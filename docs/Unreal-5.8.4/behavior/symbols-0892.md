# Записи 891001–892000

[По модулям](README.md) · [Предыдущий том](symbols-0891.md) · [Следующий том](symbols-0893.md)

<a id="sym-891001"></a>

## UPropertyAnimatorCoreSubsystem::RegisterSetterResolver

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 124 · prototype

```
bool UPropertyAnimatorCoreSubsystem::RegisterSetterResolver(FName InPropertyName,TFunction<UFunction * (const UObject *)> && InFunction)
```

[Разбор связанной реализации](symbols-0891.md#sym-890545)

<a id="sym-891002"></a>

## UPropertyAnimatorCoreSubsystem::UnregisterSetterResolver

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 126 · prototype

```
bool UPropertyAnimatorCoreSubsystem::UnregisterSetterResolver(FName InPropertyName)
```

[Разбор связанной реализации](symbols-0891.md#sym-890546)

<a id="sym-891003"></a>

## UPropertyAnimatorCoreSubsystem::IsSetterResolverRegistered

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 128 · prototype

```
bool UPropertyAnimatorCoreSubsystem::IsSetterResolverRegistered(FName InPropertyName) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890547)

<a id="sym-891004"></a>

## UPropertyAnimatorCoreSubsystem::ResolveSetter

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 130 · prototype

```
UFunction * UPropertyAnimatorCoreSubsystem::ResolveSetter(FName InPropertyName,const UObject * InOwner)
```

[Разбор связанной реализации](symbols-0891.md#sym-890548)

<a id="sym-891005"></a>

## UPropertyAnimatorCoreSubsystem::RegisterConverterClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 133 · prototype

```
bool UPropertyAnimatorCoreSubsystem::RegisterConverterClass(const UClass * InConverterClass)
```

[Разбор связанной реализации](symbols-0891.md#sym-890534)

Комментарий исходника

```
Register a converter class
```

<a id="sym-891006"></a>

## UPropertyAnimatorCoreSubsystem::UnregisterConverterClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 136 · prototype

```
bool UPropertyAnimatorCoreSubsystem::UnregisterConverterClass(const UClass * InConverterClass)
```

[Разбор связанной реализации](symbols-0891.md#sym-890535)

Комментарий исходника

```
Unregister a converter class
```

<a id="sym-891007"></a>

## UPropertyAnimatorCoreSubsystem::IsConverterClassRegistered

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 139 · prototype

```
bool UPropertyAnimatorCoreSubsystem::IsConverterClassRegistered(const UClass * InConverterClass)
```

[Разбор связанной реализации](symbols-0891.md#sym-890536)

Комментарий исходника

```
Is this converter class registered
```

<a id="sym-891008"></a>

## UPropertyAnimatorCoreSubsystem::IsConversionSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 142 · prototype

```
bool UPropertyAnimatorCoreSubsystem::IsConversionSupported(const FPropertyBagPropertyDesc & InFromProperty,const FPropertyBagPropertyDesc & InToProperty)
```

[Разбор связанной реализации](symbols-0891.md#sym-890537)

Комментарий исходника

```
Checks if any converter supports the type conversion
```

<a id="sym-891009"></a>

## UPropertyAnimatorCoreSubsystem::GetSupportedConverters

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 145 · prototype

```
TSet<UPropertyAnimatorCoreConverterBase * > UPropertyAnimatorCoreSubsystem::GetSupportedConverters(const FPropertyBagPropertyDesc & InFromProperty,const FPropertyBagPropertyDesc & InToProperty) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890538)

Комментарий исходника

```
Finds suitable converters for a type conversion
```

<a id="sym-891010"></a>

## UPropertyAnimatorCoreSubsystem::RegisterPropertyAlias

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 148 · prototype

```
bool UPropertyAnimatorCoreSubsystem::RegisterPropertyAlias(const FString & InPropertyIdentifier,const FString & InAliasPropertyName)
```

[Разбор связанной реализации](symbols-0891.md#sym-890539)

Комментарий исходника

```
Registers a property alias by using a property identifier and property name, property identifier should be like Type.InnerType.PropertyName
```

<a id="sym-891011"></a>

## UPropertyAnimatorCoreSubsystem::UnregisterPropertyAlias

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 151 · prototype

```
bool UPropertyAnimatorCoreSubsystem::UnregisterPropertyAlias(const FString & InPropertyIdentifier)
```

[Разбор связанной реализации](symbols-0891.md#sym-890540)

Комментарий исходника

```
Unregisters a property alias
```

<a id="sym-891012"></a>

## UPropertyAnimatorCoreSubsystem::FindPropertyAlias

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 154 · prototype

```
FString UPropertyAnimatorCoreSubsystem::FindPropertyAlias(const FString & InPropertyIdentifier) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890541)

Комментарий исходника

```
Finds a property alias registered or none
```

<a id="sym-891013"></a>

## UPropertyAnimatorCoreSubsystem::CreateAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 157 · prototype

```
UPropertyAnimatorCoreBase * UPropertyAnimatorCoreSubsystem::CreateAnimator(AActor * InActor,const UClass * InAnimatorClass,UPropertyAnimatorCorePresetBase * InPreset=nullptr,bool bInTransact=false) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890495)

Комментарий исходника

```
Create an animator of specific class for an actor
```

<a id="sym-891014"></a>

## UPropertyAnimatorCoreSubsystem::CreateAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 160 · prototype

```
TSet<UPropertyAnimatorCoreBase * > UPropertyAnimatorCoreSubsystem::CreateAnimators(const TSet<AActor * > & InActors,const UClass * InAnimatorClass,UPropertyAnimatorCorePresetBase * InPreset=nullptr,bool bInTransact=false) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890496)

Комментарий исходника

```
Create animators of specific class for actors
```

<a id="sym-891015"></a>

## UPropertyAnimatorCoreSubsystem::CreateAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 163 · prototype

```
TSet<UPropertyAnimatorCoreBase * > UPropertyAnimatorCoreSubsystem::CreateAnimators(const TSet<AActor * > & InActors,const UClass * InAnimatorClass,const TSet<UPropertyAnimatorCorePresetBase * > & InPresets,bool bInTransact=false) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890497)

Комментарий исходника

```
Create animators of specific class for actors with presets
```

<a id="sym-891016"></a>

## UPropertyAnimatorCoreSubsystem::CloneAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 166 · prototype

```
TSet<UPropertyAnimatorCoreBase * > UPropertyAnimatorCoreSubsystem::CloneAnimators(const TSet<UPropertyAnimatorCoreBase * > & InAnimators,AActor * InTargetActor,bool bInTransact=false) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890498)

Комментарий исходника

```
Clone animators onto an actor
```

<a id="sym-891017"></a>

## UPropertyAnimatorCoreSubsystem::RemoveAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 169 · prototype

```
bool UPropertyAnimatorCoreSubsystem::RemoveAnimator(UPropertyAnimatorCoreBase * InAnimator,bool bInTransact=false) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890499)

Комментарий исходника

```
Removes a animator bound to an owner
```

<a id="sym-891018"></a>

## UPropertyAnimatorCoreSubsystem::RemoveAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 172 · prototype

```
bool UPropertyAnimatorCoreSubsystem::RemoveAnimators(const TSet<UPropertyAnimatorCoreBase * > & InAnimators,bool bInTransact=false) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890500)

Комментарий исходника

```
Removes animators from their owner
```

<a id="sym-891019"></a>

## UPropertyAnimatorCoreSubsystem::RemoveAnimatorComponents

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 175 · prototype

```
bool UPropertyAnimatorCoreSubsystem::RemoveAnimatorComponents(const TSet<UPropertyAnimatorCoreComponent * > & InComponents,bool bInTransact=false) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890501)

Комментарий исходника

```
Removes animator components from their actor
```

<a id="sym-891020"></a>

## UPropertyAnimatorCoreSubsystem::ApplyAnimatorPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 178 · prototype

```
bool UPropertyAnimatorCoreSubsystem::ApplyAnimatorPreset(UPropertyAnimatorCoreBase * InAnimator,UPropertyAnimatorCorePresetBase * InPreset,bool bInTransact=false)
```

[Разбор связанной реализации](symbols-0891.md#sym-890502)

Комментарий исходника

```
Apply a preset on an existing animator
```

<a id="sym-891021"></a>

## UPropertyAnimatorCoreSubsystem::UnapplyAnimatorPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 181 · prototype

```
bool UPropertyAnimatorCoreSubsystem::UnapplyAnimatorPreset(UPropertyAnimatorCoreBase * InAnimator,UPropertyAnimatorCorePresetBase * InPreset,bool bInTransact=false)
```

[Разбор связанной реализации](symbols-0891.md#sym-890503)

Комментарий исходника

```
Unapply a preset from an existing animator
```

<a id="sym-891022"></a>

## UPropertyAnimatorCoreSubsystem::LinkAnimatorProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 184 · prototype

```
bool UPropertyAnimatorCoreSubsystem::LinkAnimatorProperty(UPropertyAnimatorCoreBase * InAnimator,FPropertyAnimatorCoreData & InProperty,bool bInTransact=false)
```

[Разбор связанной реализации](symbols-0891.md#sym-890504)

Комментарий исходника

```
Link a property to an existing animator
```

<a id="sym-891023"></a>

## UPropertyAnimatorCoreSubsystem::LinkAnimatorProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 185 · prototype

```
bool UPropertyAnimatorCoreSubsystem::LinkAnimatorProperties(UPropertyAnimatorCoreBase * InAnimator,const TSet<FPropertyAnimatorCoreData> & InProperties,bool bInTransact=false)
```

[Разбор связанной реализации](symbols-0891.md#sym-890505)

<a id="sym-891024"></a>

## UPropertyAnimatorCoreSubsystem::UnlinkAnimatorProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 188 · prototype

```
bool UPropertyAnimatorCoreSubsystem::UnlinkAnimatorProperty(UPropertyAnimatorCoreBase * InAnimator,FPropertyAnimatorCoreData & InProperty,bool bInTransact=false)
```

[Разбор связанной реализации](symbols-0891.md#sym-890506)

Комментарий исходника

```
Unlink a property from an existing animator
```

<a id="sym-891025"></a>

## UPropertyAnimatorCoreSubsystem::UnlinkAnimatorProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 189 · prototype

```
bool UPropertyAnimatorCoreSubsystem::UnlinkAnimatorProperties(UPropertyAnimatorCoreBase * InAnimator,const TSet<FPropertyAnimatorCoreData> & InProperties,bool bInTransact=false)
```

[Разбор связанной реализации](symbols-0891.md#sym-890507)

<a id="sym-891026"></a>

## UPropertyAnimatorCoreSubsystem::UnlinkAnimatorProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 190 · prototype

```
bool UPropertyAnimatorCoreSubsystem::UnlinkAnimatorProperties(const TSet<UPropertyAnimatorCoreContext * > & InPropertyContexts,bool bInTransact=false)
```

[Разбор связанной реализации](symbols-0891.md#sym-890508)

<a id="sym-891027"></a>

## UPropertyAnimatorCoreSubsystem::SetAnimatorPropertiesEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 193 · prototype

```
void UPropertyAnimatorCoreSubsystem::SetAnimatorPropertiesEnabled(const TSet<UPropertyAnimatorCoreContext * > & InPropertyContexts,bool bInEnabled,bool bInTransact=false)
```

[Разбор связанной реализации](symbols-0891.md#sym-890509)

Комментарий исходника

```
Set the enabled state of animator property context
```

<a id="sym-891028"></a>

## UPropertyAnimatorCoreSubsystem::SetActorAnimatorsEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 196 · prototype

```
void UPropertyAnimatorCoreSubsystem::SetActorAnimatorsEnabled(const TSet<AActor * > & InActors,bool bInEnabled,bool bInTransact=false)
```

[Разбор связанной реализации](symbols-0891.md#sym-890542)

Комментарий исходника

```
Set the enabled state of animators attached to actors, will disable state globally on the component
```

<a id="sym-891029"></a>

## UPropertyAnimatorCoreSubsystem::SetLevelAnimatorsEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 199 · prototype

```
void UPropertyAnimatorCoreSubsystem::SetLevelAnimatorsEnabled(const UWorld * InWorld,bool bInEnabled,bool bInTransact=false)
```

[Разбор связанной реализации](symbols-0891.md#sym-890543)

Комментарий исходника

```
Set the enabled state of animators in a world, will disable state globally on the component
```

<a id="sym-891030"></a>

## UPropertyAnimatorCoreSubsystem::SetAnimatorsEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 202 · prototype

```
void UPropertyAnimatorCoreSubsystem::SetAnimatorsEnabled(const TSet<UPropertyAnimatorCoreBase * > & InAnimators,bool bInEnabled,bool bInTransact=false)
```

[Разбор связанной реализации](symbols-0891.md#sym-890544)

Комментарий исходника

```
Set the enabled state of animators provided
```

<a id="sym-891031"></a>

## UPropertyAnimatorCoreSubsystem::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 206 · prototype

```
UPropertyAnimatorCoreSubsystem::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnAnimatorsSetEnabled,const UWorld *,bool,bool)
```

Явное объявление · строки 206–206

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAnimatorsSetEnabled,const UWorld *,bool,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-891032"></a>

## UPropertyAnimatorCoreSubsystem::RegisterAnimatorClasses

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 218 · prototype

```
void UPropertyAnimatorCoreSubsystem::RegisterAnimatorClasses()
```

[Разбор связанной реализации](symbols-0891.md#sym-890550)

Комментарий исходника

```
Scan for children of each of the following classes and registers their CDO:
1. UPropertyAnimatorCoreBase
2. UPropertyAnimatorCoreHandlerBase
3. UPropertyAnimatorCoreResolver
4. UPropertyAnimatorCoreTimeSourceBase
5. UPropertyAnimatorCorePresetBase
6. UPropertyAnimatorCoreConverterBase
```

<a id="sym-891033"></a>

## UPropertyAnimatorCoreSubsystem::OnAssetRegistryFilesLoaded

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 220 · prototype

```
void UPropertyAnimatorCoreSubsystem::OnAssetRegistryFilesLoaded()
```

[Разбор связанной реализации](symbols-0891.md#sym-890551)

<a id="sym-891034"></a>

## UPropertyAnimatorCoreSubsystem::OnAssetRegistryAssetAdded

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 221 · prototype

```
void UPropertyAnimatorCoreSubsystem::OnAssetRegistryAssetAdded(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0891.md#sym-890552)

<a id="sym-891035"></a>

## UPropertyAnimatorCoreSubsystem::OnAssetRegistryAssetRemoved

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 222 · prototype

```
void UPropertyAnimatorCoreSubsystem::OnAssetRegistryAssetRemoved(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0891.md#sym-890553)

<a id="sym-891036"></a>

## UPropertyAnimatorCoreSubsystem::OnAssetRegistryAssetUpdated

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 223 · prototype

```
void UPropertyAnimatorCoreSubsystem::OnAssetRegistryAssetUpdated(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0891.md#sym-890554)

<a id="sym-891037"></a>

## UPropertyAnimatorCoreSubsystem::RegisterPresetAsset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 224 · prototype

```
void UPropertyAnimatorCoreSubsystem::RegisterPresetAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0891.md#sym-890555)

<a id="sym-891038"></a>

## UPropertyAnimatorCoreSubsystem::UnregisterPresetAsset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 225 · prototype

```
void UPropertyAnimatorCoreSubsystem::UnregisterPresetAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0891.md#sym-890556)

<a id="sym-891039"></a>

## UPropertyAnimatorCoreManualTimeSource::GetCustomTimePropertyName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreManualTimeSource.h, строка 27 · prototype

```
FName UPropertyAnimatorCoreManualTimeSource::GetCustomTimePropertyName()
```

[Разбор связанной реализации](symbols-0891.md#sym-890557)

<a id="sym-891040"></a>

## UPropertyAnimatorCoreManualTimeSource::UPropertyAnimatorCoreManualTimeSource

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreManualTimeSource.h, строка 29 · function

```
UPropertyAnimatorCoreManualTimeSource::UPropertyAnimatorCoreManualTimeSource()
```

AST · строки 29–31

```
30 Инициализирует — : UPropertyAnimatorCoreTimeSourceBase(TEXT("Manual"))
31 Пустое тело функции.
```

<a id="sym-891041"></a>

## UPropertyAnimatorCoreManualTimeSource::SetCustomTime

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreManualTimeSource.h, строка 33 · prototype

```
void UPropertyAnimatorCoreManualTimeSource::SetCustomTime(double InTime)
```

[Разбор связанной реализации](symbols-0891.md#sym-890558)

<a id="sym-891042"></a>

## UPropertyAnimatorCoreManualTimeSource::GetCustomTime

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreManualTimeSource.h, строка 34 · function

```
double UPropertyAnimatorCoreManualTimeSource::GetCustomTime() const
```

AST · строки 34–37

```
36 Возвращает CustomTime
```

<a id="sym-891043"></a>

## UPropertyAnimatorCoreManualTimeSource::SetPlaybackState

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreManualTimeSource.h, строка 39 · prototype

```
void UPropertyAnimatorCoreManualTimeSource::SetPlaybackState(EPropertyAnimatorCoreManualStatus InState)
```

[Разбор связанной реализации](symbols-0891.md#sym-890559)

<a id="sym-891044"></a>

## UPropertyAnimatorCoreManualTimeSource::GetPlaybackState

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreManualTimeSource.h, строка 40 · function

```
EPropertyAnimatorCoreManualStatus UPropertyAnimatorCoreManualTimeSource::GetPlaybackState() const
```

AST · строки 40–43

```
42 Возвращает PlaybackState
```

<a id="sym-891045"></a>

## UPropertyAnimatorCoreManualTimeSource::Play

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreManualTimeSource.h, строка 45 · prototype

```
void UPropertyAnimatorCoreManualTimeSource::Play(bool bInForward)
```

[Разбор связанной реализации](symbols-0891.md#sym-890565)

<a id="sym-891046"></a>

## UPropertyAnimatorCoreManualTimeSource::Pause

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreManualTimeSource.h, строка 46 · prototype

```
void UPropertyAnimatorCoreManualTimeSource::Pause()
```

[Разбор связанной реализации](symbols-0891.md#sym-890566)

<a id="sym-891047"></a>

## UPropertyAnimatorCoreManualTimeSource::Stop

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreManualTimeSource.h, строка 47 · prototype

```
void UPropertyAnimatorCoreManualTimeSource::Stop()
```

[Разбор связанной реализации](symbols-0891.md#sym-890567)

<a id="sym-891048"></a>

## UPropertyAnimatorCoreManualTimeSource::GetPlaybackStatus

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreManualTimeSource.h, строка 49 · prototype

```
EPropertyAnimatorCoreManualStatus UPropertyAnimatorCoreManualTimeSource::GetPlaybackStatus() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890568)

<a id="sym-891049"></a>

## UPropertyAnimatorCoreManualTimeSource::IsPlaying

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreManualTimeSource.h, строка 50 · prototype

```
bool UPropertyAnimatorCoreManualTimeSource::IsPlaying() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890569)

<a id="sym-891050"></a>

## UPropertyAnimatorCoreManualTimeSource::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreManualTimeSource.h, строка 55 · prototype

```
void UPropertyAnimatorCoreManualTimeSource::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0891.md#sym-890570)

<a id="sym-891051"></a>

## UPropertyAnimatorCoreManualTimeSource::UpdateEvaluationData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreManualTimeSource.h, строка 60 · prototype

```
bool UPropertyAnimatorCoreManualTimeSource::UpdateEvaluationData(FPropertyAnimatorCoreTimeSourceEvaluationData & OutData)
```

[Разбор связанной реализации](symbols-0891.md#sym-890560)

Комментарий исходника

```
~ Begin UPropertyAnimatorTimeSourceBase
```

<a id="sym-891052"></a>

## UPropertyAnimatorCoreManualTimeSource::OnTimeSourceActive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreManualTimeSource.h, строка 61 · prototype

```
void UPropertyAnimatorCoreManualTimeSource::OnTimeSourceActive()
```

[Разбор связанной реализации](symbols-0891.md#sym-890561)

<a id="sym-891053"></a>

## UPropertyAnimatorCoreManualTimeSource::OnTimeSourceInactive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreManualTimeSource.h, строка 62 · prototype

```
void UPropertyAnimatorCoreManualTimeSource::OnTimeSourceInactive()
```

[Разбор связанной реализации](symbols-0891.md#sym-890562)

<a id="sym-891054"></a>

## UPropertyAnimatorCoreManualTimeSource::ImportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreManualTimeSource.h, строка 63 · prototype

```
bool UPropertyAnimatorCoreManualTimeSource::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890563)

<a id="sym-891055"></a>

## UPropertyAnimatorCoreManualTimeSource::ExportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreManualTimeSource.h, строка 64 · prototype

```
bool UPropertyAnimatorCoreManualTimeSource::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890564)

<a id="sym-891056"></a>

## UPropertyAnimatorCoreManualTimeSource::OnStateChanged

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreManualTimeSource.h, строка 67 · prototype

```
void UPropertyAnimatorCoreManualTimeSource::OnStateChanged()
```

[Разбор связанной реализации](symbols-0891.md#sym-890571)

<a id="sym-891057"></a>

## UPropertyAnimatorCoreSequencerTimeSource::UPropertyAnimatorCoreSequencerTimeSource

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreSequencerTimeSource.h, строка 31 · function

```
UPropertyAnimatorCoreSequencerTimeSource::UPropertyAnimatorCoreSequencerTimeSource()
```

AST · строки 31–33

```
32 Инициализирует — : UPropertyAnimatorCoreTimeSourceBase(TEXT("Sequencer"))
33 Пустое тело функции.
```

<a id="sym-891058"></a>

## UPropertyAnimatorCoreSequencerTimeSource::UpdateEvaluationData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreSequencerTimeSource.h, строка 36 · prototype

```
bool UPropertyAnimatorCoreSequencerTimeSource::UpdateEvaluationData(FPropertyAnimatorCoreTimeSourceEvaluationData & OutData)
```

[Разбор связанной реализации](symbols-0891.md#sym-890572)

Комментарий исходника

```
~ Begin UPropertyAnimatorTimeSourceBase
```

<a id="sym-891059"></a>

## UPropertyAnimatorCoreSequencerTimeSource::OnSequencerTimeEvaluated

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreSequencerTimeSource.h, строка 39 · prototype

```
void UPropertyAnimatorCoreSequencerTimeSource::OnSequencerTimeEvaluated(const TOptional<double> & InTimeEval,const TOptional<float> & InMagnitudeEval)
```

[Разбор связанной реализации](symbols-0891.md#sym-890573)

<a id="sym-891060"></a>

## UPropertyAnimatorCoreSystemTimeSource::UPropertyAnimatorCoreSystemTimeSource

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreSystemTimeSource.h, строка 47 · function

```
UPropertyAnimatorCoreSystemTimeSource::UPropertyAnimatorCoreSystemTimeSource()
```

AST · строки 47–49

```
48 Инициализирует — : UPropertyAnimatorCoreTimeSourceBase(TEXT("System"))
49 Пустое тело функции.
```

<a id="sym-891061"></a>

## UPropertyAnimatorCoreSystemTimeSource::SetMode

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreSystemTimeSource.h, строка 51 · prototype

```
void UPropertyAnimatorCoreSystemTimeSource::SetMode(EPropertyAnimatorCoreSystemMode InMode)
```

[Разбор связанной реализации](symbols-0891.md#sym-890578)

<a id="sym-891062"></a>

## UPropertyAnimatorCoreSystemTimeSource::GetMode

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreSystemTimeSource.h, строка 52 · function

```
EPropertyAnimatorCoreSystemMode UPropertyAnimatorCoreSystemTimeSource::GetMode() const
```

AST · строки 52–55

```
54 Возвращает Mode
```

<a id="sym-891063"></a>

## UPropertyAnimatorCoreSystemTimeSource::SetUseUtc

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreSystemTimeSource.h, строка 57 · prototype

```
void UPropertyAnimatorCoreSystemTimeSource::SetUseUtc(bool bInUseUtc)
```

[Разбор связанной реализации](symbols-0891.md#sym-890579)

<a id="sym-891064"></a>

## UPropertyAnimatorCoreSystemTimeSource::GetUseUtc

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreSystemTimeSource.h, строка 58 · function

```
bool UPropertyAnimatorCoreSystemTimeSource::GetUseUtc() const
```

AST · строки 58–61

```
60 Возвращает bUseUtc
```

<a id="sym-891065"></a>

## UPropertyAnimatorCoreSystemTimeSource::SetCountdownFormat

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreSystemTimeSource.h, строка 63 · prototype

```
void UPropertyAnimatorCoreSystemTimeSource::SetCountdownFormat(EPropertyAnimatorCoreSystemCountdownFormat InFormat)
```

[Разбор связанной реализации](symbols-0891.md#sym-890580)

<a id="sym-891066"></a>

## UPropertyAnimatorCoreSystemTimeSource::GetCountdownFormat

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreSystemTimeSource.h, строка 64 · function

```
EPropertyAnimatorCoreSystemCountdownFormat UPropertyAnimatorCoreSystemTimeSource::GetCountdownFormat() const
```

AST · строки 64–67

```
66 Возвращает CountdownFormat
```

<a id="sym-891067"></a>

## UPropertyAnimatorCoreSystemTimeSource::SetCountdownDuration

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreSystemTimeSource.h, строка 69 · prototype

```
void UPropertyAnimatorCoreSystemTimeSource::SetCountdownDuration(const FTimespan & InTimeSpan)
```

[Разбор связанной реализации](symbols-0891.md#sym-890581)

<a id="sym-891068"></a>

## UPropertyAnimatorCoreSystemTimeSource::GetCountdownDuration

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreSystemTimeSource.h, строка 70 · function

```
void UPropertyAnimatorCoreSystemTimeSource::GetCountdownDuration(FTimespan & OutTimeSpan) const
```

Выполняет присваивание OutTimeSpan из CountdownTimeSpan. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в OutTimeSpan значение CountdownTimeSpan
```

<a id="sym-891069"></a>

## UPropertyAnimatorCoreSystemTimeSource::SetCountdownDuration

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreSystemTimeSource.h, строка 75 · prototype

```
void UPropertyAnimatorCoreSystemTimeSource::SetCountdownDuration(const FString & InDuration)
```

[Разбор связанной реализации](symbols-0891.md#sym-890582)

<a id="sym-891070"></a>

## UPropertyAnimatorCoreSystemTimeSource::GetCountdownDuration

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreSystemTimeSource.h, строка 76 · function

```
const FString & UPropertyAnimatorCoreSystemTimeSource::GetCountdownDuration() const
```

Границы Ctags · строки 76–79

```
78 Возвращает CountdownDuration
```

<a id="sym-891071"></a>

## UPropertyAnimatorCoreSystemTimeSource::ParseTime

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreSystemTimeSource.h, строка 82 · prototype

```
FTimespan UPropertyAnimatorCoreSystemTimeSource::ParseTime(const FString & InFormat)
```

[Разбор связанной реализации](symbols-0891.md#sym-890586)

<a id="sym-891072"></a>

## UPropertyAnimatorCoreSystemTimeSource::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreSystemTimeSource.h, строка 86 · prototype

```
void UPropertyAnimatorCoreSystemTimeSource::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0891.md#sym-890583)

<a id="sym-891073"></a>

## UPropertyAnimatorCoreSystemTimeSource::UpdateEvaluationData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreSystemTimeSource.h, строка 91 · prototype

```
bool UPropertyAnimatorCoreSystemTimeSource::UpdateEvaluationData(FPropertyAnimatorCoreTimeSourceEvaluationData & OutData)
```

[Разбор связанной реализации](symbols-0891.md#sym-890574)

Комментарий исходника

```
~ Begin UPropertyAnimatorTimeSourceBase
```

<a id="sym-891074"></a>

## UPropertyAnimatorCoreSystemTimeSource::OnTimeSourceActive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreSystemTimeSource.h, строка 92 · prototype

```
void UPropertyAnimatorCoreSystemTimeSource::OnTimeSourceActive()
```

[Разбор связанной реализации](symbols-0891.md#sym-890575)

<a id="sym-891075"></a>

## UPropertyAnimatorCoreSystemTimeSource::ImportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreSystemTimeSource.h, строка 93 · prototype

```
bool UPropertyAnimatorCoreSystemTimeSource::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890576)

<a id="sym-891076"></a>

## UPropertyAnimatorCoreSystemTimeSource::ExportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreSystemTimeSource.h, строка 94 · prototype

```
bool UPropertyAnimatorCoreSystemTimeSource::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890577)

<a id="sym-891077"></a>

## UPropertyAnimatorCoreSystemTimeSource::OnModeChanged

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreSystemTimeSource.h, строка 97 · prototype

```
void UPropertyAnimatorCoreSystemTimeSource::OnModeChanged()
```

[Разбор связанной реализации](symbols-0891.md#sym-890584)

<a id="sym-891078"></a>

## UPropertyAnimatorCoreSystemTimeSource::SetActivationTime

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreSystemTimeSource.h, строка 98 · prototype

```
void UPropertyAnimatorCoreSystemTimeSource::SetActivationTime()
```

[Разбор связанной реализации](symbols-0891.md#sym-890585)

<a id="sym-891079"></a>

## UPropertyAnimatorCoreTimeSourceBase::UPropertyAnimatorCoreTimeSourceBase

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreTimeSourceBase.h, строка 43 · function

```
UPropertyAnimatorCoreTimeSourceBase::UPropertyAnimatorCoreTimeSourceBase()
```

AST · строки 43–45

```
44 Инициализирует — : UPropertyAnimatorCoreTimeSourceBase(NAME_None)
45 Пустое тело функции.
```

<a id="sym-891080"></a>

## UPropertyAnimatorCoreTimeSourceBase::UPropertyAnimatorCoreTimeSourceBase

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreTimeSourceBase.h, строка 47 · function

```
UPropertyAnimatorCoreTimeSourceBase::UPropertyAnimatorCoreTimeSourceBase(const FName & InSourceName)
```

AST · строки 47–49

```
48 Инициализирует — : TimeSourceName(InSourceName)
49 Пустое тело функции.
```

<a id="sym-891081"></a>

## UPropertyAnimatorCoreTimeSourceBase::ActivateTimeSource

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreTimeSourceBase.h, строка 51 · prototype

```
void UPropertyAnimatorCoreTimeSourceBase::ActivateTimeSource()
```

[Разбор связанной реализации](symbols-0891.md#sym-890587)

<a id="sym-891082"></a>

## UPropertyAnimatorCoreTimeSourceBase::DeactivateTimeSource

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreTimeSourceBase.h, строка 52 · prototype

```
void UPropertyAnimatorCoreTimeSourceBase::DeactivateTimeSource()
```

[Разбор связанной реализации](symbols-0891.md#sym-890588)

<a id="sym-891083"></a>

## UPropertyAnimatorCoreTimeSourceBase::IsTimeSourceActive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreTimeSourceBase.h, строка 54 · function

```
bool UPropertyAnimatorCoreTimeSourceBase::IsTimeSourceActive() const
```

AST · строки 54–57

```
56 Возвращает bTimeSourceActive
```

<a id="sym-891084"></a>

## UPropertyAnimatorCoreTimeSourceBase::FetchEvaluationData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreTimeSourceBase.h, строка 59 · prototype

```
EPropertyAnimatorCoreTimeSourceResult UPropertyAnimatorCoreTimeSourceBase::FetchEvaluationData(FPropertyAnimatorCoreTimeSourceEvaluationData & OutEvaluationData)
```

[Разбор связанной реализации](symbols-0891.md#sym-890589)

<a id="sym-891085"></a>

## UPropertyAnimatorCoreTimeSourceBase::GetTimeSourceName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreTimeSourceBase.h, строка 61 · function

```
FName UPropertyAnimatorCoreTimeSourceBase::GetTimeSourceName() const
```

AST · строки 61–64

```
63 Возвращает TimeSourceName
```

<a id="sym-891086"></a>

## UPropertyAnimatorCoreTimeSourceBase::SetFrameRate

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreTimeSourceBase.h, строка 66 · prototype

```
void UPropertyAnimatorCoreTimeSourceBase::SetFrameRate(float InFrameRate)
```

[Разбор связанной реализации](symbols-0891.md#sym-890590)

<a id="sym-891087"></a>

## UPropertyAnimatorCoreTimeSourceBase::GetFrameRate

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreTimeSourceBase.h, строка 67 · function

```
float UPropertyAnimatorCoreTimeSourceBase::GetFrameRate() const
```

AST · строки 67–70

```
69 Возвращает FrameRate
```

<a id="sym-891088"></a>

## UPropertyAnimatorCoreTimeSourceBase::SetUseFrameRate

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreTimeSourceBase.h, строка 72 · prototype

```
void UPropertyAnimatorCoreTimeSourceBase::SetUseFrameRate(bool bInUseFrameRate)
```

[Разбор связанной реализации](symbols-0891.md#sym-890591)

<a id="sym-891089"></a>

## UPropertyAnimatorCoreTimeSourceBase::GetUseFrameRate

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreTimeSourceBase.h, строка 73 · function

```
bool UPropertyAnimatorCoreTimeSourceBase::GetUseFrameRate() const
```

AST · строки 73–76

```
75 Возвращает bUseFrameRate
```

<a id="sym-891090"></a>

## UPropertyAnimatorCoreTimeSourceBase::GetLastTimeElapsed

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreTimeSourceBase.h, строка 78 · function

```
double UPropertyAnimatorCoreTimeSourceBase::GetLastTimeElapsed() const
```

AST · строки 78–81

```
80 Возвращает LastTimeElapsed
```

<a id="sym-891091"></a>

## UPropertyAnimatorCoreTimeSourceBase::ImportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreTimeSourceBase.h, строка 84 · prototype

```
bool UPropertyAnimatorCoreTimeSourceBase::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890592)

Комментарий исходника

```
~ Begin IPropertyAnimatorCorePresetable
```

<a id="sym-891092"></a>

## UPropertyAnimatorCoreTimeSourceBase::ExportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreTimeSourceBase.h, строка 85 · prototype

```
bool UPropertyAnimatorCoreTimeSourceBase::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890593)

<a id="sym-891093"></a>

## UPropertyAnimatorCoreTimeSourceBase::UpdateEvaluationData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreTimeSourceBase.h, строка 90 · prototype

```
bool UPropertyAnimatorCoreTimeSourceBase::UpdateEvaluationData(FPropertyAnimatorCoreTimeSourceEvaluationData & OutData)
```

[Разбор связанной реализации](symbols-0891.md#sym-890594)

Комментарий исходника

```
Retrieve evaluation data to provide animators, return true if data is valid, false otherwise
```

<a id="sym-891094"></a>

## UPropertyAnimatorCoreTimeSourceBase::OnTimeSourceRegistered

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreTimeSourceBase.h, строка 93 · function

```
void UPropertyAnimatorCoreTimeSourceBase::OnTimeSourceRegistered()
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-891095"></a>

## UPropertyAnimatorCoreTimeSourceBase::OnTimeSourceUnregistered

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreTimeSourceBase.h, строка 96 · function

```
void UPropertyAnimatorCoreTimeSourceBase::OnTimeSourceUnregistered()
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-891096"></a>

## UPropertyAnimatorCoreTimeSourceBase::OnTimeSourceActive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreTimeSourceBase.h, строка 99 · function

```
void UPropertyAnimatorCoreTimeSourceBase::OnTimeSourceActive()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-891097"></a>

## UPropertyAnimatorCoreTimeSourceBase::OnTimeSourceInactive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreTimeSourceBase.h, строка 102 · function

```
void UPropertyAnimatorCoreTimeSourceBase::OnTimeSourceInactive()
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-891098"></a>

## UPropertyAnimatorCoreTimeSourceBase::IsFramerateAllowed

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreTimeSourceBase.h, строка 105 · prototype

```
bool UPropertyAnimatorCoreTimeSourceBase::IsFramerateAllowed(double InNewTime) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890595)

<a id="sym-891099"></a>

## UPropertyAnimatorCoreWorldTimeSource::UPropertyAnimatorCoreWorldTimeSource

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreWorldTimeSource.h, строка 18 · function

```
UPropertyAnimatorCoreWorldTimeSource::UPropertyAnimatorCoreWorldTimeSource()
```

AST · строки 18–20

```
19 Инициализирует — : UPropertyAnimatorCoreTimeSourceBase(TEXT("World"))
20 Пустое тело функции.
```

<a id="sym-891100"></a>

## UPropertyAnimatorCoreWorldTimeSource::UpdateEvaluationData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/TimeSources/PropertyAnimatorCoreWorldTimeSource.h, строка 23 · prototype

```
bool UPropertyAnimatorCoreWorldTimeSource::UpdateEvaluationData(FPropertyAnimatorCoreTimeSourceEvaluationData & OutData)
```

[Разбор связанной реализации](symbols-0891.md#sym-890596)

Комментарий исходника

```
~ Begin UPropertyAnimatorTimeSourceBase
```

<a id="sym-891101"></a>

## FPropertyAnimatorCoreEditorContextTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorContextTypeCustomization.cpp, строка 15 · function

```
void FPropertyAnimatorCoreEditorContextTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InRow,IPropertyTypeCustomizationUtils & InUtils)
```

AST · строки 15–90

```
17 Если (!InPropertyHandle->IsValidHandle())
19   Завершает вызов без значения
23 Объявляет — const TSharedPtr<IPropertyHandle> LinkedPropertiesHandle = InPropertyHandle->GetChildHandle(0);
24 Если (!LinkedPropertiesHandle.IsValid() || !LinkedPropertiesHandle->IsValidHandle())
26   Завершает вызов без значения
30 Объявляет — const TSharedPtr<IPropertyHandle> LinkedPropertyHandle = LinkedPropertiesHandle->GetChildHandle(0);
31 Если (!LinkedPropertyHandle.IsValid() || !LinkedPropertyHandle->IsValidHandle())
33   Завершает вызов без значения
36 Объявляет — TArray<UObject*> Objects;
37 Вызывает LinkedPropertyHandle->GetOuterObjects(Objects)
38 Если (Objects.IsEmpty())
40   Завершает вызов без значения
43 Объявляет — const UPropertyAnimatorCoreContext* PropertyContext = Cast<UPropertyAnimatorCoreContext>(Objects[0]);
44 Если (!PropertyContext)
46   Завершает вызов без значения
49 Записывает в PropertyContextHandle значение LinkedPropertyHandle
50 Объявляет — const FString PropertyDisplayName = PropertyContext->GetAnimatedProperty().GetPropertyDisplayName();
51 Объявляет — const FName PropertyTypeName = PropertyContext->GetAnimatedProperty().GetLeafPropertyTypeName();
53 Операция — InRow .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &FPropertyAnimatorCoreEditorContextTypeCustomization::IsPropertyEnabled) .OnCheckStateChanged(this, &FPropertyAnimatorCoreEditorContextTypeCustomization::OnPropertyEnabled) ] + SHorizontalBox::Slot() .FillWidth(1.f) [ LinkedPropertiesHandle->CreatePropertyNameWidget(FText::FromString(PropertyDisplayName + TEXT(" (") + PropertyTypeName.ToString() + TEXT(")"))) ] ] .ValueContent() .HAlign(HAlign_Left) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SNew(SButton) .ContentPadding(2.f) .ToolTipText(LOCTEXT("UnlinkProperty", "Unlink property from animator")) .OnClicked(this, &FPropertyAnimatorCoreEditorContextTypeCustomization::UnlinkProperty) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) .DesiredSizeOverride(FVector2D(16.f)) ] ] ]
```

<a id="sym-891102"></a>

## FPropertyAnimatorCoreEditorContextTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorContextTypeCustomization.cpp, строка 92 · function

```
void FPropertyAnimatorCoreEditorContextTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InBuilder,IPropertyTypeCustomizationUtils & InUtils)
```

AST · строки 92–114

```
94 Объявляет — static const TSet<FName> SkipProperties { GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCoreContext, bAnimated) };
99 Если (PropertyContextHandle.IsValid() && PropertyContextHandle->IsValidHandle())
101   Объявляет — uint32 ChildrenCount = 0;
102   Вызывает PropertyContextHandle->GetNumChildren(ChildrenCount)
104   Цикл — for (uint32 ChildIndex = 0; ChildIndex < ChildrenCount; ++ChildIndex)
106     Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = PropertyContextHandle->GetChildHandle(ChildIndex);
108     Если (ChildHandle.IsValid() && !SkipProperties.Contains(ChildHandle->GetProperty()->GetFName()))
110       Вызывает InBuilder.AddProperty(ChildHandle.ToSharedRef())
```

<a id="sym-891103"></a>

## FPropertyAnimatorCoreEditorContextTypeCustomization::IsPropertyEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorContextTypeCustomization.cpp, строка 116 · function

```
ECheckBoxState FPropertyAnimatorCoreEditorContextTypeCustomization::IsPropertyEnabled() const
```

AST · строки 116–145

```
118 Объявляет — TOptional<ECheckBoxState> State;
120 Если (PropertyContextHandle.IsValid())
122   Объявляет — TArray<UObject*> Objects;
123   Вызывает PropertyContextHandle->GetOuterObjects(Objects)
125   Перебор — for (UObject* Object : Objects)
127     Если (UPropertyAnimatorCoreContext* ContextObject = Cast<UPropertyAnimatorCoreContext>(Object))
129       Объявляет — const ECheckBoxState ContextState = ContextObject->IsAnimated() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked;
131       Если (!State.IsSet())
133         Записывает в State значение ContextState
135       Иначе
135         Если (State.GetValue() != ContextState)
137           Записывает в State значение ECheckBoxState::Undetermined
138           Выходит из ближайшего цикла или switch — break;
144 Возвращает State.Get(ECheckBoxState::Undetermined)
```

<a id="sym-891104"></a>

## FPropertyAnimatorCoreEditorContextTypeCustomization::OnPropertyEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorContextTypeCustomization.cpp, строка 147 · function

```
void FPropertyAnimatorCoreEditorContextTypeCustomization::OnPropertyEnabled(ECheckBoxState InNewState) const
```

AST · строки 147–168

```
149 Если (!PropertyContextHandle.IsValid())
151   Завершает вызов без значения
154 Объявляет — TArray<UObject*> Objects;
155 Вызывает PropertyContextHandle->GetOuterObjects(Objects)
157 Объявляет — TSet<UPropertyAnimatorCoreContext*> PropertyContexts;
158 Вызывает Algo::Transform(Objects, PropertyContexts, [](UObject* InObject) { return Cast<UPropertyAnimatorCoreContext>(InObject); })
163 Если (UPropertyAnimatorCoreSubsystem* AnimatorSubsystem = UPropertyAnimatorCoreSubsystem::Get())
165   Объявляет — constexpr bool bShouldTransact = true;
166   Вызывает AnimatorSubsystem->SetAnimatorPropertiesEnabled(PropertyContexts, InNewState == ECheckBoxState::Checked, bShouldTransact)
```

<a id="sym-891105"></a>

## FPropertyAnimatorCoreEditorContextTypeCustomization::OnPropertyEnabled::__anonfd61ce500102

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorContextTypeCustomization.cpp, строка 159 · function

```
FPropertyAnimatorCoreEditorContextTypeCustomization::OnPropertyEnabled::__anonfd61ce500102(UObject* InObject)
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — []
160 Возвращает Cast<UPropertyAnimatorCoreContext>(InObject)
```

<a id="sym-891106"></a>

## FPropertyAnimatorCoreEditorContextTypeCustomization::UnlinkProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorContextTypeCustomization.cpp, строка 170 · function

```
FReply FPropertyAnimatorCoreEditorContextTypeCustomization::UnlinkProperty() const
```

AST · строки 170–193

```
172 Если (!PropertyContextHandle.IsValid())
174   Возвращает FReply::Unhandled()
177 Объявляет — TArray<UObject*> Objects;
178 Вызывает PropertyContextHandle->GetOuterObjects(Objects)
180 Объявляет — TSet<UPropertyAnimatorCoreContext*> PropertyContexts;
181 Вызывает Algo::Transform(Objects, PropertyContexts, [](UObject* InObject) { return Cast<UPropertyAnimatorCoreContext>(InObject); })
186 Если (UPropertyAnimatorCoreSubsystem* AnimatorSubsystem = UPropertyAnimatorCoreSubsystem::Get())
188   Объявляет — constexpr bool bShouldTransact = true;
189   Вызывает AnimatorSubsystem->UnlinkAnimatorProperties(PropertyContexts, bShouldTransact)
192 Возвращает FReply::Handled()
```

<a id="sym-891107"></a>

## FPropertyAnimatorCoreEditorContextTypeCustomization::UnlinkProperty::__anonfd61ce500202

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorContextTypeCustomization.cpp, строка 182 · function

```
FPropertyAnimatorCoreEditorContextTypeCustomization::UnlinkProperty::__anonfd61ce500202(UObject* InObject)
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — []
183 Возвращает Cast<UPropertyAnimatorCoreContext>(InObject)
```

<a id="sym-891108"></a>

## FPropertyAnimatorCoreEditorContextTypeCustomization::MakeInstance

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorContextTypeCustomization.h, строка 18 · function

```
TSharedRef<IPropertyTypeCustomization> FPropertyAnimatorCoreEditorContextTypeCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShared<FPropertyAnimatorCoreEditorContextTypeCustomization>()
```

<a id="sym-891109"></a>

## FPropertyAnimatorCoreEditorContextTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorContextTypeCustomization.h, строка 24 · prototype

```
void FPropertyAnimatorCoreEditorContextTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InRow,IPropertyTypeCustomizationUtils & InUtils)
```

[Разбор связанной реализации](symbols-0892.md#sym-891101)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-891110"></a>

## FPropertyAnimatorCoreEditorContextTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorContextTypeCustomization.h, строка 25 · prototype

```
void FPropertyAnimatorCoreEditorContextTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InBuilder,IPropertyTypeCustomizationUtils & InUtils)
```

[Разбор связанной реализации](symbols-0892.md#sym-891102)

<a id="sym-891111"></a>

## FPropertyAnimatorCoreEditorContextTypeCustomization::IsPropertyEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorContextTypeCustomization.h, строка 29 · prototype

```
ECheckBoxState FPropertyAnimatorCoreEditorContextTypeCustomization::IsPropertyEnabled() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891103)

<a id="sym-891112"></a>

## FPropertyAnimatorCoreEditorContextTypeCustomization::OnPropertyEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorContextTypeCustomization.h, строка 30 · prototype

```
void FPropertyAnimatorCoreEditorContextTypeCustomization::OnPropertyEnabled(ECheckBoxState InNewState) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891104)

<a id="sym-891113"></a>

## FPropertyAnimatorCoreEditorContextTypeCustomization::UnlinkProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorContextTypeCustomization.h, строка 31 · prototype

```
FReply FPropertyAnimatorCoreEditorContextTypeCustomization::UnlinkProperty() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891106)

<a id="sym-891114"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.cpp, строка 22 · function

```
void FPropertyAnimatorCoreEditorDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 22–138

```
24 Объявляет — const TSharedPtr<IPropertyHandle> LinkedPropertiesHandle = InDetailBuilder.GetProperty( UPropertyAnimatorCoreBase::GetLinkedPropertiesPropertyName(), UPropertyAnimatorCoreBase::StaticClass() );
29 Если (!LinkedPropertiesHandle.IsValid())
31   Завершает вызов без значения
34 Записывает в AnimatorsWeak значение InDetailBuilder.GetObjectsOfTypeBeingCustomized<UPropertyAnimatorCoreBase>()
36 Если (AnimatorsWeak.IsEmpty())
38   Завершает вызов без значения
41 Объявляет — IDetailPropertyRow* PropertyRow = InDetailBuilder.EditDefaultProperty(LinkedPropertiesHandle);
43 Если (!PropertyRow)
45   Завершает вызов без значения
48 Вызывает PropertyRow->ShouldAutoExpand(true)
50 Объявляет — const TSharedRef<SWidget> NewValueWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SNew(SButton) .ContentPadding(2.f) .ToolTipText(LOCTEXT("UnlinkProperties", "Unlink properties from this animator")) .IsEnabled(this, &FPropertyAnimatorCoreEditorDetailCustomization::IsAnyPropertyLinked) .OnClicked(this, &FPropertyAnimatorCoreEditorDetailCustomization::UnlinkProperties) .Content() [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.f)) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SNew(SComboButton) .ContentPadding(2.f) .ButtonStyle(&FCoreStyle::Get().GetWidgetStyle<FButtonStyle>("Button")) .ToolTipText(LOCTEXT("LinkProperties", "Link properties to this animator")) .HasDownArrow(false) .OnGetMenuContent(this, &FPropertyAnimatorCoreEditorDetailCustomization::GenerateLinkMenu) .ButtonContent() [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.f)) .Image(FAppStyle::Get().GetBrush("Icons.Plus")) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SNew(SButton) .ContentPadding(2.f) .ButtonStyle(&FCoreStyle::Get().GetWidgetStyle<FButtonStyle>("Button")) .ToolTipText(LOCTEXT("CreatePropertyPreset", "Create a preset from these properties")) .Visibility(AnimatorsWeak.Num() == 1 ? EVisibility::Visible : EVisibility::Collapsed) .OnClicked(this, &FPropertyAnimatorCoreEditorDetailCustomization::OnCreatePropertyPresetClicked) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.f)) .Image(FPropertyAnimatorCoreEditorStyle::Get().GetBrush("PropertyControlIcon.Export")) ] ];
101 Если (FDetailWidgetDecl* ValueWidget = PropertyRow->CustomValueWidget())
103   Записывает в ValueWidget->Widget значение NewValueWidget
105 Иначе
107   Операция — PropertyRow->CustomWidget(true) .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsEnabled(this, &FPropertyAnimatorCoreEditorDetailCustomization::IsAnyPropertyLinked) .IsChecked(this, &FPropertyAnimatorCoreEditorDetailCustomization::IsPropertiesEnabled) .OnCheckStateChanged(this, &FPropertyAnimatorCoreEditorDetailCustomization::OnPropertiesEnabled) ] + SHorizontalBox::Slot() .FillWidth(1.f) [ LinkedPropertiesHandle->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(InDetailBuilder.GetDetailFont()) .Text(this, &FPropertyAnimatorCoreEditorDetailCustomization::GetPropertiesCountText) ] ] .ValueContent() [ NewValueWidget ]
```

<a id="sym-891115"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::GetPropertiesCount

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.cpp, строка 140 · function

```
int32 FPropertyAnimatorCoreEditorDetailCustomization::GetPropertiesCount() const
```

AST · строки 140–165

```
142 Объявляет — int32 Count = INDEX_NONE;
143 Перебор — for (const TWeakObjectPtr<UPropertyAnimatorCoreBase>& AnimatorWeak : AnimatorsWeak)
145   Объявляет — const UPropertyAnimatorCoreBase* Animator = AnimatorWeak.Get();
146   Если (!Animator)
148     Переходит к следующей итерации — continue;
151   Объявляет — const int32 LinkedPropertiesCount = Animator->GetLinkedPropertiesCount();
153   Если (Count == INDEX_NONE)
155     Записывает в Count значение LinkedPropertiesCount
157   Иначе
157     Если (Count != LinkedPropertiesCount)
159       Записывает в Count значение INDEX_NONE
160       Выходит из ближайшего цикла или switch — break;
164 Возвращает Count
```

<a id="sym-891116"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::GetPropertiesCountText

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.cpp, строка 167 · function

```
FText FPropertyAnimatorCoreEditorDetailCustomization::GetPropertiesCountText() const
```

AST · строки 167–177

```
169 Объявляет — const int32 Count = GetPropertiesCount();
171 Если (Count != INDEX_NONE)
173   Возвращает FText::Format(LOCTEXT("LinkedPropertiesCount", " ({0}) "), FText::FromString(FString::FromInt(Count)))
176 Возвращает LOCTEXT("LinkedPropertiesCountMismatch", " (multiple) ")
```

<a id="sym-891117"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::GenerateLinkMenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.cpp, строка 179 · function

```
TSharedRef<SWidget> FPropertyAnimatorCoreEditorDetailCustomization::GenerateLinkMenu()
```

AST · строки 179–205

```
181 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
183 Если (AnimatorsWeak.IsEmpty() || !ToolMenus)
185   Возвращает SNullWidget::NullWidget
188 Объявляет — static constexpr TCHAR MenuName[] = TEXT("LinkPropertiesCustomizationMenu");
190 Если (!ToolMenus->IsMenuRegistered(MenuName))
192   Объявляет — UToolMenu* const LinkPropertiesMenu = ToolMenus->RegisterMenu(MenuName, NAME_None, EMultiBoxType::Menu);
193   Вызывает LinkPropertiesMenu->AddDynamicSection(TEXT("FillLinkPropertiesCustomizationMenu"), FNewToolMenuDelegate::CreateStatic(&FPropertyAnimatorCoreEditorDetailCustomization::FillLinkMenu))
196 Объявляет — UPropertyAnimatorCoreEditorMenuContext* MenuContext = NewObject<UPropertyAnimatorCoreEditorMenuContext>();
198 Объявляет — TSet<UPropertyAnimatorCoreBase*> Animators;
199 Вызывает Algo::Transform(AnimatorsWeak, Animators, [](const TWeakObjectPtr<UPropertyAnimatorCoreBase>& InAnimatorWeak) { return InAnimatorWeak.Get(); })
203 Вызывает MenuContext->SetAnimators(Animators)
204 Возвращает ToolMenus->GenerateWidget(MenuName, FToolMenuContext(MenuContext))
```

<a id="sym-891118"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::GenerateLinkMenu::__anon15e20f7c0102

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.cpp, строка 200 · function

```
FPropertyAnimatorCoreEditorDetailCustomization::GenerateLinkMenu::__anon15e20f7c0102(const TWeakObjectPtr<UPropertyAnimatorCoreBase>& InAnimatorWeak)
```

Лямбда AST · строки 200–202

```
199 Захват лямбды — []
201 Возвращает InAnimatorWeak.Get()
```

<a id="sym-891119"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::FillLinkMenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.cpp, строка 207 · function

```
void FPropertyAnimatorCoreEditorDetailCustomization::FillLinkMenu(UToolMenu * InToolMenu)
```

AST · строки 207–245

```
209 Объявляет — UPropertyAnimatorCoreEditorSubsystem* AnimatorEditorSubsystem = UPropertyAnimatorCoreEditorSubsystem::Get();
210 Объявляет — const UPropertyAnimatorCoreEditorMenuContext* MenuContextObject = InToolMenu->FindContext<UPropertyAnimatorCoreEditorMenuContext>();
212 Если (!AnimatorEditorSubsystem || !MenuContextObject)
214   Завершает вызов без значения
217 Объявляет — TSet<UObject*> ContextObjects;
218 Вызывает Algo::TransformIf( MenuContextObject->GetAnimators(), ContextObjects, [](const UPropertyAnimatorCoreBase* InAnimator) { return IsValid(InAnimator); }, [](UPropertyAnimatorCoreBase* InAnimator) { return InAnimator; } )
231 Если (ContextObjects.IsEmpty())
233   Завершает вызов без значения
236 Объявляет — const FPropertyAnimatorCoreEditorMenuContext MenuContext(ContextObjects, {});
237 Объявляет — FPropertyAnimatorCoreEditorMenuOptions MenuOptions( { EPropertyAnimatorCoreEditorMenuType::Link } );
242 Вызывает MenuOptions.CreateSubMenu(false)
244 Вызывает AnimatorEditorSubsystem->FillAnimatorMenu(InToolMenu, MenuContext, MenuOptions)
```

<a id="sym-891120"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::FillLinkMenu::__anon15e20f7c0202

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.cpp, строка 222 · function

```
FPropertyAnimatorCoreEditorDetailCustomization::FillLinkMenu::__anon15e20f7c0202(const UPropertyAnimatorCoreBase* InAnimator)
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — []
223 Возвращает IsValid(InAnimator)
```

<a id="sym-891121"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::FillLinkMenu::__anon15e20f7c0302

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.cpp, строка 226 · function

```
FPropertyAnimatorCoreEditorDetailCustomization::FillLinkMenu::__anon15e20f7c0302(UPropertyAnimatorCoreBase* InAnimator)
```

Лямбда AST · строки 226–228

```
225 Захват лямбды — []
227 Возвращает InAnimator
```

<a id="sym-891122"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::IsAnyPropertyLinked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.cpp, строка 247 · function

```
bool FPropertyAnimatorCoreEditorDetailCustomization::IsAnyPropertyLinked() const
```

AST · строки 247–264

```
249 Перебор — for (const TWeakObjectPtr<UPropertyAnimatorCoreBase>& AnimatorWeak : AnimatorsWeak)
251   Объявляет — const UPropertyAnimatorCoreBase* Animator = AnimatorWeak.Get();
252   Если (!Animator)
254     Переходит к следующей итерации — continue;
257   Если (Animator->GetLinkedPropertiesCount() > 0)
259     Возвращает true
263 Возвращает false
```

<a id="sym-891123"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::IsPropertiesEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.cpp, строка 266 · function

```
ECheckBoxState FPropertyAnimatorCoreEditorDetailCustomization::IsPropertiesEnabled() const
```

AST · строки 266–316

```
268 Объявляет — TOptional<ECheckBoxState> State;
269 Перебор — for (const TWeakObjectPtr<UPropertyAnimatorCoreBase>& AnimatorWeak : AnimatorsWeak)
271   Объявляет — UPropertyAnimatorCoreBase* Animator = AnimatorWeak.Get();
272   Если (!Animator)
274     Переходит к следующей итерации — continue;
277   Объявляет — int32 EnabledProperties = 0;
278   Объявляет — constexpr bool bResolve = false;
279   Вызывает Animator->ForEachLinkedProperty<UPropertyAnimatorCoreContext>([&EnabledProperties](UPropertyAnimatorCoreContext* InOptions, const FPropertyAnimatorCoreData& InProperty)->bool { if (InOptions->IsAnimated()) { EnabledProperties++; } return true; }, bResolve)
288   Объявляет — const int32 LinkedProperties = Animator->GetLinkedPropertiesCount();
290   Объявляет — ECheckBoxState AnimatorState = ECheckBoxState::Undetermined;
291   Если (LinkedProperties > 0 && EnabledProperties == 0)
293     Записывает в AnimatorState значение ECheckBoxState::Unchecked
295   Иначе
295     Если (LinkedProperties > 0 && EnabledProperties < LinkedProperties)
297       Записывает в AnimatorState значение ECheckBoxState::Undetermined
299     Иначе
301       Записывает в AnimatorState значение ECheckBoxState::Checked
304   Если (!State.IsSet())
306     Записывает в State значение AnimatorState
308   Иначе
308     Если (State.GetValue() != AnimatorState)
310       Записывает в State значение ECheckBoxState::Undetermined
311       Выходит из ближайшего цикла или switch — break;
315 Возвращает State.Get(ECheckBoxState::Undetermined)
```

<a id="sym-891124"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::IsPropertiesEnabled::__anon15e20f7c0402

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.cpp, строка 280 · function

```
bool FPropertyAnimatorCoreEditorDetailCustomization::IsPropertiesEnabled::__anon15e20f7c0402(UPropertyAnimatorCoreContext* InOptions, const FPropertyAnimatorCoreData& InProperty)
```

Лямбда AST · строки 280–286

```
279 Захват лямбды — [&EnabledProperties]
281 Если (InOptions->IsAnimated())
283   Операция — EnabledProperties++
285 Возвращает true
```

<a id="sym-891125"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::OnPropertiesEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.cpp, строка 318 · function

```
void FPropertyAnimatorCoreEditorDetailCustomization::OnPropertiesEnabled(ECheckBoxState InNewState) const
```

AST · строки 318–347

```
320 Если (InNewState == ECheckBoxState::Undetermined)
322   Завершает вызов без значения
325 Объявляет — TSet<UPropertyAnimatorCoreContext*> PropertyContexts;
326 Перебор — for (const TWeakObjectPtr<UPropertyAnimatorCoreBase>& AnimatorWeak : AnimatorsWeak)
328   Объявляет — const UPropertyAnimatorCoreBase* Animator = AnimatorWeak.Get();
329   Если (!Animator)
331     Переходит к следующей итерации — continue;
334   Объявляет — constexpr bool bResolve = false;
335   Вызывает Animator->ForEachLinkedProperty<UPropertyAnimatorCoreContext>([&PropertyContexts](UPropertyAnimatorCoreContext* InOptions, const FPropertyAnimatorCoreData& InProperty)->bool { PropertyContexts.Add(InOptions); return true; }, bResolve)
342 Если (UPropertyAnimatorCoreSubsystem* AnimatorSubsystem = UPropertyAnimatorCoreSubsystem::Get())
344   Объявляет — constexpr bool bShouldTransact = true;
345   Вызывает AnimatorSubsystem->SetAnimatorPropertiesEnabled(PropertyContexts, InNewState == ECheckBoxState::Checked, bShouldTransact)
```

<a id="sym-891126"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::OnPropertiesEnabled::__anon15e20f7c0502

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.cpp, строка 336 · function

```
bool FPropertyAnimatorCoreEditorDetailCustomization::OnPropertiesEnabled::__anon15e20f7c0502(UPropertyAnimatorCoreContext* InOptions, const FPropertyAnimatorCoreData& InProperty)
```

Лямбда AST · строки 336–339

```
335 Захват лямбды — [&PropertyContexts]
337 Вызывает PropertyContexts.Add(InOptions)
338 Возвращает true
```

<a id="sym-891127"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::UnlinkProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.cpp, строка 349 · function

```
FReply FPropertyAnimatorCoreEditorDetailCustomization::UnlinkProperties() const
```

AST · строки 349–370

```
351 Если (UPropertyAnimatorCoreSubsystem* AnimatorSubsystem = UPropertyAnimatorCoreSubsystem::Get())
353   Объявляет — TSet<UPropertyAnimatorCoreContext*> PropertyContexts;
354   Перебор — for (const TWeakObjectPtr<UPropertyAnimatorCoreBase>& AnimatorWeak : AnimatorsWeak)
356     Объявляет — const UPropertyAnimatorCoreBase* Animator = AnimatorWeak.Get();
357     Если (!Animator)
359       Переходит к следующей итерации — continue;
362     Вызывает PropertyContexts.Append(Animator->GetLinkedPropertiesContext())
365   Объявляет — constexpr bool bShouldTransact = true;
366   Вызывает AnimatorSubsystem->UnlinkAnimatorProperties(PropertyContexts, bShouldTransact)
369 Возвращает FReply::Handled()
```

<a id="sym-891128"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::OnCreatePropertyPresetClicked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.cpp, строка 372 · function

```
FReply FPropertyAnimatorCoreEditorDetailCustomization::OnCreatePropertyPresetClicked() const
```

AST · строки 372–391

```
374 Если (AnimatorsWeak.IsEmpty())
376   Возвращает FReply::Handled()
379 Объявляет — const UPropertyAnimatorCoreBase* Animator = AnimatorsWeak[0].Get();
380 Если (!Animator)
382   Возвращает FReply::Handled()
385 Если (UPropertyAnimatorCoreEditorSubsystem* AnimatorEditorSubsystem = UPropertyAnimatorCoreEditorSubsystem::Get())
387   Вызывает AnimatorEditorSubsystem->CreatePresetAsset(UPropertyAnimatorCorePropertyPreset::StaticClass(), TArray<IPropertyAnimatorCorePresetable*>{Animator->GetLinkedPropertiesContext()})
390 Возвращает FReply::Handled()
```

<a id="sym-891129"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::MakeInstance

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.h, строка 19 · function

```
TSharedRef<IDetailCustomization> FPropertyAnimatorCoreEditorDetailCustomization::MakeInstance()
```

AST · строки 19–22

```
21 Возвращает MakeShared<FPropertyAnimatorCoreEditorDetailCustomization>()
```

<a id="sym-891130"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.h, строка 25 · prototype

```
void FPropertyAnimatorCoreEditorDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0892.md#sym-891114)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-891131"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::FillLinkMenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.h, строка 29 · prototype

```
void FPropertyAnimatorCoreEditorDetailCustomization::FillLinkMenu(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-0892.md#sym-891119)

<a id="sym-891132"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::GenerateLinkMenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.h, строка 31 · prototype

```
TSharedRef<SWidget> FPropertyAnimatorCoreEditorDetailCustomization::GenerateLinkMenu()
```

[Разбор связанной реализации](symbols-0892.md#sym-891117)

<a id="sym-891133"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::IsAnyPropertyLinked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.h, строка 33 · prototype

```
bool FPropertyAnimatorCoreEditorDetailCustomization::IsAnyPropertyLinked() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891122)

<a id="sym-891134"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::IsPropertiesEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.h, строка 34 · prototype

```
ECheckBoxState FPropertyAnimatorCoreEditorDetailCustomization::IsPropertiesEnabled() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891123)

<a id="sym-891135"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::OnPropertiesEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.h, строка 35 · prototype

```
void FPropertyAnimatorCoreEditorDetailCustomization::OnPropertiesEnabled(ECheckBoxState InNewState) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891125)

<a id="sym-891136"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::GetPropertiesCount

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.h, строка 37 · prototype

```
int32 FPropertyAnimatorCoreEditorDetailCustomization::GetPropertiesCount() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891115)

<a id="sym-891137"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::GetPropertiesCountText

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.h, строка 38 · prototype

```
FText FPropertyAnimatorCoreEditorDetailCustomization::GetPropertiesCountText() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891116)

<a id="sym-891138"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::UnlinkProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.h, строка 40 · prototype

```
FReply FPropertyAnimatorCoreEditorDetailCustomization::UnlinkProperties() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891127)

<a id="sym-891139"></a>

## FPropertyAnimatorCoreEditorDetailCustomization::OnCreatePropertyPresetClicked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorDetailCustomization.h, строка 42 · prototype

```
FReply FPropertyAnimatorCoreEditorDetailCustomization::OnCreatePropertyPresetClicked() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891128)

<a id="sym-891140"></a>

## FPropertyAnimatorCoreEditorManualStateTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorManualStateTypeCustomization.cpp, строка 13 · function

```
void FPropertyAnimatorCoreEditorManualStateTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InRow,IPropertyTypeCustomizationUtils & InUtils)
```

AST · строки 13–119

```
15 Если (!InPropertyHandle->IsValidHandle())
17   Завершает вызов без значения
20 Записывает в StatusPropertyHandle значение InPropertyHandle
22 Если (const TSharedPtr<IPropertyHandle> ParentHandle = InPropertyHandle->GetParentHandle())
24   Записывает в CustomTimePropertyHandle значение ParentHandle->GetChildHandle(UPropertyAnimatorCoreManualTimeSource::GetCustomTimePropertyName(), /** Recurse */false)
27 Операция — InRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ]
32 Объявляет — const FVector2D ImageSize(16.f);
34 Операция — InRow.ValueContent() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 0.f, 5.f) .HAlign(HAlign_Fill) [ SNew(SButton) .HAlign(HAlign_Fill) .ButtonColorAndOpacity(this, &FPropertyAnimatorCoreEditorManualStateTypeCustomization::IsPlaybackStatusActive, EPropertyAnimatorCoreManualStatus::PlayingBackward) .OnClicked(this, &FPropertyAnimatorCoreEditorManualStateTypeCustomization::SetPlaybackStatus, EPropertyAnimatorCoreManualStatus::PlayingBackward) .IsEnabled(this, &FPropertyAnimatorCoreEditorManualStateTypeCustomization::IsPlaybackStatusAllowed, EPropertyAnimatorCoreManualStatus::PlayingBackward) [ SNew(SImage) .DesiredSizeOverride(ImageSize) .Image(FPropertyAnimatorCoreEditorStyle::Get().GetBrush(TEXT("ManualTimeSourceControl.PlayBackward"))) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 0.f, 0.f, 5.f) .HAlign(HAlign_Fill) [ SNew(SButton) .HAlign(HAlign_Fill) .ButtonColorAndOpacity(this, &FPropertyAnimatorCoreEditorManualStateTypeCustomization::IsPlaybackStatusActive, EPropertyAnimatorCoreManualStatus::PlayingForward) .OnClicked(this, &FPropertyAnimatorCoreEditorManualStateTypeCustomization::SetPlaybackStatus, EPropertyAnimatorCoreManualStatus::PlayingForward) .IsEnabled(this, &FPropertyAnimatorCoreEditorManualStateTypeCustomization::IsPlaybackStatusAllowed, EPropertyAnimatorCoreManualStatus::PlayingForward) [ SNew(SImage) .DesiredSizeOverride(ImageSize) .Image(FPropertyAnimatorCoreEditorStyle::Get().GetBrush(TEXT("ManualTimeSourceControl.PlayForward"))) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 0.f, 0.f, 5.f) .HAlign(HAlign_Fill) [ SNew(SButton) .HAlign(HAlign_Fill) .ButtonColorAndOpacity(this, &FPropertyAnimatorCoreEditorManualStateTypeCustomization::IsPlaybackStatusActive, EPropertyAnimatorCoreManualStatus::Paused) .OnClicked(this, &FPropertyAnimatorCoreEditorManualStateTypeCustomization::SetPlaybackStatus, EPropertyAnimatorCoreManualStatus::Paused) .IsEnabled(this, &FPropertyAnimatorCoreEditorManualStateTypeCustomization::IsPlaybackStatusAllowed, EPropertyAnimatorCoreManualStatus::Paused) [ SNew(SImage) .DesiredSizeOverride(ImageSize) .Image(FPropertyAnimatorCoreEditorStyle::Get().GetBrush(TEXT("ManualTimeSourceControl.Pause"))) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 0.f, 0.f, 5.f) .HAlign(HAlign_Fill) [ SNew(SButton) .HAlign(HAlign_Fill) .ButtonColorAndOpacity(this, &FPropertyAnimatorCoreEditorManualStateTypeCustomization::IsPlaybackStatusActive, EPropertyAnimatorCoreManualStatus::Stopped) .OnClicked(this, &FPropertyAnimatorCoreEditorManualStateTypeCustomization::SetPlaybackStatus, EPropertyAnimatorCoreManualStatus::Stopped) .IsEnabled(this, &FPropertyAnimatorCoreEditorManualStateTypeCustomization::IsPlaybackStatusAllowed, EPropertyAnimatorCoreManualStatus::Stopped) [ SNew(SImage) .DesiredSizeOverride(ImageSize) .Image(FPropertyAnimatorCoreEditorStyle::Get().GetBrush(TEXT("ManualTimeSourceControl.Stop"))) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 0.f, 0.f, 5.f) .HAlign(HAlign_Fill) [ SNew(SButton) .HAlign(HAlign_Fill) .ButtonColorAndOpacity(FStyleColors::White) .OnClicked(this, &FPropertyAnimatorCoreEditorManualStateTypeCustomization::ResetPlaybackStatus) .Visibility(CustomTimePropertyHandle.IsValid() ? EVisibility::Visible : EVisibility::Collapsed) [ SNew(SImage) .DesiredSizeOverride(ImageSize) .Image(FPropertyAnimatorCoreEditorStyle::Get().GetBrush(TEXT("ManualTimeSourceControl.Reset"))) ] ] ]
```

<a id="sym-891141"></a>

## FPropertyAnimatorCoreEditorManualStateTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorManualStateTypeCustomization.cpp, строка 121 · function

```
void FPropertyAnimatorCoreEditorManualStateTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InBuilder,IPropertyTypeCustomizationUtils & InUtils)
```

AST · строки 121–123

```
122 Пустое тело функции.
```

<a id="sym-891142"></a>

## FPropertyAnimatorCoreEditorManualStateTypeCustomization::SetPlaybackStatus

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorManualStateTypeCustomization.cpp, строка 125 · function

```
FReply FPropertyAnimatorCoreEditorManualStateTypeCustomization::SetPlaybackStatus(EPropertyAnimatorCoreManualStatus InStatus)
```

AST · строки 125–133

```
127 Если (StatusPropertyHandle.IsValid() && StatusPropertyHandle->IsValidHandle())
129   Вызывает StatusPropertyHandle->SetValue(static_cast<uint8>(InStatus))
132 Возвращает FReply::Handled()
```

<a id="sym-891143"></a>

## FPropertyAnimatorCoreEditorManualStateTypeCustomization::ResetPlaybackStatus

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorManualStateTypeCustomization.cpp, строка 135 · function

```
FReply FPropertyAnimatorCoreEditorManualStateTypeCustomization::ResetPlaybackStatus()
```

AST · строки 135–148

```
137 Если (StatusPropertyHandle.IsValid() && StatusPropertyHandle->IsValidHandle())
139   Вызывает StatusPropertyHandle->SetValue(static_cast<uint8>(EPropertyAnimatorCoreManualStatus::Paused))
142 Если (CustomTimePropertyHandle.IsValid() && CustomTimePropertyHandle->IsValidHandle())
144   Вызывает CustomTimePropertyHandle->SetValue(0.0)
147 Возвращает FReply::Handled()
```

<a id="sym-891144"></a>

## FPropertyAnimatorCoreEditorManualStateTypeCustomization::IsPlaybackStatusAllowed

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorManualStateTypeCustomization.cpp, строка 150 · function

```
bool FPropertyAnimatorCoreEditorManualStateTypeCustomization::IsPlaybackStatusAllowed(EPropertyAnimatorCoreManualStatus InStatus) const
```

AST · строки 150–187

```
152 Если (StatusPropertyHandle.IsValid() && StatusPropertyHandle->IsValidHandle())
154   Объявляет — uint8 CurrentStatus = 0;
155   Если (StatusPropertyHandle->GetValue(CurrentStatus) == FPropertyAccess::Success)
157     Выбор ветви — switch(static_cast<EPropertyAnimatorCoreManualStatus>(CurrentStatus))
159       Ветка EPropertyAnimatorCoreManualStatus::Stopped
161         Возвращает InStatus == EPropertyAnimatorCoreManualStatus::PlayingForward || InStatus == EPropertyAnimatorCoreManualStatus::PlayingBackward
164       Ветка EPropertyAnimatorCoreManualStatus::Paused
166         Возвращает InStatus == EPropertyAnimatorCoreManualStatus::PlayingForward || InStatus == EPropertyAnimatorCoreManualStatus::PlayingBackward || InStatus == EPropertyAnimatorCoreManualStatus::Stopped
170       Ветка EPropertyAnimatorCoreManualStatus::PlayingForward
172         Возвращает InStatus == EPropertyAnimatorCoreManualStatus::PlayingBackward || InStatus == EPropertyAnimatorCoreManualStatus::Paused || InStatus == EPropertyAnimatorCoreManualStatus::Stopped
176       Ветка EPropertyAnimatorCoreManualStatus::PlayingBackward
178         Возвращает InStatus == EPropertyAnimatorCoreManualStatus::PlayingForward || InStatus == EPropertyAnimatorCoreManualStatus::Paused || InStatus == EPropertyAnimatorCoreManualStatus::Stopped
186 Возвращает false
```

<a id="sym-891145"></a>

## FPropertyAnimatorCoreEditorManualStateTypeCustomization::IsPlaybackStatusActive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorManualStateTypeCustomization.cpp, строка 189 · function

```
FSlateColor FPropertyAnimatorCoreEditorManualStateTypeCustomization::IsPlaybackStatusActive(EPropertyAnimatorCoreManualStatus InStatus) const
```

AST · строки 189–204

```
191 Если (StatusPropertyHandle.IsValid() && StatusPropertyHandle->IsValidHandle())
193   Объявляет — uint8 CurrentStatus = 0;
194   Если (StatusPropertyHandle->GetValue(CurrentStatus) == FPropertyAccess::Success)
196     Если (InStatus == static_cast<EPropertyAnimatorCoreManualStatus>(CurrentStatus))
198       Возвращает FStyleColors::Select
203 Возвращает FStyleColors::White
```

<a id="sym-891146"></a>

## FPropertyAnimatorCoreEditorManualStateTypeCustomization::MakeInstance

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorManualStateTypeCustomization.h, строка 17 · function

```
TSharedRef<IPropertyTypeCustomization> FPropertyAnimatorCoreEditorManualStateTypeCustomization::MakeInstance()
```

AST · строки 17–20

```
19 Возвращает MakeShared<FPropertyAnimatorCoreEditorManualStateTypeCustomization>()
```

<a id="sym-891147"></a>

## FPropertyAnimatorCoreEditorManualStateTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorManualStateTypeCustomization.h, строка 23 · prototype

```
void FPropertyAnimatorCoreEditorManualStateTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InRow,IPropertyTypeCustomizationUtils & InUtils)
```

[Разбор связанной реализации](symbols-0892.md#sym-891140)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-891148"></a>

## FPropertyAnimatorCoreEditorManualStateTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorManualStateTypeCustomization.h, строка 24 · prototype

```
void FPropertyAnimatorCoreEditorManualStateTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InBuilder,IPropertyTypeCustomizationUtils & InUtils)
```

[Разбор связанной реализации](symbols-0892.md#sym-891141)

<a id="sym-891149"></a>

## FPropertyAnimatorCoreEditorManualStateTypeCustomization::SetPlaybackStatus

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorManualStateTypeCustomization.h, строка 28 · prototype

```
FReply FPropertyAnimatorCoreEditorManualStateTypeCustomization::SetPlaybackStatus(EPropertyAnimatorCoreManualStatus InStatus)
```

[Разбор связанной реализации](symbols-0892.md#sym-891142)

<a id="sym-891150"></a>

## FPropertyAnimatorCoreEditorManualStateTypeCustomization::ResetPlaybackStatus

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorManualStateTypeCustomization.h, строка 29 · prototype

```
FReply FPropertyAnimatorCoreEditorManualStateTypeCustomization::ResetPlaybackStatus()
```

[Разбор связанной реализации](symbols-0892.md#sym-891143)

<a id="sym-891151"></a>

## FPropertyAnimatorCoreEditorManualStateTypeCustomization::IsPlaybackStatusAllowed

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorManualStateTypeCustomization.h, строка 30 · prototype

```
bool FPropertyAnimatorCoreEditorManualStateTypeCustomization::IsPlaybackStatusAllowed(EPropertyAnimatorCoreManualStatus InStatus) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891144)

<a id="sym-891152"></a>

## FPropertyAnimatorCoreEditorManualStateTypeCustomization::IsPlaybackStatusActive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorManualStateTypeCustomization.h, строка 31 · prototype

```
FSlateColor FPropertyAnimatorCoreEditorManualStateTypeCustomization::IsPlaybackStatusActive(EPropertyAnimatorCoreManualStatus InStatus) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891145)

<a id="sym-891153"></a>

## FPropertyAnimatorCoreEditorSeedTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorSeedTypeCustomization.cpp, строка 15 · function

```
void FPropertyAnimatorCoreEditorSeedTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InRow,IPropertyTypeCustomizationUtils & InUtils)
```

AST с фрагментами · строки 15–46

```
17 Операция — check(InPropertyHandle->IsValidHandle() && !!InPropertyHandle->GetProperty() && InPropertyHandle->GetProperty()->IsA<FNumericProperty>()) InRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ]
24 Операция — InRow.ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(0.f, 0.f, 3.f, 0.f) [ InPropertyHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .OnClicked_Static(&FPropertyAnimatorCoreEditorSeedTypeCustomization::OnGenerateSeedClicked, InPropertyHandle.ToWeakPtr()) [ SNew(STextBlock) .Font(InUtils.GetRegularFont()) .Text(LOCTEXT("GenerateSeed", "Seed")) .ToolTipText(LOCTEXT("GenerateSeedTooltip", "Generates a new seed between property type min and max value")) ] ] ]
```

<a id="sym-891154"></a>

## FPropertyAnimatorCoreEditorSeedTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorSeedTypeCustomization.cpp, строка 48 · function

```
void FPropertyAnimatorCoreEditorSeedTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InBuilder,IPropertyTypeCustomizationUtils & InUtils)
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-891155"></a>

## FPropertyAnimatorCoreEditorSeedTypeCustomization::OnGenerateSeedClicked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorSeedTypeCustomization.cpp, строка 52 · function

```
FReply FPropertyAnimatorCoreEditorSeedTypeCustomization::OnGenerateSeedClicked(TWeakPtr<IPropertyHandle> InPropertyHandleWeak)
```

AST · строки 52–128

```
54 Если (const TSharedPtr<IPropertyHandle> PropertyHandle = InPropertyHandleWeak.Pin())
56   Объявляет — const FNumericProperty* NumericProperty = CastField<FNumericProperty>(PropertyHandle->GetProperty());
58   Если (NumericProperty && !NumericProperty->IsEnum())
60     Если (NumericProperty->IsInteger())
62       Объявляет — int64 MinValue = 0;
63       Объявляет — int64 MaxValue = 0;
65       Если (NumericProperty->IsA<FInt64Property>() || NumericProperty->IsA<FIntProperty>())
67         Записывает в MinValue значение TNumericLimits<int32>::Min()
68         Записывает в MaxValue значение TNumericLimits<int32>::Max()
70       Иначе
70         Если (NumericProperty->IsA<FByteProperty>())
72           Записывает в MinValue значение TNumericLimits<uint8>::Min()
73           Записывает в MaxValue значение TNumericLimits<uint8>::Max()
76       Если (PropertyHandle->HasMetaData(TEXT("ClampMin")))
78         Записывает в MinValue значение FMath::Max(PropertyHandle->GetIntMetaData(TEXT("ClampMin")), MinValue)
81       Если (PropertyHandle->HasMetaData(TEXT("ClampMax")))
83         Записывает в MaxValue значение FMath::Min(PropertyHandle->GetIntMetaData(TEXT("ClampMax")), MaxValue)
86       Цикл — for (int32 Index = 0; Index < PropertyHandle->GetNumPerObjectValues(); Index++)
88         Объявляет — const int32 Value = FMath::Lerp(MinValue, MaxValue, FMath::FRand());
89         Вызывает PropertyHandle->SetPerObjectValue(Index, LexToString(Value))
92     Иначе
92       Если (NumericProperty->IsFloatingPoint())
94         Объявляет — double MinValue = 0;
95         Объявляет — double MaxValue = 0;
97         Если (NumericProperty->IsA<FDoubleProperty>())
99           Записывает в MinValue значение TNumericLimits<double>::Min()
100           Записывает в MaxValue значение TNumericLimits<double>::Max()
102         Иначе
102           Если (NumericProperty->IsA<FFloatProperty>())
104             Записывает в MinValue значение TNumericLimits<float>::Min()
105             Записывает в MaxValue значение TNumericLimits<float>::Max()
108         Если (PropertyHandle->HasMetaData(TEXT("ClampMin")))
110           Записывает в MinValue значение FMath::Max(PropertyHandle->GetDoubleMetaData(TEXT("ClampMin")), MinValue)
113         Если (PropertyHandle->HasMetaData(TEXT("ClampMax")))
115           Записывает в MaxValue значение FMath::Min(PropertyHandle->GetDoubleMetaData(TEXT("ClampMax")), MaxValue)
118         Цикл — for (int32 Index = 0; Index < PropertyHandle->GetNumPerObjectValues(); Index++)
120           Объявляет — const double Value = FMath::Lerp(MinValue, MaxValue, FMath::FRand());
121           Вызывает PropertyHandle->SetPerObjectValue(Index, LexToString(Value))
127 Возвращает FReply::Handled()
```

<a id="sym-891156"></a>

## FPropertyAnimatorCoreEditorSeedTypeIdentifier::IsPropertyTypeCustomized

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorSeedTypeCustomization.h, строка 20 · function

```
bool FPropertyAnimatorCoreEditorSeedTypeIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & InPropertyHandle) const
```

AST · строки 20–23

```
22 Возвращает InPropertyHandle.HasMetaData(TEXT("Seed"))
```

<a id="sym-891157"></a>

## FPropertyAnimatorCoreEditorSeedTypeCustomization::MakeInstance

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorSeedTypeCustomization.h, строка 31 · function

```
TSharedRef<IPropertyTypeCustomization> FPropertyAnimatorCoreEditorSeedTypeCustomization::MakeInstance()
```

AST · строки 31–34

```
33 Возвращает MakeShared<FPropertyAnimatorCoreEditorSeedTypeCustomization>()
```

<a id="sym-891158"></a>

## FPropertyAnimatorCoreEditorSeedTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorSeedTypeCustomization.h, строка 37 · prototype

```
void FPropertyAnimatorCoreEditorSeedTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InRow,IPropertyTypeCustomizationUtils & InUtils)
```

[Разбор связанной реализации](symbols-0892.md#sym-891153)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-891159"></a>

## FPropertyAnimatorCoreEditorSeedTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorSeedTypeCustomization.h, строка 38 · prototype

```
void FPropertyAnimatorCoreEditorSeedTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InBuilder,IPropertyTypeCustomizationUtils & InUtils)
```

[Разбор связанной реализации](symbols-0892.md#sym-891154)

<a id="sym-891160"></a>

## FPropertyAnimatorCoreEditorSeedTypeCustomization::OnGenerateSeedClicked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorSeedTypeCustomization.h, строка 42 · prototype

```
FReply FPropertyAnimatorCoreEditorSeedTypeCustomization::OnGenerateSeedClicked(TWeakPtr<IPropertyHandle> InPropertyHandleWeak)
```

[Разбор связанной реализации](symbols-0892.md#sym-891155)

<a id="sym-891161"></a>

## FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorSequencerTimeSourceEvalResultTypeCustomization.cpp, строка 16 · function

```
void FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InRow,IPropertyTypeCustomizationUtils & InUtils)
```

AST · строки 16–63

```
18 Если (!InPropertyHandle->IsValidHandle())
20   Завершает вызов без значения
23 Записывает в EvalTimePropertyHandle значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPropertyAnimatorCoreSequencerTimeSourceEvalResult, EvalTime))
25 Если (!EvalTimePropertyHandle->IsValidHandle())
27   Завершает вызов без значения
30 Операция — InRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ]
35 Операция — InRow.ValueContent() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Fill) [ EvalTimePropertyHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .Padding(5.f, 0.f) .AutoWidth() .HAlign(HAlign_Fill) [ SNew(SButton) .HAlign(HAlign_Fill) .Visibility(this, &FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::GetCreateTrackButtonVisibility) .OnClicked(this, &FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::OnCreateTrackButtonClicked) .IsEnabled(this, &FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::IsCreateTrackButtonEnabled) [ SNew(STextBlock) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .Text(LOCTEXT("AddSequencerTrack", "Create track")) .ToolTipText(LOCTEXT("AddSequencerTrackTooltip", "Create a sequencer track linked to this time source")) ] ] ]
```

<a id="sym-891162"></a>

## FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorSequencerTimeSourceEvalResultTypeCustomization.cpp, строка 65 · function

```
void FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InBuilder,IPropertyTypeCustomizationUtils & InUtils)
```

AST · строки 65–68

```
66 Пустое тело функции.
```

<a id="sym-891163"></a>

## FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::OnCreateTrackButtonClicked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorSequencerTimeSourceEvalResultTypeCustomization.cpp, строка 70 · function

```
FReply FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::OnCreateTrackButtonClicked()
```

AST · строки 70–95

```
72 Объявляет — const TArray<UObject*> BindingObjects = GetBindingObjects();
74 Если (BindingObjects.IsEmpty())
76   Возвращает FReply::Handled()
79 Объявляет — TArray<AActor*> SelectedActors = GetSelectedActors();
81 Вызывает FMovieSceneAnimatorTrackEditor::OnAddAnimatorTrack.Broadcast(BindingObjects)
84 Если (GEditor)
86   Вызывает GEditor->SelectNone(/** Notify */false, /** DeselectBSP */true)
88   Цикл — for (int32 Index = 0; Index < SelectedActors.Num(); Index++)
90     Вызывает GEditor->SelectActor(SelectedActors[Index], /** Selected */true, /** Notify */Index == SelectedActors.Num() - 1)
94 Возвращает FReply::Handled()
```

<a id="sym-891164"></a>

## FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::GetCreateTrackButtonVisibility

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorSequencerTimeSourceEvalResultTypeCustomization.cpp, строка 97 · function

```
EVisibility FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::GetCreateTrackButtonVisibility() const
```

AST · строки 97–102

```
99 Возвращает EvalTimePropertyHandle.IsValid() && EvalTimePropertyHandle->IsValidHandle() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-891165"></a>

## FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::IsCreateTrackButtonEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorSequencerTimeSourceEvalResultTypeCustomization.cpp, строка 104 · function

```
bool FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::IsCreateTrackButtonEnabled() const
```

AST · строки 104–112

```
106 Объявляет — const TArray<UObject*> BindingObjects = GetBindingObjects();
108 Объявляет — int32 Count = 0;
109 Вызывает FMovieSceneAnimatorTrackEditor::OnGetAnimatorTrackCount.Broadcast(BindingObjects, Count)
111 Возвращает !BindingObjects.IsEmpty() && BindingObjects.Num() != Count
```

<a id="sym-891166"></a>

## FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::GetSelectedActors

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorSequencerTimeSourceEvalResultTypeCustomization.cpp, строка 114 · function

```
TArray<AActor * > FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::GetSelectedActors() const
```

AST · строки 114–127

```
116 Объявляет — TArray<AActor*> SelectedActors;
118 Если (GEditor)
120   Если (USelection* ActorSelection = GEditor->GetSelectedActors())
122     Вызывает ActorSelection->GetSelectedObjects<AActor>(SelectedActors)
126 Возвращает SelectedActors
```

<a id="sym-891167"></a>

## FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::GetBindingObjects

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorSequencerTimeSourceEvalResultTypeCustomization.cpp, строка 129 · function

```
TArray<UObject * > FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::GetBindingObjects() const
```

AST · строки 129–141

```
131 Объявляет — TArray<UObject*> BindingObjects;
133 Если (!EvalTimePropertyHandle.IsValid() || !EvalTimePropertyHandle->IsValidHandle())
135   Возвращает BindingObjects
138 Вызывает EvalTimePropertyHandle->GetOuterObjects(BindingObjects)
140 Возвращает BindingObjects
```

<a id="sym-891168"></a>

## FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::MakeInstance

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorSequencerTimeSourceEvalResultTypeCustomization.h, строка 19 · function

```
TSharedRef<IPropertyTypeCustomization> FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::MakeInstance()
```

AST · строки 19–22

```
21 Возвращает MakeShared<FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization>()
```

<a id="sym-891169"></a>

## FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorSequencerTimeSourceEvalResultTypeCustomization.h, строка 25 · prototype

```
void FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InRow,IPropertyTypeCustomizationUtils & InUtils)
```

[Разбор связанной реализации](symbols-0892.md#sym-891161)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-891170"></a>

## FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorSequencerTimeSourceEvalResultTypeCustomization.h, строка 26 · prototype

```
void FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InBuilder,IPropertyTypeCustomizationUtils & InUtils)
```

[Разбор связанной реализации](symbols-0892.md#sym-891162)

<a id="sym-891171"></a>

## FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::OnCreateTrackButtonClicked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorSequencerTimeSourceEvalResultTypeCustomization.h, строка 30 · prototype

```
FReply FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::OnCreateTrackButtonClicked()
```

[Разбор связанной реализации](symbols-0892.md#sym-891163)

<a id="sym-891172"></a>

## FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::GetCreateTrackButtonVisibility

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorSequencerTimeSourceEvalResultTypeCustomization.h, строка 31 · prototype

```
EVisibility FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::GetCreateTrackButtonVisibility() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891164)

<a id="sym-891173"></a>

## FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::IsCreateTrackButtonEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorSequencerTimeSourceEvalResultTypeCustomization.h, строка 32 · prototype

```
bool FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::IsCreateTrackButtonEnabled() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891165)

<a id="sym-891174"></a>

## FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::GetSelectedActors

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorSequencerTimeSourceEvalResultTypeCustomization.h, строка 33 · prototype

```
TArray<AActor * > FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::GetSelectedActors() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891166)

<a id="sym-891175"></a>

## FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::GetBindingObjects

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorSequencerTimeSourceEvalResultTypeCustomization.h, строка 34 · prototype

```
TArray<UObject * > FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::GetBindingObjects() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891167)

<a id="sym-891176"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPropertyAnimatorCoreEditorStackCustomization,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-891177"></a>

## UPropertyAnimatorCoreEditorStackCustomization::UPropertyAnimatorCoreEditorStackCustomization

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.cpp, строка 24 · function

```
UPropertyAnimatorCoreEditorStackCustomization::UPropertyAnimatorCoreEditorStackCustomization()
```

AST · строки 24–38

```
25 Инициализирует — : UOperatorStackEditorStackCustomization( TEXT("Animators") , LOCTEXT("CustomizationLabel", "Animators") , 0 )
31 Вызывает RegisterCustomizationFor(UPropertyAnimatorCoreBase::StaticClass())
32 Вызывает RegisterCustomizationFor(UPropertyAnimatorCoreComponent::StaticClass())
35 Вызывает UPropertyAnimatorCoreBase::OnPropertyAnimatorAdded().AddUObject(this, &UPropertyAnimatorCoreEditorStackCustomization::OnAnimatorUpdated)
36 Вызывает UPropertyAnimatorCoreBase::OnPropertyAnimatorRemoved().AddUObject(this, &UPropertyAnimatorCoreEditorStackCustomization::OnAnimatorRemoved)
37 Вызывает UPropertyAnimatorCoreBase::OnPropertyAnimatorRenamed().AddUObject(this, &UPropertyAnimatorCoreEditorStackCustomization::OnAnimatorUpdated)
```

<a id="sym-891178"></a>

## UPropertyAnimatorCoreEditorStackCustomization::~UPropertyAnimatorCoreEditorStackCustomization

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.cpp, строка 40 · function

```
UPropertyAnimatorCoreEditorStackCustomization::~UPropertyAnimatorCoreEditorStackCustomization()
```

AST · строки 40–45

```
42 Вызывает UPropertyAnimatorCoreBase::OnPropertyAnimatorAdded().RemoveAll(this)
43 Вызывает UPropertyAnimatorCoreBase::OnPropertyAnimatorRemoved().RemoveAll(this)
44 Вызывает UPropertyAnimatorCoreBase::OnPropertyAnimatorRenamed().RemoveAll(this)
```

<a id="sym-891179"></a>

## UPropertyAnimatorCoreEditorStackCustomization::GetRootItem

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.cpp, строка 47 · function

```
bool UPropertyAnimatorCoreEditorStackCustomization::GetRootItem(const FOperatorStackEditorContext & InContext,FOperatorStackEditorItemPtr & OutRootItem) const
```

AST · строки 47–88

```
49 Объявляет — TArray<FOperatorStackEditorItemPtr> RootItems;
52 Перебор — for (const FOperatorStackEditorItemPtr& Item : InContext.GetItems())
54   Если (!Item.IsValid())
56     Переходит к следующей итерации — continue;
59   Если (Item->IsA<AActor>())
61     Перебор — for (const AActor* Actor : Item->GetAsArray<AActor>())
63       Если (UActorComponent* AnimatorComponent = Actor->FindComponentByClass(UPropertyAnimatorCoreComponent::StaticClass()))
65         Вызывает RootItems.Add(MakeShared<FOperatorStackEditorObjectItem>(AnimatorComponent))
69   Иначе
69     Если (Item->IsA<UPropertyAnimatorCoreComponent>())
71       Перебор — for (UPropertyAnimatorCoreComponent* Component : Item->GetAsArray<UPropertyAnimatorCoreComponent>())
73         Вызывает RootItems.Add(MakeShared<FOperatorStackEditorObjectItem>(Component))
76     Иначе
76       Если (Item->IsA<UPropertyAnimatorCoreBase>())
78         Перебор — for (const UPropertyAnimatorCoreBase* Animator : Item->GetAsArray<UPropertyAnimatorCoreBase>())
80           Вызывает RootItems.Add(MakeShared<FOperatorStackEditorObjectItem>(Animator->GetAnimatorComponent()))
85 Записывает в OutRootItem значение MakeShared<FOperatorStackEditorGroupItem>(RootItems, FOperatorStackEditorItemType(UPropertyAnimatorCoreComponent::StaticClass(), EOperatorStackEditorItemType::Object))
87 Возвращает Super::GetRootItem(InContext, OutRootItem)
```

<a id="sym-891180"></a>

## UPropertyAnimatorCoreEditorStackCustomization::GetChildrenItem

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.cpp, строка 90 · function

```
bool UPropertyAnimatorCoreEditorStackCustomization::GetChildrenItem(const FOperatorStackEditorItemPtr & InItem,TArray<FOperatorStackEditorItemPtr> & OutChildrenItems) const
```

AST · строки 90–133

```
92 Если (InItem->IsA<UPropertyAnimatorCoreComponent>())
94   Если (InItem->GetValueCount() > 1)
96     Объявляет — TMap<UClass*, int32> ClassToIndex;
97     Объявляет — TArray<TArray<FOperatorStackEditorItemPtr>> Animators;
99     Перебор — for (const UPropertyAnimatorCoreComponent* AnimatorComponent : InItem->GetAsArray<UPropertyAnimatorCoreComponent>())
101       Перебор — for (UPropertyAnimatorCoreBase* Animator : AnimatorComponent->GetAnimators())
103         Если (const int32* Index = ClassToIndex.Find(Animator->GetClass()))
105           Вызывает Animators[*Index].Add(MakeShared<FOperatorStackEditorObjectItem>(Animator))
107         Иначе
109           Объявляет — TArray<FOperatorStackEditorItemPtr> ModifierGroup;
110           Вызывает ModifierGroup.Add(MakeShared<FOperatorStackEditorObjectItem>(Animator))
111           Объявляет — int32 GroupIndex = Animators.Add(ModifierGroup);
112           Вызывает ClassToIndex.Add(Animator->GetClass(), GroupIndex)
117     Цикл — for (int32 Index = 0; Index < Animators.Num(); Index++)
119       Объявляет — const UClass* const* AnimatorClass = ClassToIndex.FindKey(Index);
120       Вызывает OutChildrenItems.Add(MakeShared<FOperatorStackEditorGroupItem>(Animators[Index], FOperatorStackEditorItemType(*AnimatorClass, EOperatorStackEditorItemType::Object)))
123   Иначе
125     Перебор — for (UPropertyAnimatorCoreBase* Animator : InItem->Get<UPropertyAnimatorCoreComponent>(0)->GetAnimators())
127       Вызывает OutChildrenItems.Add(MakeShared<FOperatorStackEditorObjectItem>(Animator))
132 Возвращает Super::GetChildrenItem(InItem, OutChildrenItems)
```

<a id="sym-891181"></a>

## UPropertyAnimatorCoreEditorStackCustomization::CustomizeStackHeader

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.cpp, строка 135 · function

```
void UPropertyAnimatorCoreEditorStackCustomization::CustomizeStackHeader(const FOperatorStackEditorTree & InItemTree,FOperatorStackEditorHeaderBuilder & InHeaderBuilder)
```

AST · строки 135–170

```
137 Если (!InItemTree.GetContext().GetItems().IsEmpty())
139   Объявляет — static const FName AddAnimatorMenuName = TEXT("AddAnimatorMenu");
140   Если (!UToolMenus::Get()->IsMenuRegistered(AddAnimatorMenuName))
142     Объявляет — UToolMenu* const AddAnimatorMenu = UToolMenus::Get()->RegisterMenu(AddAnimatorMenuName, NAME_None, EMultiBoxType::Menu);
143     Вызывает AddAnimatorMenu->AddDynamicSection(TEXT("FillAddAnimatorMenuSection"), FNewToolMenuDelegate::CreateUObject(this, &UPropertyAnimatorCoreEditorStackCustomization::FillAddAnimatorMenuSection))
147   Объявляет — TSet<FString> PinnedAnimatorNames;
148   Перебор — for (const FOperatorStackEditorItemPtr& SupportedItem : InItemTree.GetAllItems())
150     Если (SupportedItem.IsValid() && SupportedItem->IsA<UPropertyAnimatorCoreBase>())
152       Если (const UPropertyAnimatorCoreBase* Animator = SupportedItem->Get<UPropertyAnimatorCoreBase>(0))
154         Вызывает PinnedAnimatorNames.Add(Animator->GetAnimatorMetadata()->Name.ToString())
159   Вызывает InHeaderBuilder .SetToolMenu( AddAnimatorMenuName , LOCTEXT("AddAnimatorsMenu", "Add Animators") , FAppStyle::GetBrush("Icons.Plus") ) .SetSearchAllowed(true) .SetSearchPinnedKeywords(PinnedAnimatorNames)
169 Вызывает Super::CustomizeStackHeader(InItemTree, InHeaderBuilder)
```

<a id="sym-891182"></a>

## UPropertyAnimatorCoreEditorStackCustomization::CustomizeItemHeader

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.cpp, строка 172 · function

```
void UPropertyAnimatorCoreEditorStackCustomization::CustomizeItemHeader(const FOperatorStackEditorItemPtr & InItem,const FOperatorStackEditorTree & InItemTree,FOperatorStackEditorHeaderBuilder & InHeaderBuilder)
```

AST · строки 172–297

```
175 Объявляет — static const FName HeaderAnimatorMenuName = TEXT("HeaderAnimatorMenu");
176 Если (!UToolMenus::Get()->IsMenuRegistered(HeaderAnimatorMenuName))
178   Объявляет — UToolMenu* const HeaderModifierMenu = UToolMenus::Get()->RegisterMenu(HeaderAnimatorMenuName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
179   Вызывает HeaderModifierMenu->AddDynamicSection(TEXT("FillHeaderAnimatorMenu"), FNewToolMenuDelegate::CreateUObject(this, &UPropertyAnimatorCoreEditorStackCustomization::FillAnimatorHeaderActionMenu))
183 Объявляет — static const FName ContextAnimatorMenuName = TEXT("ContextAnimatorMenu");
184 Если (!UToolMenus::Get()->IsMenuRegistered(ContextAnimatorMenuName))
186   Объявляет — UToolMenu* const ContextModifierMenu = UToolMenus::Get()->RegisterMenu(ContextAnimatorMenuName, NAME_None, EMultiBoxType::Menu);
187   Вызывает ContextModifierMenu->AddDynamicSection(TEXT("FillContextAnimatorMenu"), FNewToolMenuDelegate::CreateUObject(this, &UPropertyAnimatorCoreEditorStackCustomization::FillAnimatorContextActionMenu))
191 Если (InItem->IsA<UPropertyAnimatorCoreComponent>())
193   Объявляет — FBoolProperty* EnableProperty = FindFProperty<FBoolProperty>(UPropertyAnimatorCoreComponent::StaticClass(), UPropertyAnimatorCoreComponent::GetAnimatorsEnabledPropertyName());
195   Объявляет — const FSlateIcon ClassIcon = FSlateIconFinder::FindIconForClass(UPropertyAnimatorCoreComponent::StaticClass());
198   Объявляет — const TSharedPtr<FUICommandList> ComponentCommands = CreateAnimatorCommands(InItem);
200   Объявляет — FText HeaderLabel = LOCTEXT("AnimatorComponentHeaderLabel", "Animators");
201   Объявляет — TAttribute<EOperatorStackEditorMessageType> MessageType = EOperatorStackEditorMessageType::None;
202   Объявляет — TAttribute<FText> MessageText = FText::GetEmpty();
204   Если (InItem->GetValueCount() > 1)
206     Записывает в HeaderLabel значение FText::Format(LOCTEXT("AnimatorsHeaderLabel", "{0} ({1})"), HeaderLabel, FText::AsNumber(InItem->GetValueCount()))
207     Записывает в MessageType значение EOperatorStackEditorMessageType::Info
208     Записывает в MessageText значение LOCTEXT("MultiAnimatorView", "You are viewing multiple items")
211   Вызывает InHeaderBuilder .SetProperty(EnableProperty) .SetIcon(ClassIcon.GetIcon()) .SetLabel(HeaderLabel) .SetToolbarMenu(HeaderAnimatorMenuName) .SetContextMenu(ContextAnimatorMenuName) .SetCommandList(ComponentCommands) .SetMessageBox(MessageType, MessageText)
221 Иначе
221   Если (InItem->IsA<UPropertyAnimatorCoreBase>())
223     Объявляет — UPropertyAnimatorCoreBase* Animator = InItem->Get<UPropertyAnimatorCoreBase>(0);
225     Объявляет — FBoolProperty* EnableProperty = FindFProperty<FBoolProperty>(UPropertyAnimatorCoreBase::StaticClass(), UPropertyAnimatorCoreBase::GetAnimatorEnabledPropertyName());
227     Объявляет — const FSlateIcon ClassIcon = FSlateIconFinder::FindIconForClass(Animator->GetClass());
230     Объявляет — const TSharedPtr<FUICommandList> AnimatorCommands = CreateAnimatorCommands(InItem);
232     Объявляет — const FString AnimatorDisplayName = Animator->GetAnimatorDisplayName().ToString();
233     Объявляет — const TSharedPtr<const FPropertyAnimatorCoreMetadata> AnimatorMetadata = Animator->GetAnimatorMetadata();
235     Объявляет — const TSet<FString> SearchKeywords { AnimatorMetadata->Name.ToString(), AnimatorMetadata->DisplayName.ToString(), AnimatorDisplayName };
243     Объявляет — TAttribute<EOperatorStackEditorMessageType> MessageType = EOperatorStackEditorMessageType::None;
244     Объявляет — TAttribute<FText> MessageText = FText::GetEmpty();
245     Объявляет — FText HeaderLabel = FText::FromString(TEXT("Animator"));
247     Если (InItem->GetValueCount() == 1)
249       Записывает в HeaderLabel значение AnimatorMetadata->DisplayName
251       Объявляет — TWeakObjectPtr<UPropertyAnimatorCoreBase> AnimatorWeak(Animator);
253       Записывает в MessageType значение TAttribute<EOperatorStackEditorMessageType>::CreateLambda([AnimatorWeak]() { if (const UPropertyAnimatorCoreBase* Animator = AnimatorWeak.Get()) { return Animator->GetLinkedPropertiesCount() > 0 ? EOperatorStackEditorMessageType::None : EOperatorStackEditorMessageType::Info; } return EOperatorStackEditorMessageType::None; })
265       Записывает в MessageText значение TAttribute<FText>::CreateLambda([AnimatorWeak]() { if (AnimatorWeak.IsValid()) { return LOCTEXT("NoPropertiesLinked", "No properties are currently linked to this animator"); } return FText::GetEmpty(); })
275     Иначе
277       Записывает в HeaderLabel значение FText::Format(LOCTEXT("AnimatorHeaderLabel", "{0} ({1})"), AnimatorMetadata->DisplayName, FText::AsNumber(InItem->GetValueCount()))
280     Объявляет — static const FLinearColor AnimatorColor = FLinearColor(FColor::Orange).Desaturate(0.25);
282     Вызывает InHeaderBuilder .SetBorderColor(AnimatorColor) .SetSearchAllowed(true) .SetSearchKeywords(SearchKeywords) .SetExpandable(true) .SetIcon(ClassIcon.GetIcon()) .SetLabel(HeaderLabel) .SetProperty(EnableProperty) .SetCommandList(AnimatorCommands) .SetToolbarMenu(HeaderAnimatorMenuName) .SetContextMenu(ContextAnimatorMenuName) .SetMessageBox(MessageType, MessageText)
296 Вызывает Super::CustomizeItemHeader(InItem, InItemTree, InHeaderBuilder)
```

<a id="sym-891183"></a>

## UPropertyAnimatorCoreEditorStackCustomization::CustomizeItemHeader::__anon3c5c4d5f0102

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.cpp, строка 254 · function

```
UPropertyAnimatorCoreEditorStackCustomization::CustomizeItemHeader::__anon3c5c4d5f0102()
```

Лямбда AST · строки 254–263

```
253 Захват лямбды — [AnimatorWeak]
255 Если (const UPropertyAnimatorCoreBase* Animator = AnimatorWeak.Get())
257   Возвращает Animator->GetLinkedPropertiesCount() > 0 ? EOperatorStackEditorMessageType::None : EOperatorStackEditorMessageType::Info
262 Возвращает EOperatorStackEditorMessageType::None
```

<a id="sym-891184"></a>

## UPropertyAnimatorCoreEditorStackCustomization::CustomizeItemHeader::__anon3c5c4d5f0202

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.cpp, строка 266 · function

```
UPropertyAnimatorCoreEditorStackCustomization::CustomizeItemHeader::__anon3c5c4d5f0202()
```

Лямбда AST · строки 266–273

```
265 Захват лямбды — [AnimatorWeak]
267 Если (AnimatorWeak.IsValid())
269   Возвращает LOCTEXT("NoPropertiesLinked", "No properties are currently linked to this animator")
272 Возвращает FText::GetEmpty()
```

<a id="sym-891185"></a>

## UPropertyAnimatorCoreEditorStackCustomization::CustomizeItemBody

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.cpp, строка 299 · function

```
void UPropertyAnimatorCoreEditorStackCustomization::CustomizeItemBody(const FOperatorStackEditorItemPtr & InItem,const FOperatorStackEditorTree & InItemTree,FOperatorStackEditorBodyBuilder & InBodyBuilder)
```

AST · строки 299–324

```
301 Если (InItem->IsA<UPropertyAnimatorCoreComponent>())
303   Объявляет — FProperty* AnimatorsEnabledProperty = FindFProperty<FProperty>(UPropertyAnimatorCoreComponent::StaticClass(), UPropertyAnimatorCoreComponent::GetAnimatorsEnabledPropertyName());
304   Объявляет — FProperty* PropertyAnimatorsProperty = FindFProperty<FProperty>(UPropertyAnimatorCoreComponent::StaticClass(), UPropertyAnimatorCoreComponent::GetPropertyAnimatorsPropertyName());
306   Вызывает InBodyBuilder .DisallowProperty(AnimatorsEnabledProperty) .DisallowProperty(PropertyAnimatorsProperty) .SetShowDetailsView(true)
312 Иначе
312   Если (InItem->IsA<UPropertyAnimatorCoreBase>())
314     Объявляет — FBoolProperty* EnableProperty = FindFProperty<FBoolProperty>(UPropertyAnimatorCoreBase::StaticClass(), UPropertyAnimatorCoreBase::GetAnimatorEnabledPropertyName());
315     Объявляет — FProperty* LinkedPropertiesProperty = FindFProperty<FProperty>(UPropertyAnimatorCoreBase::StaticClass(), UPropertyAnimatorCoreBase::GetLinkedPropertiesPropertyName());
317     Вызывает InBodyBuilder .SetShowDetailsView(true) .DisallowProperty(EnableProperty) .ExpandProperty(LinkedPropertiesProperty)
323 Вызывает Super::CustomizeItemBody(InItem, InItemTree, InBodyBuilder)
```

<a id="sym-891186"></a>

## UPropertyAnimatorCoreEditorStackCustomization::OnIsItemSelectable

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.cpp, строка 326 · function

```
bool UPropertyAnimatorCoreEditorStackCustomization::OnIsItemSelectable(const FOperatorStackEditorItemPtr & InItem)
```

AST · строки 326–334

```
328 Если (InItem->IsA<UPropertyAnimatorCoreBase>())
330   Возвращает true
333 Возвращает Super::OnIsItemDraggable(InItem)
```

<a id="sym-891187"></a>

## UPropertyAnimatorCoreEditorStackCustomization::GetIcon

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.cpp, строка 336 · function

```
const FSlateBrush * UPropertyAnimatorCoreEditorStackCustomization::GetIcon() const
```

AST · строки 336–339

```
338 Возвращает FSlateIconFinder::FindIconForClass(UPropertyAnimatorCoreBase::StaticClass()).GetIcon()
```

<a id="sym-891188"></a>

## UPropertyAnimatorCoreEditorStackCustomization::ShouldFocusCustomization

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.cpp, строка 341 · function

```
bool UPropertyAnimatorCoreEditorStackCustomization::ShouldFocusCustomization(const FOperatorStackEditorContext & InContext) const
```

AST · строки 341–350

```
343 Если (InContext.GetItems().IsEmpty())
345   Возвращает false
348 Возвращает InContext.GetItems().Last().IsValid() && (InContext.GetItems().Last()->IsA<UPropertyAnimatorCoreComponent>() || InContext.GetItems().Last()->IsA<UPropertyAnimatorCoreBase>())
```

<a id="sym-891189"></a>

## UPropertyAnimatorCoreEditorStackCustomization::RemoveAnimatorAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.cpp, строка 352 · function

```
void UPropertyAnimatorCoreEditorStackCustomization::RemoveAnimatorAction(FOperatorStackEditorItemPtr InItem) const
```

AST с фрагментами · строки 352–384

```
354 Если (!InItem.IsValid() || !InItem->HasValue())
356   Завершает вызов без значения
359 Объявляет — const UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
361 Если (!Subsystem)
363   Завершает вызов без значения
366 Если (InItem->IsA<UPropertyAnimatorCoreBase>())
368   Объявляет — const TSet<UPropertyAnimatorCoreBase*> Animators(InItem->GetAsArray<UPropertyAnimatorCoreBase>());
370   Если (!Subsystem->RemoveAnimators(Animators, /** Transact */true))
372     Вызывает UE_LOGF(LogPropertyAnimatorCoreEditorStackCustomization, Warning, "Could not remove %i animator(s)", Animators.Num())
375 Иначе
375   Если (InItem->IsA<UPropertyAnimatorCoreComponent>())
377     Объявляет — const TSet<UPropertyAnimatorCoreComponent*> Components(InItem->GetAsArray<UPropertyAnimatorCoreComponent>());
379     Если (!Subsystem->RemoveAnimatorComponents(Components, /** Transact */true))
381       Вызывает UE_LOGF(LogPropertyAnimatorCoreEditorStackCustomization, Warning, "Could not remove %i animator component(s)", Components.Num())
```

<a id="sym-891190"></a>

## UPropertyAnimatorCoreEditorStackCustomization::CanExportAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.cpp, строка 386 · function

```
bool UPropertyAnimatorCoreEditorStackCustomization::CanExportAnimator(FOperatorStackEditorItemPtr InItem) const
```

AST · строки 386–389

```
388 Возвращает InItem.IsValid() && InItem->GetValueCount() == 1 && InItem->HasValue(0)
```

<a id="sym-891191"></a>

## UPropertyAnimatorCoreEditorStackCustomization::ExportAnimatorAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.cpp, строка 391 · function

```
void UPropertyAnimatorCoreEditorStackCustomization::ExportAnimatorAction(FOperatorStackEditorItemPtr InItem)
```

AST · строки 391–402

```
393 Если (!CanExportAnimator(InItem))
395   Завершает вызов без значения
398 Если (UPropertyAnimatorCoreEditorSubsystem* AnimatorEditorSubsystem = UPropertyAnimatorCoreEditorSubsystem::Get())
400   Вызывает AnimatorEditorSubsystem->CreatePresetAsset(UPropertyAnimatorCoreAnimatorPreset::StaticClass(), {InItem->Get<UPropertyAnimatorCoreBase>(0)})
```

<a id="sym-891192"></a>

## UPropertyAnimatorCoreEditorStackCustomization::FillAddAnimatorMenuSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.cpp, строка 404 · function

```
void UPropertyAnimatorCoreEditorStackCustomization::FillAddAnimatorMenuSection(UToolMenu * InToolMenu) const
```

AST · строки 404–444

```
406 Если (!InToolMenu)
408   Завершает вызов без значения
411 Объявляет — const UOperatorStackEditorMenuContext* const AddAnimatorContext = InToolMenu->FindContext<UOperatorStackEditorMenuContext>();
412 Если (!AddAnimatorContext)
414   Завершает вызов без значения
417 Объявляет — const FOperatorStackEditorContextPtr Context = AddAnimatorContext->GetContext();
418 Если (!Context)
420   Завершает вызов без значения
423 Объявляет — UPropertyAnimatorCoreEditorSubsystem* AnimatorEditorSubsystem = UPropertyAnimatorCoreEditorSubsystem::Get();
424 Если (!AnimatorEditorSubsystem)
426   Завершает вызов без значения
429 Объявляет — TSet<UObject*> ContextObjects;
430 Перебор — for (const FOperatorStackEditorItemPtr& ContextItem : Context->GetItems())
432   Если (ContextItem->IsA<UObject>())
434     Перебор — for (UObject* ContextObject : ContextItem->GetAsArray<UObject>())
436       Вызывает ContextObjects.Add(ContextObject)
441 Объявляет — const FPropertyAnimatorCoreEditorMenuContext MenuContext(ContextObjects, {});
442 Объявляет — const FPropertyAnimatorCoreEditorMenuOptions MenuOptions({EPropertyAnimatorCoreEditorMenuType::NewSimple});
443 Вызывает AnimatorEditorSubsystem->FillAnimatorMenu(InToolMenu, MenuContext, MenuOptions)
```

<a id="sym-891193"></a>

## UPropertyAnimatorCoreEditorStackCustomization::FillAnimatorHeaderActionMenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.cpp, строка 446 · function

```
void UPropertyAnimatorCoreEditorStackCustomization::FillAnimatorHeaderActionMenu(UToolMenu * InToolMenu)
```

AST · строки 446–496

```
448 Если (!InToolMenu)
450   Завершает вызов без значения
453 Объявляет — const UOperatorStackEditorMenuContext* const MenuContext = InToolMenu->FindContext<UOperatorStackEditorMenuContext>();
454 Если (!MenuContext)
456   Завершает вызов без значения
459 Объявляет — const FOperatorStackEditorItemPtr ItemContext = MenuContext->GetItem();
460 Если (!ItemContext)
462   Завершает вызов без значения
465 Если (!ItemContext->IsA<UPropertyAnimatorCoreBase>() && !ItemContext->IsA<UPropertyAnimatorCoreComponent>())
467   Завершает вызов без значения
470 Если (ItemContext->IsA<UPropertyAnimatorCoreBase>())
472   Объявляет — const FToolMenuEntry ExportAnimatorAction = FToolMenuEntry::InitToolBarButton( TEXT("ExportAnimatorMenuEntry") , FUIAction( FExecuteAction::CreateUObject(this, &UPropertyAnimatorCoreEditorStackCustomization::ExportAnimatorAction, ItemContext) , FCanExecuteAction::CreateUObject(this, &UPropertyAnimatorCoreEditorStackCustomization::CanExportAnimator, ItemContext) , FIsActionChecked() , FIsActionButtonVisible::CreateUObject(this, &UPropertyAnimatorCoreEditorStackCustomization::CanExportAnimator, ItemContext)) , FText::GetEmpty() , FText::GetEmpty() , FSlateIcon(FPropertyAnimatorCoreEditorStyle::Get().GetStyleSetName(), "PropertyControlIcon.Export") );
484   Вызывает InToolMenu->AddMenuEntry(ExportAnimatorAction.Name, ExportAnimatorAction)
487 Объявляет — const FToolMenuEntry RemoveAnimatorAction = FToolMenuEntry::InitToolBarButton( TEXT("RemoveAnimatorMenuEntry") , FExecuteAction::CreateUObject(this, &UPropertyAnimatorCoreEditorStackCustomization::RemoveAnimatorAction, ItemContext) , FText::GetEmpty() , FText::GetEmpty() , FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete") );
495 Вызывает InToolMenu->AddMenuEntry(RemoveAnimatorAction.Name, RemoveAnimatorAction)
```

<a id="sym-891194"></a>

## UPropertyAnimatorCoreEditorStackCustomization::FillAnimatorContextActionMenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.cpp, строка 498 · function

```
void UPropertyAnimatorCoreEditorStackCustomization::FillAnimatorContextActionMenu(UToolMenu * InToolMenu) const
```

AST · строки 498–529

```
500 Если (!InToolMenu)
502   Завершает вызов без значения
505 Объявляет — const UOperatorStackEditorMenuContext* const MenuContext = InToolMenu->FindContext<UOperatorStackEditorMenuContext>();
506 Если (!MenuContext)
508   Завершает вызов без значения
511 Объявляет — const FOperatorStackEditorItemPtr ItemContext = MenuContext->GetItem();
512 Если (!ItemContext)
514   Завершает вызов без значения
517 Если (!ItemContext->IsA<UPropertyAnimatorCoreBase>() && !ItemContext->IsA<UPropertyAnimatorCoreComponent>())
519   Завершает вызов без значения
523 Объявляет — TSharedPtr<const FUICommandList> Commands;
524 Объявляет — const TSharedPtr<FUICommandInfo> DeleteCommand = FGenericCommands::Get().Delete;
525 Вызывает InToolMenu->Context.GetActionForCommand(DeleteCommand, Commands)
526 Объявляет — const FToolMenuEntry RemoveAnimatorMenuEntry = FToolMenuEntry::InitMenuEntryWithCommandList(DeleteCommand, Commands);
528 Вызывает InToolMenu->AddMenuEntry(RemoveAnimatorMenuEntry.Name, RemoveAnimatorMenuEntry)
```

<a id="sym-891195"></a>

## UPropertyAnimatorCoreEditorStackCustomization::OnAnimatorUpdated

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.cpp, строка 531 · function

```
void UPropertyAnimatorCoreEditorStackCustomization::OnAnimatorUpdated(UPropertyAnimatorCoreComponent * InComponent,UPropertyAnimatorCoreBase * InAnimator,EPropertyAnimatorCoreUpdateEvent InType)
```

AST · строки 531–542

```
533 Если (InComponent)
535   Вызывает RefreshActiveSelection(InComponent, /** Force */false)
537   Если (InAnimator && InType == EPropertyAnimatorCoreUpdateEvent::User)
539     Вызывает FocusCustomization(InComponent)
```

<a id="sym-891196"></a>

## UPropertyAnimatorCoreEditorStackCustomization::OnAnimatorRemoved

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.cpp, строка 544 · function

```
void UPropertyAnimatorCoreEditorStackCustomization::OnAnimatorRemoved(UPropertyAnimatorCoreComponent * InComponent,UPropertyAnimatorCoreBase * InAnimator,EPropertyAnimatorCoreUpdateEvent InType)
```

AST · строки 544–550

```
546 Если (InComponent)
548   Вызывает RefreshActiveSelection(InComponent, /** Force */true)
```

<a id="sym-891197"></a>

## UPropertyAnimatorCoreEditorStackCustomization::CreateAnimatorCommands

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.cpp, строка 552 · function

```
TSharedRef<FUICommandList> UPropertyAnimatorCoreEditorStackCustomization::CreateAnimatorCommands(FOperatorStackEditorItemPtr InItem)
```

AST · строки 552–564

```
554 Объявляет — TSharedRef<FUICommandList> Commands = MakeShared<FUICommandList>();
556 Вызывает Commands->MapAction(FGenericCommands::Get().Delete, FUIAction( FExecuteAction::CreateUObject(this, &UPropertyAnimatorCoreEditorStackCustomization::RemoveAnimatorAction, InItem), FCanExecuteAction() ) )
563 Возвращает Commands
```

<a id="sym-891198"></a>

## UPropertyAnimatorCoreEditorStackCustomization::UPropertyAnimatorCoreEditorStackCustomization

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.h, строка 20 · prototype

```
UPropertyAnimatorCoreEditorStackCustomization::UPropertyAnimatorCoreEditorStackCustomization()
```

[Разбор связанной реализации](symbols-0892.md#sym-891177)

<a id="sym-891199"></a>

## UPropertyAnimatorCoreEditorStackCustomization::GetRootItem

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.h, строка 24 · prototype

```
bool UPropertyAnimatorCoreEditorStackCustomization::GetRootItem(const FOperatorStackEditorContext & InContext,FOperatorStackEditorItemPtr & OutRootItem) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891179)

Комментарий исходника

```
~ Begin UOperatorStackEditorStackCustomization
```

<a id="sym-891200"></a>

## UPropertyAnimatorCoreEditorStackCustomization::GetChildrenItem

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.h, строка 25 · prototype

```
bool UPropertyAnimatorCoreEditorStackCustomization::GetChildrenItem(const FOperatorStackEditorItemPtr & InItem,TArray<FOperatorStackEditorItemPtr> & OutChildrenItems) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891180)

<a id="sym-891201"></a>

## UPropertyAnimatorCoreEditorStackCustomization::CustomizeStackHeader

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.h, строка 26 · prototype

```
void UPropertyAnimatorCoreEditorStackCustomization::CustomizeStackHeader(const FOperatorStackEditorTree & InItemTree,FOperatorStackEditorHeaderBuilder & InHeaderBuilder)
```

[Разбор связанной реализации](symbols-0892.md#sym-891181)

<a id="sym-891202"></a>

## UPropertyAnimatorCoreEditorStackCustomization::CustomizeItemHeader

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.h, строка 27 · prototype

```
void UPropertyAnimatorCoreEditorStackCustomization::CustomizeItemHeader(const FOperatorStackEditorItemPtr & InItem,const FOperatorStackEditorTree & InItemTree,FOperatorStackEditorHeaderBuilder & InHeaderBuilder)
```

[Разбор связанной реализации](symbols-0892.md#sym-891182)

<a id="sym-891203"></a>

## UPropertyAnimatorCoreEditorStackCustomization::CustomizeItemBody

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.h, строка 28 · prototype

```
void UPropertyAnimatorCoreEditorStackCustomization::CustomizeItemBody(const FOperatorStackEditorItemPtr & InItem,const FOperatorStackEditorTree & InItemTree,FOperatorStackEditorBodyBuilder & InBodyBuilder)
```

[Разбор связанной реализации](symbols-0892.md#sym-891185)

<a id="sym-891204"></a>

## UPropertyAnimatorCoreEditorStackCustomization::OnIsItemSelectable

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.h, строка 29 · prototype

```
bool UPropertyAnimatorCoreEditorStackCustomization::OnIsItemSelectable(const FOperatorStackEditorItemPtr & InItem)
```

[Разбор связанной реализации](symbols-0892.md#sym-891186)

<a id="sym-891205"></a>

## UPropertyAnimatorCoreEditorStackCustomization::GetIcon

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.h, строка 30 · prototype

```
const FSlateBrush * UPropertyAnimatorCoreEditorStackCustomization::GetIcon() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891187)

<a id="sym-891206"></a>

## UPropertyAnimatorCoreEditorStackCustomization::ShouldFocusCustomization

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.h, строка 31 · prototype

```
bool UPropertyAnimatorCoreEditorStackCustomization::ShouldFocusCustomization(const FOperatorStackEditorContext & InContext) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891188)

<a id="sym-891207"></a>

## UPropertyAnimatorCoreEditorStackCustomization::RemoveAnimatorAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.h, строка 36 · prototype

```
void UPropertyAnimatorCoreEditorStackCustomization::RemoveAnimatorAction(FOperatorStackEditorItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891189)

Комментарий исходника

```
Remove animator menu action
```

<a id="sym-891208"></a>

## UPropertyAnimatorCoreEditorStackCustomization::CanExportAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.h, строка 38 · prototype

```
bool UPropertyAnimatorCoreEditorStackCustomization::CanExportAnimator(FOperatorStackEditorItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891190)

<a id="sym-891209"></a>

## UPropertyAnimatorCoreEditorStackCustomization::ExportAnimatorAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.h, строка 39 · prototype

```
void UPropertyAnimatorCoreEditorStackCustomization::ExportAnimatorAction(FOperatorStackEditorItemPtr InItem)
```

[Разбор связанной реализации](symbols-0892.md#sym-891191)

<a id="sym-891210"></a>

## UPropertyAnimatorCoreEditorStackCustomization::FillAddAnimatorMenuSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.h, строка 42 · prototype

```
void UPropertyAnimatorCoreEditorStackCustomization::FillAddAnimatorMenuSection(UToolMenu * InToolMenu) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891192)

Комментарий исходника

```
Fill item action menus
```

<a id="sym-891211"></a>

## UPropertyAnimatorCoreEditorStackCustomization::FillAnimatorHeaderActionMenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.h, строка 43 · prototype

```
void UPropertyAnimatorCoreEditorStackCustomization::FillAnimatorHeaderActionMenu(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-0892.md#sym-891193)

<a id="sym-891212"></a>

## UPropertyAnimatorCoreEditorStackCustomization::FillAnimatorContextActionMenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.h, строка 44 · prototype

```
void UPropertyAnimatorCoreEditorStackCustomization::FillAnimatorContextActionMenu(UToolMenu * InToolMenu) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891194)

<a id="sym-891213"></a>

## UPropertyAnimatorCoreEditorStackCustomization::OnAnimatorUpdated

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.h, строка 46 · prototype

```
void UPropertyAnimatorCoreEditorStackCustomization::OnAnimatorUpdated(UPropertyAnimatorCoreComponent * InComponent,UPropertyAnimatorCoreBase * InAnimator,EPropertyAnimatorCoreUpdateEvent InType)
```

[Разбор связанной реализации](symbols-0892.md#sym-891195)

<a id="sym-891214"></a>

## UPropertyAnimatorCoreEditorStackCustomization::OnAnimatorRemoved

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.h, строка 47 · prototype

```
void UPropertyAnimatorCoreEditorStackCustomization::OnAnimatorRemoved(UPropertyAnimatorCoreComponent * InComponent,UPropertyAnimatorCoreBase * InAnimator,EPropertyAnimatorCoreUpdateEvent InType)
```

[Разбор связанной реализации](symbols-0892.md#sym-891196)

<a id="sym-891215"></a>

## UPropertyAnimatorCoreEditorStackCustomization::CreateAnimatorCommands

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Customizations/PropertyAnimatorCoreEditorStackCustomization.h, строка 50 · prototype

```
TSharedRef<FUICommandList> UPropertyAnimatorCoreEditorStackCustomization::CreateAnimatorCommands(FOperatorStackEditorItemPtr InItem)
```

[Разбор связанной реализации](symbols-0892.md#sym-891197)

Комментарий исходника

```
Create commands for animator
```

<a id="sym-891216"></a>

## UE::PropertyAnimatorCoreEditor::Menu::FillNewAnimatorSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 20 · function

```
void UE::PropertyAnimatorCoreEditor::Menu::FillNewAnimatorSection(UToolMenu * InMenu,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Границы Ctags · строки 20–113

```
22 Если (!InMenu || InMenuData->GetContext().IsEmpty())
24   Завершает вызов без значения
27 Объявляет — const UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
28 Объявляет — const UPropertyAnimatorCoreEditorSubsystem* EditorSubsystem = UPropertyAnimatorCoreEditorSubsystem::Get();
29 Если (!Subsystem || !EditorSubsystem)
31   Завершает вызов без значения
34 Объявляет — TSet<UPropertyAnimatorCoreBase*> NewAvailableAnimators = Subsystem->GetAvailableAnimators();
35 Перебор — for (const FPropertyAnimatorCoreData& Property : InMenuData->GetContext().GetProperties())
37   Записывает в NewAvailableAnimators значение NewAvailableAnimators.Intersect(Subsystem->GetAvailableAnimators(&Property))
40 Объявляет — constexpr bool bCloseMenuAfterSelection = false;
41 Объявляет — constexpr bool bOpenOnClick = false;
42 Объявляет — const bool bAdvancedMenu = InMenuData->GetOptions().IsMenuType(EPropertyAnimatorCoreEditorMenuType::NewAdvanced);
43 Объявляет — const TSet<AActor*>& ContextActors = InMenuData->GetContext().GetActors();
45 Объявляет — FToolMenuSection& NewAnimatorsSection = InMenu->FindOrAddSection(TEXT("NewAnimators"), LOCTEXT("NewAnimators.Label", "New Animators"));
47 Объявляет — TMap<UPropertyAnimatorCoreBase*, TArray<UPropertyAnimatorCoreAnimatorPreset*>> AvailablePresetAnimators;
49 Объявляет — UPropertyAnimatorCoreAnimatorPreset* EmptyPreset = nullptr;
50 Перебор — for (UPropertyAnimatorCoreBase* NewAnimator : NewAvailableAnimators)
52   Вызывает AvailablePresetAnimators.FindOrAdd(NewAnimator).Add(EmptyPreset)
55 Перебор — for (UPropertyAnimatorCorePresetBase* Preset : Subsystem->GetAvailablePresets(UPropertyAnimatorCoreAnimatorPreset::StaticClass()))
57   Если (UPropertyAnimatorCoreAnimatorPreset* AnimatorPreset = Cast<UPropertyAnimatorCoreAnimatorPreset>(Preset))
59     Если (UPropertyAnimatorCoreBase* AnimatorTemplate = AnimatorPreset->GetAnimatorTemplate())
61       Вызывает AvailablePresetAnimators.FindOrAdd(AnimatorTemplate).Add(AnimatorPreset)
66 Перебор — for (const TPair<UPropertyAnimatorCoreBase*, TArray<UPropertyAnimatorCoreAnimatorPreset*>>& NewPresetAnimator : AvailablePresetAnimators)
68   Объявляет — UPropertyAnimatorCoreBase* NewAnimator = NewPresetAnimator.Key;
70   Объявляет — const FName MenuName = NAME_None;
71   Объявляет — const TSharedPtr<const FPropertyAnimatorCoreMetadata> Metadata = NewAnimator->GetAnimatorMetadata();
72   Объявляет — FName MenuCategory = Metadata->Category;
73   Объявляет — FText MenuLabel = Metadata->DisplayName;
74   Объявляет — const FText MenuTooltip = LOCTEXT("NewAnimator.Tooltip", "Create a new animator");
75   Объявляет — const FSlateIcon MenuIcon = FSlateIconFinder::FindIconForClass(NewAnimator->GetClass());
77   Объявляет — UPropertyAnimatorCorePropertyPreset* EmptyPropertyPreset = nullptr;
78   Перебор — for (UPropertyAnimatorCoreAnimatorPreset* AnimatorPreset : NewPresetAnimator.Value)
80     Если (AnimatorPreset)
82       Записывает в MenuLabel значение FText::Format(LOCTEXT("PresetMenuLabel", "{0} ({1})"), AnimatorPreset->GetPresetDisplayName(), Metadata->DisplayName)
83       Записывает в MenuCategory значение TEXT("Presets")
86     Если (bAdvancedMenu)
88       Вызывает NewAnimatorsSection.AddSubMenu( MenuName , MenuLabel , MenuTooltip , FNewToolMenuDelegate::CreateLambda(&FillNewAnimatorSubmenu, NewAnimator, AnimatorPreset, InMenuData) , bOpenOnClick , MenuIcon , bCloseMenuAfterSelection )
98     Иначе
100       Объявляет — TSharedPtr<const FPropertyAnimatorCoreEditorCategoryMetadata> AnimatorCategory = EditorSubsystem->FindAnimatorCategory(MenuCategory);
101       Объявляет — FToolMenuSection& AnimatorCategorySection = InMenu->FindOrAddSection(AnimatorCategory ? AnimatorCategory->Name : MenuCategory, AnimatorCategory ? AnimatorCategory->DisplayName : FText::FromName(MenuCategory));
103       Вызывает AnimatorCategorySection.AddMenuEntry( MenuName , MenuLabel , MenuTooltip , MenuIcon , FExecuteAction::CreateLambda(&ExecuteNewAnimatorPresetAction, NewAnimator, ContextActors, AnimatorPreset, EmptyPropertyPreset, InMenuData) )
```

<a id="sym-891217"></a>

## UE::PropertyAnimatorCoreEditor::Menu::FillExistingAnimatorSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 115 · function

```
void UE::PropertyAnimatorCoreEditor::Menu::FillExistingAnimatorSection(UToolMenu * InMenu,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Границы Ctags · строки 115–164

```
117 Если (!InMenu || InMenuData->GetContext().IsEmpty())
119   Завершает вызов без значения
122 Объявляет — const UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
123 Если (!Subsystem)
125   Завершает вызов без значения
128 Объявляет — FToolMenuSection& ExistingAnimatorsSection = InMenu->FindOrAddSection(TEXT("ExistingAnimators"), LOCTEXT("ExistingAnimators.Label", "Existing Animators"));
130 Объявляет — constexpr bool bCloseMenuAfterSelection = true;
131 Объявляет — constexpr bool bOpenOnClick = false;
133 Объявляет — TMap<FName, TSet<UPropertyAnimatorCoreBase*>> ExistingAnimatorsMap;
134 Перебор — for (const FPropertyAnimatorCoreData& Property : InMenuData->GetContext().GetProperties())
136   Перебор — for (AActor* Actor : InMenuData->GetContext().GetActors())
138     Объявляет — const FPropertyAnimatorCoreData ActorProperty(Actor, Property.GetLocatorPath());
139     Перебор — for (UPropertyAnimatorCoreBase* Animator : Subsystem->GetExistingAnimators(ActorProperty))
141       Объявляет — const FName AnimatorKey = FName(Animator->GetAnimatorDisplayName().ToString() + TEXT(" (") + Animator->GetClass()->GetName() + TEXT(")"));
142       Вызывает ExistingAnimatorsMap.FindOrAdd(AnimatorKey).Add(Animator)
147 Перебор — for (const TPair<FName, TSet<UPropertyAnimatorCoreBase*>>& ExistingAnimators : ExistingAnimatorsMap)
149   Объявляет — UPropertyAnimatorCoreBase* Animator = ExistingAnimators.Value.Array()[0];
150   Объявляет — const FName MenuName = ExistingAnimators.Key;
151   Объявляет — const FText MenuLabel = FText::FromName(ExistingAnimators.Key);
152   Объявляет — const FSlateIcon MenuIcon = FSlateIconFinder::FindIconForClass(Animator->GetClass());
154   Вызывает ExistingAnimatorsSection.AddSubMenu( MenuName , MenuLabel , LOCTEXT("ExistingAnimatorSection.Tooltip", "Link or unlink properties for this animator") , FNewToolMenuDelegate::CreateLambda(&FillLinkAnimatorSubmenu, ExistingAnimators.Value, InMenuData) , bOpenOnClick , MenuIcon , bCloseMenuAfterSelection )
```

<a id="sym-891218"></a>

## UE::PropertyAnimatorCoreEditor::Menu::FillLinkAnimatorSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 166 · function

```
void UE::PropertyAnimatorCoreEditor::Menu::FillLinkAnimatorSection(UToolMenu * InMenu,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Границы Ctags · строки 166–187

```
168 Если (!InMenu || InMenuData->GetContext().IsEmpty())
170   Завершает вызов без значения
173 Объявляет — const UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
174 Если (!Subsystem)
176   Завершает вызов без значения
179 Объявляет — const TSet<UPropertyAnimatorCoreBase*> Animators = InMenuData->GetContext().GetAnimators();
181 Если (Animators.IsEmpty())
183   Завершает вызов без значения
186 Вызывает FillLinkAnimatorSubmenu(InMenu, Animators, InMenuData)
```

<a id="sym-891219"></a>

## UE::PropertyAnimatorCoreEditor::Menu::FillDeleteAnimatorSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 189 · function

```
void UE::PropertyAnimatorCoreEditor::Menu::FillDeleteAnimatorSection(UToolMenu * InMenu,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Границы Ctags · строки 189–240

```
191 Если (!InMenu || !InMenuData->GetContext().ContainsAnyComponent())
193   Завершает вызов без значения
196 Объявляет — const UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
197 Если (!Subsystem)
199   Завершает вызов без значения
202 Объявляет — FToolMenuSection& ActorAnimatorsSection = InMenu->FindOrAddSection(TEXT("ActorAnimators"), LOCTEXT("ActorAnimators.Label", "Actor Animators"));
204 Вызывает ActorAnimatorsSection.AddMenuEntry( TEXT("DeleteActorAnimator") , LOCTEXT("DeleteActorAnimators.Label", "Delete actor animators") , LOCTEXT("DeleteActorAnimators.Tooltip", "Delete selected actor animators") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteDeleteActorAnimatorAction, InMenuData) ) )
214 Объявляет — const TSet<UPropertyAnimatorCoreBase*>& Animators = InMenuData->GetContext().GetAnimators();
216 Если (Animators.IsEmpty())
218   Завершает вызов без значения
221 Вызывает ActorAnimatorsSection.AddSeparator(TEXT("ActorAnimatorSeparator"))
223 Перебор — for (UPropertyAnimatorCoreBase* Animator : Animators)
225   Если (!IsValid(Animator))
227     Переходит к следующей итерации — continue;
230   Вызывает ActorAnimatorsSection.AddMenuEntry( Animator->GetAnimatorDisplayName() , FText::Format(LOCTEXT("DeleteSingleActorAnimator.Label", "Delete {0}"), FText::FromName(Animator->GetAnimatorDisplayName())) , LOCTEXT("DeleteSingleActorAnimator.Tooltip", "Delete selected animator") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteDeleteAnimatorAction, Animator, InMenuData) ) )
```

<a id="sym-891220"></a>

## UE::PropertyAnimatorCoreEditor::Menu::FillEnableAnimatorSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 242 · function

```
void UE::PropertyAnimatorCoreEditor::Menu::FillEnableAnimatorSection(UToolMenu * InMenu,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Границы Ctags · строки 242–307

```
244 Если (!InMenu || InMenuData->GetContext().IsEmpty() || !InMenuData->GetContext().ContainsAnyDisabledAnimator())
248   Завершает вызов без значения
251 Объявляет — const UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
252 Если (!Subsystem)
254   Завершает вызов без значения
257 Объявляет — FToolMenuSection& ActorAnimatorsSection = InMenu->FindOrAddSection(TEXT("ActorAnimators"), LOCTEXT("ActorAnimators.Label", "Actor Animators"));
259 Объявляет — constexpr bool bEnable = true;
261 Вызывает ActorAnimatorsSection.AddMenuEntry( TEXT("EnableActorAnimator") , LOCTEXT("EnableActorAnimator.Label", "Enable actor animators") , LOCTEXT("EnableActorAnimator.Tooltip", "Enable selected actor animators") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteEnableActorAnimatorAction, InMenuData, bEnable) ) )
271 Вызывает ActorAnimatorsSection.AddMenuEntry( TEXT("EnableLevelAnimator") , LOCTEXT("EnableLevelAnimator.Label", "Enable level animators") , LOCTEXT("EnableLevelAnimator.Tooltip", "Enable current level animators") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteEnableLevelAnimatorAction, InMenuData, bEnable) ) )
281 Объявляет — const TSet<UPropertyAnimatorCoreBase*> DisabledAnimators = InMenuData->GetContext().GetDisabledAnimators();
283 Если (DisabledAnimators.IsEmpty())
285   Завершает вызов без значения
288 Вызывает ActorAnimatorsSection.AddSeparator(TEXT("ActorAnimatorSeparator"))
290 Перебор — for (UPropertyAnimatorCoreBase* Animator : DisabledAnimators)
292   Если (!IsValid(Animator))
294     Переходит к следующей итерации — continue;
297   Вызывает ActorAnimatorsSection.AddMenuEntry( Animator->GetAnimatorDisplayName() , FText::Format(LOCTEXT("EnableAnimator.Label", "Enable {0}"), FText::FromName(Animator->GetAnimatorDisplayName())) , LOCTEXT("EnableAnimator.Tooltip", "Enable selected animator") , FSlateIconFinder::FindIconForClass(Animator->GetClass()) , FUIAction( FExecuteAction::CreateLambda(&ExecuteEnableAnimatorAction, Animator, bEnable, InMenuData) ) )
```

<a id="sym-891221"></a>

## UE::PropertyAnimatorCoreEditor::Menu::FillDisableAnimatorSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 309 · function

```
void UE::PropertyAnimatorCoreEditor::Menu::FillDisableAnimatorSection(UToolMenu * InMenu,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Границы Ctags · строки 309–374

```
311 Если (!InMenu || InMenuData->GetContext().IsEmpty() || !InMenuData->GetContext().ContainsAnyEnabledAnimator())
315   Завершает вызов без значения
318 Объявляет — const UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
319 Если (!Subsystem)
321   Завершает вызов без значения
324 Объявляет — FToolMenuSection& ActorAnimatorsSection = InMenu->FindOrAddSection(TEXT("ActorAnimators"), LOCTEXT("ActorAnimators.Label", "Actor Animators"));
326 Объявляет — constexpr bool bEnable = false;
328 Вызывает ActorAnimatorsSection.AddMenuEntry( TEXT("DisableActorAnimator") , LOCTEXT("DisableActorAnimator.Label", "Disable actor animators") , LOCTEXT("DisableActorAnimator.Tooltip", "Disable selected actor animators") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteEnableActorAnimatorAction, InMenuData, bEnable) ) )
338 Вызывает ActorAnimatorsSection.AddMenuEntry( TEXT("DisableLevelAnimator") , LOCTEXT("DisableLevelAnimator.Label", "Disable level animators") , LOCTEXT("DisableLevelAnimator.Tooltip", "Disable current level animators") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteEnableLevelAnimatorAction, InMenuData, bEnable) ) )
348 Объявляет — const TSet<UPropertyAnimatorCoreBase*> EnabledAnimators = InMenuData->GetContext().GetEnabledAnimators();
350 Если (EnabledAnimators.IsEmpty())
352   Завершает вызов без значения
355 Вызывает ActorAnimatorsSection.AddSeparator(TEXT("ActorAnimatorSeparator"))
357 Перебор — for (UPropertyAnimatorCoreBase* Animator : EnabledAnimators)
359   Если (!IsValid(Animator))
361     Переходит к следующей итерации — continue;
364   Вызывает ActorAnimatorsSection.AddMenuEntry( Animator->GetAnimatorDisplayName() , FText::Format(LOCTEXT("DisableAnimator.Label", "Disable {0}"), FText::FromName(Animator->GetAnimatorDisplayName())) , LOCTEXT("DisableAnimator.Tooltip", "Disable selected animator") , FSlateIconFinder::FindIconForClass(Animator->GetClass()) , FUIAction( FExecuteAction::CreateLambda(&ExecuteEnableAnimatorAction, Animator, bEnable, InMenuData) ) )
```

<a id="sym-891222"></a>

## UE::PropertyAnimatorCoreEditor::Menu::ExecuteNewAnimatorPresetAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 376 · function

```
void UE::PropertyAnimatorCoreEditor::Menu::ExecuteNewAnimatorPresetAction(const UPropertyAnimatorCoreBase * InAnimator,const TSet<AActor * > & InActors,UPropertyAnimatorCoreAnimatorPreset * InAnimatorPreset,UPropertyAnimatorCorePropertyPreset * InPropertyPreset,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Границы Ctags · строки 376–395

```
378 Объявляет — const UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
380 Если (!Subsystem || !IsValid(InAnimator) || !InAnimator->IsTemplate() || InMenuData->GetContext().IsEmpty())
385   Завершает вызов без значения
388 Объявляет — const TSet<UPropertyAnimatorCorePresetBase*> Presets { InAnimatorPreset, InPropertyPreset };
394 Вызывает InMenuData->SetLastCreatedAnimators(Subsystem->CreateAnimators(InActors, InAnimator->GetClass(), Presets, InMenuData->GetOptions().ShouldTransact()))
```

<a id="sym-891223"></a>

## UE::PropertyAnimatorCoreEditor::Menu::ExecuteNewAnimatorPropertyAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 397 · function

```
void UE::PropertyAnimatorCoreEditor::Menu::ExecuteNewAnimatorPropertyAction(const UPropertyAnimatorCoreBase * InAnimator,const FString & InPropertyLocatorPath,UPropertyAnimatorCoreAnimatorPreset * InAnimatorPreset,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Границы Ctags · строки 397–427

```
399 Объявляет — UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
401 Если (!Subsystem || !IsValid(InAnimator) || !InAnimator->IsTemplate() || InMenuData->GetContext().IsEmpty())
406   Завершает вызов без значения
409 Объявляет — const TSet<AActor*>& ContextActors = InMenuData->GetContext().GetActors();
410 Объявляет — const bool bShouldTransact = InMenuData->GetOptions().ShouldTransact();
412 Объявляет — FScopedTransaction Transaction( FText::Format(LOCTEXT("CreateAnimatorWithProperty", "Create animator with property on {0} actors"), FText::AsNumber(ContextActors.Num())) , bShouldTransact && !GIsTransacting);
417 Объявляет — TSet<UPropertyAnimatorCoreBase*> CreatedAnimators;
418 Перебор — for (AActor* Actor : ContextActors)
420   Объявляет — UPropertyAnimatorCoreBase* NewAnimator = Subsystem->CreateAnimator(Actor, InAnimator->GetClass(), InAnimatorPreset, bShouldTransact);
421   Объявляет — FPropertyAnimatorCoreData Property(Actor, InPropertyLocatorPath);
422   Вызывает Subsystem->LinkAnimatorProperty(NewAnimator, Property, bShouldTransact)
423   Вызывает CreatedAnimators.Add(NewAnimator)
426 Вызывает InMenuData->SetLastCreatedAnimators(CreatedAnimators)
```

<a id="sym-891224"></a>

## UE::PropertyAnimatorCoreEditor::Menu::ExecuteLinkLastCreatedAnimatorPropertyAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 429 · function

```
void UE::PropertyAnimatorCoreEditor::Menu::ExecuteLinkLastCreatedAnimatorPropertyAction(const UPropertyAnimatorCoreBase * InAnimator,const FString & InPropertyLocatorPath,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Границы Ctags · строки 429–466

```
431 Объявляет — UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
433 Если (!Subsystem || !IsValid(InAnimator) || !InAnimator->IsTemplate())
437   Завершает вызов без значения
440 Объявляет — const TSet<UPropertyAnimatorCoreBase*> LastAnimators = InMenuData->GetLastCreatedAnimators();
442 Объявляет — const bool bShouldTransact = InMenuData->GetOptions().ShouldTransact();
444 Объявляет — FScopedTransaction Transaction( FText::Format(LOCTEXT("LinkPropertyToAnimators", "Toggle link property to {0} animator(s)"), FText::AsNumber(LastAnimators.Num())) , bShouldTransact && !GIsTransacting);
449 Перебор — for (UPropertyAnimatorCoreBase* LastCreatedAnimator : LastAnimators)
451   Если (LastCreatedAnimator->GetClass() != InAnimator->GetClass())
453     Переходит к следующей итерации — continue;
456   Объявляет — FPropertyAnimatorCoreData Property(LastCreatedAnimator->GetAnimatorActor(), InPropertyLocatorPath);
457   Если (LastCreatedAnimator->IsPropertyLinked(Property))
459     Вызывает Subsystem->UnlinkAnimatorProperty(LastCreatedAnimator, Property, bShouldTransact)
461   Иначе
463     Вызывает Subsystem->LinkAnimatorProperty(LastCreatedAnimator, Property, bShouldTransact)
```

<a id="sym-891225"></a>

## UE::PropertyAnimatorCoreEditor::Menu::ExecuteApplyLastCreatedAnimatorPresetAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 468 · function

```
void UE::PropertyAnimatorCoreEditor::Menu::ExecuteApplyLastCreatedAnimatorPresetAction(const UPropertyAnimatorCoreBase * InAnimator,UPropertyAnimatorCorePropertyPreset * InPreset,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Границы Ctags · строки 468–505

```
470 Объявляет — UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
472 Если (!Subsystem || !IsValid(InAnimator) || !InAnimator->IsTemplate())
476   Завершает вызов без значения
479 Объявляет — const TSet<UPropertyAnimatorCoreBase*> LastAnimators = InMenuData->GetLastCreatedAnimators();
481 Объявляет — const bool bShouldTransact = InMenuData->GetOptions().ShouldTransact();
483 Объявляет — FScopedTransaction Transaction( FText::Format(LOCTEXT("ApplyAnimatorsPreset", "Toggle apply preset {0} on {1} animator(s)"), InPreset->GetPresetDisplayName(), FText::AsNumber(LastAnimators.Num())) , bShouldTransact && !GIsTransacting);
489 Перебор — for (UPropertyAnimatorCoreBase* LastCreatedAnimator : LastAnimators)
491   Если (LastCreatedAnimator->GetClass() != InAnimator->GetClass())
493     Переходит к следующей итерации — continue;
496   Если (InPreset->IsPresetApplied(LastCreatedAnimator))
498     Вызывает Subsystem->UnapplyAnimatorPreset(LastCreatedAnimator, InPreset, bShouldTransact)
500   Иначе
502     Вызывает Subsystem->ApplyAnimatorPreset(LastCreatedAnimator, InPreset, bShouldTransact)
```

<a id="sym-891226"></a>

## UE::PropertyAnimatorCoreEditor::Menu::ExecuteLinkAnimatorPresetAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 507 · function

```
void UE::PropertyAnimatorCoreEditor::Menu::ExecuteLinkAnimatorPresetAction(const TSet<UPropertyAnimatorCoreBase * > & InAnimators,UPropertyAnimatorCorePropertyPreset * InPreset,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Границы Ctags · строки 507–545

```
509 Объявляет — UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
511 Если (!Subsystem || !InPreset || InAnimators.IsEmpty() || InMenuData->GetContext().IsEmpty())
516   Завершает вызов без значения
519 Объявляет — const ECheckBoxState State = GetAnimatorPresetState(InAnimators, InPreset);
521 Объявляет — const bool bShouldTransact = InMenuData->GetOptions().ShouldTransact();
523 Объявляет — FScopedTransaction Transaction( FText::Format(LOCTEXT("ApplyAnimatorsPreset", "Toggle apply preset {0} on {1} animator(s)"), InPreset->GetPresetDisplayName(), FText::AsNumber(InAnimators.Num())) , bShouldTransact && !GIsTransacting);
529 Перебор — for (UPropertyAnimatorCoreBase* Animator : InAnimators)
531   Если (!IsValid(Animator) || Animator->IsTemplate())
533     Переходит к следующей итерации — continue;
536   Если (State == ECheckBoxState::Undetermined || InPreset->IsPresetApplied(Animator))
538     Вызывает Subsystem->UnapplyAnimatorPreset(Animator, InPreset, bShouldTransact)
540   Иначе
542     Вызывает Subsystem->ApplyAnimatorPreset(Animator, InPreset, bShouldTransact)
```

<a id="sym-891227"></a>

## UE::PropertyAnimatorCoreEditor::Menu::ExecuteLinkAnimatorPropertyAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 547 · function

```
void UE::PropertyAnimatorCoreEditor::Menu::ExecuteLinkAnimatorPropertyAction(const TSet<UPropertyAnimatorCoreBase * > & InAnimators,const FString & InPropertyLocatorPath,UPropertyAnimatorCorePropertyPreset * InPreset,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Границы Ctags · строки 547–600

```
549 Объявляет — UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
551 Если (!Subsystem || InAnimators.IsEmpty() || InMenuData->GetContext().IsEmpty())
555   Завершает вызов без значения
558 Объявляет — const ECheckBoxState State = GetAnimatorPropertyLinkState(InAnimators, InPropertyLocatorPath);
560 Объявляет — const bool bShouldTransact = InMenuData->GetOptions().ShouldTransact();
562 Объявляет — FScopedTransaction Transaction( FText::Format(LOCTEXT("LinkPropertyToAnimators", "Toggle link property to {0} animator(s)"), FText::AsNumber(InAnimators.Num())) , bShouldTransact && !GIsTransacting);
567 Перебор — for (UPropertyAnimatorCoreBase* Animator : InAnimators)
569   Если (!IsValid(Animator) || Animator->IsTemplate())
571     Переходит к следующей итерации — continue;
574   Объявляет — FPropertyAnimatorCoreData AnimatorProperty(Animator->GetAnimatorActor(), InPropertyLocatorPath);
576   Если (!AnimatorProperty.IsResolved() || !Animator->HasPropertySupport(AnimatorProperty))
578     Переходит к следующей итерации — continue;
581   Если (State == ECheckBoxState::Undetermined || Animator->IsPropertyLinked(AnimatorProperty))
583     Вызывает Subsystem->UnlinkAnimatorProperty(Animator, AnimatorProperty, bShouldTransact)
585     Если (InPreset)
587       Вызывает InPreset->OnPresetUnapplied(Animator, {AnimatorProperty})
590   Иначе
592     Вызывает Subsystem->LinkAnimatorProperty(Animator, AnimatorProperty, bShouldTransact)
594     Если (InPreset)
596       Вызывает InPreset->OnPresetApplied(Animator, {AnimatorProperty})
```

<a id="sym-891228"></a>

## UE::PropertyAnimatorCoreEditor::Menu::ExecuteEnableActorAnimatorAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 602 · function

```
void UE::PropertyAnimatorCoreEditor::Menu::ExecuteEnableActorAnimatorAction(TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData,bool bInEnable)
```

Границы Ctags · строки 602–612

```
604 Объявляет — UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
606 Если (InMenuData->GetContext().IsEmpty() || !Subsystem)
608   Завершает вызов без значения
611 Вызывает Subsystem->SetActorAnimatorsEnabled(InMenuData->GetContext().GetActors(), bInEnable, InMenuData->GetOptions().ShouldTransact())
```

<a id="sym-891229"></a>

## UE::PropertyAnimatorCoreEditor::Menu::ExecuteEnableLevelAnimatorAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 614 · function

```
void UE::PropertyAnimatorCoreEditor::Menu::ExecuteEnableLevelAnimatorAction(TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData,bool bInEnable)
```

Границы Ctags · строки 614–625

```
616 Объявляет — UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
617 Объявляет — const UWorld* World = InMenuData->GetContext().GetWorld();
619 Если (!IsValid(World) || !Subsystem)
621   Завершает вызов без значения
624 Вызывает Subsystem->SetLevelAnimatorsEnabled(World, bInEnable, InMenuData->GetOptions().ShouldTransact())
```

<a id="sym-891230"></a>

## UE::PropertyAnimatorCoreEditor::Menu::ExecuteEnableAnimatorAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 627 · function

```
void UE::PropertyAnimatorCoreEditor::Menu::ExecuteEnableAnimatorAction(UPropertyAnimatorCoreBase * InAnimator,bool bInEnable,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Границы Ctags · строки 627–637

```
629 Объявляет — UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
631 Если (!IsValid(InAnimator) || !Subsystem)
633   Завершает вызов без значения
636 Вызывает Subsystem->SetAnimatorsEnabled({InAnimator}, bInEnable, InMenuData->GetOptions().ShouldTransact())
```

<a id="sym-891231"></a>

## UE::PropertyAnimatorCoreEditor::Menu::ExecuteDeleteActorAnimatorAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 639 · function

```
void UE::PropertyAnimatorCoreEditor::Menu::ExecuteDeleteActorAnimatorAction(TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Границы Ctags · строки 639–667

```
641 Объявляет — const UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
643 Если (!Subsystem || InMenuData->GetContext().IsEmpty())
645   Завершает вызов без значения
648 Объявляет — TSet<UPropertyAnimatorCoreBase*> Animators;
650 Перебор — for (const UPropertyAnimatorCoreComponent* Component : InMenuData->GetContext().GetComponents())
652   Если (!IsValid(Component))
654     Переходит к следующей итерации — continue;
657   Перебор — for (const TObjectPtr<UPropertyAnimatorCoreBase>& Animator : Component->GetAnimators())
659     Если (Animator)
661       Вызывает Animators.Add(Animator)
666 Вызывает Subsystem->RemoveAnimators(Animators, InMenuData->GetOptions().ShouldTransact())
```

<a id="sym-891232"></a>

## UE::PropertyAnimatorCoreEditor::Menu::ExecuteDeleteAnimatorAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 669 · function

```
void UE::PropertyAnimatorCoreEditor::Menu::ExecuteDeleteAnimatorAction(UPropertyAnimatorCoreBase * InAnimator,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Границы Ctags · строки 669–679

```
671 Объявляет — const UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
673 Если (!IsValid(InAnimator) || !Subsystem)
675   Завершает вызов без значения
678 Вызывает Subsystem->RemoveAnimator(InAnimator, InMenuData->GetOptions().ShouldTransact())
```

<a id="sym-891233"></a>

## UE::PropertyAnimatorCoreEditor::Menu::GetAnimatorPresetState

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 681 · function

```
ECheckBoxState UE::PropertyAnimatorCoreEditor::Menu::GetAnimatorPresetState(const TSet<UPropertyAnimatorCoreBase * > & InAnimators,UPropertyAnimatorCorePropertyPreset * InPreset)
```

Границы Ctags · строки 681–712

```
683 Если (InAnimators.IsEmpty() || !InPreset)
685   Возвращает ECheckBoxState::Unchecked
688 Объявляет — TSet<FPropertyAnimatorCoreData> SupportedProperties;
689 Объявляет — TSet<FPropertyAnimatorCoreData> AppliedProperties;
691 Перебор — for (UPropertyAnimatorCoreBase* Animator : InAnimators)
693   Если (!IsValid(Animator) || Animator->IsTemplate())
695     Переходит к следующей итерации — continue;
698   Объявляет — TSet<FPropertyAnimatorCoreData> AnimatorSupportedProperties;
699   Объявляет — TSet<FPropertyAnimatorCoreData> AnimatorAppliedProperties;
700   Вызывает InPreset->GetAppliedPresetProperties(Animator, AnimatorSupportedProperties, AnimatorAppliedProperties)
702   Вызывает SupportedProperties.Append(AnimatorSupportedProperties)
703   Вызывает AppliedProperties.Append(AnimatorAppliedProperties)
706 Если (!SupportedProperties.IsEmpty() && SupportedProperties.Num() == AppliedProperties.Num())
708   Возвращает ECheckBoxState::Checked
711 Возвращает !AppliedProperties.IsEmpty() ? ECheckBoxState::Undetermined : ECheckBoxState::Unchecked
```

<a id="sym-891234"></a>

## UE::PropertyAnimatorCoreEditor::Menu::GetLastAnimatorCreatedPresetState

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 714 · function

```
ECheckBoxState UE::PropertyAnimatorCoreEditor::Menu::GetLastAnimatorCreatedPresetState(const UPropertyAnimatorCoreBase * InAnimator,UPropertyAnimatorCorePropertyPreset * InPreset,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Границы Ctags · строки 714–745

```
716 Если (!IsValid(InAnimator) || !InAnimator->IsTemplate() || !InPreset || !InMenuData->ContainsAnyLastCreatedAnimator())
721   Возвращает ECheckBoxState::Unchecked
724 Объявляет — TOptional<ECheckBoxState> AnimatorsState;
726 Перебор — for (UPropertyAnimatorCoreBase* LastCreatedAnimator : InMenuData->GetLastCreatedAnimators())
728   Если (LastCreatedAnimator->GetClass() == InAnimator->GetClass())
730     Объявляет — TSet<UPropertyAnimatorCoreBase*> Animators {LastCreatedAnimator};
732     Если (!AnimatorsState.IsSet())
734       Записывает в AnimatorsState значение GetAnimatorPresetState(Animators, InPreset)
736     Иначе
736       Если (GetAnimatorPresetState(Animators, InPreset) != AnimatorsState.GetValue())
738         Записывает в AnimatorsState значение ECheckBoxState::Undetermined
739         Выходит из ближайшего цикла или switch — break;
744 Возвращает AnimatorsState.Get(ECheckBoxState::Unchecked)
```

<a id="sym-891235"></a>

## UE::PropertyAnimatorCoreEditor::Menu::GetAnimatorPropertyLinkState

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 747 · function

```
ECheckBoxState UE::PropertyAnimatorCoreEditor::Menu::GetAnimatorPropertyLinkState(const TSet<UPropertyAnimatorCoreBase * > & InAnimators,const FString & InPropertyLocatorPath)
```

Границы Ctags · строки 747–788

```
749 Если (InAnimators.IsEmpty())
751   Возвращает ECheckBoxState::Undetermined
754 Объявляет — ECheckBoxState State = ECheckBoxState::Undetermined;
755 Перебор — for (const UPropertyAnimatorCoreBase* Animator : InAnimators)
757   Если (!IsValid(Animator) || Animator->IsTemplate())
759     Переходит к следующей итерации — continue;
762   Объявляет — ECheckBoxState AnimatorState = ECheckBoxState::Undetermined;
763   Объявляет — FPropertyAnimatorCoreData AnimatorProperty(Animator->GetAnimatorActor(), InPropertyLocatorPath);
765   Если (IsAnimatorPropertyLinked(Animator, AnimatorProperty))
767     Записывает в AnimatorState значение ECheckBoxState::Checked
769   Иначе
771     Записывает в AnimatorState значение ECheckBoxState::Unchecked
774   Если (State == ECheckBoxState::Undetermined)
776     Записывает в State значение AnimatorState
777     Переходит к следующей итерации — continue;
780   Если (AnimatorState != State)
782     Записывает в State значение ECheckBoxState::Undetermined
783     Выходит из ближайшего цикла или switch — break;
787 Возвращает State
```

<a id="sym-891236"></a>

## UE::PropertyAnimatorCoreEditor::Menu::IsAnimatorPresetLinked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 790 · function

```
bool UE::PropertyAnimatorCoreEditor::Menu::IsAnimatorPresetLinked(UPropertyAnimatorCoreBase * InAnimator,UPropertyAnimatorCorePropertyPreset * InPreset)
```

Границы Ctags · строки 790–798

```
792 Если (!IsValid(InAnimator) || InAnimator->IsTemplate() || !InPreset)
794   Возвращает false
797 Возвращает InPreset->IsPresetApplied(InAnimator)
```

<a id="sym-891237"></a>

## UE::PropertyAnimatorCoreEditor::Menu::FillNewAnimatorSubmenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 800 · function

```
void UE::PropertyAnimatorCoreEditor::Menu::FillNewAnimatorSubmenu(UToolMenu * InMenu,UPropertyAnimatorCoreBase * InAnimator,UPropertyAnimatorCoreAnimatorPreset * InAnimatorPreset,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Границы Ctags · строки 800–912

```
802 Объявляет — const UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
804 Если (!InMenu || !Subsystem || !InAnimator || !InAnimator->IsTemplate())
809   Завершает вызов без значения
812 Если (InMenuData->GetContext().ContainsAnyActor())
814   Объявляет — const TSet<AActor*>& ContextActors = InMenuData->GetContext().GetActors();
816   Объявляет — FToolMenuSection& PresetSection = InMenu->FindOrAddSection(TEXT("PropertyPresets"), LOCTEXT("NewAnimatorPropertyPresetsSection.Label", "Property Presets"));
818   Объявляет — UPropertyAnimatorCorePropertyPreset* EmptyPropertyPreset = nullptr;
820   Вызывает PresetSection.AddMenuEntry( TEXT("EmptyPreset") , LOCTEXT("NewAnimatorEmptyPresetSection.Label", "Empty") , LOCTEXT("NewAnimatorEmptyPresetSection.Tooltip", "Create an empty animator") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteNewAnimatorPresetAction, InAnimator, ContextActors, InAnimatorPreset, EmptyPropertyPreset, InMenuData) , FCanExecuteAction() , FIsActionChecked() , FIsActionButtonVisible::CreateLambda(&IsLastAnimatorCreatedActionHidden, InAnimator, InMenuData) ) )
833   Объявляет — TSet<UPropertyAnimatorCorePresetBase*> SupportedPropertyPresets = Subsystem->GetAvailablePresets(UPropertyAnimatorCorePropertyPreset::StaticClass());
835   Перебор — for (const AActor* Actor : ContextActors)
837     Записывает в SupportedPropertyPresets значение SupportedPropertyPresets.Intersect(Subsystem->GetSupportedPresets(Actor, InAnimator, UPropertyAnimatorCorePropertyPreset::StaticClass()))
840   Объявляет — constexpr bool bCloseMenuAfterSelection = false;
841   Объявляет — constexpr bool bOpenOnClick = false;
843   Перебор — for (UPropertyAnimatorCorePresetBase* SupportedPropertyPreset : SupportedPropertyPresets)
845     Объявляет — UPropertyAnimatorCorePropertyPreset* PropertyPreset = Cast<UPropertyAnimatorCorePropertyPreset>(SupportedPropertyPreset);
846     Если (!PropertyPreset)
848       Переходит к следующей итерации — continue;
851     Объявляет — const FString MenuName = SupportedPropertyPreset->GetPresetName().ToString();
852     Объявляет — const FText MenuLabel = SupportedPropertyPreset->GetPresetDisplayName();
854     Вызывает PresetSection.AddSubMenu( FName(TEXT("Create") + MenuName) , MenuLabel , LOCTEXT("NewAnimatorPresetSection.Tooltip", "Create this animator using this preset") , FNewToolMenuDelegate::CreateLambda(&FillNewPresetAnimatorSubmenu, InAnimator, InAnimatorPreset, PropertyPreset, InMenuData) , bOpenOnClick , FSlateIcon() , bCloseMenuAfterSelection )
866 Если (InMenuData->GetContext().ContainsAnyProperty())
868   Объявляет — FToolMenuSection& PropertySection = InMenu->FindOrAddSection(TEXT("Properties"), LOCTEXT("NewAnimatorPropertiesSection.Label", "Properties"));
870   Объявляет — TSet<FPropertyAnimatorCoreData> SupportedProperties;
871   Перебор — for (const FPropertyAnimatorCoreData& Property : InMenuData->GetContext().GetProperties())
873     Вызывает InAnimator->GetPropertiesSupported(Property, SupportedProperties, /** SearchDepth */3)
876   Перебор — for (const FPropertyAnimatorCoreData& SupportedProperty : SupportedProperties)
878     Объявляет — const FString MenuName = SupportedProperty.GetPropertyDisplayName();
879     Объявляет — const FText MenuLabel = FText::FromString(MenuName + TEXT(" (") + SupportedProperty.GetLeafPropertyTypeName().ToString() + TEXT(")"));
880     Объявляет — const FString PropertyLocatorPath = SupportedProperty.GetLocatorPath();
883     Вызывает PropertySection.AddMenuEntry( FName(TEXT("Create") + MenuName) , MenuLabel , LOCTEXT("NewAnimatorPropertySection.Tooltip", "Create this animator using this property") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteNewAnimatorPropertyAction, InAnimator, PropertyLocatorPath, InAnimatorPreset, InMenuData) , FCanExecuteAction() , FIsActionChecked() , FIsActionButtonVisible::CreateLambda(&IsLastAnimatorCreatedActionHidden, InAnimator, InMenuData) ) )
897     Вызывает PropertySection.AddMenuEntry( FName(TEXT("Link") + MenuName) , MenuLabel , LOCTEXT("LinkLastCreatedAnimatorPropertySection.Tooltip", "Link this property to the last created animator") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteLinkLastCreatedAnimatorPropertyAction, InAnimator, PropertyLocatorPath, InMenuData) , FCanExecuteAction() , FIsActionChecked::CreateLambda(&IsLastAnimatorCreatedPropertyLinked, InAnimator, PropertyLocatorPath, InMenuData) , FIsActionButtonVisible::CreateLambda(&IsLastAnimatorCreatedActionVisible, InAnimator, InMenuData) ) , EUserInterfaceActionType::ToggleButton )
```

<a id="sym-891238"></a>

## UE::PropertyAnimatorCoreEditor::Menu::FillLinkAnimatorSubmenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 914 · function

```
void UE::PropertyAnimatorCoreEditor::Menu::FillLinkAnimatorSubmenu(UToolMenu * InMenu,const TSet<UPropertyAnimatorCoreBase * > & InAnimators,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Границы Ctags · строки 914–1011

```
916 Если (!InMenu || InAnimators.IsEmpty() || InMenuData->GetContext().IsEmpty())
920   Завершает вызов без значения
923 Объявляет — const UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
924 Если (!Subsystem)
926   Завершает вызов без значения
929 Объявляет — FToolMenuSection& PresetSection = InMenu->FindOrAddSection(TEXT("PropertyPresets"), LOCTEXT("LinkAnimatorPropertyPresetsSection.Label", "Property Presets"));
931 Объявляет — TSet<UPropertyAnimatorCorePresetBase*> SupportedPresets = Subsystem->GetAvailablePresets(UPropertyAnimatorCorePropertyPreset::StaticClass());
933 Перебор — for (const UPropertyAnimatorCoreBase* Animator : InAnimators)
935   Если (!IsValid(Animator) || Animator->IsTemplate())
937     Переходит к следующей итерации — continue;
940   Записывает в SupportedPresets значение SupportedPresets.Intersect(Subsystem->GetSupportedPresets(Animator->GetAnimatorActor(), Animator, UPropertyAnimatorCorePropertyPreset::StaticClass()))
943 Объявляет — constexpr bool bCloseMenuAfterSelection = false;
944 Объявляет — constexpr bool bOpenOnClick = false;
946 Перебор — for (UPropertyAnimatorCorePresetBase* SupportedPreset : SupportedPresets)
948   Если (!SupportedPreset)
950     Переходит к следующей итерации — continue;
953   Объявляет — const FName MenuName = SupportedPreset->GetPresetName();
954   Объявляет — const FText MenuLabel = SupportedPreset->GetPresetDisplayName();
955   Объявляет — const FText MenuTooltip = LOCTEXT("LinkAnimatorPresetSection.Tooltip", "Link or unlink a preset from this animator");
957   Вызывает PresetSection.AddSubMenu( MenuName , MenuLabel , MenuTooltip , FNewToolMenuDelegate::CreateLambda(&FillPresetAnimatorSubmenu, InAnimators, Cast<UPropertyAnimatorCorePropertyPreset>(SupportedPreset), InMenuData) , bOpenOnClick , FSlateIcon() , bCloseMenuAfterSelection )
968 Объявляет — FToolMenuSection& PropertySection = InMenu->FindOrAddSection(TEXT("Properties"), LOCTEXT("LinkAnimatorPropertiesSection.Label", "Properties"));
970 Объявляет — bool bFirstAnimator = true;
971 Объявляет — TSet<FPropertyAnimatorCoreData> SupportedProperties;
972 Перебор — for (const UPropertyAnimatorCoreBase* Animator : InAnimators)
974   Перебор — for (const FPropertyAnimatorCoreData& Property : InMenuData->GetContext().GetProperties())
976     Объявляет — TSet<FPropertyAnimatorCoreData> AnimatorSupportedProperties;
977     Вызывает Animator->GetPropertiesSupported(Property, AnimatorSupportedProperties, /** SearchDepth */3)
979     Если (bFirstAnimator)
981       Записывает в SupportedProperties значение AnimatorSupportedProperties
982       Записывает в bFirstAnimator значение false
984     Иначе
986       Записывает в SupportedProperties значение SupportedProperties.Intersect(AnimatorSupportedProperties)
991 Объявляет — UPropertyAnimatorCorePropertyPreset* Empty = nullptr;
992 Перебор — for (const FPropertyAnimatorCoreData& SupportedProperty : SupportedProperties)
994   Объявляет — const FString MenuName = SupportedProperty.GetPropertyDisplayName();
995   Объявляет — const FText MenuLabel = FText::FromString(MenuName + TEXT(" (") + SupportedProperty.GetLeafPropertyTypeName().ToString() + TEXT(")"));
996   Объявляет — const FString PropertyLocatorPath = SupportedProperty.GetLocatorPath();
998   Вызывает PropertySection.AddMenuEntry( FName(MenuName) , MenuLabel , LOCTEXT("LinkAnimatorPropertySection.Tooltip", "Link or unlink this property from the animator") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteLinkAnimatorPropertyAction, InAnimators, PropertyLocatorPath, Empty, InMenuData) , FCanExecuteAction::CreateLambda(&IsAnimatorLinkPropertyAllowed, InAnimators, PropertyLocatorPath) , FGetActionCheckState::CreateLambda(&GetAnimatorPropertyLinkState, InAnimators, PropertyLocatorPath) ) , EUserInterfaceActionType::ToggleButton )
```

<a id="sym-891239"></a>

## UE::PropertyAnimatorCoreEditor::Menu::FillPresetAnimatorSubmenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 1013 · function

```
void UE::PropertyAnimatorCoreEditor::Menu::FillPresetAnimatorSubmenu(UToolMenu * InMenu,const TSet<UPropertyAnimatorCoreBase * > & InAnimators,UPropertyAnimatorCorePropertyPreset * InPreset,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Границы Ctags · строки 1013–1088

```
1015 Если (!InMenu)
1017   Завершает вызов без значения
1020 Объявляет — const FToolMenuEntry AllPropertiesEntry = FToolMenuEntry::InitMenuEntry( TEXT("All") , LOCTEXT("LinkAllPresetProperty.Label", "All") , LOCTEXT("LinkAllPresetProperty.Tooltip", "Link all properties from this preset") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteLinkAnimatorPresetAction, InAnimators, InPreset, InMenuData) , FCanExecuteAction() , FGetActionCheckState::CreateLambda(&GetAnimatorPresetState, InAnimators, InPreset) ) , EUserInterfaceActionType::ToggleButton );
1034 Вызывает InMenu->AddMenuEntry( AllPropertiesEntry.Name, AllPropertiesEntry )
1039 Объявляет — const FToolMenuEntry SeparatorEntry = FToolMenuEntry::InitSeparator(TEXT("PresetSeparator"));
1040 Вызывает InMenu->AddMenuEntry(SeparatorEntry.Name, SeparatorEntry)
1042 Объявляет — bool bFirstAnimator = true;
1043 Объявляет — TSet<FPropertyAnimatorCoreData> SupportedProperties;
1045 Перебор — for (UPropertyAnimatorCoreBase* Animator : InAnimators)
1047   Если (!IsValid(Animator) || Animator->IsTemplate())
1049     Переходит к следующей итерации — continue;
1052   Объявляет — TSet<FPropertyAnimatorCoreData> AnimatorSupportedProperties;
1053   Вызывает InPreset->GetSupportedPresetProperties(Animator->GetAnimatorActor(), Animator, AnimatorSupportedProperties)
1055   Если (bFirstAnimator)
1057     Записывает в SupportedProperties значение AnimatorSupportedProperties
1058     Записывает в bFirstAnimator значение false
1060   Иначе
1062     Записывает в SupportedProperties значение SupportedProperties.Intersect(AnimatorSupportedProperties)
1066 Перебор — for (const FPropertyAnimatorCoreData& SupportedProperty : SupportedProperties)
1068   Объявляет — const FString MenuName = SupportedProperty.GetPropertyDisplayName();
1069   Объявляет — const FText MenuLabel = FText::FromString(MenuName + TEXT(" (") + SupportedProperty.GetLeafPropertyTypeName().ToString() + TEXT(")"));
1070   Объявляет — const FText MenuTooltip = LOCTEXT("LinkPresetProperty.Tooltip", "Link this preset property");
1071   Объявляет — const FString PropertyLocatorPath = SupportedProperty.GetLocatorPath();
1073   Объявляет — const FToolMenuEntry SupportedPropertyEntry = FToolMenuEntry::InitMenuEntry( FName(MenuName) , MenuLabel , MenuTooltip , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteLinkAnimatorPropertyAction, InAnimators, PropertyLocatorPath, InPreset, InMenuData) , FCanExecuteAction::CreateLambda(&IsAnimatorLinkPropertyAllowed, InAnimators, PropertyLocatorPath) , FGetActionCheckState::CreateLambda(&GetAnimatorPropertyLinkState, InAnimators, PropertyLocatorPath) ) , EUserInterfaceActionType::ToggleButton );
1086   Вызывает InMenu->AddMenuEntry(SupportedPropertyEntry.Name, SupportedPropertyEntry)
```

<a id="sym-891240"></a>

## UE::PropertyAnimatorCoreEditor::Menu::FillNewPresetAnimatorSubmenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 1090 · function

```
void UE::PropertyAnimatorCoreEditor::Menu::FillNewPresetAnimatorSubmenu(UToolMenu * InMenu,UPropertyAnimatorCoreBase * InAnimator,UPropertyAnimatorCoreAnimatorPreset * InAnimatorPreset,UPropertyAnimatorCorePropertyPreset * InPropertyPreset,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Границы Ctags · строки 1090–1203

```
1092 Если (!InMenu)
1094   Завершает вызов без значения
1097 Объявляет — const TSet<AActor*>& ContextActors = InMenuData->GetContext().GetActors();
1099 Объявляет — int32 Index = 0;
1100 Объявляет — TSet<FPropertyAnimatorCoreData> PresetProperties;
1101 Перебор — for (const AActor* ContextActor : ContextActors)
1103   Объявляет — TSet<FPropertyAnimatorCoreData> SupportedProperties;
1104   Вызывает InPropertyPreset->GetSupportedPresetProperties(ContextActor, InAnimator, SupportedProperties)
1106   Если (Index++ == 0)
1108     Записывает в PresetProperties значение SupportedProperties
1110   Иначе
1112     Записывает в PresetProperties значение PresetProperties.Intersect(SupportedProperties)
1116 Объявляет — const FToolMenuEntry CreateAllPropertiesEntry = FToolMenuEntry::InitMenuEntry( TEXT("CreateAllProperties") , LOCTEXT("NewAnimatorPresetSection.Label", "All") , LOCTEXT("NewAnimatorPresetSection.Tooltip", "Create this animator using this preset") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteNewAnimatorPresetAction, InAnimator, ContextActors, InAnimatorPreset, InPropertyPreset, InMenuData) , FCanExecuteAction() , FIsActionChecked() , FIsActionButtonVisible::CreateLambda(&IsLastAnimatorCreatedActionHidden, InAnimator, InMenuData) ) );
1130 Вызывает InMenu->AddMenuEntry( CreateAllPropertiesEntry.Name , CreateAllPropertiesEntry )
1135 Объявляет — const FToolMenuEntry LinkAllPropertiesEntry = FToolMenuEntry::InitMenuEntry( TEXT("LinkAllProperties") , LOCTEXT("ApplyLastCreatedAnimatorPresetSection.Label", "All") , LOCTEXT("ApplyLastCreatedAnimatorPresetSection.Tooltip", "Apply this preset to the last created animator") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteApplyLastCreatedAnimatorPresetAction, InAnimator, InPropertyPreset, InMenuData) , FCanExecuteAction() , FGetActionCheckState::CreateLambda(&GetLastAnimatorCreatedPresetState, InAnimator, InPropertyPreset, InMenuData) , FIsActionButtonVisible::CreateLambda(&IsLastAnimatorCreatedActionVisible, InAnimator, InMenuData) ) , EUserInterfaceActionType::ToggleButton );
1150 Вызывает InMenu->AddMenuEntry( LinkAllPropertiesEntry.Name , LinkAllPropertiesEntry )
1155 Объявляет — const FToolMenuEntry SeparatorEntry = FToolMenuEntry::InitSeparator(TEXT("PresetSeparator"));
1156 Вызывает InMenu->AddMenuEntry(SeparatorEntry.Name, SeparatorEntry)
1158 Перебор — for (const FPropertyAnimatorCoreData& PresetProperty : PresetProperties)
1160   Объявляет — const FString MenuName = PresetProperty.GetPropertyDisplayName();
1161   Объявляет — const FText MenuLabel = FText::FromString(MenuName + TEXT(" (") + PresetProperty.GetLeafPropertyTypeName().ToString() + TEXT(")"));
1162   Объявляет — const FString PropertyLocatorPath = PresetProperty.GetLocatorPath();
1164   Объявляет — const FToolMenuEntry CreatePropertyEntry = FToolMenuEntry::InitMenuEntry( FName(TEXT("CreateProperty") + MenuName) , MenuLabel , LOCTEXT("CreateAnimatorPresetProperty.Tooltip", "Create this animator using this preset property") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteNewAnimatorPropertyAction, InAnimator, PropertyLocatorPath, InAnimatorPreset, InMenuData) , FCanExecuteAction() , FIsActionChecked() , FIsActionButtonVisible::CreateLambda(&IsLastAnimatorCreatedActionHidden, InAnimator, InMenuData) ) );
1178   Вызывает InMenu->AddMenuEntry( CreatePropertyEntry.Name , CreatePropertyEntry )
1183   Объявляет — const FToolMenuEntry LinkPropertyEntry = FToolMenuEntry::InitMenuEntry( FName(TEXT("LinkProperty") + MenuName) , MenuLabel , LOCTEXT("LinkAnimatorPresetProperty.Tooltip", "Link this preset property to the last created animator") , FSlateIcon() , FUIAction( FExecuteAction::CreateLambda(&ExecuteLinkLastCreatedAnimatorPropertyAction, InAnimator, PropertyLocatorPath, InMenuData) , FCanExecuteAction() , FIsActionChecked::CreateLambda(&IsLastAnimatorCreatedPropertyLinked, InAnimator, PropertyLocatorPath, InMenuData) , FIsActionButtonVisible::CreateLambda(&IsLastAnimatorCreatedActionVisible, InAnimator, InMenuData) ) , EUserInterfaceActionType::ToggleButton );
1198   Вызывает InMenu->AddMenuEntry( LinkPropertyEntry.Name , LinkPropertyEntry )
```

<a id="sym-891241"></a>

## UE::PropertyAnimatorCoreEditor::Menu::IsAnimatorPropertyLinked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 1205 · function

```
bool UE::PropertyAnimatorCoreEditor::Menu::IsAnimatorPropertyLinked(const UPropertyAnimatorCoreBase * InAnimator,const FPropertyAnimatorCoreData & InProperty)
```

Границы Ctags · строки 1205–1213

```
1207 Если (!IsValid(InAnimator) || InAnimator->IsTemplate())
1209   Возвращает false
1212 Возвращает InAnimator->IsPropertyLinked(InProperty)
```

<a id="sym-891242"></a>

## UE::PropertyAnimatorCoreEditor::Menu::IsAnimatorLinkPropertyAllowed

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 1215 · function

```
bool UE::PropertyAnimatorCoreEditor::Menu::IsAnimatorLinkPropertyAllowed(const TSet<UPropertyAnimatorCoreBase * > & InAnimators,const FString & InPropertyLocatorPath)
```

Границы Ctags · строки 1215–1247

```
1217 Если (InAnimators.IsEmpty())
1219   Возвращает false
1222 Объявляет — bool bAllowed = false;
1224 Перебор — for (const UPropertyAnimatorCoreBase* Animator : InAnimators)
1226   Если (!IsValid(Animator) || Animator->IsTemplate())
1228     Переходит к следующей итерации — continue;
1231   Объявляет — FPropertyAnimatorCoreData AnimatorProperty(Animator->GetAnimatorActor(), InPropertyLocatorPath);
1232   Если (!AnimatorProperty.IsResolved())
1234     Переходит к следующей итерации — continue;
1238   Обновляет bAllowed операцией |= с (!Animator->IsPropertyLinked(AnimatorProperty) && Animator->GetInnerPropertiesLinked(AnimatorProperty).IsEmpty()) || Animator->GetLinkedPropertyContext(AnimatorProperty) != nullptr
1240   Если (!bAllowed)
1242     Выходит из ближайшего цикла или switch — break;
1246 Возвращает bAllowed
```

<a id="sym-891243"></a>

## UE::PropertyAnimatorCoreEditor::Menu::IsLastAnimatorCreatedPropertyLinked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 1249 · function

```
bool UE::PropertyAnimatorCoreEditor::Menu::IsLastAnimatorCreatedPropertyLinked(const UPropertyAnimatorCoreBase * InAnimator,const FString & InPropertyLocatorPath,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Границы Ctags · строки 1249–1273

```
1251 Если (!IsValid(InAnimator) || !InAnimator->IsTemplate() || !InMenuData->ContainsAnyLastCreatedAnimator())
1255   Возвращает false
1258 Перебор — for (const UPropertyAnimatorCoreBase* LastCreatedAnimator : InMenuData->GetLastCreatedAnimators())
1260   Если (LastCreatedAnimator->GetClass() != InAnimator->GetClass())
1262     Возвращает false
1265   Объявляет — const FPropertyAnimatorCoreData Property(LastCreatedAnimator->GetAnimatorActor(), InPropertyLocatorPath);
1266   Если (!LastCreatedAnimator->IsPropertyLinked(Property))
1268     Возвращает false
1272 Возвращает true
```

<a id="sym-891244"></a>

## UE::PropertyAnimatorCoreEditor::Menu::IsLastAnimatorCreatedActionVisible

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 1275 · function

```
bool UE::PropertyAnimatorCoreEditor::Menu::IsLastAnimatorCreatedActionVisible(const UPropertyAnimatorCoreBase * InAnimator,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Границы Ctags · строки 1275–1293

```
1277 Если (!IsValid(InAnimator) || !InAnimator->IsTemplate() || !InMenuData->ContainsAnyLastCreatedAnimator())
1281   Возвращает false
1284 Перебор — for (const UPropertyAnimatorCoreBase* LastCreatedAnimator : InMenuData->GetLastCreatedAnimators())
1286   Если (LastCreatedAnimator->GetClass() != InAnimator->GetClass())
1288     Возвращает false
1292 Возвращает true
```

<a id="sym-891245"></a>

## UE::PropertyAnimatorCoreEditor::Menu::IsLastAnimatorCreatedActionHidden

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.cpp, строка 1295 · function

```
bool UE::PropertyAnimatorCoreEditor::Menu::IsLastAnimatorCreatedActionHidden(const UPropertyAnimatorCoreBase * InAnimator,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Границы Ctags · строки 1295–1298

```
1297 Возвращает !IsLastAnimatorCreatedActionVisible(InAnimator, InMenuData)
```

<a id="sym-891246"></a>

## UE::PropertyAnimatorCoreEditor::Menu::FillNewAnimatorSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 23 · prototype

```
void UE::PropertyAnimatorCoreEditor::Menu::FillNewAnimatorSection(UToolMenu * InMenu,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

[Разбор связанной реализации](symbols-0892.md#sym-891216)

<a id="sym-891247"></a>

## UE::PropertyAnimatorCoreEditor::Menu::FillExistingAnimatorSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 25 · prototype

```
void UE::PropertyAnimatorCoreEditor::Menu::FillExistingAnimatorSection(UToolMenu * InMenu,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

[Разбор связанной реализации](symbols-0892.md#sym-891217)

<a id="sym-891248"></a>

## UE::PropertyAnimatorCoreEditor::Menu::FillLinkAnimatorSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 27 · prototype

```
void UE::PropertyAnimatorCoreEditor::Menu::FillLinkAnimatorSection(UToolMenu * InMenu,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

[Разбор связанной реализации](symbols-0892.md#sym-891218)

<a id="sym-891249"></a>

## UE::PropertyAnimatorCoreEditor::Menu::FillEnableAnimatorSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 29 · prototype

```
void UE::PropertyAnimatorCoreEditor::Menu::FillEnableAnimatorSection(UToolMenu * InMenu,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

[Разбор связанной реализации](symbols-0892.md#sym-891220)

<a id="sym-891250"></a>

## UE::PropertyAnimatorCoreEditor::Menu::FillDisableAnimatorSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 31 · prototype

```
void UE::PropertyAnimatorCoreEditor::Menu::FillDisableAnimatorSection(UToolMenu * InMenu,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

[Разбор связанной реализации](symbols-0892.md#sym-891221)

<a id="sym-891251"></a>

## UE::PropertyAnimatorCoreEditor::Menu::FillDeleteAnimatorSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 33 · prototype

```
void UE::PropertyAnimatorCoreEditor::Menu::FillDeleteAnimatorSection(UToolMenu * InMenu,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

[Разбор связанной реализации](symbols-0892.md#sym-891219)

<a id="sym-891252"></a>

## UE::PropertyAnimatorCoreEditor::Menu::FillNewAnimatorSubmenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 37 · prototype

```
void UE::PropertyAnimatorCoreEditor::Menu::FillNewAnimatorSubmenu(UToolMenu * InMenu,UPropertyAnimatorCoreBase * InAnimator,UPropertyAnimatorCoreAnimatorPreset * InAnimatorPreset,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

[Разбор связанной реализации](symbols-0892.md#sym-891237)

<a id="sym-891253"></a>

## UE::PropertyAnimatorCoreEditor::Menu::FillLinkAnimatorSubmenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 39 · prototype

```
void UE::PropertyAnimatorCoreEditor::Menu::FillLinkAnimatorSubmenu(UToolMenu * InMenu,const TSet<UPropertyAnimatorCoreBase * > & InAnimators,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

[Разбор связанной реализации](symbols-0892.md#sym-891238)

<a id="sym-891254"></a>

## UE::PropertyAnimatorCoreEditor::Menu::FillPresetAnimatorSubmenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 41 · prototype

```
void UE::PropertyAnimatorCoreEditor::Menu::FillPresetAnimatorSubmenu(UToolMenu * InMenu,const TSet<UPropertyAnimatorCoreBase * > & InAnimators,UPropertyAnimatorCorePropertyPreset * InPreset,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

[Разбор связанной реализации](symbols-0892.md#sym-891239)

<a id="sym-891255"></a>

## UE::PropertyAnimatorCoreEditor::Menu::FillNewPresetAnimatorSubmenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 43 · prototype

```
void UE::PropertyAnimatorCoreEditor::Menu::FillNewPresetAnimatorSubmenu(UToolMenu * InMenu,UPropertyAnimatorCoreBase * InAnimator,UPropertyAnimatorCoreAnimatorPreset * InAnimatorPreset,UPropertyAnimatorCorePropertyPreset * InPropertyPreset,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

[Разбор связанной реализации](symbols-0892.md#sym-891240)

<a id="sym-891256"></a>

## UE::PropertyAnimatorCoreEditor::Menu::ExecuteNewAnimatorPresetAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 47 · prototype

```
void UE::PropertyAnimatorCoreEditor::Menu::ExecuteNewAnimatorPresetAction(const UPropertyAnimatorCoreBase * InAnimator,const TSet<AActor * > & InActors,UPropertyAnimatorCoreAnimatorPreset * InAnimatorPreset,UPropertyAnimatorCorePropertyPreset * InPropertyPreset,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

[Разбор связанной реализации](symbols-0892.md#sym-891222)

<a id="sym-891257"></a>

## UE::PropertyAnimatorCoreEditor::Menu::ExecuteNewAnimatorPropertyAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 49 · prototype

```
void UE::PropertyAnimatorCoreEditor::Menu::ExecuteNewAnimatorPropertyAction(const UPropertyAnimatorCoreBase * InAnimator,const FString & InPropertyLocatorPath,UPropertyAnimatorCoreAnimatorPreset * InAnimatorPreset,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

[Разбор связанной реализации](symbols-0892.md#sym-891223)

<a id="sym-891258"></a>

## UE::PropertyAnimatorCoreEditor::Menu::ExecuteLinkLastCreatedAnimatorPropertyAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 51 · prototype

```
void UE::PropertyAnimatorCoreEditor::Menu::ExecuteLinkLastCreatedAnimatorPropertyAction(const UPropertyAnimatorCoreBase * InAnimator,const FString & InPropertyLocatorPath,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

[Разбор связанной реализации](symbols-0892.md#sym-891224)

<a id="sym-891259"></a>

## UE::PropertyAnimatorCoreEditor::Menu::ExecuteApplyLastCreatedAnimatorPresetAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 53 · prototype

```
void UE::PropertyAnimatorCoreEditor::Menu::ExecuteApplyLastCreatedAnimatorPresetAction(const UPropertyAnimatorCoreBase * InAnimator,UPropertyAnimatorCorePropertyPreset * InPreset,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

[Разбор связанной реализации](symbols-0892.md#sym-891225)

<a id="sym-891260"></a>

## UE::PropertyAnimatorCoreEditor::Menu::ExecuteLinkAnimatorPresetAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 55 · prototype

```
void UE::PropertyAnimatorCoreEditor::Menu::ExecuteLinkAnimatorPresetAction(const TSet<UPropertyAnimatorCoreBase * > & InAnimators,UPropertyAnimatorCorePropertyPreset * InPreset,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

[Разбор связанной реализации](symbols-0892.md#sym-891226)

<a id="sym-891261"></a>

## UE::PropertyAnimatorCoreEditor::Menu::ExecuteLinkAnimatorPropertyAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 57 · prototype

```
void UE::PropertyAnimatorCoreEditor::Menu::ExecuteLinkAnimatorPropertyAction(const TSet<UPropertyAnimatorCoreBase * > & InAnimators,const FString & InPropertyLocatorPath,UPropertyAnimatorCorePropertyPreset * InPreset,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

[Разбор связанной реализации](symbols-0892.md#sym-891227)

<a id="sym-891262"></a>

## UE::PropertyAnimatorCoreEditor::Menu::ExecuteEnableActorAnimatorAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 59 · prototype

```
void UE::PropertyAnimatorCoreEditor::Menu::ExecuteEnableActorAnimatorAction(TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData,bool bInEnable)
```

[Разбор связанной реализации](symbols-0892.md#sym-891228)

<a id="sym-891263"></a>

## UE::PropertyAnimatorCoreEditor::Menu::ExecuteEnableLevelAnimatorAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 61 · prototype

```
void UE::PropertyAnimatorCoreEditor::Menu::ExecuteEnableLevelAnimatorAction(TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData,bool bInEnable)
```

[Разбор связанной реализации](symbols-0892.md#sym-891229)

<a id="sym-891264"></a>

## UE::PropertyAnimatorCoreEditor::Menu::ExecuteEnableAnimatorAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 63 · prototype

```
void UE::PropertyAnimatorCoreEditor::Menu::ExecuteEnableAnimatorAction(UPropertyAnimatorCoreBase * InAnimator,bool bInEnable,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

[Разбор связанной реализации](symbols-0892.md#sym-891230)

<a id="sym-891265"></a>

## UE::PropertyAnimatorCoreEditor::Menu::ExecuteDeleteActorAnimatorAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 65 · prototype

```
void UE::PropertyAnimatorCoreEditor::Menu::ExecuteDeleteActorAnimatorAction(TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

[Разбор связанной реализации](symbols-0892.md#sym-891231)

<a id="sym-891266"></a>

## UE::PropertyAnimatorCoreEditor::Menu::ExecuteDeleteAnimatorAction

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 67 · prototype

```
void UE::PropertyAnimatorCoreEditor::Menu::ExecuteDeleteAnimatorAction(UPropertyAnimatorCoreBase * InAnimator,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

[Разбор связанной реализации](symbols-0892.md#sym-891232)

<a id="sym-891267"></a>

## UE::PropertyAnimatorCoreEditor::Menu::GetAnimatorPresetState

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 71 · prototype

```
ECheckBoxState UE::PropertyAnimatorCoreEditor::Menu::GetAnimatorPresetState(const TSet<UPropertyAnimatorCoreBase * > & InAnimators,UPropertyAnimatorCorePropertyPreset * InPreset)
```

[Разбор связанной реализации](symbols-0892.md#sym-891233)

<a id="sym-891268"></a>

## UE::PropertyAnimatorCoreEditor::Menu::GetLastAnimatorCreatedPresetState

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 73 · prototype

```
ECheckBoxState UE::PropertyAnimatorCoreEditor::Menu::GetLastAnimatorCreatedPresetState(const UPropertyAnimatorCoreBase * InAnimator,UPropertyAnimatorCorePropertyPreset * InPreset,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

[Разбор связанной реализации](symbols-0892.md#sym-891234)

<a id="sym-891269"></a>

## UE::PropertyAnimatorCoreEditor::Menu::GetAnimatorPropertyLinkState

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 75 · prototype

```
ECheckBoxState UE::PropertyAnimatorCoreEditor::Menu::GetAnimatorPropertyLinkState(const TSet<UPropertyAnimatorCoreBase * > & InAnimators,const FString & InPropertyLocatorPath)
```

[Разбор связанной реализации](symbols-0892.md#sym-891235)

<a id="sym-891270"></a>

## UE::PropertyAnimatorCoreEditor::Menu::IsAnimatorPresetLinked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 77 · prototype

```
bool UE::PropertyAnimatorCoreEditor::Menu::IsAnimatorPresetLinked(UPropertyAnimatorCoreBase * InAnimator,UPropertyAnimatorCorePropertyPreset * InPreset)
```

[Разбор связанной реализации](symbols-0892.md#sym-891236)

<a id="sym-891271"></a>

## UE::PropertyAnimatorCoreEditor::Menu::IsAnimatorPropertyLinked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 79 · prototype

```
bool UE::PropertyAnimatorCoreEditor::Menu::IsAnimatorPropertyLinked(const UPropertyAnimatorCoreBase * InAnimator,const FPropertyAnimatorCoreData & InProperty)
```

[Разбор связанной реализации](symbols-0892.md#sym-891241)

<a id="sym-891272"></a>

## UE::PropertyAnimatorCoreEditor::Menu::IsAnimatorLinkPropertyAllowed

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 81 · prototype

```
bool UE::PropertyAnimatorCoreEditor::Menu::IsAnimatorLinkPropertyAllowed(const TSet<UPropertyAnimatorCoreBase * > & InAnimators,const FString & InPropertyLocatorPath)
```

[Разбор связанной реализации](symbols-0892.md#sym-891242)

<a id="sym-891273"></a>

## UE::PropertyAnimatorCoreEditor::Menu::IsLastAnimatorCreatedPropertyLinked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 83 · prototype

```
bool UE::PropertyAnimatorCoreEditor::Menu::IsLastAnimatorCreatedPropertyLinked(const UPropertyAnimatorCoreBase * InAnimator,const FString & InPropertyLocatorPath,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

[Разбор связанной реализации](symbols-0892.md#sym-891243)

<a id="sym-891274"></a>

## UE::PropertyAnimatorCoreEditor::Menu::IsLastAnimatorCreatedPresetLinked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 85 · prototype

```
bool UE::PropertyAnimatorCoreEditor::Menu::IsLastAnimatorCreatedPresetLinked(const UPropertyAnimatorCoreBase * InAnimator,UPropertyAnimatorCorePropertyPreset * InPreset,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

Реализация для этой записи пока не установлена.

<a id="sym-891275"></a>

## UE::PropertyAnimatorCoreEditor::Menu::IsLastAnimatorCreatedActionVisible

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 87 · prototype

```
bool UE::PropertyAnimatorCoreEditor::Menu::IsLastAnimatorCreatedActionVisible(const UPropertyAnimatorCoreBase * InAnimator,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

[Разбор связанной реализации](symbols-0892.md#sym-891244)

<a id="sym-891276"></a>

## UE::PropertyAnimatorCoreEditor::Menu::IsLastAnimatorCreatedActionHidden

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenu.h, строка 89 · prototype

```
bool UE::PropertyAnimatorCoreEditor::Menu::IsLastAnimatorCreatedActionHidden(const UPropertyAnimatorCoreBase * InAnimator,TSharedRef<FPropertyAnimatorCoreEditorMenuData> InMenuData)
```

[Разбор связанной реализации](symbols-0892.md#sym-891245)

<a id="sym-891277"></a>

## UPropertyAnimatorCoreEditorMenuContext::GetProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuContext.h, строка 20 · function

```
const TArray<FPropertyAnimatorCoreData> & UPropertyAnimatorCoreEditorMenuContext::GetProperties() const
```

Границы Ctags · строки 20–23

```
22 Возвращает Properties
```

<a id="sym-891278"></a>

## UPropertyAnimatorCoreEditorMenuContext::SetProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuContext.h, строка 25 · function

```
void UPropertyAnimatorCoreEditorMenuContext::SetProperties(const TArray<FPropertyAnimatorCoreData> & InProperties)
```

Выполняет присваивание Properties из InProperties. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в Properties значение InProperties
```

<a id="sym-891279"></a>

## UPropertyAnimatorCoreEditorMenuContext::GetAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuContext.h, строка 30 · function

```
const TSet<UPropertyAnimatorCoreBase * > & UPropertyAnimatorCoreEditorMenuContext::GetAnimators() const
```

Границы Ctags · строки 30–33

```
32 Возвращает Animators
```

<a id="sym-891280"></a>

## UPropertyAnimatorCoreEditorMenuContext::SetAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuContext.h, строка 35 · function

```
void UPropertyAnimatorCoreEditorMenuContext::SetAnimators(const TSet<UPropertyAnimatorCoreBase * > & InAnimators)
```

Выполняет присваивание Animators из InAnimators. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в Animators значение InAnimators
```

<a id="sym-891281"></a>

## FPropertyAnimatorCoreEditorMenuContext::FPropertyAnimatorCoreEditorMenuContext

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 8 · function

```
FPropertyAnimatorCoreEditorMenuContext::FPropertyAnimatorCoreEditorMenuContext(const TSet<UObject * > & InObjects,const TArray<FPropertyAnimatorCoreData> & InProperties)
```

AST · строки 8–59

```
10 Объявляет — auto AddActor = [this](AActor* InActor) { if (IsValid(InActor)) { ContextActors.Add(InActor); if (UPropertyAnimatorCoreComponent* Component = InActor->FindComponentByClass<UPropertyAnimatorCoreComponent>()) { ContextComponents.Add(Component); } } };
23 Если (!InProperties.IsEmpty())
25   Перебор — for (const FPropertyAnimatorCoreData& Property : InProperties)
27     Если (Property.IsResolved())
29       Вызывает ContextProperties.Add(Property)
30       Вызывает AddActor(Property.GetOwningActor())
35 Если (!InObjects.IsEmpty())
37   Перебор — for (UObject* Object : InObjects)
39     Если (!IsValid(Object))
41       Переходит к следующей итерации — continue;
44     Если (AActor* Actor = Cast<AActor>(Object))
46       Вызывает AddActor(Actor)
48     Иначе
48       Если (const UPropertyAnimatorCoreComponent* Component = Cast<UPropertyAnimatorCoreComponent>(Object))
50         Вызывает AddActor(Component->GetOwner())
52       Иначе
52         Если (UPropertyAnimatorCoreBase* Animator = Cast<UPropertyAnimatorCoreBase>(Object))
54           Вызывает ContextAnimators.Add(Animator)
55           Вызывает AddActor(Animator->GetAnimatorActor())
```

<a id="sym-891282"></a>

## FPropertyAnimatorCoreEditorMenuContext::FPropertyAnimatorCoreEditorMenuContext::__anonc4616e030102

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 11 · function

```
FPropertyAnimatorCoreEditorMenuContext::FPropertyAnimatorCoreEditorMenuContext::__anonc4616e030102(AActor* InActor)
```

Лямбда AST · строки 11–21

```
10 Захват лямбды — [this]
12 Если (IsValid(InActor))
14   Вызывает ContextActors.Add(InActor)
16   Если (UPropertyAnimatorCoreComponent* Component = InActor->FindComponentByClass<UPropertyAnimatorCoreComponent>())
18     Вызывает ContextComponents.Add(Component)
```

<a id="sym-891283"></a>

## FPropertyAnimatorCoreEditorMenuContext::GetActors

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 61 · function

```
const TSet<AActor * > & FPropertyAnimatorCoreEditorMenuContext::GetActors() const
```

Границы Ctags · строки 61–64

```
63 Возвращает ContextActors
```

<a id="sym-891284"></a>

## FPropertyAnimatorCoreEditorMenuContext::GetProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 66 · function

```
const TSet<FPropertyAnimatorCoreData> & FPropertyAnimatorCoreEditorMenuContext::GetProperties() const
```

Границы Ctags · строки 66–69

```
68 Возвращает ContextProperties
```

<a id="sym-891285"></a>

## FPropertyAnimatorCoreEditorMenuContext::GetComponents

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 71 · function

```
const TSet<UPropertyAnimatorCoreComponent * > & FPropertyAnimatorCoreEditorMenuContext::GetComponents() const
```

Границы Ctags · строки 71–74

```
73 Возвращает ContextComponents
```

<a id="sym-891286"></a>

## FPropertyAnimatorCoreEditorMenuContext::GetAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 76 · function

```
const TSet<UPropertyAnimatorCoreBase * > & FPropertyAnimatorCoreEditorMenuContext::GetAnimators() const
```

Границы Ctags · строки 76–79

```
78 Возвращает ContextAnimators
```

<a id="sym-891287"></a>

## FPropertyAnimatorCoreEditorMenuContext::GetDisabledAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 81 · function

```
TSet<UPropertyAnimatorCoreBase * > FPropertyAnimatorCoreEditorMenuContext::GetDisabledAnimators() const
```

AST · строки 81–85

```
83 Объявляет — constexpr bool bAnimatorEnabled = false;
84 Возвращает GetStateAnimators(bAnimatorEnabled)
```

<a id="sym-891288"></a>

## FPropertyAnimatorCoreEditorMenuContext::GetEnabledAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 87 · function

```
TSet<UPropertyAnimatorCoreBase * > FPropertyAnimatorCoreEditorMenuContext::GetEnabledAnimators() const
```

AST · строки 87–91

```
89 Объявляет — constexpr bool bAnimatorEnabled = true;
90 Возвращает GetStateAnimators(bAnimatorEnabled)
```

<a id="sym-891289"></a>

## FPropertyAnimatorCoreEditorMenuContext::GetWorld

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 93 · function

```
UWorld * FPropertyAnimatorCoreEditorMenuContext::GetWorld() const
```

AST · строки 93–104

```
95 Перебор — for (const AActor* Actor : ContextActors)
97   Если (IsValid(Actor))
99     Возвращает Actor->GetWorld()
103 Возвращает nullptr
```

<a id="sym-891290"></a>

## FPropertyAnimatorCoreEditorMenuContext::IsEmpty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 106 · function

```
bool FPropertyAnimatorCoreEditorMenuContext::IsEmpty() const
```

AST · строки 106–109

```
108 Возвращает ContextProperties.IsEmpty() && ContextActors.IsEmpty() && ContextAnimators.IsEmpty()
```

<a id="sym-891291"></a>

## FPropertyAnimatorCoreEditorMenuContext::ContainsAnyProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 111 · function

```
bool FPropertyAnimatorCoreEditorMenuContext::ContainsAnyProperty() const
```

AST · строки 111–114

```
113 Возвращает !ContextProperties.IsEmpty()
```

<a id="sym-891292"></a>

## FPropertyAnimatorCoreEditorMenuContext::ContainsAnyActor

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 116 · function

```
bool FPropertyAnimatorCoreEditorMenuContext::ContainsAnyActor() const
```

AST · строки 116–119

```
118 Возвращает !ContextActors.IsEmpty()
```

<a id="sym-891293"></a>

## FPropertyAnimatorCoreEditorMenuContext::ContainsAnyAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 121 · function

```
bool FPropertyAnimatorCoreEditorMenuContext::ContainsAnyAnimator() const
```

AST · строки 121–124

```
123 Возвращает !ContextAnimators.IsEmpty()
```

<a id="sym-891294"></a>

## FPropertyAnimatorCoreEditorMenuContext::ContainsAnyComponent

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 126 · function

```
bool FPropertyAnimatorCoreEditorMenuContext::ContainsAnyComponent() const
```

AST · строки 126–129

```
128 Возвращает !ContextComponents.IsEmpty()
```

<a id="sym-891295"></a>

## FPropertyAnimatorCoreEditorMenuContext::ContainsAnyDisabledAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 131 · function

```
bool FPropertyAnimatorCoreEditorMenuContext::ContainsAnyDisabledAnimator() const
```

AST · строки 131–135

```
133 Объявляет — constexpr bool bAnimatorEnabled = false;
134 Возвращает ContainsAnimatorState(bAnimatorEnabled)
```

<a id="sym-891296"></a>

## FPropertyAnimatorCoreEditorMenuContext::ContainsAnyEnabledAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 137 · function

```
bool FPropertyAnimatorCoreEditorMenuContext::ContainsAnyEnabledAnimator() const
```

AST · строки 137–141

```
139 Объявляет — constexpr bool bAnimatorEnabled = true;
140 Возвращает ContainsAnimatorState(bAnimatorEnabled)
```

<a id="sym-891297"></a>

## FPropertyAnimatorCoreEditorMenuContext::ContainsAnyComponentAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 143 · function

```
bool FPropertyAnimatorCoreEditorMenuContext::ContainsAnyComponentAnimator() const
```

AST · строки 143–164

```
145 Если (!ContextAnimators.IsEmpty())
147   Возвращает true
150 Перебор — for (const UPropertyAnimatorCoreComponent* Component : ContextComponents)
152   Если (!IsValid(Component))
154     Переходит к следующей итерации — continue;
157   Если (Component->GetAnimatorsCount() > 0)
159     Возвращает true
163 Возвращает false
```

<a id="sym-891298"></a>

## FPropertyAnimatorCoreEditorMenuContext::ContainsAnimatorState

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 166 · function

```
bool FPropertyAnimatorCoreEditorMenuContext::ContainsAnimatorState(bool bInState) const
```

AST · строки 166–185

```
168 Перебор — for (const UPropertyAnimatorCoreBase* Animator : ContextAnimators)
170   Если (Animator && Animator->GetAnimatorEnabled() == bInState)
172     Возвращает true
176 Перебор — for (const UPropertyAnimatorCoreComponent* AnimatorComponent : ContextComponents)
178   Если (AnimatorComponent && AnimatorComponent->GetAnimatorsEnabled() == bInState)
180     Возвращает true
184 Возвращает false
```

<a id="sym-891299"></a>

## FPropertyAnimatorCoreEditorMenuContext::GetStateAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 187 · function

```
TSet<UPropertyAnimatorCoreBase * > FPropertyAnimatorCoreEditorMenuContext::GetStateAnimators(bool bInState) const
```

AST · строки 187–202

```
189 Объявляет — TSet<UPropertyAnimatorCoreBase*> FoundAnimators;
191 Перебор — for (UPropertyAnimatorCoreBase* Animator : ContextAnimators)
193   Если (!IsValid(Animator) || Animator->GetAnimatorEnabled() != bInState)
195     Переходит к следующей итерации — continue;
198   Вызывает FoundAnimators.Add(Animator)
201 Возвращает FoundAnimators
```

<a id="sym-891300"></a>

## FPropertyAnimatorCoreEditorMenuOptions::FPropertyAnimatorCoreEditorMenuOptions

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 204 · function

```
FPropertyAnimatorCoreEditorMenuOptions::FPropertyAnimatorCoreEditorMenuOptions(const TSet<EPropertyAnimatorCoreEditorMenuType> & InMenus)
```

AST · строки 204–210

```
206 Перебор — for (const EPropertyAnimatorCoreEditorMenuType& Menu : InMenus)
208   Обновляет MenuTypes операцией |= с static_cast<uint8>(Menu)
```

<a id="sym-891301"></a>

## FPropertyAnimatorCoreEditorMenuOptions::CreateSubMenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 212 · function

```
FPropertyAnimatorCoreEditorMenuOptions & FPropertyAnimatorCoreEditorMenuOptions::CreateSubMenu(bool bInCreateSubMenu)
```

Границы Ctags · строки 212–216

```
214 Записывает в bCreateSubMenu значение bInCreateSubMenu
215 Возвращает *this
```

<a id="sym-891302"></a>

## FPropertyAnimatorCoreEditorMenuOptions::UseTransact

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 218 · function

```
FPropertyAnimatorCoreEditorMenuOptions & FPropertyAnimatorCoreEditorMenuOptions::UseTransact(bool bInUseTransact)
```

Границы Ctags · строки 218–222

```
220 Записывает в bUseTransact значение bInUseTransact
221 Возвращает *this
```

<a id="sym-891303"></a>

## FPropertyAnimatorCoreEditorMenuOptions::IsMenuType

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 224 · function

```
bool FPropertyAnimatorCoreEditorMenuOptions::IsMenuType(EPropertyAnimatorCoreEditorMenuType InMenuType) const
```

AST · строки 224–227

```
226 Возвращает EnumHasAnyFlags(static_cast<EPropertyAnimatorCoreEditorMenuType>(MenuTypes), InMenuType)
```

<a id="sym-891304"></a>

## FPropertyAnimatorCoreEditorMenuData::SetLastCreatedAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 229 · function

```
void FPropertyAnimatorCoreEditorMenuData::SetLastCreatedAnimator(UPropertyAnimatorCoreBase * InAnimator)
```

AST · строки 229–232

```
231 Записывает в LastCreatedAnimators значение {InAnimator}
```

<a id="sym-891305"></a>

## FPropertyAnimatorCoreEditorMenuData::SetLastCreatedAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 234 · function

```
void FPropertyAnimatorCoreEditorMenuData::SetLastCreatedAnimators(const TSet<UPropertyAnimatorCoreBase * > & InAnimators)
```

AST · строки 234–250

```
236 Вызывает LastCreatedAnimators.Empty(InAnimators.Num())
238 Вызывает Algo::TransformIf( InAnimators , LastCreatedAnimators , [](const UPropertyAnimatorCoreBase* InAnimator) { return IsValid(InAnimator); } , [](UPropertyAnimatorCoreBase* InAnimator) { return InAnimator; } )
```

<a id="sym-891306"></a>

## FPropertyAnimatorCoreEditorMenuData::SetLastCreatedAnimators::__anonc4616e030202

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 242 · function

```
FPropertyAnimatorCoreEditorMenuData::SetLastCreatedAnimators::__anonc4616e030202(const UPropertyAnimatorCoreBase* InAnimator)
```

Лямбда AST · строки 242–244

```
241 Захват лямбды — []
243 Возвращает IsValid(InAnimator)
```

<a id="sym-891307"></a>

## FPropertyAnimatorCoreEditorMenuData::SetLastCreatedAnimators::__anonc4616e030302

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 246 · function

```
FPropertyAnimatorCoreEditorMenuData::SetLastCreatedAnimators::__anonc4616e030302(UPropertyAnimatorCoreBase* InAnimator)
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — []
247 Возвращает InAnimator
```

<a id="sym-891308"></a>

## FPropertyAnimatorCoreEditorMenuData::GetLastCreatedAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 252 · function

```
TSet<UPropertyAnimatorCoreBase * > FPropertyAnimatorCoreEditorMenuData::GetLastCreatedAnimators() const
```

AST · строки 252–270

```
254 Объявляет — TSet<UPropertyAnimatorCoreBase*> Animators;
256 Вызывает Algo::TransformIf( LastCreatedAnimators , Animators , [](const TWeakObjectPtr<UPropertyAnimatorCoreBase>& InAnimatorWeak) { return InAnimatorWeak.IsValid(); } , [](const TWeakObjectPtr<UPropertyAnimatorCoreBase>& InAnimatorWeak) { return InAnimatorWeak.Get(); } )
269 Возвращает Animators
```

<a id="sym-891309"></a>

## FPropertyAnimatorCoreEditorMenuData::GetLastCreatedAnimators::__anonc4616e030402

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 260 · function

```
FPropertyAnimatorCoreEditorMenuData::GetLastCreatedAnimators::__anonc4616e030402(const TWeakObjectPtr<UPropertyAnimatorCoreBase>& InAnimatorWeak)
```

Лямбда AST · строки 260–262

```
259 Захват лямбды — []
261 Возвращает InAnimatorWeak.IsValid()
```

<a id="sym-891310"></a>

## FPropertyAnimatorCoreEditorMenuData::GetLastCreatedAnimators::__anonc4616e030502

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 264 · function

```
FPropertyAnimatorCoreEditorMenuData::GetLastCreatedAnimators::__anonc4616e030502(const TWeakObjectPtr<UPropertyAnimatorCoreBase>& InAnimatorWeak)
```

Лямбда AST · строки 264–266

```
263 Захват лямбды — []
265 Возвращает InAnimatorWeak.Get()
```

<a id="sym-891311"></a>

## FPropertyAnimatorCoreEditorMenuData::ContainsAnyLastCreatedAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 272 · function

```
bool FPropertyAnimatorCoreEditorMenuData::ContainsAnyLastCreatedAnimator() const
```

AST · строки 272–275

```
274 Возвращает !LastCreatedAnimators.IsEmpty()
```

<a id="sym-891312"></a>

## FPropertyAnimatorCoreEditorMenuData::GetLastCreatedAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Menus/PropertyAnimatorCoreEditorMenuDefs.cpp, строка 277 · function

```
UPropertyAnimatorCoreBase * FPropertyAnimatorCoreEditorMenuData::GetLastCreatedAnimator() const
```

AST · строки 277–280

```
279 Возвращает !LastCreatedAnimators.IsEmpty() ? LastCreatedAnimators.Array()[0].Get() : nullptr
```

<a id="sym-891313"></a>

## UAssetDefinition_PropertyAnimatorCorePreset::GetAssetDisplayName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Presets/AssetDefinition_PropertyAnimatorCorePreset.cpp, строка 9 · function

```
FText UAssetDefinition_PropertyAnimatorCorePreset::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetDisplayName", "PropertyAnimatorCorePreset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает LOCTEXT("AssetDisplayName", "PropertyAnimatorCorePreset")
```

<a id="sym-891314"></a>

## UAssetDefinition_PropertyAnimatorCorePreset::GetAssetClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Presets/AssetDefinition_PropertyAnimatorCorePreset.cpp, строка 14 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PropertyAnimatorCorePreset::GetAssetClass() const
```

Возвращает результат UPropertyAnimatorCorePresetBase::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает UPropertyAnimatorCorePresetBase::StaticClass()
```

<a id="sym-891315"></a>

## UAssetDefinition_PropertyAnimatorCorePreset::GetAssetColor

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Presets/AssetDefinition_PropertyAnimatorCorePreset.cpp, строка 19 · function

```
FLinearColor UAssetDefinition_PropertyAnimatorCorePreset::GetAssetColor() const
```

AST · строки 19–22

```
21 Возвращает FLinearColor::White
```

<a id="sym-891316"></a>

## UAssetDefinition_PropertyAnimatorCorePreset::GetAssetCategories

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Presets/AssetDefinition_PropertyAnimatorCorePreset.cpp, строка 24 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PropertyAnimatorCorePreset::GetAssetCategories() const
```

AST · строки 24–28

```
26 Объявляет — static const TArray<FAssetCategoryPath> Categories = {EAssetCategoryPaths::Animation};
27 Возвращает Categories
```

<a id="sym-891317"></a>

## UAssetDefinition_PropertyAnimatorCorePreset::GetAssetDisplayName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Presets/AssetDefinition_PropertyAnimatorCorePreset.h, строка 15 · prototype

```
FText UAssetDefinition_PropertyAnimatorCorePreset::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891313)

Комментарий исходника

```
~ Begin UAssetDefinition
```

<a id="sym-891318"></a>

## UAssetDefinition_PropertyAnimatorCorePreset::GetAssetClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Presets/AssetDefinition_PropertyAnimatorCorePreset.h, строка 16 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_PropertyAnimatorCorePreset::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891314)

<a id="sym-891319"></a>

## UAssetDefinition_PropertyAnimatorCorePreset::GetAssetColor

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Presets/AssetDefinition_PropertyAnimatorCorePreset.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_PropertyAnimatorCorePreset::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891315)

<a id="sym-891320"></a>

## UAssetDefinition_PropertyAnimatorCorePreset::GetAssetCategories

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Presets/AssetDefinition_PropertyAnimatorCorePreset.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PropertyAnimatorCorePreset::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891316)

<a id="sym-891321"></a>

## UPropertyAnimatorCorePresetFactory::UPropertyAnimatorCorePresetFactory

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Presets/PropertyAnimatorCorePresetFactory.cpp, строка 14 · function

```
UPropertyAnimatorCorePresetFactory::UPropertyAnimatorCorePresetFactory()
```

AST · строки 14–21

```
16 Записывает в SupportedClass значение UPropertyAnimatorCorePresetBase::StaticClass()
17 Записывает в bCreateNew значение true
18 Записывает в bEditAfterNew значение false
19 Записывает в bEditorImport значение false
20 Записывает в bText значение true
```

<a id="sym-891322"></a>

## UPropertyAnimatorCorePresetFactory::ConfigureProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Presets/PropertyAnimatorCorePresetFactory.cpp, строка 23 · function

```
bool UPropertyAnimatorCorePresetFactory::ConfigureProperties()
```

AST · строки 23–74

```
25 Записывает в NewPresetClass значение nullptr
28 Вызывает FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer")
30 Операция — class FAssetClassParentFilter : public IClassViewerFilter { public: FAssetClassParentFilter() : DisallowedClassFlags(CLASS_None) {} virtual bool IsClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const UClass* InClass, TSharedRef<FClassViewerFilterFuncs> InFilterFunc) override { return !InClass->HasAnyClassFlags(DisallowedClassFlags) && InClass->CanCreateAssetOfClass() && InFilterFunc->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed && !FKismetEditorUtilities::CanCreateBlueprintOfClass(InClass); } virtual bool IsUnloadedClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData, TSharedRef<FClassViewerFilterFuncs> InFilterFunc) override { // Disallow blueprint base class return false; } TSet<const UClass*> AllowedChildrenOfClasses; EClassFlags DisallowedClassFlags; }
55 Объявляет — const TSharedPtr<FAssetClassParentFilter> ClassFilter = MakeShareable(new FAssetClassParentFilter());
56 Записывает в ClassFilter->DisallowedClassFlags значение CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_Transient
57 Вызывает ClassFilter->AllowedChildrenOfClasses.Add(UPropertyAnimatorCorePresetBase::StaticClass())
59 Объявляет — FClassViewerInitializationOptions Options;
60 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
61 Вызывает Options.ClassFilters.Add(ClassFilter.ToSharedRef())
63 Объявляет — const FText TitleText = LOCTEXT("CreatePropertyAnimatorCorePreset", "Pick Preset Class");
65 Объявляет — UClass* PickedClass = nullptr;
66 Объявляет — const bool bSuccess = SClassPickerDialog::PickClass(TitleText, Options, PickedClass, UPropertyAnimatorCorePresetBase::StaticClass());
68 Если (bSuccess)
70   Записывает в NewPresetClass значение PickedClass
73 Возвращает bSuccess
```

<a id="sym-891323"></a>

## UPropertyAnimatorCorePresetFactory::ConfigureProperties::FAssetClassParentFilter::FAssetClassParentFilter

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Presets/PropertyAnimatorCorePresetFactory.cpp, строка 33 · function

```
UPropertyAnimatorCorePresetFactory::ConfigureProperties::FAssetClassParentFilter::FAssetClassParentFilter()
```

AST · строки 33–35

```
34 Инициализирует — : DisallowedClassFlags(CLASS_None)
35 Пустое тело функции.
```

<a id="sym-891324"></a>

## UPropertyAnimatorCorePresetFactory::ConfigureProperties::FAssetClassParentFilter::IsClassAllowed

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Presets/PropertyAnimatorCorePresetFactory.cpp, строка 37 · function

```
bool UPropertyAnimatorCorePresetFactory::ConfigureProperties::FAssetClassParentFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFunc)
```

AST · строки 37–43

```
39 Возвращает !InClass->HasAnyClassFlags(DisallowedClassFlags) && InClass->CanCreateAssetOfClass() && InFilterFunc->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed && !FKismetEditorUtilities::CanCreateBlueprintOfClass(InClass)
```

<a id="sym-891325"></a>

## UPropertyAnimatorCorePresetFactory::ConfigureProperties::FAssetClassParentFilter::IsUnloadedClassAllowed

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Presets/PropertyAnimatorCorePresetFactory.cpp, строка 45 · function

```
bool UPropertyAnimatorCorePresetFactory::ConfigureProperties::FAssetClassParentFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFunc)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–49

```
48 Возвращает false
```

<a id="sym-891326"></a>

## UPropertyAnimatorCorePresetFactory::FactoryCreateNew

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Presets/PropertyAnimatorCorePresetFactory.cpp, строка 76 · function

```
UObject * UPropertyAnimatorCorePresetFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

AST · строки 76–86

```
78 Объявляет — UPropertyAnimatorCorePresetBase* NewObjectAsset = nullptr;
80 Если (NewPresetClass)
82   Записывает в NewObjectAsset значение NewObject<UPropertyAnimatorCorePresetBase>(InParent, NewPresetClass, InName, InFlags | RF_Transactional)
85 Возвращает NewObjectAsset
```

<a id="sym-891327"></a>

## UPropertyAnimatorCorePresetFactory::FactoryCreateText

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Presets/PropertyAnimatorCorePresetFactory.cpp, строка 88 · function

```
UObject * UPropertyAnimatorCorePresetFactory::FactoryCreateText(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,const TCHAR * InType,const TCHAR * & InBuffer,const TCHAR * InBufferEnd,FFeedbackContext * InWarn)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 88–92

```
91 Возвращает nullptr
```

<a id="sym-891328"></a>

## UPropertyAnimatorCorePresetFactory::FactoryCanImport

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Presets/PropertyAnimatorCorePresetFactory.cpp, строка 94 · function

```
bool UPropertyAnimatorCorePresetFactory::FactoryCanImport(const FString & InFilename)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 94–97

```
96 Возвращает false
```

<a id="sym-891329"></a>

## UPropertyAnimatorCorePresetFactory::UPropertyAnimatorCorePresetFactory

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Presets/PropertyAnimatorCorePresetFactory.h, строка 16 · prototype

```
UPropertyAnimatorCorePresetFactory::UPropertyAnimatorCorePresetFactory()
```

[Разбор связанной реализации](symbols-0892.md#sym-891321)

<a id="sym-891330"></a>

## UPropertyAnimatorCorePresetFactory::ConfigureProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Presets/PropertyAnimatorCorePresetFactory.h, строка 19 · prototype

```
bool UPropertyAnimatorCorePresetFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0892.md#sym-891322)

Комментарий исходника

```
~ Begin UFactory
```

<a id="sym-891331"></a>

## UPropertyAnimatorCorePresetFactory::FactoryCreateNew

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Presets/PropertyAnimatorCorePresetFactory.h, строка 20 · prototype

```
UObject * UPropertyAnimatorCorePresetFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

[Разбор связанной реализации](symbols-0892.md#sym-891326)

<a id="sym-891332"></a>

## UPropertyAnimatorCorePresetFactory::FactoryCreateText

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Presets/PropertyAnimatorCorePresetFactory.h, строка 21 · prototype

```
UObject * UPropertyAnimatorCorePresetFactory::FactoryCreateText(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,const TCHAR * InType,const TCHAR * & InBuffer,const TCHAR * InBufferEnd,FFeedbackContext * InWarn)
```

[Разбор связанной реализации](symbols-0892.md#sym-891327)

<a id="sym-891333"></a>

## UPropertyAnimatorCorePresetFactory::FactoryCanImport

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Presets/PropertyAnimatorCorePresetFactory.h, строка 22 · prototype

```
bool UPropertyAnimatorCorePresetFactory::FactoryCanImport(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0892.md#sym-891328)

<a id="sym-891334"></a>

## FPropertyAnimatorCoreEditorModule::StartupModule

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/PropertyAnimatorCoreEditorModule.cpp, строка 19 · function

```
void FPropertyAnimatorCoreEditorModule::StartupModule()
```

AST · строки 19–32

```
21 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
23 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(RegisteredCustomizations.Add_GetRef(UPropertyAnimatorCoreContext::StaticClass()->GetFName()), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPropertyAnimatorCoreEditorContextTypeCustomization::MakeInstance))
24 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(RegisteredCustomizations.Add_GetRef(StaticEnum<EPropertyAnimatorCoreManualStatus>()->GetFName()), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPropertyAnimatorCoreEditorManualStateTypeCustomization::MakeInstance))
25 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(RegisteredCustomizations.Add_GetRef(FPropertyAnimatorCoreSequencerTimeSourceEvalResult::StaticStruct()->GetFName()), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPropertyAnimatorCoreEditorSequencerTimeSourceChannelTypeCustomization::MakeInstance))
26 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(RegisteredCustomizations.Add_GetRef(FIntProperty::StaticClass()->GetFName()), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPropertyAnimatorCoreEditorSeedTypeCustomization::MakeInstance), MakeShared<FPropertyAnimatorCoreEditorSeedTypeIdentifier>())
28 Вызывает PropertyModule.RegisterCustomClassLayout(RegisteredCustomizations.Add_GetRef(UPropertyAnimatorCoreBase::StaticClass()->GetFName()), FOnGetDetailCustomizationInstance::CreateStatic(&FPropertyAnimatorCoreEditorDetailCustomization::MakeInstance))
30 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
31 Записывает в AnimatorTrackCreateEditorHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FMovieSceneAnimatorTrackEditor::CreateTrackEditor))
```

<a id="sym-891335"></a>

## FPropertyAnimatorCoreEditorModule::ShutdownModule

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/PropertyAnimatorCoreEditorModule.cpp, строка 34 · function

```
void FPropertyAnimatorCoreEditorModule::ShutdownModule()
```

AST · строки 34–55

```
36 Если (UObjectInitialized() && !IsEngineExitRequested())
38   Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
40     Перебор — for (const FName& RegisteredCustomization : RegisteredCustomizations)
42       Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(RegisteredCustomization)
43       Вызывает PropertyModule->UnregisterCustomClassLayout(RegisteredCustomization)
47   Вызывает RegisteredCustomizations.Empty()
49   Если (ISequencerModule* SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>("Sequencer"))
51     Вызывает SequencerModule->UnRegisterTrackEditor(AnimatorTrackCreateEditorHandle)
52     Вызывает AnimatorTrackCreateEditorHandle.Reset()
```

<a id="sym-891336"></a>

## FPropertyAnimatorCoreEditorModule::StartupModule

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/PropertyAnimatorCoreEditorModule.h, строка 13 · prototype

```
void FPropertyAnimatorCoreEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0892.md#sym-891334)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-891337"></a>

## FPropertyAnimatorCoreEditorModule::ShutdownModule

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/PropertyAnimatorCoreEditorModule.h, строка 14 · prototype

```
void FPropertyAnimatorCoreEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0892.md#sym-891335)

<a id="sym-891338"></a>

## FMovieSceneAnimatorTrackEditor::~FMovieSceneAnimatorTrackEditor

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Sequencer/MovieSceneAnimatorTrackEditor.cpp, строка 14 · function

```
FMovieSceneAnimatorTrackEditor::~FMovieSceneAnimatorTrackEditor()
```

AST · строки 14–18

```
16 Вызывает OnAddAnimatorTrack.RemoveAll(this)
17 Вызывает OnGetAnimatorTrackCount.RemoveAll(this)
```

<a id="sym-891339"></a>

## FMovieSceneAnimatorTrackEditor::GetDisplayName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Sequencer/MovieSceneAnimatorTrackEditor.cpp, строка 20 · function

```
FText FMovieSceneAnimatorTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AnimatorTrackEditor_DisplayName", "Animator". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает LOCTEXT("AnimatorTrackEditor_DisplayName", "Animator")
```

<a id="sym-891340"></a>

## FMovieSceneAnimatorTrackEditor::BuildAddTrackMenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Sequencer/MovieSceneAnimatorTrackEditor.cpp, строка 25 · function

```
void FMovieSceneAnimatorTrackEditor::BuildAddTrackMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 25–28

```
26 Пустое тело функции.
```

<a id="sym-891341"></a>

## FMovieSceneAnimatorTrackEditor::BuildOutlinerEditWidget

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Sequencer/MovieSceneAnimatorTrackEditor.cpp, строка 30 · function

```
TSharedPtr<SWidget> FMovieSceneAnimatorTrackEditor::BuildOutlinerEditWidget(const FGuid & InObjectBinding,UMovieSceneTrack * InTrack,const FBuildEditWidgetParams & InParams)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 30–34

```
33 Возвращает nullptr
```

<a id="sym-891342"></a>

## FMovieSceneAnimatorTrackEditor::SupportsSequence

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Sequencer/MovieSceneAnimatorTrackEditor.cpp, строка 36 · function

```
bool FMovieSceneAnimatorTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 36–46

```
38 Объявляет — const ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieSceneAnimatorTrack::StaticClass()) : ETrackSupport::NotSupported;
40 Если (TrackSupported == ETrackSupport::NotSupported)
42   Возвращает false
45 Возвращает InSequence->IsA(ULevelSequence::StaticClass())
```

<a id="sym-891343"></a>

## FMovieSceneAnimatorTrackEditor::BindDelegates

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Sequencer/MovieSceneAnimatorTrackEditor.cpp, строка 48 · function

```
void FMovieSceneAnimatorTrackEditor::BindDelegates()
```

AST · строки 48–52

```
50 Вызывает OnAddAnimatorTrack.AddSP(this, &FMovieSceneAnimatorTrackEditor::ExecuteAddTrack)
51 Вызывает OnGetAnimatorTrackCount.AddSP(this, &FMovieSceneAnimatorTrackEditor::GetTrackCount)
```

<a id="sym-891344"></a>

## FMovieSceneAnimatorTrackEditor::GetTrackCount

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Sequencer/MovieSceneAnimatorTrackEditor.cpp, строка 54 · function

```
void FMovieSceneAnimatorTrackEditor::GetTrackCount(const TArray<UObject * > & InOwners,int32 & OutCount) const
```

AST · строки 54–90

```
56 Объявляет — const UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
57 Если (!FocusedMovieScene)
59   Завершает вызов без значения
62 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
63 Если (!SequencerPtr)
65   Завершает вызов без значения
68 Перебор — for (UObject* Owner : InOwners)
70   Если (!Owner)
72     Переходит к следующей итерации — continue;
75   Объявляет — const FGuid ObjectBinding = SequencerPtr->GetHandleToObject(Owner, /** Create */false);
77   Если (!ObjectBinding.IsValid())
79     Завершает вызов без значения
82   Перебор — for (const UMovieSceneTrack* Track : FocusedMovieScene->FindTracks(UMovieSceneAnimatorTrack::StaticClass(), ObjectBinding))
84     Если (Track->IsA<UMovieSceneAnimatorTrack>())
86       Операция — OutCount++
```

<a id="sym-891345"></a>

## FMovieSceneAnimatorTrackEditor::CanExecuteAddTrack

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Sequencer/MovieSceneAnimatorTrackEditor.cpp, строка 92 · function

```
bool FMovieSceneAnimatorTrackEditor::CanExecuteAddTrack() const
```

AST · строки 92–95

```
94 Возвращает GetSequencer() && GetFocusedMovieScene()
```

<a id="sym-891346"></a>

## FMovieSceneAnimatorTrackEditor::ExecuteAddTrack

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Sequencer/MovieSceneAnimatorTrackEditor.cpp, строка 97 · function

```
void FMovieSceneAnimatorTrackEditor::ExecuteAddTrack(const TArray<UObject * > & InOwners)
```

AST · строки 97–149

```
99 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
100 Если (!FocusedMovieScene || FocusedMovieScene->IsReadOnly())
102   Завершает вызов без значения
105 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
106 Если (!SequencerPtr)
108   Завершает вызов без значения
111 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddAnimatorTrack", "Add Animator Track"));
113 Вызывает FocusedMovieScene->Modify()
115 Перебор — for (UObject* Owner : InOwners)
117   Если (!Owner || !Owner->GetOuter())
119     Переходит к следующей итерации — continue;
122   Объявляет — const FGuid ObjectBinding = SequencerPtr->GetHandleToObject(Owner, /** Create */true);
124   Если (!ObjectBinding.IsValid() || FocusedMovieScene->FindSpawnable(ObjectBinding))
127     Переходит к следующей итерации — continue;
130   Если (!FocusedMovieScene->FindTrack<UMovieSceneAnimatorTrack>(ObjectBinding))
132     Объявляет — UMovieSceneAnimatorTrack* NewTrack = FocusedMovieScene->AddTrack<UMovieSceneAnimatorTrack>(ObjectBinding);
134     Если (const UPropertyAnimatorCoreBase* Animator = Cast<UPropertyAnimatorCoreBase>(Owner->GetOuter()))
136       Вызывает NewTrack->SetDisplayName(FText::Format(LOCTEXT("MovieSceneAnimatorTrackName", "Animator {0} Track"), Animator->GetAnimatorMetadata()->DisplayName))
138     Иначе
140       Вызывает NewTrack->SetDisplayName(LOCTEXT("MovieSceneAnimatorComponentTrackName", "Animator Component Track"))
143     Объявляет — UMovieSceneAnimatorSection* NewSection = Cast<UMovieSceneAnimatorSection>(NewTrack->CreateNewSection());
144     Вызывает NewTrack->AddSection(*NewSection)
148 Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-891347"></a>

## FMovieSceneAnimatorTrackEditor::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Sequencer/MovieSceneAnimatorTrackEditor.h, строка 14 · prototype

```
FMovieSceneAnimatorTrackEditor::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAddAnimatorTrack,const TArray<UObject * > &)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAddAnimatorTrack,const TArray<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-891348"></a>

## FMovieSceneAnimatorTrackEditor::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Sequencer/MovieSceneAnimatorTrackEditor.h, строка 17 · prototype

```
FMovieSceneAnimatorTrackEditor::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnGetAnimatorTrackCount,const TArray<UObject * > &,int32 &)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGetAnimatorTrackCount,const TArray<UObject * > &,int32 &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-891349"></a>

## FMovieSceneAnimatorTrackEditor::FMovieSceneAnimatorTrackEditor

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Sequencer/MovieSceneAnimatorTrackEditor.h, строка 20 · function

```
FMovieSceneAnimatorTrackEditor::FMovieSceneAnimatorTrackEditor(const TSharedRef<ISequencer> & InSequencer)
```

AST · строки 20–22

```
21 Инициализирует — : FKeyframeTrackEditor<UMovieSceneAnimatorTrack>(InSequencer)
22 Пустое тело функции.
```

<a id="sym-891350"></a>

## FMovieSceneAnimatorTrackEditor::CreateTrackEditor

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Sequencer/MovieSceneAnimatorTrackEditor.h, строка 26 · function

```
TSharedRef<ISequencerTrackEditor> FMovieSceneAnimatorTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 26–31

```
28 Объявляет — TSharedRef<FMovieSceneAnimatorTrackEditor> TrackEditor = MakeShared<FMovieSceneAnimatorTrackEditor>(InSequencer);
29 Вызывает TrackEditor->BindDelegates()
30 Возвращает TrackEditor
```

<a id="sym-891351"></a>

## FMovieSceneAnimatorTrackEditor::GetDisplayName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Sequencer/MovieSceneAnimatorTrackEditor.h, строка 35 · prototype

```
FText FMovieSceneAnimatorTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891339)

Комментарий исходника

```
~ Begin FMovieSceneTrackEditor
```

<a id="sym-891352"></a>

## FMovieSceneAnimatorTrackEditor::BuildAddTrackMenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Sequencer/MovieSceneAnimatorTrackEditor.h, строка 36 · prototype

```
void FMovieSceneAnimatorTrackEditor::BuildAddTrackMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0892.md#sym-891340)

<a id="sym-891353"></a>

## FMovieSceneAnimatorTrackEditor::BuildOutlinerEditWidget

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Sequencer/MovieSceneAnimatorTrackEditor.h, строка 37 · prototype

```
TSharedPtr<SWidget> FMovieSceneAnimatorTrackEditor::BuildOutlinerEditWidget(const FGuid & InObjectBinding,UMovieSceneTrack * InTrack,const FBuildEditWidgetParams & InParams)
```

[Разбор связанной реализации](symbols-0892.md#sym-891341)

<a id="sym-891354"></a>

## FMovieSceneAnimatorTrackEditor::SupportsSequence

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Sequencer/MovieSceneAnimatorTrackEditor.h, строка 38 · prototype

```
bool FMovieSceneAnimatorTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891342)

<a id="sym-891355"></a>

## FMovieSceneAnimatorTrackEditor::BindDelegates

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Sequencer/MovieSceneAnimatorTrackEditor.h, строка 41 · prototype

```
void FMovieSceneAnimatorTrackEditor::BindDelegates()
```

[Разбор связанной реализации](symbols-0892.md#sym-891343)

<a id="sym-891356"></a>

## FMovieSceneAnimatorTrackEditor::GetTrackCount

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Sequencer/MovieSceneAnimatorTrackEditor.h, строка 43 · prototype

```
void FMovieSceneAnimatorTrackEditor::GetTrackCount(const TArray<UObject * > & InOwners,int32 & OutCount) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891344)

<a id="sym-891357"></a>

## FMovieSceneAnimatorTrackEditor::CanExecuteAddTrack

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Sequencer/MovieSceneAnimatorTrackEditor.h, строка 45 · prototype

```
bool FMovieSceneAnimatorTrackEditor::CanExecuteAddTrack() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891345)

<a id="sym-891358"></a>

## FMovieSceneAnimatorTrackEditor::ExecuteAddTrack

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Sequencer/MovieSceneAnimatorTrackEditor.h, строка 46 · prototype

```
void FMovieSceneAnimatorTrackEditor::ExecuteAddTrack(const TArray<UObject * > & InOwners)
```

[Разбор связанной реализации](symbols-0892.md#sym-891346)

<a id="sym-891359"></a>

## FPropertyAnimatorCoreEditorStyle::FPropertyAnimatorCoreEditorStyle

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Styles/PropertyAnimatorCoreEditorStyle.cpp, строка 12 · function

```
FPropertyAnimatorCoreEditorStyle::FPropertyAnimatorCoreEditorStyle()
```

AST · строки 12–36

```
13 Инициализирует — : FSlateStyleSet(UE_MODULE_NAME)
15 Объявляет — const FVector2f Icon16x16(16.f, 16.f);
17 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
19 Вызывает check(Plugin.IsValid())
21 Записывает в ContentRootDir значение FPaths::Combine(Plugin->GetBaseDir(), TEXT("Content"))
23 Вызывает Set("ClassIcon.MovieSceneAnimatorTrack", new IMAGE_BRUSH_SVG("EditorIcons/PropertyAnimatorCoreDefault", Icon16x16))
24 Вызывает Set("ClassIcon.PropertyAnimatorCoreComponent", new IMAGE_BRUSH_SVG("EditorIcons/PropertyAnimatorCoreDefault", Icon16x16))
25 Вызывает Set("ClassIcon.PropertyAnimatorCoreBase", new IMAGE_BRUSH_SVG("EditorIcons/PropertyAnimatorCoreDefault", Icon16x16))
26 Вызывает Set("PropertyControlIcon.Default", new IMAGE_BRUSH_SVG("EditorIcons/PropertyAnimatorCoreDefault", Icon16x16))
27 Вызывает Set("PropertyControlIcon.Linked", new IMAGE_BRUSH_SVG("EditorIcons/PropertyAnimatorCoreLinked", Icon16x16))
28 Вызывает Set("PropertyControlIcon.Export", new IMAGE_BRUSH_SVG("EditorIcons/Export", Icon16x16))
29 Вызывает Set("ManualTimeSourceControl.PlayForward", new IMAGE_BRUSH_SVG("EditorIcons/Play", Icon16x16))
30 Вызывает Set("ManualTimeSourceControl.PlayBackward", new IMAGE_BRUSH_SVG("EditorIcons/PlayReverse", Icon16x16))
31 Вызывает Set("ManualTimeSourceControl.Pause", new IMAGE_BRUSH_SVG("EditorIcons/Pause", Icon16x16))
32 Вызывает Set("ManualTimeSourceControl.Stop", new IMAGE_BRUSH_SVG("EditorIcons/Stop", Icon16x16))
33 Вызывает Set("ManualTimeSourceControl.Reset", new IMAGE_BRUSH("EditorIcons/Reset", Icon16x16))
35 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-891360"></a>

## FPropertyAnimatorCoreEditorStyle::~FPropertyAnimatorCoreEditorStyle

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Styles/PropertyAnimatorCoreEditorStyle.cpp, строка 38 · function

```
FPropertyAnimatorCoreEditorStyle::~FPropertyAnimatorCoreEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-891361"></a>

## FPropertyAnimatorCoreEditorStyle::FPropertyAnimatorCoreEditorStyle

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Styles/PropertyAnimatorCoreEditorStyle.h, строка 10 · prototype

```
FPropertyAnimatorCoreEditorStyle::FPropertyAnimatorCoreEditorStyle()
```

[Разбор связанной реализации](symbols-0892.md#sym-891359)

<a id="sym-891362"></a>

## FPropertyAnimatorCoreEditorStyle::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Styles/PropertyAnimatorCoreEditorStyle.h, строка 14 · function

```
FPropertyAnimatorCoreEditorStyle & FPropertyAnimatorCoreEditorStyle::Get()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static FPropertyAnimatorCoreEditorStyle StyleSet;
17 Возвращает StyleSet
```

<a id="sym-891363"></a>

## UPropertyAnimatorCoreEditorSubsystem::FillAnimatorMenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Subsystems/PropertyAnimatorCoreEditorSubsystem.cpp, строка 22 · function

```
bool UPropertyAnimatorCoreEditorSubsystem::FillAnimatorMenu(UToolMenu * InMenu,const FPropertyAnimatorCoreEditorMenuContext & InContext,const FPropertyAnimatorCoreEditorMenuOptions & InOptions)
```

AST · строки 22–158

```
24 Если (!InMenu || InContext.IsEmpty())
26   Возвращает false
29 Записывает в LastMenuData значение MakeShared<FPropertyAnimatorCoreEditorMenuData>(InContext, InOptions)
31 Объявляет — FToolMenuSection* AnimatorSection = nullptr;
32 Если (InOptions.ShouldCreateSubMenu())
34   Объявляет — static const FName AnimatorSectionName("ContextAnimatorActions");
36   Записывает в AnimatorSection значение InMenu->FindSection(AnimatorSectionName)
37   Если (!AnimatorSection)
39     Записывает в AnimatorSection значение &InMenu->AddSection(AnimatorSectionName , LOCTEXT("ContextAnimatorActions", "Animators Actions") , FToolMenuInsert(NAME_None, EToolMenuInsertType::First))
45 Если (InOptions.IsMenuType(EPropertyAnimatorCoreEditorMenuType::NewSimple) && InContext.ContainsAnyActor())
47   Если (InOptions.ShouldCreateSubMenu())
49     Вызывает AnimatorSection->AddSubMenu( TEXT("NewSimpleAnimatorMenu"), LOCTEXT("NewSimpleAnimatorMenu.Label", "Add Animators"), LOCTEXT("NewSimpleAnimatorMenu.Tooltip", "Add animators to the selection"), FNewToolMenuDelegate::CreateLambda(&UE::PropertyAnimatorCoreEditor::Menu::FillNewAnimatorSection, LastMenuData.ToSharedRef()))
55   Иначе
57     Вызывает UE::PropertyAnimatorCoreEditor::Menu::FillNewAnimatorSection(InMenu, LastMenuData.ToSharedRef())
61 Если (InOptions.IsMenuType(EPropertyAnimatorCoreEditorMenuType::NewAdvanced) && InContext.ContainsAnyActor())
63   Если (InOptions.ShouldCreateSubMenu())
65     Вызывает AnimatorSection->AddSubMenu( TEXT("NewAdvancedAnimatorMenu"), LOCTEXT("NewAdvancedAnimatorMenu.Label", "Add Animators"), LOCTEXT("NewAdvancedAnimatorMenu.Tooltip", "Add animators to the selection"), FNewToolMenuDelegate::CreateLambda(&UE::PropertyAnimatorCoreEditor::Menu::FillNewAnimatorSection, LastMenuData.ToSharedRef()))
71   Иначе
73     Вызывает UE::PropertyAnimatorCoreEditor::Menu::FillNewAnimatorSection(InMenu, LastMenuData.ToSharedRef())
77 Если (InOptions.IsMenuType(EPropertyAnimatorCoreEditorMenuType::Existing) && InContext.ContainsAnyProperty())
79   Если (InOptions.ShouldCreateSubMenu())
81     Вызывает AnimatorSection->AddSubMenu( TEXT("ExistingAnimatorMenu"), LOCTEXT("ExistingAnimatorMenu.Label", "Existing Animators"), LOCTEXT("ExistingAnimatorMenu.Tooltip", "Link or unlink selection to/from existing animators"), FNewToolMenuDelegate::CreateLambda(&UE::PropertyAnimatorCoreEditor::Menu::FillExistingAnimatorSection, LastMenuData.ToSharedRef()))
87   Иначе
89     Вызывает UE::PropertyAnimatorCoreEditor::Menu::FillExistingAnimatorSection(InMenu, LastMenuData.ToSharedRef())
93 Если (InOptions.IsMenuType(EPropertyAnimatorCoreEditorMenuType::Link) && InContext.ContainsAnyAnimator())
95   Если (InOptions.ShouldCreateSubMenu())
97     Вызывает AnimatorSection->AddSubMenu( TEXT("LinkAnimatorMenu"), LOCTEXT("LinkAnimatorMenu.Label", "Link Animators"), LOCTEXT("LinkAnimatorMenu.Tooltip", "Link selection to/from animators"), FNewToolMenuDelegate::CreateLambda(&UE::PropertyAnimatorCoreEditor::Menu::FillLinkAnimatorSection, LastMenuData.ToSharedRef()))
103   Иначе
105     Вызывает UE::PropertyAnimatorCoreEditor::Menu::FillLinkAnimatorSection(InMenu, LastMenuData.ToSharedRef())
109 Если (InOptions.IsMenuType(EPropertyAnimatorCoreEditorMenuType::Enable) && InContext.ContainsAnyDisabledAnimator())
111   Если (InOptions.ShouldCreateSubMenu())
113     Вызывает AnimatorSection->AddSubMenu( TEXT("EnableAnimatorMenu"), LOCTEXT("EnableAnimatorMenu.Label", "Enable Animators"), LOCTEXT("EnableAnimatorMenu.Tooltip", "Enable selected animators"), FNewToolMenuDelegate::CreateLambda(&UE::PropertyAnimatorCoreEditor::Menu::FillEnableAnimatorSection, LastMenuData.ToSharedRef()))
119   Иначе
121     Вызывает UE::PropertyAnimatorCoreEditor::Menu::FillEnableAnimatorSection(InMenu, LastMenuData.ToSharedRef())
125 Если (InOptions.IsMenuType(EPropertyAnimatorCoreEditorMenuType::Disable) && InContext.ContainsAnyEnabledAnimator())
127   Если (InOptions.ShouldCreateSubMenu())
129     Вызывает AnimatorSection->AddSubMenu( TEXT("DisableAnimatorMenu"), LOCTEXT("DisableAnimatorMenu.Label", "Disable Animators"), LOCTEXT("DisableAnimatorMenu.Tooltip", "Disable selected animators"), FNewToolMenuDelegate::CreateLambda(&UE::PropertyAnimatorCoreEditor::Menu::FillDisableAnimatorSection, LastMenuData.ToSharedRef()))
135   Иначе
137     Вызывает UE::PropertyAnimatorCoreEditor::Menu::FillDisableAnimatorSection(InMenu, LastMenuData.ToSharedRef())
141 Если (InOptions.IsMenuType(EPropertyAnimatorCoreEditorMenuType::Delete) && InContext.ContainsAnyComponentAnimator())
143   Если (InOptions.ShouldCreateSubMenu())
145     Вызывает AnimatorSection->AddSubMenu( TEXT("DeleteAnimatorMenu"), LOCTEXT("DeleteAnimatorMenu.Label", "Delete Animators"), LOCTEXT("DeleteAnimatorMenu.Tooltip", "Delete selected animators"), FNewToolMenuDelegate::CreateLambda(&UE::PropertyAnimatorCoreEditor::Menu::FillDeleteAnimatorSection, LastMenuData.ToSharedRef()))
151   Иначе
153     Вызывает UE::PropertyAnimatorCoreEditor::Menu::FillDeleteAnimatorSection(InMenu, LastMenuData.ToSharedRef())
157 Возвращает false
```

<a id="sym-891364"></a>

## UPropertyAnimatorCoreEditorSubsystem::CreatePresetAsset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Subsystems/PropertyAnimatorCoreEditorSubsystem.cpp, строка 160 · function

```
UPropertyAnimatorCorePresetBase * UPropertyAnimatorCoreEditorSubsystem::CreatePresetAsset(TSubclassOf<UPropertyAnimatorCorePresetBase> InPresetClass,const TArray<IPropertyAnimatorCorePresetable * > & InPresetables)
```

AST · строки 160–209

```
162 Объявляет — UPropertyAnimatorCorePresetBase* NewPreset = nullptr;
164 Если (!InPresetClass.Get() || InPresetables.IsEmpty())
166   Возвращает NewPreset
170 Объявляет — FString PickedPath;
171 Объявляет — FString PickedName;
173 Объявляет — TSharedPtr<SDlgPickAssetPath> DialogWidget = SNew(SDlgPickAssetPath) .Title(LOCTEXT("PickAssetsLocation", "Choose preset name and location")) .DefaultAssetPath(FText::FromString(TEXT("/PropertyAnimatorCore/Presets/NewPreset"))) .AllowReadOnlyFolders(true);
178 Если (DialogWidget->ShowModal() != EAppReturnType::Ok)
180   Записывает в PickedPath значение TEXT("")
181   Возвращает NewPreset
184 Записывает в PickedPath значение DialogWidget->GetAssetPath().ToString()
185 Записывает в PickedName значение DialogWidget->GetAssetName().ToString()
188 Если (PickedPath.IsEmpty() || PickedName.IsEmpty())
190   Возвращает NewPreset
194 Объявляет — UPackage* Package = CreatePackage(*(PickedPath + TEXT("/") + PickedName));
196 Если (!Package)
198   Возвращает nullptr
201 Записывает в NewPreset значение NewObject<UPropertyAnimatorCorePresetBase>(Package, InPresetClass.Get(), FName(PickedName), RF_Public | RF_Standalone)
202 Вызывает NewPreset->CreatePreset(FName(PickedName), InPresetables)
203 Вызывает NewPreset->MarkPackageDirty()
206 Вызывает FAssetRegistryModule::AssetCreated(NewPreset)
208 Возвращает NewPreset
```

<a id="sym-891365"></a>

## UPropertyAnimatorCoreEditorSubsystem::RegisterAnimatorCategory

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Subsystems/PropertyAnimatorCoreEditorSubsystem.cpp, строка 211 · function

```
bool UPropertyAnimatorCoreEditorSubsystem::RegisterAnimatorCategory(const FPropertyAnimatorCoreEditorCategoryMetadata & InCategoryMetadata)
```

AST · строки 211–226

```
213 Если (InCategoryMetadata.Name.IsNone())
215   Возвращает false
218 Если (AnimatorCategories.Contains(InCategoryMetadata.Name))
220   Возвращает false
223 Вызывает AnimatorCategories.Emplace(InCategoryMetadata.Name, MakeShared<const FPropertyAnimatorCoreEditorCategoryMetadata>(InCategoryMetadata))
225 Возвращает true
```

<a id="sym-891366"></a>

## UPropertyAnimatorCoreEditorSubsystem::FindAnimatorCategory

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Subsystems/PropertyAnimatorCoreEditorSubsystem.cpp, строка 228 · function

```
TSharedPtr<const FPropertyAnimatorCoreEditorCategoryMetadata> UPropertyAnimatorCoreEditorSubsystem::FindAnimatorCategory(FName InCategoryIdentifier) const
```

AST · строки 228–236

```
230 Если (const TSharedRef<const FPropertyAnimatorCoreEditorCategoryMetadata>* Category = AnimatorCategories.Find(InCategoryIdentifier))
232   Возвращает *Category
235 Возвращает nullptr
```

<a id="sym-891367"></a>

## UPropertyAnimatorCoreEditorSubsystem::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Subsystems/PropertyAnimatorCoreEditorSubsystem.cpp, строка 238 · function

```
UPropertyAnimatorCoreEditorSubsystem * UPropertyAnimatorCoreEditorSubsystem::Get()
```

AST · строки 238–245

```
240 Если (GEditor)
242   Возвращает GEditor->GetEditorSubsystem<UPropertyAnimatorCoreEditorSubsystem>()
244 Возвращает nullptr
```

<a id="sym-891368"></a>

## UPropertyAnimatorCoreEditorSubsystem::RegisterDetailPanelCustomization

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Subsystems/PropertyAnimatorCoreEditorSubsystem.cpp, строка 247 · function

```
void UPropertyAnimatorCoreEditorSubsystem::RegisterDetailPanelCustomization()
```

AST · строки 247–251

```
249 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
250 Записывает в OnGetGlobalRowExtensionHandle значение PropertyEditor.GetGlobalRowExtensionDelegate().AddUObject(this, &UPropertyAnimatorCoreEditorSubsystem::OnGetGlobalRowExtension)
```

<a id="sym-891369"></a>

## UPropertyAnimatorCoreEditorSubsystem::UnregisterDetailPanelCustomization

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Subsystems/PropertyAnimatorCoreEditorSubsystem.cpp, строка 253 · function

```
void UPropertyAnimatorCoreEditorSubsystem::UnregisterDetailPanelCustomization()
```

AST · строки 253–258

```
255 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
256 Вызывает PropertyEditor.GetGlobalRowExtensionDelegate().Remove(OnGetGlobalRowExtensionHandle)
257 Вызывает OnGetGlobalRowExtensionHandle.Reset()
```

<a id="sym-891370"></a>

## UPropertyAnimatorCoreEditorSubsystem::Initialize

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Subsystems/PropertyAnimatorCoreEditorSubsystem.cpp, строка 260 · function

```
void UPropertyAnimatorCoreEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 260–303

```
262 Вызывает Super::Initialize(Collection)
265 Вызывает FPropertyAnimatorCoreEditorStyle::Get()
269 Объявляет — const FPropertyAnimatorCoreEditorCategoryMetadata DefaultCategory { .Name = TEXT("Default"), .DisplayName = LOCTEXT("DefaultCategoryDisplayName", "Default") };
275 Вызывает RegisterAnimatorCategory(DefaultCategory)
277 Объявляет — const FPropertyAnimatorCoreEditorCategoryMetadata PresetCategory { .Name = TEXT("Presets"), .DisplayName = LOCTEXT("PresetCategoryDisplayName", "Presets") };
283 Вызывает RegisterAnimatorCategory(PresetCategory)
285 Объявляет — const FPropertyAnimatorCoreEditorCategoryMetadata TextCategory { .Name = TEXT("Text"), .DisplayName = LOCTEXT("TextCategoryDisplayName", "Text") };
291 Вызывает RegisterAnimatorCategory(TextCategory)
293 Объявляет — const FPropertyAnimatorCoreEditorCategoryMetadata NumericCategory { .Name = TEXT("Numeric"), .DisplayName = LOCTEXT("NumericCategoryDisplayName", "Numeric") };
299 Вызывает RegisterAnimatorCategory(NumericCategory)
302 Вызывает RegisterDetailPanelCustomization()
```

<a id="sym-891371"></a>

## UPropertyAnimatorCoreEditorSubsystem::Deinitialize

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Subsystems/PropertyAnimatorCoreEditorSubsystem.cpp, строка 305 · function

```
void UPropertyAnimatorCoreEditorSubsystem::Deinitialize()
```

AST · строки 305–310

```
307 Вызывает Super::Deinitialize()
309 Вызывает UnregisterDetailPanelCustomization()
```

<a id="sym-891372"></a>

## UPropertyAnimatorCoreEditorSubsystem::OnGetGlobalRowExtension

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Subsystems/PropertyAnimatorCoreEditorSubsystem.cpp, строка 312 · function

```
void UPropertyAnimatorCoreEditorSubsystem::OnGetGlobalRowExtension(const FOnGenerateGlobalRowExtensionArgs & InArgs,TArray<FPropertyRowExtensionButton> & OutExtensions)
```

AST · строки 312–349

```
314 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = InArgs.PropertyHandle;
315 Если (!PropertyHandle.IsValid())
317   Завершает вызов без значения
321 Вызывает ExtendPropertyRowContextMenu()
323 Объявляет — TWeakPtr<IDetailTreeNode> OwnerTreeNodeWeak = InArgs.OwnerTreeNode;
325 Объявляет — const FText Label = LOCTEXT("PropertyAnimatorCoreEditorExtension.Label", "Edit Animators");
326 Объявляет — const FText Tooltip = LOCTEXT("PropertyAnimatorCoreEditorExtension.Tooltip", "Edit animators for this property");
329 Объявляет — const TAttribute<FSlateIcon> Icon = MakeAttributeLambda([this, OwnerTreeNodeWeak, PropertyHandle]() { static const FSlateIcon ControlPropertyIcon(FPropertyAnimatorCoreEditorStyle::Get().GetStyleSetName(), "PropertyControlIcon.Default"); static const FSlateIcon LinkedControlPropertyIcon(FPropertyAnimatorCoreEditorStyle::Get().GetStyleSetName(), "PropertyControlIcon.Linked"); return IsControlPropertyLinked(OwnerTreeNodeWeak, PropertyHandle) ? LinkedControlPropertyIcon : ControlPropertyIcon; });
337 Объявляет — const FUIAction Action = FUIAction( FExecuteAction::CreateUObject(this, &UPropertyAnimatorCoreEditorSubsystem::OnControlPropertyClicked, OwnerTreeNodeWeak, PropertyHandle), FCanExecuteAction::CreateUObject(this, &UPropertyAnimatorCoreEditorSubsystem::IsControlPropertySupported, OwnerTreeNodeWeak, PropertyHandle), FGetActionCheckState(), FIsActionButtonVisible::CreateUObject(this, &UPropertyAnimatorCoreEditorSubsystem::IsControlPropertyVisible, OwnerTreeNodeWeak, PropertyHandle) );
344 Объявляет — FPropertyRowExtensionButton& AnimatePropertyButton = OutExtensions.AddDefaulted_GetRef();
345 Записывает в AnimatePropertyButton.Label значение Label
346 Записывает в AnimatePropertyButton.ToolTip значение Tooltip
347 Записывает в AnimatePropertyButton.Icon значение Icon
348 Записывает в AnimatePropertyButton.UIAction значение Action
```

<a id="sym-891373"></a>

## UPropertyAnimatorCoreEditorSubsystem::OnGetGlobalRowExtension::__anonf0b75c550102

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Subsystems/PropertyAnimatorCoreEditorSubsystem.cpp, строка 330 · function

```
UPropertyAnimatorCoreEditorSubsystem::OnGetGlobalRowExtension::__anonf0b75c550102()
```

Лямбда AST · строки 330–335

```
329 Захват лямбды — [this, OwnerTreeNodeWeak, PropertyHandle]
331 Объявляет — static const FSlateIcon ControlPropertyIcon(FPropertyAnimatorCoreEditorStyle::Get().GetStyleSetName(), "PropertyControlIcon.Default");
332 Объявляет — static const FSlateIcon LinkedControlPropertyIcon(FPropertyAnimatorCoreEditorStyle::Get().GetStyleSetName(), "PropertyControlIcon.Linked");
334 Возвращает IsControlPropertyLinked(OwnerTreeNodeWeak, PropertyHandle) ? LinkedControlPropertyIcon : ControlPropertyIcon
```

<a id="sym-891374"></a>

## UPropertyAnimatorCoreEditorSubsystem::OnControlPropertyClicked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Subsystems/PropertyAnimatorCoreEditorSubsystem.cpp, строка 351 · function

```
void UPropertyAnimatorCoreEditorSubsystem::OnControlPropertyClicked(TWeakPtr<IDetailTreeNode> InOwnerTreeNode,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 351–376

```
353 Объявляет — constexpr bool bFindMemberProperty = true;
354 Объявляет — TArray<FPropertyAnimatorCoreData> Properties;
355 Если (!GetPropertiesFromHandle(InPropertyHandle, Properties, bFindMemberProperty))
357   Завершает вызов без значения
360 Объявляет — const TSharedPtr<SWindow> ActiveWindow = FSlateApplication::Get().GetActiveTopLevelWindow();
361 Если (!ActiveWindow)
363   Завершает вызов без значения
367 Объявляет — const FVector2D MenuLocation = FSlateApplication::Get().GetCursorPos() + FVector2D(0, 16);
369 Вызывает FSlateApplication::Get().PushMenu( ActiveWindow.ToSharedRef(), FWidgetPath(), GenerateContextMenuWidget(Properties), MenuLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-891375"></a>

## UPropertyAnimatorCoreEditorSubsystem::IsControlPropertySupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Subsystems/PropertyAnimatorCoreEditorSubsystem.cpp, строка 378 · function

```
bool UPropertyAnimatorCoreEditorSubsystem::IsControlPropertySupported(TWeakPtr<IDetailTreeNode> InOwnerTreeNode,TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

AST · строки 378–402

```
380 Объявляет — constexpr bool bFindMemberProperty = true;
381 Объявляет — TArray<FPropertyAnimatorCoreData> Properties;
382 Если (!GetPropertiesFromHandle(InPropertyHandle, Properties, bFindMemberProperty))
384   Возвращает false
387 Объявляет — const UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
388 Если (!Subsystem)
390   Возвращает false
393 Перебор — for (FPropertyAnimatorCoreData& Property : Properties)
395   Если (!Subsystem->IsPropertySupported(Property))
397     Возвращает false
401 Возвращает true
```

<a id="sym-891376"></a>

## UPropertyAnimatorCoreEditorSubsystem::IsControlPropertyVisible

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Subsystems/PropertyAnimatorCoreEditorSubsystem.cpp, строка 404 · function

```
bool UPropertyAnimatorCoreEditorSubsystem::IsControlPropertyVisible(TWeakPtr<IDetailTreeNode> InOwnerTreeNode,TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

Возвращает результат IsControlPropertyLinked с аргументами InOwnerTreeNode, InPropertyHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–407

```
406 Возвращает IsControlPropertyLinked(InOwnerTreeNode, InPropertyHandle)
```

<a id="sym-891377"></a>

## UPropertyAnimatorCoreEditorSubsystem::IsControlPropertyLinked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Subsystems/PropertyAnimatorCoreEditorSubsystem.cpp, строка 409 · function

```
bool UPropertyAnimatorCoreEditorSubsystem::IsControlPropertyLinked(TWeakPtr<IDetailTreeNode> InOwnerTreeNode,TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

AST · строки 409–451

```
411 Объявляет — constexpr bool bFindMemberProperty = true;
412 Объявляет — TArray<FPropertyAnimatorCoreData> Properties;
413 Если (!GetPropertiesFromHandle(InPropertyHandle, Properties, bFindMemberProperty))
415   Возвращает false
418 Объявляет — const UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
419 Если (!Subsystem)
421   Возвращает false
424 Объявляет — bool bAnimated = false;
425 Перебор — for (FPropertyAnimatorCoreData& Property : Properties)
427   Перебор — for (const UPropertyAnimatorCoreBase* Animator : Subsystem->GetExistingAnimators(Property.GetOwningActor()))
429     Если (Animator->IsPropertyLinked(Property))
431       Обновляет bAnimated операцией |= с true
433     Иначе
433       Если (!Animator->GetInnerPropertiesLinked(Property).IsEmpty())
435         Обновляет bAnimated операцией |= с true
437       Иначе
439         Обновляет bAnimated операцией |= с false
440         Выходит из ближайшего цикла или switch — break;
444   Если (!bAnimated)
446     Выходит из ближайшего цикла или switch — break;
450 Возвращает bAnimated
```

<a id="sym-891378"></a>

## UPropertyAnimatorCoreEditorSubsystem::GenerateContextMenuWidget

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Subsystems/PropertyAnimatorCoreEditorSubsystem.cpp, строка 453 · function

```
TSharedRef<SWidget> UPropertyAnimatorCoreEditorSubsystem::GenerateContextMenuWidget(const TArray<FPropertyAnimatorCoreData> & InProperties)
```

AST · строки 453–476

```
455 Объявляет — UToolMenus* Menus = UToolMenus::Get();
457 Вызывает check(Menus)
459 Объявляет — static const FName AnimatorExtensionMenuName = TEXT("AnimatorExtensionMenu");
461 Если (!Menus->IsMenuRegistered(AnimatorExtensionMenuName))
463   Объявляет — UToolMenu* const DetailsViewExtensionMenu = Menus->RegisterMenu(AnimatorExtensionMenuName, NAME_None, EMultiBoxType::Menu);
465   Вызывает DetailsViewExtensionMenu->AddDynamicSection( TEXT("FillAnimatorExtensionSection") , FNewToolMenuDelegate::CreateUObject(this, &UPropertyAnimatorCoreEditorSubsystem::FillAnimatorExtensionSection) )
471 Объявляет — UPropertyAnimatorCoreEditorMenuContext* MenuContext = NewObject<UPropertyAnimatorCoreEditorMenuContext>();
472 Вызывает MenuContext->SetProperties(InProperties)
474 Объявляет — const FToolMenuContext ToolMenuContext(MenuContext);
475 Возвращает Menus->GenerateWidget(AnimatorExtensionMenuName, ToolMenuContext)
```

<a id="sym-891379"></a>

## UPropertyAnimatorCoreEditorSubsystem::ExtendPropertyRowContextMenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Subsystems/PropertyAnimatorCoreEditorSubsystem.cpp, строка 478 · function

```
void UPropertyAnimatorCoreEditorSubsystem::ExtendPropertyRowContextMenu()
```

AST · строки 478–490

```
480 Объявляет — UToolMenus* Menus = UToolMenus::Get();
482 Вызывает check(Menus)
484 Если (UToolMenu* ContextMenu = Menus->FindMenu(UE::PropertyEditor::RowContextMenuName))
486   Вызывает ContextMenu->AddDynamicSection( TEXT("FillAnimatorRowContextSection") , FNewToolMenuDelegate::CreateUObject(this, &UPropertyAnimatorCoreEditorSubsystem::FillAnimatorRowContextSection))
```

<a id="sym-891380"></a>

## UPropertyAnimatorCoreEditorSubsystem::FillAnimatorExtensionSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Subsystems/PropertyAnimatorCoreEditorSubsystem.cpp, строка 492 · function

```
void UPropertyAnimatorCoreEditorSubsystem::FillAnimatorExtensionSection(UToolMenu * InToolMenu)
```

AST · строки 492–514

```
494 Если (!InToolMenu)
496   Завершает вызов без значения
499 Объявляет — const UPropertyAnimatorCoreEditorMenuContext* const Context = InToolMenu->FindContext<UPropertyAnimatorCoreEditorMenuContext>();
501 Если (!Context)
503   Завершает вызов без значения
506 Объявляет — const FPropertyAnimatorCoreEditorMenuContext MenuContext({}, Context->GetProperties());
507 Объявляет — const FPropertyAnimatorCoreEditorMenuOptions MenuOptions( { EPropertyAnimatorCoreEditorMenuType::NewAdvanced , EPropertyAnimatorCoreEditorMenuType::Existing } );
513 Вызывает FillAnimatorMenu(InToolMenu, MenuContext, MenuOptions)
```

<a id="sym-891381"></a>

## UPropertyAnimatorCoreEditorSubsystem::FillAnimatorRowContextSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Subsystems/PropertyAnimatorCoreEditorSubsystem.cpp, строка 516 · function

```
void UPropertyAnimatorCoreEditorSubsystem::FillAnimatorRowContextSection(UToolMenu * InToolMenu)
```

AST · строки 516–556

```
518 Если (!InToolMenu)
520   Завершает вызов без значения
524 Объявляет — const UDetailRowMenuContext* Context = InToolMenu->FindContext<UDetailRowMenuContext>();
526 Если (!Context || Context->PropertyHandles.IsEmpty())
528   Завершает вызов без значения
531 Объявляет — constexpr bool bFindMemberProperty = true;
532 Объявляет — TArray<FPropertyAnimatorCoreData> Properties;
533 Перебор — for (const TSharedPtr<IPropertyHandle>& PropertyHandle : Context->PropertyHandles)
535   Если (GetPropertiesFromHandle(PropertyHandle, Properties, bFindMemberProperty))
537     Выходит из ближайшего цикла или switch — break;
540   Вызывает Properties.Reset()
543 Если (Properties.IsEmpty())
545   Завершает вызов без значения
548 Объявляет — const FPropertyAnimatorCoreEditorMenuContext MenuContext({}, Properties);
549 Объявляет — const FPropertyAnimatorCoreEditorMenuOptions MenuOptions( { EPropertyAnimatorCoreEditorMenuType::NewAdvanced , EPropertyAnimatorCoreEditorMenuType::Existing } );
555 Вызывает FillAnimatorMenu(InToolMenu, MenuContext, MenuOptions)
```

<a id="sym-891382"></a>

## UPropertyAnimatorCoreEditorSubsystem::GetPropertiesFromHandle

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Subsystems/PropertyAnimatorCoreEditorSubsystem.cpp, строка 558 · function

```
bool UPropertyAnimatorCoreEditorSubsystem::GetPropertiesFromHandle(const TSharedPtr<IPropertyHandle> & InPropertyHandle,TArray<FPropertyAnimatorCoreData> & OutProperties,bool bInFindMemberProperty) const
```

AST · строки 558–638

```
560 Если (!InPropertyHandle.IsValid() || !InPropertyHandle->IsValidHandle())
562   Возвращает false
565 Объявляет — const FProperty* Property = InPropertyHandle->GetProperty();
566 Если (!Property)
568   Возвращает false
571 Объявляет — TArray<UObject*> Owners;
572 Вызывает InPropertyHandle->GetOuterObjects(Owners)
574 Если (Owners.IsEmpty() || !IsValid(Owners[0]))
576   Возвращает false
579 Если (Owners[0]->IsA<UPropertyAnimatorCoreComponent>() || Owners[0]->GetTypedOuter<UPropertyAnimatorCoreComponent>())
581   Возвращает false
584 Объявляет — const FString OwnerPath = Owners[0]->GetPathName();
585 Если (OwnerPath.IsEmpty())
587   Возвращает false
590 Объявляет — const FString PropertyPath = InPropertyHandle->GeneratePathToProperty();
591 Если (PropertyPath.IsEmpty())
593   Возвращает false
597 Объявляет — TFunction<TSharedPtr<IPropertyHandle>(TSharedPtr<IPropertyHandle>, bool)> FindMemberProperty = [&FindMemberProperty](TSharedPtr<IPropertyHandle> InHandle, bool bInRecurse)->TSharedPtr<IPropertyHandle> { if (!InHandle.IsValid() || !InHandle->IsValidHandle() || !InHandle->GetProperty()) { return nullptr; } const TSharedPtr<IPropertyHandle> ParentHandle = InHandle->GetParentHandle(); if (ParentHandle.IsValid() && ParentHandle->GetProperty() && !ParentHandle->GetProperty()->IsA<FObjectProperty>()) { return bInRecurse ? FindMemberProperty(ParentHandle, bInRecurse) : nullptr; } return InHandle; };
613 Объявляет — const TSharedPtr<IPropertyHandle> MemberPropertyHandle = FindMemberProperty(InPropertyHandle, bInFindMemberProperty);
615 Если (!MemberPropertyHandle.IsValid() || !MemberPropertyHandle->IsValidHandle())
617   Возвращает false
620 Объявляет — FPropertyAnimatorCoreData PropertyData(Owners[0], MemberPropertyHandle->GetProperty(), nullptr);
623 Если (!PropertyData.HasSetter())
625   Возвращает false
628 Вызывает OutProperties.Emplace(PropertyData)
629 Цикл — for (int32 Index = 1; Index < Owners.Num(); Index++)
631   Если (IsValid(Owners[Index]))
633     Вызывает OutProperties.Emplace(FPropertyAnimatorCoreData(Owners[Index], MemberPropertyHandle->GetProperty(), nullptr))
637 Возвращает PropertyData.GetOwningActor() != nullptr
```

<a id="sym-891383"></a>

## UPropertyAnimatorCoreEditorSubsystem::GetPropertiesFromHandle::__anonf0b75c550202

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Private/Subsystems/PropertyAnimatorCoreEditorSubsystem.cpp, строка 598 · function

```
TSharedPtr<IPropertyHandle> UPropertyAnimatorCoreEditorSubsystem::GetPropertiesFromHandle::__anonf0b75c550202(TSharedPtr<IPropertyHandle> InHandle, bool bInRecurse)
```

Лямбда AST · строки 598–611

```
597 Захват лямбды — [&FindMemberProperty]
599 Если (!InHandle.IsValid() || !InHandle->IsValidHandle() || !InHandle->GetProperty())
601   Возвращает nullptr
604 Объявляет — const TSharedPtr<IPropertyHandle> ParentHandle = InHandle->GetParentHandle();
605 Если (ParentHandle.IsValid() && ParentHandle->GetProperty() && !ParentHandle->GetProperty()->IsA<FObjectProperty>())
607   Возвращает bInRecurse ? FindMemberProperty(ParentHandle, bInRecurse) : nullptr
610 Возвращает InHandle
```

<a id="sym-891384"></a>

## FPropertyAnimatorCoreEditorMenuContext::FPropertyAnimatorCoreEditorMenuContext

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 37 · function

```
FPropertyAnimatorCoreEditorMenuContext::FPropertyAnimatorCoreEditorMenuContext()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-891385"></a>

## FPropertyAnimatorCoreEditorMenuContext::FPropertyAnimatorCoreEditorMenuContext

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 38 · prototype

```
FPropertyAnimatorCoreEditorMenuContext::FPropertyAnimatorCoreEditorMenuContext(const TSet<UObject * > & InObjects,const TArray<FPropertyAnimatorCoreData> & InProperties)
```

[Разбор связанной реализации](symbols-0892.md#sym-891281)

<a id="sym-891386"></a>

## FPropertyAnimatorCoreEditorMenuContext::GetActors

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 40 · prototype

```
const TSet<AActor * > & FPropertyAnimatorCoreEditorMenuContext::GetActors() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891283)

<a id="sym-891387"></a>

## FPropertyAnimatorCoreEditorMenuContext::GetProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 41 · prototype

```
const TSet<FPropertyAnimatorCoreData> & FPropertyAnimatorCoreEditorMenuContext::GetProperties() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891284)

<a id="sym-891388"></a>

## FPropertyAnimatorCoreEditorMenuContext::GetComponents

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 42 · prototype

```
const TSet<UPropertyAnimatorCoreComponent * > & FPropertyAnimatorCoreEditorMenuContext::GetComponents() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891285)

<a id="sym-891389"></a>

## FPropertyAnimatorCoreEditorMenuContext::GetAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 43 · prototype

```
const TSet<UPropertyAnimatorCoreBase * > & FPropertyAnimatorCoreEditorMenuContext::GetAnimators() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891286)

<a id="sym-891390"></a>

## FPropertyAnimatorCoreEditorMenuContext::GetDisabledAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 44 · prototype

```
TSet<UPropertyAnimatorCoreBase * > FPropertyAnimatorCoreEditorMenuContext::GetDisabledAnimators() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891287)

<a id="sym-891391"></a>

## FPropertyAnimatorCoreEditorMenuContext::GetEnabledAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 45 · prototype

```
TSet<UPropertyAnimatorCoreBase * > FPropertyAnimatorCoreEditorMenuContext::GetEnabledAnimators() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891288)

<a id="sym-891392"></a>

## FPropertyAnimatorCoreEditorMenuContext::GetWorld

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 46 · prototype

```
UWorld * FPropertyAnimatorCoreEditorMenuContext::GetWorld() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891289)

<a id="sym-891393"></a>

## FPropertyAnimatorCoreEditorMenuContext::IsEmpty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 48 · prototype

```
bool FPropertyAnimatorCoreEditorMenuContext::IsEmpty() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891290)

<a id="sym-891394"></a>

## FPropertyAnimatorCoreEditorMenuContext::ContainsAnyProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 49 · prototype

```
bool FPropertyAnimatorCoreEditorMenuContext::ContainsAnyProperty() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891291)

<a id="sym-891395"></a>

## FPropertyAnimatorCoreEditorMenuContext::ContainsAnyActor

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 50 · prototype

```
bool FPropertyAnimatorCoreEditorMenuContext::ContainsAnyActor() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891292)

<a id="sym-891396"></a>

## FPropertyAnimatorCoreEditorMenuContext::ContainsAnyAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 51 · prototype

```
bool FPropertyAnimatorCoreEditorMenuContext::ContainsAnyAnimator() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891293)

<a id="sym-891397"></a>

## FPropertyAnimatorCoreEditorMenuContext::ContainsAnyComponent

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 52 · prototype

```
bool FPropertyAnimatorCoreEditorMenuContext::ContainsAnyComponent() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891294)

<a id="sym-891398"></a>

## FPropertyAnimatorCoreEditorMenuContext::ContainsAnyDisabledAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 53 · prototype

```
bool FPropertyAnimatorCoreEditorMenuContext::ContainsAnyDisabledAnimator() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891295)

<a id="sym-891399"></a>

## FPropertyAnimatorCoreEditorMenuContext::ContainsAnyEnabledAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 54 · prototype

```
bool FPropertyAnimatorCoreEditorMenuContext::ContainsAnyEnabledAnimator() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891296)

<a id="sym-891400"></a>

## FPropertyAnimatorCoreEditorMenuContext::ContainsAnyComponentAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 55 · prototype

```
bool FPropertyAnimatorCoreEditorMenuContext::ContainsAnyComponentAnimator() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891297)

<a id="sym-891401"></a>

## FPropertyAnimatorCoreEditorMenuContext::ContainsAnimatorState

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 58 · prototype

```
bool FPropertyAnimatorCoreEditorMenuContext::ContainsAnimatorState(bool bInState) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891298)

<a id="sym-891402"></a>

## FPropertyAnimatorCoreEditorMenuContext::GetStateAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 59 · prototype

```
TSet<UPropertyAnimatorCoreBase * > FPropertyAnimatorCoreEditorMenuContext::GetStateAnimators(bool bInState) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891299)

<a id="sym-891403"></a>

## FPropertyAnimatorCoreEditorMenuOptions::FPropertyAnimatorCoreEditorMenuOptions

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 70 · function

```
FPropertyAnimatorCoreEditorMenuOptions::FPropertyAnimatorCoreEditorMenuOptions()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-891404"></a>

## FPropertyAnimatorCoreEditorMenuOptions::FPropertyAnimatorCoreEditorMenuOptions

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 71 · prototype

```
FPropertyAnimatorCoreEditorMenuOptions::FPropertyAnimatorCoreEditorMenuOptions(const TSet<EPropertyAnimatorCoreEditorMenuType> & InMenus)
```

[Разбор связанной реализации](symbols-0892.md#sym-891300)

<a id="sym-891405"></a>

## FPropertyAnimatorCoreEditorMenuOptions::FPropertyAnimatorCoreEditorMenuOptions

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 72 · function

```
FPropertyAnimatorCoreEditorMenuOptions::FPropertyAnimatorCoreEditorMenuOptions(uint8 InMenus)
```

AST · строки 72–74

```
73 Инициализирует — : MenuTypes(InMenus)
74 Пустое тело функции.
```

<a id="sym-891406"></a>

## FPropertyAnimatorCoreEditorMenuOptions::CreateSubMenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 76 · prototype

```
FPropertyAnimatorCoreEditorMenuOptions & FPropertyAnimatorCoreEditorMenuOptions::CreateSubMenu(bool bInCreateSubMenu)
```

[Разбор связанной реализации](symbols-0892.md#sym-891301)

<a id="sym-891407"></a>

## FPropertyAnimatorCoreEditorMenuOptions::UseTransact

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 77 · prototype

```
FPropertyAnimatorCoreEditorMenuOptions & FPropertyAnimatorCoreEditorMenuOptions::UseTransact(bool bInUseTransact)
```

[Разбор связанной реализации](symbols-0892.md#sym-891302)

<a id="sym-891408"></a>

## FPropertyAnimatorCoreEditorMenuOptions::IsMenuType

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 79 · prototype

```
bool FPropertyAnimatorCoreEditorMenuOptions::IsMenuType(EPropertyAnimatorCoreEditorMenuType InMenuType) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891303)

<a id="sym-891409"></a>

## FPropertyAnimatorCoreEditorMenuOptions::ShouldTransact

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 80 · function

```
bool FPropertyAnimatorCoreEditorMenuOptions::ShouldTransact() const
```

AST · строки 80–80

```
80 Возвращает bUseTransact
```

<a id="sym-891410"></a>

## FPropertyAnimatorCoreEditorMenuOptions::ShouldCreateSubMenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 81 · function

```
bool FPropertyAnimatorCoreEditorMenuOptions::ShouldCreateSubMenu() const
```

AST · строки 81–81

```
81 Возвращает bCreateSubMenu
```

<a id="sym-891411"></a>

## FPropertyAnimatorCoreEditorMenuData::FPropertyAnimatorCoreEditorMenuData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 97 · function

```
FPropertyAnimatorCoreEditorMenuData::FPropertyAnimatorCoreEditorMenuData(const FPropertyAnimatorCoreEditorMenuContext & InContext,const FPropertyAnimatorCoreEditorMenuOptions & InOptions)
```

AST · строки 97–100

```
98 Инициализирует — : Context(InContext) , Options(InOptions)
100 Пустое тело функции.
```

<a id="sym-891412"></a>

## FPropertyAnimatorCoreEditorMenuData::GetContext

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 102 · function

```
const FPropertyAnimatorCoreEditorMenuContext & FPropertyAnimatorCoreEditorMenuData::GetContext() const
```

Границы Ctags · строки 102–105

```
104 Возвращает Context
```

<a id="sym-891413"></a>

## FPropertyAnimatorCoreEditorMenuData::GetOptions

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 107 · function

```
const FPropertyAnimatorCoreEditorMenuOptions & FPropertyAnimatorCoreEditorMenuData::GetOptions() const
```

Границы Ctags · строки 107–110

```
109 Возвращает Options
```

<a id="sym-891414"></a>

## FPropertyAnimatorCoreEditorMenuData::SetLastCreatedAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 112 · prototype

```
void FPropertyAnimatorCoreEditorMenuData::SetLastCreatedAnimator(UPropertyAnimatorCoreBase * InAnimator)
```

[Разбор связанной реализации](symbols-0892.md#sym-891304)

<a id="sym-891415"></a>

## FPropertyAnimatorCoreEditorMenuData::GetLastCreatedAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 113 · prototype

```
UPropertyAnimatorCoreBase * FPropertyAnimatorCoreEditorMenuData::GetLastCreatedAnimator() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891312)

<a id="sym-891416"></a>

## FPropertyAnimatorCoreEditorMenuData::SetLastCreatedAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 115 · prototype

```
void FPropertyAnimatorCoreEditorMenuData::SetLastCreatedAnimators(const TSet<UPropertyAnimatorCoreBase * > & InAnimators)
```

[Разбор связанной реализации](symbols-0892.md#sym-891305)

<a id="sym-891417"></a>

## FPropertyAnimatorCoreEditorMenuData::GetLastCreatedAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 116 · prototype

```
TSet<UPropertyAnimatorCoreBase * > FPropertyAnimatorCoreEditorMenuData::GetLastCreatedAnimators() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891308)

<a id="sym-891418"></a>

## FPropertyAnimatorCoreEditorMenuData::ContainsAnyLastCreatedAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Menus/PropertyAnimatorCoreEditorMenuDefs.h, строка 118 · prototype

```
bool FPropertyAnimatorCoreEditorMenuData::ContainsAnyLastCreatedAnimator() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891311)

<a id="sym-891419"></a>

## UPropertyAnimatorCoreEditorSubsystem::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Subsystems/PropertyAnimatorCoreEditorSubsystem.h, строка 39 · prototype

```
UPropertyAnimatorCoreEditorSubsystem * UPropertyAnimatorCoreEditorSubsystem::Get()
```

[Разбор связанной реализации](symbols-0892.md#sym-891367)

Комментарий исходника

```
Get this subsystem instance
```

<a id="sym-891420"></a>

## UPropertyAnimatorCoreEditorSubsystem::Initialize

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Subsystems/PropertyAnimatorCoreEditorSubsystem.h, строка 42 · prototype

```
void UPropertyAnimatorCoreEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0892.md#sym-891370)

Комментарий исходника

```
~ Begin UEditorSubsystem
```

<a id="sym-891421"></a>

## UPropertyAnimatorCoreEditorSubsystem::Deinitialize

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Subsystems/PropertyAnimatorCoreEditorSubsystem.h, строка 43 · prototype

```
void UPropertyAnimatorCoreEditorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0892.md#sym-891371)

<a id="sym-891422"></a>

## UPropertyAnimatorCoreEditorSubsystem::FillAnimatorMenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Subsystems/PropertyAnimatorCoreEditorSubsystem.h, строка 47 · prototype

```
bool UPropertyAnimatorCoreEditorSubsystem::FillAnimatorMenu(UToolMenu * InMenu,const FPropertyAnimatorCoreEditorMenuContext & InContext,const FPropertyAnimatorCoreEditorMenuOptions & InOptions)
```

[Разбор связанной реализации](symbols-0892.md#sym-891363)

Комментарий исходника

```
Fills a menu based on context objects and menu options
```

<a id="sym-891423"></a>

## UPropertyAnimatorCoreEditorSubsystem::CreatePresetAsset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Subsystems/PropertyAnimatorCoreEditorSubsystem.h, строка 50 · prototype

```
UPropertyAnimatorCorePresetBase * UPropertyAnimatorCoreEditorSubsystem::CreatePresetAsset(TSubclassOf<UPropertyAnimatorCorePresetBase> InPresetClass,const TArray<IPropertyAnimatorCorePresetable * > & InPresetables)
```

[Разбор связанной реализации](symbols-0892.md#sym-891364)

Комментарий исходника

```
Creates a preset asset for an item
```

<a id="sym-891424"></a>

## UPropertyAnimatorCoreEditorSubsystem::RegisterAnimatorCategory

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Subsystems/PropertyAnimatorCoreEditorSubsystem.h, строка 53 · prototype

```
bool UPropertyAnimatorCoreEditorSubsystem::RegisterAnimatorCategory(const FPropertyAnimatorCoreEditorCategoryMetadata & InCategoryMetadata)
```

[Разбор связанной реализации](symbols-0892.md#sym-891365)

Комментарий исходника

```
Register a category for animator
```

<a id="sym-891425"></a>

## UPropertyAnimatorCoreEditorSubsystem::FindAnimatorCategory

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Subsystems/PropertyAnimatorCoreEditorSubsystem.h, строка 56 · prototype

```
TSharedPtr<const FPropertyAnimatorCoreEditorCategoryMetadata> UPropertyAnimatorCoreEditorSubsystem::FindAnimatorCategory(FName InCategoryIdentifier) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891366)

Комментарий исходника

```
Finds a registered category for animator
```

<a id="sym-891426"></a>

## UPropertyAnimatorCoreEditorSubsystem::RegisterDetailPanelCustomization

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Subsystems/PropertyAnimatorCoreEditorSubsystem.h, строка 60 · prototype

```
void UPropertyAnimatorCoreEditorSubsystem::RegisterDetailPanelCustomization()
```

[Разбор связанной реализации](symbols-0892.md#sym-891368)

Комментарий исходника

```
Setup details panel button customization
```

<a id="sym-891427"></a>

## UPropertyAnimatorCoreEditorSubsystem::UnregisterDetailPanelCustomization

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Subsystems/PropertyAnimatorCoreEditorSubsystem.h, строка 63 · prototype

```
void UPropertyAnimatorCoreEditorSubsystem::UnregisterDetailPanelCustomization()
```

[Разбор связанной реализации](symbols-0892.md#sym-891369)

Комментарий исходника

```
Removes details panel button customization
```

<a id="sym-891428"></a>

## UPropertyAnimatorCoreEditorSubsystem::OnGetGlobalRowExtension

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Subsystems/PropertyAnimatorCoreEditorSubsystem.h, строка 66 · prototype

```
void UPropertyAnimatorCoreEditorSubsystem::OnGetGlobalRowExtension(const FOnGenerateGlobalRowExtensionArgs & InArgs,TArray<FPropertyRowExtensionButton> & OutExtensions)
```

[Разбор связанной реализации](symbols-0892.md#sym-891372)

Комментарий исходника

```
Extends the row extension from the details panel to display a button for each property row
```

<a id="sym-891429"></a>

## UPropertyAnimatorCoreEditorSubsystem::OnControlPropertyClicked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Subsystems/PropertyAnimatorCoreEditorSubsystem.h, строка 69 · prototype

```
void UPropertyAnimatorCoreEditorSubsystem::OnControlPropertyClicked(TWeakPtr<IDetailTreeNode> InOwnerTreeNode,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0892.md#sym-891374)

Комментарий исходника

```
Called when user press the control property button in details panel
```

<a id="sym-891430"></a>

## UPropertyAnimatorCoreEditorSubsystem::IsControlPropertySupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Subsystems/PropertyAnimatorCoreEditorSubsystem.h, строка 72 · prototype

```
bool UPropertyAnimatorCoreEditorSubsystem::IsControlPropertySupported(TWeakPtr<IDetailTreeNode> InOwnerTreeNode,TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891375)

Комментарий исходника

```
Checks whether any controller supports that property
```

<a id="sym-891431"></a>

## UPropertyAnimatorCoreEditorSubsystem::IsControlPropertyVisible

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Subsystems/PropertyAnimatorCoreEditorSubsystem.h, строка 75 · prototype

```
bool UPropertyAnimatorCoreEditorSubsystem::IsControlPropertyVisible(TWeakPtr<IDetailTreeNode> InOwnerTreeNode,TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891376)

Комментарий исходника

```
Checks whether the property control window is opened to display the icon
```

<a id="sym-891432"></a>

## UPropertyAnimatorCoreEditorSubsystem::IsControlPropertyLinked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Subsystems/PropertyAnimatorCoreEditorSubsystem.h, строка 78 · prototype

```
bool UPropertyAnimatorCoreEditorSubsystem::IsControlPropertyLinked(TWeakPtr<IDetailTreeNode> InOwnerTreeNode,TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891377)

Комментарий исходника

```
Checks whether any controller is linked to that property
```

<a id="sym-891433"></a>

## UPropertyAnimatorCoreEditorSubsystem::GenerateContextMenuWidget

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Subsystems/PropertyAnimatorCoreEditorSubsystem.h, строка 81 · prototype

```
TSharedRef<SWidget> UPropertyAnimatorCoreEditorSubsystem::GenerateContextMenuWidget(const TArray<FPropertyAnimatorCoreData> & InProperties)
```

[Разбор связанной реализации](symbols-0892.md#sym-891378)

Комментарий исходника

```
Creates the context menu to display when selecting the animator icon
```

<a id="sym-891434"></a>

## UPropertyAnimatorCoreEditorSubsystem::ExtendPropertyRowContextMenu

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Subsystems/PropertyAnimatorCoreEditorSubsystem.h, строка 84 · prototype

```
void UPropertyAnimatorCoreEditorSubsystem::ExtendPropertyRowContextMenu()
```

[Разбор связанной реализации](symbols-0892.md#sym-891379)

Комментарий исходника

```
Extend the context menu on each property row in details panel with additional entries
```

<a id="sym-891435"></a>

## UPropertyAnimatorCoreEditorSubsystem::FillAnimatorExtensionSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Subsystems/PropertyAnimatorCoreEditorSubsystem.h, строка 87 · prototype

```
void UPropertyAnimatorCoreEditorSubsystem::FillAnimatorExtensionSection(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-0892.md#sym-891380)

Комментарий исходника

```
Fills the animator details view extension menu
```

<a id="sym-891436"></a>

## UPropertyAnimatorCoreEditorSubsystem::FillAnimatorRowContextSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Subsystems/PropertyAnimatorCoreEditorSubsystem.h, строка 90 · prototype

```
void UPropertyAnimatorCoreEditorSubsystem::FillAnimatorRowContextSection(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-0892.md#sym-891381)

Комментарий исходника

```
Fills the animator details view row context menu
```

<a id="sym-891437"></a>

## UPropertyAnimatorCoreEditorSubsystem::GetPropertiesFromHandle

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/Public/Subsystems/PropertyAnimatorCoreEditorSubsystem.h, строка 93 · prototype

```
bool UPropertyAnimatorCoreEditorSubsystem::GetPropertiesFromHandle(const TSharedPtr<IPropertyHandle> & InPropertyHandle,TArray<FPropertyAnimatorCoreData> & OutProperties,bool bInFindMemberProperty=false) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891382)

Комментарий исходника

```
Extracts property data along with owners from a property handle
```

<a id="sym-891438"></a>

## FLightIntensityDefaultValueFactory::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RCDefaultValueFactories.cpp, строка 9 · function

```
TSharedRef<IRCDefaultValueFactory> FLightIntensityDefaultValueFactory::MakeInstance()
```

AST · строки 9–12

```
11 Возвращает MakeShared<FLightIntensityDefaultValueFactory>()
```

<a id="sym-891439"></a>

## FLightIntensityDefaultValueFactory::CanResetToDefaultValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RCDefaultValueFactories.cpp, строка 14 · function

```
bool FLightIntensityDefaultValueFactory::CanResetToDefaultValue(UObject * InObject,const FRCResetToDefaultArgs & InArgs) const
```

AST · строки 14–25

```
16 Если (const ULightComponent* LightComponent = Cast<ULightComponent>(InObject))
18   Если (const ULightComponent* ArchetypeComponent = Cast<ULightComponent>(LightComponent->GetArchetype()))
20     Возвращает !FMath::IsNearlyEqual(LightComponent->ComputeLightBrightness(), ArchetypeComponent->ComputeLightBrightness())
24 Возвращает false
```

<a id="sym-891440"></a>

## FLightIntensityDefaultValueFactory::ResetToDefaultValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RCDefaultValueFactories.cpp, строка 27 · function

```
void FLightIntensityDefaultValueFactory::ResetToDefaultValue(UObject * InObject,FRCResetToDefaultArgs & InArgs)
```

AST · строки 27–52

```
29 Ветка препроцессора — #if WITH_EDITOR
31   Объявляет — bool bReset = false;
33   Вызывает InObject->PreEditChange(InArgs.Property)
34   Вызывает InObject->Modify()
36   Если (ULightComponent* LightComponent = Cast<ULightComponent>(InObject))
38     Если (const ULightComponent* ArchetypeComponent = Cast<ULightComponent>(LightComponent->GetArchetype()))
40       Вызывает LightComponent->SetLightBrightness(ArchetypeComponent->ComputeLightBrightness())
41       Записывает в bReset значение true
45   Если (bReset)
47     Объявляет — FPropertyChangedEvent ChangeEvent(InArgs.Property, EPropertyChangeType::ValueSet);
48     Вызывает InObject->PostEditChangeProperty(ChangeEvent)
```

<a id="sym-891441"></a>

## FLightIntensityDefaultValueFactory::SupportsClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RCDefaultValueFactories.cpp, строка 54 · function

```
bool FLightIntensityDefaultValueFactory::SupportsClass(const UClass * InObjectClass) const
```

AST · строки 54–62

```
56 Если (!InObjectClass)
58   Возвращает false
61 Возвращает InObjectClass->IsChildOf<ULightComponentBase>()
```

<a id="sym-891442"></a>

## FLightIntensityDefaultValueFactory::SupportsProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RCDefaultValueFactories.cpp, строка 64 · function

```
bool FLightIntensityDefaultValueFactory::SupportsProperty(const FProperty * InProperty) const
```

AST · строки 64–72

```
66 Если (!InProperty)
68   Возвращает false
71 Возвращает InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(ULightComponentBase, Intensity)
```

<a id="sym-891443"></a>

## FOverrideMaterialsDefaultValueFactory::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RCDefaultValueFactories.cpp, строка 74 · function

```
TSharedRef<IRCDefaultValueFactory> FOverrideMaterialsDefaultValueFactory::MakeInstance()
```

AST · строки 74–77

```
76 Возвращает MakeShared<FOverrideMaterialsDefaultValueFactory>()
```

<a id="sym-891444"></a>

## FOverrideMaterialsDefaultValueFactory::CanResetToDefaultValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RCDefaultValueFactories.cpp, строка 79 · function

```
bool FOverrideMaterialsDefaultValueFactory::CanResetToDefaultValue(UObject * InObject,const FRCResetToDefaultArgs & InArgs) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–82

```
81 Возвращает true
```

<a id="sym-891445"></a>

## FOverrideMaterialsDefaultValueFactory::ResetToDefaultValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RCDefaultValueFactories.cpp, строка 84 · function

```
void FOverrideMaterialsDefaultValueFactory::ResetToDefaultValue(UObject * InObject,FRCResetToDefaultArgs & InArgs)
```

AST · строки 84–127

```
86 Ветка препроцессора — #if WITH_EDITOR
88   Объявляет — bool bReset = false;
90   Вызывает InObject->PreEditChange(InArgs.Property)
91   Вызывает InObject->Modify()
93   Если (UMeshComponent* MeshComponent = Cast<UMeshComponent>(InObject))
95     Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(MeshComponent))
97       Если (StaticMeshComponent->GetMaterial(InArgs.ArrayIndex))
99         Вызывает StaticMeshComponent->SetMaterial(InArgs.ArrayIndex, NULL)
100         Вызывает MeshComponent->SetMaterial(InArgs.ArrayIndex, StaticMeshComponent->GetMaterial(InArgs.ArrayIndex))
101         Записывает в bReset значение true
104     Иначе
104       Если (USkinnedMeshComponent* SkinnedMeshComponent = Cast<USkinnedMeshComponent>(MeshComponent))
106         Если (SkinnedMeshComponent->GetMaterial(InArgs.ArrayIndex))
108           Вызывает SkinnedMeshComponent->SetMaterial(InArgs.ArrayIndex, NULL)
109           Вызывает MeshComponent->SetMaterial(InArgs.ArrayIndex, SkinnedMeshComponent->GetMaterial(InArgs.ArrayIndex))
110           Записывает в bReset значение true
115   Если (bReset)
117     Объявляет — FPropertyChangedEvent ChangeEvent(InArgs.Property, EPropertyChangeType::ValueSet);
119     Объявляет — TArray<TMap<FString, int32>, TInlineAllocator<1>> ArrayIndexPerObject;
120     Вызывает ArrayIndexPerObject.Add({ { InArgs.Property->GetName(), InArgs.ArrayIndex } })
122     Вызывает ChangeEvent.SetArrayIndexPerObject(ArrayIndexPerObject)
123     Вызывает InObject->PostEditChangeProperty(ChangeEvent)
```

<a id="sym-891446"></a>

## FOverrideMaterialsDefaultValueFactory::SupportsClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RCDefaultValueFactories.cpp, строка 129 · function

```
bool FOverrideMaterialsDefaultValueFactory::SupportsClass(const UClass * InObjectClass) const
```

AST · строки 129–137

```
131 Если (!InObjectClass)
133   Возвращает false
136 Возвращает InObjectClass->IsChildOf<UMeshComponent>()
```

<a id="sym-891447"></a>

## FOverrideMaterialsDefaultValueFactory::SupportsProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RCDefaultValueFactories.cpp, строка 139 · function

```
bool FOverrideMaterialsDefaultValueFactory::SupportsProperty(const FProperty * InProperty) const
```

AST · строки 139–147

```
141 Если (!InProperty)
143   Возвращает false
146 Возвращает InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UMeshComponent, OverrideMaterials)
```

<a id="sym-891448"></a>

## FLightIntensityDefaultValueFactory::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RCDefaultValueFactories.h, строка 14 · prototype

```
TSharedRef<IRCDefaultValueFactory> FLightIntensityDefaultValueFactory::MakeInstance()
```

[Разбор связанной реализации](symbols-0892.md#sym-891438)

<a id="sym-891449"></a>

## FLightIntensityDefaultValueFactory::CanResetToDefaultValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RCDefaultValueFactories.h, строка 17 · prototype

```
bool FLightIntensityDefaultValueFactory::CanResetToDefaultValue(UObject * InObject,const FRCResetToDefaultArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891439)

Комментарий исходника

```
~ Begin IRCDefaultValueFactory interface
```

<a id="sym-891450"></a>

## FLightIntensityDefaultValueFactory::ResetToDefaultValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RCDefaultValueFactories.h, строка 18 · prototype

```
void FLightIntensityDefaultValueFactory::ResetToDefaultValue(UObject * InObject,FRCResetToDefaultArgs & InArgs)
```

[Разбор связанной реализации](symbols-0892.md#sym-891440)

<a id="sym-891451"></a>

## FLightIntensityDefaultValueFactory::SupportsClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RCDefaultValueFactories.h, строка 19 · prototype

```
bool FLightIntensityDefaultValueFactory::SupportsClass(const UClass * InObjectClass) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891441)

<a id="sym-891452"></a>

## FLightIntensityDefaultValueFactory::SupportsProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RCDefaultValueFactories.h, строка 20 · prototype

```
bool FLightIntensityDefaultValueFactory::SupportsProperty(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891442)

<a id="sym-891453"></a>

## FOverrideMaterialsDefaultValueFactory::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RCDefaultValueFactories.h, строка 27 · prototype

```
TSharedRef<IRCDefaultValueFactory> FOverrideMaterialsDefaultValueFactory::MakeInstance()
```

[Разбор связанной реализации](symbols-0892.md#sym-891443)

<a id="sym-891454"></a>

## FOverrideMaterialsDefaultValueFactory::CanResetToDefaultValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RCDefaultValueFactories.h, строка 30 · prototype

```
bool FOverrideMaterialsDefaultValueFactory::CanResetToDefaultValue(UObject * InObject,const FRCResetToDefaultArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891444)

Комментарий исходника

```
~ Begin IRCDefaultValueFactory interface
```

<a id="sym-891455"></a>

## FOverrideMaterialsDefaultValueFactory::ResetToDefaultValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RCDefaultValueFactories.h, строка 31 · prototype

```
void FOverrideMaterialsDefaultValueFactory::ResetToDefaultValue(UObject * InObject,FRCResetToDefaultArgs & InArgs)
```

[Разбор связанной реализации](symbols-0892.md#sym-891445)

<a id="sym-891456"></a>

## FOverrideMaterialsDefaultValueFactory::SupportsClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RCDefaultValueFactories.h, строка 32 · prototype

```
bool FOverrideMaterialsDefaultValueFactory::SupportsClass(const UClass * InObjectClass) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891446)

<a id="sym-891457"></a>

## FOverrideMaterialsDefaultValueFactory::SupportsProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RCDefaultValueFactories.h, строка 33 · prototype

```
bool FOverrideMaterialsDefaultValueFactory::SupportsProperty(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891447)

<a id="sym-891458"></a>

## FVectorMaskingFactory::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 11 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedRef<IRemoteControlMaskingFactory> FVectorMaskingFactory::MakeInstance()
```

AST · строки 11–14

```
13 Возвращает MakeShared<FVectorMaskingFactory>()
```

<a id="sym-891459"></a>

## FVectorMaskingFactory::ApplyMaskedValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 16 · function

```
void FVectorMaskingFactory::ApplyMaskedValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation,bool bIsInteractive)
```

AST · строки 16–43

```
18 Если (FStructProperty* ToStructProp = CastField<FStructProperty>(InMaskingOperation->ObjectRef.Property.Get()))
20   Если (UObject* OwningObject = InMaskingOperation->ObjectRef.Object.Get())
22     Ветка препроцессора — #if WITH_EDITOR
23       Вызывает OwningObject->PreEditChange(ToStructProp)
26     Если (const FVector* VectorProp = ToStructProp->ContainerPtrToValuePtr<FVector>(OwningObject))
28       Объявляет — FVector MaskedVector;
30       Записывает в MaskedVector.X значение InMaskingOperation->HasMask(ERCMask::MaskA) ? VectorProp->X : InMaskingOperation->PreMaskingCache.X
31       Записывает в MaskedVector.Y значение InMaskingOperation->HasMask(ERCMask::MaskB) ? VectorProp->Y : InMaskingOperation->PreMaskingCache.Y
32       Записывает в MaskedVector.Z значение InMaskingOperation->HasMask(ERCMask::MaskC) ? VectorProp->Z : InMaskingOperation->PreMaskingCache.Z
34       Вызывает ToStructProp->SetValue_InContainer(OwningObject, &MaskedVector)
37     Ветка препроцессора — #if WITH_EDITOR
38       Объявляет — FPropertyChangedEvent ChangeEvent(ToStructProp, bIsInteractive ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet);
39       Вызывает OwningObject->PostEditChangeProperty(ChangeEvent)
```

<a id="sym-891460"></a>

## FVectorMaskingFactory::CacheRawValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 45 · function

```
void FVectorMaskingFactory::CacheRawValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation)
```

AST · строки 45–59

```
47 Если (const FStructProperty* FromStructProp = CastField<FStructProperty>(InMaskingOperation->ObjectRef.Property.Get()))
49   Если (const UObject* OwningObject = InMaskingOperation->ObjectRef.Object.Get())
51     Если (const FVector* VectorProp = FromStructProp->ContainerPtrToValuePtr<FVector>(OwningObject))
53       Записывает в InMaskingOperation->PreMaskingCache.X значение VectorProp->X
54       Записывает в InMaskingOperation->PreMaskingCache.Y значение VectorProp->Y
55       Записывает в InMaskingOperation->PreMaskingCache.Z значение VectorProp->Z
```

<a id="sym-891461"></a>

## FVectorMaskingFactory::SupportsExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 61 · function

```
bool FVectorMaskingFactory::SupportsExposedEntity(UScriptStruct * ScriptStruct) const
```

AST · строки 61–64

```
63 Возвращает ScriptStruct == TBaseStructure<FVector>::Get()
```

<a id="sym-891462"></a>

## FVector4MaskingFactory::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 69 · function

```
TSharedRef<IRemoteControlMaskingFactory> FVector4MaskingFactory::MakeInstance()
```

AST · строки 69–72

```
71 Возвращает MakeShared<FVector4MaskingFactory>()
```

<a id="sym-891463"></a>

## FVector4MaskingFactory::ApplyMaskedValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 74 · function

```
void FVector4MaskingFactory::ApplyMaskedValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation,bool bIsInteractive)
```

AST · строки 74–102

```
76 Если (FStructProperty* ToStructProp = CastField<FStructProperty>(InMaskingOperation->ObjectRef.Property.Get()))
78   Если (UObject* OwningObject = InMaskingOperation->ObjectRef.Object.Get())
80     Ветка препроцессора — #if WITH_EDITOR
81       Вызывает OwningObject->PreEditChange(ToStructProp)
84     Если (const FVector4* Vector4Prop = ToStructProp->ContainerPtrToValuePtr<FVector4>(OwningObject))
86       Объявляет — FVector4 MaskedVector4;
88       Записывает в MaskedVector4.X значение InMaskingOperation->HasMask(ERCMask::MaskA) ? Vector4Prop->X : InMaskingOperation->PreMaskingCache.X
89       Записывает в MaskedVector4.Y значение InMaskingOperation->HasMask(ERCMask::MaskB) ? Vector4Prop->Y : InMaskingOperation->PreMaskingCache.Y
90       Записывает в MaskedVector4.Z значение InMaskingOperation->HasMask(ERCMask::MaskC) ? Vector4Prop->Z : InMaskingOperation->PreMaskingCache.Z
91       Записывает в MaskedVector4.W значение InMaskingOperation->HasMask(ERCMask::MaskD) ? Vector4Prop->W : InMaskingOperation->PreMaskingCache.W
93       Вызывает ToStructProp->SetValue_InContainer(OwningObject, &MaskedVector4)
96     Ветка препроцессора — #if WITH_EDITOR
97       Объявляет — FPropertyChangedEvent ChangeEvent(ToStructProp, bIsInteractive ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet);
98       Вызывает OwningObject->PostEditChangeProperty(ChangeEvent)
```

<a id="sym-891464"></a>

## FVector4MaskingFactory::CacheRawValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 104 · function

```
void FVector4MaskingFactory::CacheRawValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation)
```

AST · строки 104–119

```
106 Если (const FStructProperty* FromStructProp = CastField<FStructProperty>(InMaskingOperation->ObjectRef.Property.Get()))
108   Если (const UObject* OwningObject = InMaskingOperation->ObjectRef.Object.Get())
110     Если (const FVector4* Vector4Prop = FromStructProp->ContainerPtrToValuePtr<FVector4>(OwningObject))
112       Записывает в InMaskingOperation->PreMaskingCache.X значение Vector4Prop->X
113       Записывает в InMaskingOperation->PreMaskingCache.Y значение Vector4Prop->Y
114       Записывает в InMaskingOperation->PreMaskingCache.Z значение Vector4Prop->Z
115       Записывает в InMaskingOperation->PreMaskingCache.W значение Vector4Prop->W
```

<a id="sym-891465"></a>

## FVector4MaskingFactory::SupportsExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 121 · function

```
bool FVector4MaskingFactory::SupportsExposedEntity(UScriptStruct * ScriptStruct) const
```

AST · строки 121–124

```
123 Возвращает ScriptStruct == TBaseStructure<FVector4>::Get()
```

<a id="sym-891466"></a>

## FIntVectorMaskingFactory::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 129 · function

```
TSharedRef<IRemoteControlMaskingFactory> FIntVectorMaskingFactory::MakeInstance()
```

AST · строки 129–132

```
131 Возвращает MakeShared<FIntVectorMaskingFactory>()
```

<a id="sym-891467"></a>

## FIntVectorMaskingFactory::ApplyMaskedValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 134 · function

```
void FIntVectorMaskingFactory::ApplyMaskedValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation,bool bIsInteractive)
```

AST · строки 134–161

```
136 Если (FStructProperty* ToStructProp = CastField<FStructProperty>(InMaskingOperation->ObjectRef.Property.Get()))
138   Если (UObject* OwningObject = InMaskingOperation->ObjectRef.Object.Get())
140     Ветка препроцессора — #if WITH_EDITOR
141       Вызывает OwningObject->PreEditChange(ToStructProp)
144     Если (const FIntVector* IntVectorProp = ToStructProp->ContainerPtrToValuePtr<FIntVector>(OwningObject))
146       Объявляет — FIntVector MaskedIntVector;
148       Записывает в MaskedIntVector.X значение InMaskingOperation->HasMask(ERCMask::MaskA) ? IntVectorProp->X : InMaskingOperation->PreMaskingCache.X
149       Записывает в MaskedIntVector.Y значение InMaskingOperation->HasMask(ERCMask::MaskB) ? IntVectorProp->Y : InMaskingOperation->PreMaskingCache.Y
150       Записывает в MaskedIntVector.Z значение InMaskingOperation->HasMask(ERCMask::MaskC) ? IntVectorProp->Z : InMaskingOperation->PreMaskingCache.Z
152       Вызывает ToStructProp->SetValue_InContainer(OwningObject, &MaskedIntVector)
155     Ветка препроцессора — #if WITH_EDITOR
156       Объявляет — FPropertyChangedEvent ChangeEvent(ToStructProp, bIsInteractive ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet);
157       Вызывает OwningObject->PostEditChangeProperty(ChangeEvent)
```

<a id="sym-891468"></a>

## FIntVectorMaskingFactory::CacheRawValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 163 · function

```
void FIntVectorMaskingFactory::CacheRawValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation)
```

AST · строки 163–177

```
165 Если (const FStructProperty* FromStructProp = CastField<FStructProperty>(InMaskingOperation->ObjectRef.Property.Get()))
167   Если (const UObject* OwningObject = InMaskingOperation->ObjectRef.Object.Get())
169     Если (const FIntVector* IntVectorProp = FromStructProp->ContainerPtrToValuePtr<FIntVector>(OwningObject))
171       Записывает в InMaskingOperation->PreMaskingCache.X значение IntVectorProp->X
172       Записывает в InMaskingOperation->PreMaskingCache.Y значение IntVectorProp->Y
173       Записывает в InMaskingOperation->PreMaskingCache.Z значение IntVectorProp->Z
```

<a id="sym-891469"></a>

## FIntVectorMaskingFactory::SupportsExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 179 · function

```
bool FIntVectorMaskingFactory::SupportsExposedEntity(UScriptStruct * ScriptStruct) const
```

AST · строки 179–182

```
181 Возвращает ScriptStruct == TBaseStructure<FIntVector>::Get()
```

<a id="sym-891470"></a>

## FIntVector4MaskingFactory::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 187 · function

```
TSharedRef<IRemoteControlMaskingFactory> FIntVector4MaskingFactory::MakeInstance()
```

AST · строки 187–190

```
189 Возвращает MakeShared<FIntVector4MaskingFactory>()
```

<a id="sym-891471"></a>

## FIntVector4MaskingFactory::ApplyMaskedValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 192 · function

```
void FIntVector4MaskingFactory::ApplyMaskedValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation,bool bIsInteractive)
```

AST · строки 192–220

```
194 Если (FStructProperty* ToStructProp = CastField<FStructProperty>(InMaskingOperation->ObjectRef.Property.Get()))
196   Если (UObject* OwningObject = InMaskingOperation->ObjectRef.Object.Get())
198     Ветка препроцессора — #if WITH_EDITOR
199       Вызывает OwningObject->PreEditChange(ToStructProp)
202     Если (const FIntVector4* IntVector4Prop = ToStructProp->ContainerPtrToValuePtr<FIntVector4>(OwningObject))
204       Объявляет — FIntVector4 MaskedIntVector4;
206       Записывает в MaskedIntVector4.X значение InMaskingOperation->HasMask(ERCMask::MaskA) ? IntVector4Prop->X : InMaskingOperation->PreMaskingCache.X
207       Записывает в MaskedIntVector4.Y значение InMaskingOperation->HasMask(ERCMask::MaskB) ? IntVector4Prop->Y : InMaskingOperation->PreMaskingCache.Y
208       Записывает в MaskedIntVector4.Z значение InMaskingOperation->HasMask(ERCMask::MaskC) ? IntVector4Prop->Z : InMaskingOperation->PreMaskingCache.Z
209       Записывает в MaskedIntVector4.W значение InMaskingOperation->HasMask(ERCMask::MaskD) ? IntVector4Prop->W : InMaskingOperation->PreMaskingCache.W
211       Вызывает ToStructProp->SetValue_InContainer(OwningObject, &MaskedIntVector4)
214     Ветка препроцессора — #if WITH_EDITOR
215       Объявляет — FPropertyChangedEvent ChangeEvent(ToStructProp, bIsInteractive ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet);
216       Вызывает OwningObject->PostEditChangeProperty(ChangeEvent)
```

<a id="sym-891472"></a>

## FIntVector4MaskingFactory::CacheRawValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 222 · function

```
void FIntVector4MaskingFactory::CacheRawValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation)
```

AST · строки 222–237

```
224 Если (const FStructProperty* FromStructProp = CastField<FStructProperty>(InMaskingOperation->ObjectRef.Property.Get()))
226   Если (const UObject* OwningObject = InMaskingOperation->ObjectRef.Object.Get())
228     Если (const FIntVector4* IntVector4Prop = FromStructProp->ContainerPtrToValuePtr<FIntVector4>(OwningObject))
230       Записывает в InMaskingOperation->PreMaskingCache.X значение IntVector4Prop->X
231       Записывает в InMaskingOperation->PreMaskingCache.Y значение IntVector4Prop->Y
232       Записывает в InMaskingOperation->PreMaskingCache.Z значение IntVector4Prop->Z
233       Записывает в InMaskingOperation->PreMaskingCache.W значение IntVector4Prop->W
```

<a id="sym-891473"></a>

## FIntVector4MaskingFactory::SupportsExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 239 · function

```
bool FIntVector4MaskingFactory::SupportsExposedEntity(UScriptStruct * ScriptStruct) const
```

AST · строки 239–242

```
241 Возвращает ScriptStruct == TBaseStructure<FIntVector4>::Get()
```

<a id="sym-891474"></a>

## FRotatorMaskingFactory::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 247 · function

```
TSharedRef<IRemoteControlMaskingFactory> FRotatorMaskingFactory::MakeInstance()
```

AST · строки 247–250

```
249 Возвращает MakeShared<FRotatorMaskingFactory>()
```

<a id="sym-891475"></a>

## FRotatorMaskingFactory::ApplyMaskedValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 252 · function

```
void FRotatorMaskingFactory::ApplyMaskedValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation,bool bIsInteractive)
```

AST · строки 252–279

```
254 Если (FStructProperty* ToStructProp = CastField<FStructProperty>(InMaskingOperation->ObjectRef.Property.Get()))
256   Если (UObject* OwningObject = InMaskingOperation->ObjectRef.Object.Get())
258     Ветка препроцессора — #if WITH_EDITOR
259       Вызывает OwningObject->PreEditChange(ToStructProp)
262     Если (const FRotator* RotatorProp = ToStructProp->ContainerPtrToValuePtr<FRotator>(OwningObject))
264       Объявляет — FRotator MaskedRotator;
266       Записывает в MaskedRotator.Roll значение InMaskingOperation->HasMask(ERCMask::MaskA) ? RotatorProp->Roll : InMaskingOperation->PreMaskingCache.X
267       Записывает в MaskedRotator.Pitch значение InMaskingOperation->HasMask(ERCMask::MaskB) ? RotatorProp->Pitch : InMaskingOperation->PreMaskingCache.Y
268       Записывает в MaskedRotator.Yaw значение InMaskingOperation->HasMask(ERCMask::MaskC) ? RotatorProp->Yaw : InMaskingOperation->PreMaskingCache.Z
270       Вызывает ToStructProp->SetValue_InContainer(OwningObject, &MaskedRotator)
273     Ветка препроцессора — #if WITH_EDITOR
274       Объявляет — FPropertyChangedEvent ChangeEvent(ToStructProp, bIsInteractive ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet);
275       Вызывает OwningObject->PostEditChangeProperty(ChangeEvent)
```

<a id="sym-891476"></a>

## FRotatorMaskingFactory::CacheRawValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 281 · function

```
void FRotatorMaskingFactory::CacheRawValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation)
```

AST · строки 281–295

```
283 Если (const FStructProperty* FromStructProp = CastField<FStructProperty>(InMaskingOperation->ObjectRef.Property.Get()))
285   Если (const UObject* OwningObject = InMaskingOperation->ObjectRef.Object.Get())
287     Если (const FRotator* RotatorProp = FromStructProp->ContainerPtrToValuePtr<FRotator>(OwningObject))
289       Записывает в InMaskingOperation->PreMaskingCache.X значение RotatorProp->Roll
290       Записывает в InMaskingOperation->PreMaskingCache.Y значение RotatorProp->Pitch
291       Записывает в InMaskingOperation->PreMaskingCache.Z значение RotatorProp->Yaw
```

<a id="sym-891477"></a>

## FRotatorMaskingFactory::SupportsExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 297 · function

```
bool FRotatorMaskingFactory::SupportsExposedEntity(UScriptStruct * ScriptStruct) const
```

AST · строки 297–300

```
299 Возвращает ScriptStruct == TBaseStructure<FRotator>::Get()
```

<a id="sym-891478"></a>

## FColorMaskingFactory::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 305 · function

```
TSharedRef<IRemoteControlMaskingFactory> FColorMaskingFactory::MakeInstance()
```

AST · строки 305–308

```
307 Возвращает MakeShared<FColorMaskingFactory>()
```

<a id="sym-891479"></a>

## FColorMaskingFactory::ApplyMaskedValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 310 · function

```
void FColorMaskingFactory::ApplyMaskedValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation,bool bIsInteractive)
```

AST · строки 310–337

```
312 Если (FStructProperty* ToStructProp = CastField<FStructProperty>(InMaskingOperation->ObjectRef.Property.Get()))
314   Если (UObject* OwningObject = InMaskingOperation->ObjectRef.Object.Get())
316     Ветка препроцессора — #if WITH_EDITOR
317       Вызывает OwningObject->PreEditChange(ToStructProp)
320     Если (const FColor* ColorProp = ToStructProp->ContainerPtrToValuePtr<FColor>(OwningObject))
322       Объявляет — FColor MaskedColor;
324       Записывает в MaskedColor.R значение InMaskingOperation->HasMask(ERCMask::MaskA) ? ColorProp->R : InMaskingOperation->PreMaskingCache.X
325       Записывает в MaskedColor.G значение InMaskingOperation->HasMask(ERCMask::MaskB) ? ColorProp->G : InMaskingOperation->PreMaskingCache.Y
326       Записывает в MaskedColor.B значение InMaskingOperation->HasMask(ERCMask::MaskC) ? ColorProp->B : InMaskingOperation->PreMaskingCache.Z
328       Вызывает ToStructProp->SetValue_InContainer(OwningObject, &MaskedColor)
331     Ветка препроцессора — #if WITH_EDITOR
332       Объявляет — FPropertyChangedEvent ChangeEvent(ToStructProp, bIsInteractive ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet);
333       Вызывает OwningObject->PostEditChangeProperty(ChangeEvent)
```

<a id="sym-891480"></a>

## FColorMaskingFactory::CacheRawValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 339 · function

```
void FColorMaskingFactory::CacheRawValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation)
```

AST · строки 339–353

```
341 Если (const FStructProperty* FromStructProp = CastField<FStructProperty>(InMaskingOperation->ObjectRef.Property.Get()))
343   Если (const UObject* OwningObject = InMaskingOperation->ObjectRef.Object.Get())
345     Если (const FColor* ColorProp = FromStructProp->ContainerPtrToValuePtr<FColor>(OwningObject))
347       Записывает в InMaskingOperation->PreMaskingCache.X значение ColorProp->R
348       Записывает в InMaskingOperation->PreMaskingCache.Y значение ColorProp->G
349       Записывает в InMaskingOperation->PreMaskingCache.Z значение ColorProp->B
```

<a id="sym-891481"></a>

## FColorMaskingFactory::SupportsExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 355 · function

```
bool FColorMaskingFactory::SupportsExposedEntity(UScriptStruct * ScriptStruct) const
```

AST · строки 355–358

```
357 Возвращает ScriptStruct == TBaseStructure<FColor>::Get()
```

<a id="sym-891482"></a>

## FLinearColorMaskingFactory::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 363 · function

```
TSharedRef<IRemoteControlMaskingFactory> FLinearColorMaskingFactory::MakeInstance()
```

AST · строки 363–366

```
365 Возвращает MakeShared<FLinearColorMaskingFactory>()
```

<a id="sym-891483"></a>

## FLinearColorMaskingFactory::ApplyMaskedValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 368 · function

```
void FLinearColorMaskingFactory::ApplyMaskedValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation,bool bIsInteractive)
```

AST · строки 368–396

```
370 Если (FStructProperty* ToStructProp = CastField<FStructProperty>(InMaskingOperation->ObjectRef.Property.Get()))
372   Если (UObject* OwningObject = InMaskingOperation->ObjectRef.Object.Get())
374     Ветка препроцессора — #if WITH_EDITOR
375       Вызывает OwningObject->PreEditChange(ToStructProp)
378     Если (const FLinearColor* LinearColorProp = ToStructProp->ContainerPtrToValuePtr<FLinearColor>(OwningObject))
380       Объявляет — FLinearColor MaskedLinearColor;
382       Записывает в MaskedLinearColor.R значение InMaskingOperation->HasMask(ERCMask::MaskA) ? LinearColorProp->R : InMaskingOperation->PreMaskingCache.X
383       Записывает в MaskedLinearColor.G значение InMaskingOperation->HasMask(ERCMask::MaskB) ? LinearColorProp->G : InMaskingOperation->PreMaskingCache.Y
384       Записывает в MaskedLinearColor.B значение InMaskingOperation->HasMask(ERCMask::MaskC) ? LinearColorProp->B : InMaskingOperation->PreMaskingCache.Z
385       Записывает в MaskedLinearColor.A значение InMaskingOperation->HasMask(ERCMask::MaskD) ? LinearColorProp->A : InMaskingOperation->PreMaskingCache.W
387       Вызывает ToStructProp->SetValue_InContainer(OwningObject, &MaskedLinearColor)
390     Ветка препроцессора — #if WITH_EDITOR
391       Объявляет — FPropertyChangedEvent ChangeEvent(ToStructProp, bIsInteractive ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet);
392       Вызывает OwningObject->PostEditChangeProperty(ChangeEvent)
```

<a id="sym-891484"></a>

## FLinearColorMaskingFactory::CacheRawValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 398 · function

```
void FLinearColorMaskingFactory::CacheRawValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation)
```

AST · строки 398–413

```
400 Если (const FStructProperty* FromStructProp = CastField<FStructProperty>(InMaskingOperation->ObjectRef.Property.Get()))
402   Если (const UObject* OwningObject = InMaskingOperation->ObjectRef.Object.Get())
404     Если (const FLinearColor* LinearColorProp = FromStructProp->ContainerPtrToValuePtr<FLinearColor>(OwningObject))
406       Записывает в InMaskingOperation->PreMaskingCache.X значение LinearColorProp->R
407       Записывает в InMaskingOperation->PreMaskingCache.Y значение LinearColorProp->G
408       Записывает в InMaskingOperation->PreMaskingCache.Z значение LinearColorProp->B
409       Записывает в InMaskingOperation->PreMaskingCache.W значение LinearColorProp->A
```

<a id="sym-891485"></a>

## FLinearColorMaskingFactory::SupportsExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.cpp, строка 415 · function

```
bool FLinearColorMaskingFactory::SupportsExposedEntity(UScriptStruct * ScriptStruct) const
```

AST · строки 415–418

```
417 Возвращает ScriptStruct == TBaseStructure<FLinearColor>::Get()
```

<a id="sym-891486"></a>

## FVectorMaskingFactory::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 13 · prototype

```
TSharedRef<IRemoteControlMaskingFactory> FVectorMaskingFactory::MakeInstance()
```

[Разбор связанной реализации](symbols-0892.md#sym-891458)

<a id="sym-891487"></a>

## FVectorMaskingFactory::ApplyMaskedValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 16 · prototype

```
void FVectorMaskingFactory::ApplyMaskedValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation,bool bIsInteractive)
```

[Разбор связанной реализации](symbols-0892.md#sym-891459)

Комментарий исходника

```
~ Begin IRemoteControlMaskingFactory interface
```

<a id="sym-891488"></a>

## FVectorMaskingFactory::CacheRawValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 17 · prototype

```
void FVectorMaskingFactory::CacheRawValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation)
```

[Разбор связанной реализации](symbols-0892.md#sym-891460)

<a id="sym-891489"></a>

## FVectorMaskingFactory::SupportsExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 18 · prototype

```
bool FVectorMaskingFactory::SupportsExposedEntity(UScriptStruct * ScriptStruct) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891461)

<a id="sym-891490"></a>

## FVectorMaskingFactory::FVectorMaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 22 · prototype

```
FVectorMaskingFactory::FVectorMaskingFactory()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891491"></a>

## FVectorMaskingFactory::FVectorMaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 23 · prototype

```
FVectorMaskingFactory::FVectorMaskingFactory(const FVectorMaskingFactory &)
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891492"></a>

## FVectorMaskingFactory::FVectorMaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 24 · prototype

```
FVectorMaskingFactory::FVectorMaskingFactory(FVectorMaskingFactory &&)
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891493"></a>

## FVector4MaskingFactory::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 33 · prototype

```
TSharedRef<IRemoteControlMaskingFactory> FVector4MaskingFactory::MakeInstance()
```

[Разбор связанной реализации](symbols-0892.md#sym-891462)

<a id="sym-891494"></a>

## FVector4MaskingFactory::ApplyMaskedValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 36 · prototype

```
void FVector4MaskingFactory::ApplyMaskedValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation,bool bIsInteractive)
```

[Разбор связанной реализации](symbols-0892.md#sym-891463)

Комментарий исходника

```
~ Begin IRemoteControlMaskingFactory interface
```

<a id="sym-891495"></a>

## FVector4MaskingFactory::CacheRawValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 37 · prototype

```
void FVector4MaskingFactory::CacheRawValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation)
```

[Разбор связанной реализации](symbols-0892.md#sym-891464)

<a id="sym-891496"></a>

## FVector4MaskingFactory::SupportsExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 38 · prototype

```
bool FVector4MaskingFactory::SupportsExposedEntity(UScriptStruct * ScriptStruct) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891465)

<a id="sym-891497"></a>

## FVector4MaskingFactory::FVector4MaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 42 · prototype

```
FVector4MaskingFactory::FVector4MaskingFactory()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891498"></a>

## FVector4MaskingFactory::FVector4MaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 43 · prototype

```
FVector4MaskingFactory::FVector4MaskingFactory(const FVector4MaskingFactory &)
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891499"></a>

## FVector4MaskingFactory::FVector4MaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 44 · prototype

```
FVector4MaskingFactory::FVector4MaskingFactory(FVector4MaskingFactory &&)
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891500"></a>

## FIntVectorMaskingFactory::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 53 · prototype

```
TSharedRef<IRemoteControlMaskingFactory> FIntVectorMaskingFactory::MakeInstance()
```

[Разбор связанной реализации](symbols-0892.md#sym-891466)

<a id="sym-891501"></a>

## FIntVectorMaskingFactory::ApplyMaskedValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 56 · prototype

```
void FIntVectorMaskingFactory::ApplyMaskedValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation,bool bIsInteractive)
```

[Разбор связанной реализации](symbols-0892.md#sym-891467)

Комментарий исходника

```
~ Begin IRemoteControlMaskingFactory interface
```

<a id="sym-891502"></a>

## FIntVectorMaskingFactory::CacheRawValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 57 · prototype

```
void FIntVectorMaskingFactory::CacheRawValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation)
```

[Разбор связанной реализации](symbols-0892.md#sym-891468)

<a id="sym-891503"></a>

## FIntVectorMaskingFactory::SupportsExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 58 · prototype

```
bool FIntVectorMaskingFactory::SupportsExposedEntity(UScriptStruct * ScriptStruct) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891469)

<a id="sym-891504"></a>

## FIntVectorMaskingFactory::FIntVectorMaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 62 · prototype

```
FIntVectorMaskingFactory::FIntVectorMaskingFactory()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891505"></a>

## FIntVectorMaskingFactory::FIntVectorMaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 63 · prototype

```
FIntVectorMaskingFactory::FIntVectorMaskingFactory(const FIntVectorMaskingFactory &)
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891506"></a>

## FIntVectorMaskingFactory::FIntVectorMaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 64 · prototype

```
FIntVectorMaskingFactory::FIntVectorMaskingFactory(FIntVectorMaskingFactory &&)
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891507"></a>

## FIntVector4MaskingFactory::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 73 · prototype

```
TSharedRef<IRemoteControlMaskingFactory> FIntVector4MaskingFactory::MakeInstance()
```

[Разбор связанной реализации](symbols-0892.md#sym-891470)

<a id="sym-891508"></a>

## FIntVector4MaskingFactory::ApplyMaskedValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 76 · prototype

```
void FIntVector4MaskingFactory::ApplyMaskedValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation,bool bIsInteractive)
```

[Разбор связанной реализации](symbols-0892.md#sym-891471)

Комментарий исходника

```
~ Begin IRemoteControlMaskingFactory interface
```

<a id="sym-891509"></a>

## FIntVector4MaskingFactory::CacheRawValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 77 · prototype

```
void FIntVector4MaskingFactory::CacheRawValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation)
```

[Разбор связанной реализации](symbols-0892.md#sym-891472)

<a id="sym-891510"></a>

## FIntVector4MaskingFactory::SupportsExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 78 · prototype

```
bool FIntVector4MaskingFactory::SupportsExposedEntity(UScriptStruct * ScriptStruct) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891473)

<a id="sym-891511"></a>

## FIntVector4MaskingFactory::FIntVector4MaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 82 · prototype

```
FIntVector4MaskingFactory::FIntVector4MaskingFactory()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891512"></a>

## FIntVector4MaskingFactory::FIntVector4MaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 83 · prototype

```
FIntVector4MaskingFactory::FIntVector4MaskingFactory(const FIntVector4MaskingFactory &)
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891513"></a>

## FIntVector4MaskingFactory::FIntVector4MaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 84 · prototype

```
FIntVector4MaskingFactory::FIntVector4MaskingFactory(FIntVector4MaskingFactory &&)
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891514"></a>

## FRotatorMaskingFactory::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 93 · prototype

```
TSharedRef<IRemoteControlMaskingFactory> FRotatorMaskingFactory::MakeInstance()
```

[Разбор связанной реализации](symbols-0892.md#sym-891474)

<a id="sym-891515"></a>

## FRotatorMaskingFactory::ApplyMaskedValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 96 · prototype

```
void FRotatorMaskingFactory::ApplyMaskedValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation,bool bIsInteractive)
```

[Разбор связанной реализации](symbols-0892.md#sym-891475)

Комментарий исходника

```
~ Begin IRemoteControlMaskingFactory interface
```

<a id="sym-891516"></a>

## FRotatorMaskingFactory::CacheRawValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 97 · prototype

```
void FRotatorMaskingFactory::CacheRawValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation)
```

[Разбор связанной реализации](symbols-0892.md#sym-891476)

<a id="sym-891517"></a>

## FRotatorMaskingFactory::SupportsExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 98 · prototype

```
bool FRotatorMaskingFactory::SupportsExposedEntity(UScriptStruct * ScriptStruct) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891477)

<a id="sym-891518"></a>

## FRotatorMaskingFactory::FRotatorMaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 102 · prototype

```
FRotatorMaskingFactory::FRotatorMaskingFactory()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891519"></a>

## FRotatorMaskingFactory::FRotatorMaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 103 · prototype

```
FRotatorMaskingFactory::FRotatorMaskingFactory(const FRotatorMaskingFactory &)
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891520"></a>

## FRotatorMaskingFactory::FRotatorMaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 104 · prototype

```
FRotatorMaskingFactory::FRotatorMaskingFactory(FRotatorMaskingFactory &&)
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891521"></a>

## FColorMaskingFactory::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 113 · prototype

```
TSharedRef<IRemoteControlMaskingFactory> FColorMaskingFactory::MakeInstance()
```

[Разбор связанной реализации](symbols-0892.md#sym-891478)

<a id="sym-891522"></a>

## FColorMaskingFactory::ApplyMaskedValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 116 · prototype

```
void FColorMaskingFactory::ApplyMaskedValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation,bool bIsInteractive)
```

[Разбор связанной реализации](symbols-0892.md#sym-891479)

Комментарий исходника

```
~ Begin IRemoteControlMaskingFactory interface
```

<a id="sym-891523"></a>

## FColorMaskingFactory::CacheRawValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 117 · prototype

```
void FColorMaskingFactory::CacheRawValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation)
```

[Разбор связанной реализации](symbols-0892.md#sym-891480)

<a id="sym-891524"></a>

## FColorMaskingFactory::SupportsExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 118 · prototype

```
bool FColorMaskingFactory::SupportsExposedEntity(UScriptStruct * ScriptStruct) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891481)

<a id="sym-891525"></a>

## FColorMaskingFactory::FColorMaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 122 · prototype

```
FColorMaskingFactory::FColorMaskingFactory()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891526"></a>

## FColorMaskingFactory::FColorMaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 123 · prototype

```
FColorMaskingFactory::FColorMaskingFactory(const FColorMaskingFactory &)
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891527"></a>

## FColorMaskingFactory::FColorMaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 124 · prototype

```
FColorMaskingFactory::FColorMaskingFactory(FColorMaskingFactory &&)
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891528"></a>

## FLinearColorMaskingFactory::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 133 · prototype

```
TSharedRef<IRemoteControlMaskingFactory> FLinearColorMaskingFactory::MakeInstance()
```

[Разбор связанной реализации](symbols-0892.md#sym-891482)

<a id="sym-891529"></a>

## FLinearColorMaskingFactory::ApplyMaskedValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 136 · prototype

```
void FLinearColorMaskingFactory::ApplyMaskedValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation,bool bIsInteractive)
```

[Разбор связанной реализации](symbols-0892.md#sym-891483)

Комментарий исходника

```
~ Begin IRemoteControlMaskingFactory interface
```

<a id="sym-891530"></a>

## FLinearColorMaskingFactory::CacheRawValues

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 137 · prototype

```
void FLinearColorMaskingFactory::CacheRawValues(const TSharedRef<FRCMaskingOperation> & InMaskingOperation)
```

[Разбор связанной реализации](symbols-0892.md#sym-891484)

<a id="sym-891531"></a>

## FLinearColorMaskingFactory::SupportsExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 138 · prototype

```
bool FLinearColorMaskingFactory::SupportsExposedEntity(UScriptStruct * ScriptStruct) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891485)

<a id="sym-891532"></a>

## FLinearColorMaskingFactory::FLinearColorMaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 142 · prototype

```
FLinearColorMaskingFactory::FLinearColorMaskingFactory()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891533"></a>

## FLinearColorMaskingFactory::FLinearColorMaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 143 · prototype

```
FLinearColorMaskingFactory::FLinearColorMaskingFactory(const FLinearColorMaskingFactory &)
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891534"></a>

## FLinearColorMaskingFactory::FLinearColorMaskingFactory

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/Factories/RemoteControlMaskingFactories.h, строка 144 · prototype

```
FLinearColorMaskingFactory::FLinearColorMaskingFactory(FLinearColorMaskingFactory &&)
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891535"></a>

## FBasePropertyIdHandler::IsPropertySupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/BasePropertyIdHandler.cpp, строка 5 · function

```
bool FBasePropertyIdHandler::IsPropertySupported(const FProperty * InProperty) const
```

AST · строки 5–15

```
7 Если (InProperty)
9   Объявляет — const FProperty* Property = GetPropertyInsideContainer(InProperty);
10   Возвращает !(Property->GetClass()->IsChildOf(FStructProperty::StaticClass()) || Property->GetClass()->IsChildOf(FObjectProperty::StaticClass()) || Property->GetClass()->IsChildOf(FEnumProperty::StaticClass()) )
14 Возвращает false
```

<a id="sym-891536"></a>

## FBasePropertyIdHandler::GetPropertyType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/BasePropertyIdHandler.cpp, строка 17 · function

```
EPropertyBagPropertyType FBasePropertyIdHandler::GetPropertyType(const FProperty * InProperty) const
```

AST · строки 17–73

```
19 Объявляет — EPropertyBagPropertyType PropertyType = EPropertyBagPropertyType::None;
20 Если (InProperty)
22   Объявляет — const FProperty* Property = GetPropertyInsideContainer(InProperty);
23   Объявляет — const FName PropertyName = Property->GetClass()->GetFName();
24   Если (PropertyName == NAME_BoolProperty)
26     Записывает в PropertyType значение EPropertyBagPropertyType::Bool
28   Иначе
28     Если (PropertyName == NAME_ByteProperty)
30       Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(InProperty))
32         Если (ByteProperty->Enum)
34           Записывает в PropertyType значение EPropertyBagPropertyType::Enum
36         Иначе
38           Записывает в PropertyType значение EPropertyBagPropertyType::Byte
42     Иначе
42       Если (PropertyName == NAME_Int32Property)
44         Записывает в PropertyType значение EPropertyBagPropertyType::Int32
46       Иначе
46         Если (PropertyName == NAME_Int64Property)
48           Записывает в PropertyType значение EPropertyBagPropertyType::Int64
51         Иначе
51           Если (PropertyName == NAME_FloatProperty)
53             Записывает в PropertyType значение EPropertyBagPropertyType::Double
55           Иначе
55             Если (PropertyName == NAME_DoubleProperty)
57               Записывает в PropertyType значение EPropertyBagPropertyType::Double
59             Иначе
59               Если (PropertyName == NAME_NameProperty)
61                 Записывает в PropertyType значение EPropertyBagPropertyType::Name
63               Иначе
63                 Если (PropertyName == NAME_StrProperty)
65                   Записывает в PropertyType значение EPropertyBagPropertyType::String
67                 Иначе
67                   Если (PropertyName == NAME_TextProperty)
69                     Записывает в PropertyType значение EPropertyBagPropertyType::Text
72 Возвращает PropertyType
```

<a id="sym-891537"></a>

## FBasePropertyIdHandler::GetPropertySuperTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/BasePropertyIdHandler.cpp, строка 75 · function

```
FName FBasePropertyIdHandler::GetPropertySuperTypeName(const FProperty * InProperty) const
```

Возвращает результат GetPropertySubTypeName с аргументами InProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает GetPropertySubTypeName(InProperty)
```

<a id="sym-891538"></a>

## FBasePropertyIdHandler::GetPropertySubTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/BasePropertyIdHandler.cpp, строка 80 · function

```
FName FBasePropertyIdHandler::GetPropertySubTypeName(const FProperty * InProperty) const
```

AST · строки 80–101

```
82 Если (InProperty)
84   Объявляет — const FProperty* Property = GetPropertyInsideContainer(InProperty);
85   Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
87     Если (ByteProperty->Enum)
89       Возвращает ByteProperty->Enum->GetFName()
92   Объявляет — const FName& ClassName = Property->GetClass()->GetFName();
93   Если (ClassName == NAME_FloatProperty)
95     Возвращает NAME_DoubleProperty
98   Возвращает ClassName
100 Возвращает NAME_None
```

<a id="sym-891539"></a>

## FBasePropertyIdHandler::GetPropertyTypeObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/BasePropertyIdHandler.cpp, строка 103 · function

```
UObject * FBasePropertyIdHandler::GetPropertyTypeObject(const FProperty * InProperty) const
```

AST · строки 103–117

```
105 Если (InProperty)
107   Объявляет — const FProperty* Property = GetPropertyInsideContainer(InProperty);
108   Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
110     Если (ByteProperty->Enum)
112       Возвращает ByteProperty->Enum
116 Возвращает nullptr
```

<a id="sym-891540"></a>

## FBasePropertyIdHandler::IsPropertySupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/BasePropertyIdHandler.h, строка 11 · prototype

```
bool FBasePropertyIdHandler::IsPropertySupported(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891535)

Комментарий исходника

```
~ Begin IPropertyIdHandler
```

<a id="sym-891541"></a>

## FBasePropertyIdHandler::GetPropertyType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/BasePropertyIdHandler.h, строка 12 · prototype

```
EPropertyBagPropertyType FBasePropertyIdHandler::GetPropertyType(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891536)

<a id="sym-891542"></a>

## FBasePropertyIdHandler::GetPropertySuperTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/BasePropertyIdHandler.h, строка 13 · prototype

```
FName FBasePropertyIdHandler::GetPropertySuperTypeName(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891537)

<a id="sym-891543"></a>

## FBasePropertyIdHandler::GetPropertySubTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/BasePropertyIdHandler.h, строка 14 · prototype

```
FName FBasePropertyIdHandler::GetPropertySubTypeName(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891538)

<a id="sym-891544"></a>

## FBasePropertyIdHandler::GetPropertyTypeObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/BasePropertyIdHandler.h, строка 15 · prototype

```
UObject * FBasePropertyIdHandler::GetPropertyTypeObject(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891539)

<a id="sym-891545"></a>

## FEnumPropertyIdHandler::IsPropertySupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/EnumPropertyIdHandler.cpp, строка 5 · function

```
bool FEnumPropertyIdHandler::IsPropertySupported(const FProperty * InProperty) const
```

AST · строки 5–13

```
7 Если (InProperty)
9   Объявляет — const FProperty* Property = GetPropertyInsideContainer(InProperty);
10   Возвращает Property->GetClass()->IsChildOf(FEnumProperty::StaticClass())
12 Возвращает false
```

<a id="sym-891546"></a>

## FEnumPropertyIdHandler::GetPropertyType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/EnumPropertyIdHandler.cpp, строка 15 · function

```
EPropertyBagPropertyType FEnumPropertyIdHandler::GetPropertyType(const FProperty * InProperty) const
```

AST · строки 15–18

```
17 Возвращает EPropertyBagPropertyType::Enum
```

<a id="sym-891547"></a>

## FEnumPropertyIdHandler::GetPropertySuperTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/EnumPropertyIdHandler.cpp, строка 20 · function

```
FName FEnumPropertyIdHandler::GetPropertySuperTypeName(const FProperty * InProperty) const
```

AST · строки 20–23

```
22 Возвращает NAME_EnumProperty
```

<a id="sym-891548"></a>

## FEnumPropertyIdHandler::GetPropertySubTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/EnumPropertyIdHandler.cpp, строка 25 · function

```
FName FEnumPropertyIdHandler::GetPropertySubTypeName(const FProperty * InProperty) const
```

AST · строки 25–36

```
27 Если (InProperty)
29   Объявляет — const FProperty* Property = GetPropertyInsideContainer(InProperty);
30   Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
32     Возвращает EnumProperty->GetEnum()->GetFName()
35 Возвращает NAME_None
```

<a id="sym-891549"></a>

## FEnumPropertyIdHandler::GetPropertyTypeObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/EnumPropertyIdHandler.cpp, строка 38 · function

```
UObject * FEnumPropertyIdHandler::GetPropertyTypeObject(const FProperty * InProperty) const
```

AST · строки 38–49

```
40 Если (InProperty)
42   Объявляет — const FProperty* Property = GetPropertyInsideContainer(InProperty);
43   Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
45     Возвращает EnumProperty->GetEnum()
48 Возвращает nullptr
```

<a id="sym-891550"></a>

## FEnumPropertyIdHandler::IsPropertySupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/EnumPropertyIdHandler.h, строка 11 · prototype

```
bool FEnumPropertyIdHandler::IsPropertySupported(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891545)

Комментарий исходника

```
~ Begin IPropertyIdHandler
```

<a id="sym-891551"></a>

## FEnumPropertyIdHandler::GetPropertyType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/EnumPropertyIdHandler.h, строка 12 · prototype

```
EPropertyBagPropertyType FEnumPropertyIdHandler::GetPropertyType(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891546)

<a id="sym-891552"></a>

## FEnumPropertyIdHandler::GetPropertySuperTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/EnumPropertyIdHandler.h, строка 13 · prototype

```
FName FEnumPropertyIdHandler::GetPropertySuperTypeName(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891547)

<a id="sym-891553"></a>

## FEnumPropertyIdHandler::GetPropertySubTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/EnumPropertyIdHandler.h, строка 14 · prototype

```
FName FEnumPropertyIdHandler::GetPropertySubTypeName(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891548)

<a id="sym-891554"></a>

## FEnumPropertyIdHandler::GetPropertyTypeObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/EnumPropertyIdHandler.h, строка 15 · prototype

```
UObject * FEnumPropertyIdHandler::GetPropertyTypeObject(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891549)

<a id="sym-891555"></a>

## FObjectPropertyIdHandler::IsPropertySupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/ObjectPropertyIdHandler.cpp, строка 10 · function

```
bool FObjectPropertyIdHandler::IsPropertySupported(const FProperty * InProperty) const
```

AST · строки 10–18

```
12 Если (InProperty)
14   Объявляет — const FProperty* Property = GetPropertyInsideContainer(InProperty);
15   Возвращает Property->GetClass()->IsChildOf(FObjectProperty::StaticClass())
17 Возвращает false
```

<a id="sym-891556"></a>

## FObjectPropertyIdHandler::GetPropertyType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/ObjectPropertyIdHandler.cpp, строка 20 · function

```
EPropertyBagPropertyType FObjectPropertyIdHandler::GetPropertyType(const FProperty * InProperty) const
```

AST · строки 20–23

```
22 Возвращает EPropertyBagPropertyType::Object
```

<a id="sym-891557"></a>

## FObjectPropertyIdHandler::GetPropertySuperTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/ObjectPropertyIdHandler.cpp, строка 25 · function

```
FName FObjectPropertyIdHandler::GetPropertySuperTypeName(const FProperty * InProperty) const
```

AST · строки 25–28

```
27 Возвращает NAME_ObjectProperty
```

<a id="sym-891558"></a>

## FObjectPropertyIdHandler::GetPropertySubTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/ObjectPropertyIdHandler.cpp, строка 30 · function

```
FName FObjectPropertyIdHandler::GetPropertySubTypeName(const FProperty * InProperty) const
```

AST · строки 30–44

```
32 Если (InProperty)
34   Объявляет — const FProperty* Property = GetPropertyInsideContainer(InProperty);
35   Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
37     Если (ObjectProperty->PropertyClass)
39       Возвращает ObjectProperty->PropertyClass->GetFName()
43 Возвращает NAME_None
```

<a id="sym-891559"></a>

## FObjectPropertyIdHandler::GetPropertyTypeObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/ObjectPropertyIdHandler.cpp, строка 46 · function

```
UObject * FObjectPropertyIdHandler::GetPropertyTypeObject(const FProperty * InProperty) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 46–49

```
48 Возвращает nullptr
```

<a id="sym-891560"></a>

## FObjectPropertyIdHandler::IsPropertySupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/ObjectPropertyIdHandler.h, строка 11 · prototype

```
bool FObjectPropertyIdHandler::IsPropertySupported(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891555)

Комментарий исходника

```
~ Begin IPropertyIdHandler
```

<a id="sym-891561"></a>

## FObjectPropertyIdHandler::GetPropertyType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/ObjectPropertyIdHandler.h, строка 12 · prototype

```
EPropertyBagPropertyType FObjectPropertyIdHandler::GetPropertyType(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891556)

<a id="sym-891562"></a>

## FObjectPropertyIdHandler::GetPropertySuperTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/ObjectPropertyIdHandler.h, строка 13 · prototype

```
FName FObjectPropertyIdHandler::GetPropertySuperTypeName(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891557)

<a id="sym-891563"></a>

## FObjectPropertyIdHandler::GetPropertySubTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/ObjectPropertyIdHandler.h, строка 14 · prototype

```
FName FObjectPropertyIdHandler::GetPropertySubTypeName(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891558)

<a id="sym-891564"></a>

## FObjectPropertyIdHandler::GetPropertyTypeObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/ObjectPropertyIdHandler.h, строка 15 · prototype

```
UObject * FObjectPropertyIdHandler::GetPropertyTypeObject(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891559)

<a id="sym-891565"></a>

## FStructPropertyIdHandler::IsPropertySupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/StructPropertyIdHandler.cpp, строка 5 · function

```
bool FStructPropertyIdHandler::IsPropertySupported(const FProperty * InProperty) const
```

AST · строки 5–13

```
7 Если (InProperty)
9   Объявляет — const FProperty* Property = GetPropertyInsideContainer(InProperty);
10   Возвращает Property->GetClass()->IsChildOf(FStructProperty::StaticClass())
12 Возвращает false
```

<a id="sym-891566"></a>

## FStructPropertyIdHandler::GetPropertyType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/StructPropertyIdHandler.cpp, строка 15 · function

```
EPropertyBagPropertyType FStructPropertyIdHandler::GetPropertyType(const FProperty * InProperty) const
```

AST · строки 15–18

```
17 Возвращает EPropertyBagPropertyType::Struct
```

<a id="sym-891567"></a>

## FStructPropertyIdHandler::GetPropertySuperTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/StructPropertyIdHandler.cpp, строка 20 · function

```
FName FStructPropertyIdHandler::GetPropertySuperTypeName(const FProperty * InProperty) const
```

AST · строки 20–23

```
22 Возвращает NAME_StructProperty
```

<a id="sym-891568"></a>

## FStructPropertyIdHandler::GetPropertySubTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/StructPropertyIdHandler.cpp, строка 25 · function

```
FName FStructPropertyIdHandler::GetPropertySubTypeName(const FProperty * InProperty) const
```

AST · строки 25–44

```
27 Если (InProperty)
29   Объявляет — const FProperty* Property = GetPropertyInsideContainer(InProperty);
30   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
32     Если (StructProperty->Struct)
34       Объявляет — const FName& StructName = StructProperty->Struct->GetFName();
35       Если (StructName == NAME_Color)
37         Возвращает NAME_LinearColor
39       Возвращает StructName
43 Возвращает NAME_None
```

<a id="sym-891569"></a>

## FStructPropertyIdHandler::GetPropertyTypeObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/StructPropertyIdHandler.cpp, строка 46 · function

```
UObject * FStructPropertyIdHandler::GetPropertyTypeObject(const FProperty * InProperty) const
```

AST · строки 46–61

```
48 Если (InProperty)
50   Объявляет — const FProperty* Property = GetPropertyInsideContainer(InProperty);
51   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
53     Если (StructProperty->Struct->GetFName() == NAME_Color)
55       Возвращает TBaseStructure<FLinearColor>::Get()
57     Возвращает StructProperty->Struct
60 Возвращает nullptr
```

<a id="sym-891570"></a>

## FStructPropertyIdHandler::IsPropertySupported

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/StructPropertyIdHandler.h, строка 11 · prototype

```
bool FStructPropertyIdHandler::IsPropertySupported(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891565)

Комментарий исходника

```
~ Begin IPropertyIdHandler
```

<a id="sym-891571"></a>

## FStructPropertyIdHandler::GetPropertyType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/StructPropertyIdHandler.h, строка 12 · prototype

```
EPropertyBagPropertyType FStructPropertyIdHandler::GetPropertyType(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891566)

<a id="sym-891572"></a>

## FStructPropertyIdHandler::GetPropertySuperTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/StructPropertyIdHandler.h, строка 13 · prototype

```
FName FStructPropertyIdHandler::GetPropertySuperTypeName(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891567)

<a id="sym-891573"></a>

## FStructPropertyIdHandler::GetPropertySubTypeName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/StructPropertyIdHandler.h, строка 14 · prototype

```
FName FStructPropertyIdHandler::GetPropertySubTypeName(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891568)

<a id="sym-891574"></a>

## FStructPropertyIdHandler::GetPropertyTypeObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/PropertyIdHandler/StructPropertyIdHandler.h, строка 15 · prototype

```
UObject * FStructPropertyIdHandler::GetPropertyTypeObject(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891569)

<a id="sym-891575"></a>

## UE::RemoteControl::Private::ResolveObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCSignature.cpp, строка 12 · function

```
TArray<UObject * > UE::RemoteControl::Private::ResolveObjects(TConstArrayView<TWeakObjectPtr<UObject>> InObjects)
```

AST · строки 12–24

```
14 Объявляет — TArray<UObject*> ResolvedObjects;
15 Вызывает ResolvedObjects.Reserve(InObjects.Num())
16 Перебор — for (const TWeakObjectPtr<UObject>& ObjectWeak : InObjects)
18   Если (UObject* Object = ObjectWeak.Get())
20     Вызывает ResolvedObjects.Add(Object)
23 Возвращает ResolvedObjects
```

<a id="sym-891576"></a>

## UE::RemoteControl::Private::FindContext

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCSignature.cpp, строка 26 · function

```
UObject * UE::RemoteControl::Private::FindContext(const FRCSignatureField & InField,UObject * InOuterObject,UClass * InSupportedClass)
```

AST · строки 26–57

```
28 Объявляет — UObject* Context;
30 Если (InField.ObjectRelativePath.IsEmpty())
32   Записывает в Context значение InOuterObject
34 Иначе
36   Объявляет — UClass* FindClass = InSupportedClass ? InSupportedClass : UObject::StaticClass();
37   Записывает в Context значение StaticFindObject(FindClass, InOuterObject, *InField.ObjectRelativePath)
40   Если (!Context && InSupportedClass)
42     Вызывает ForEachObjectWithOuterBreakable(InOuterObject, [&Context, InSupportedClass](UObject* InSubobject)->bool { UClass* SubobjectClass = InSubobject->GetClass(); if (SubobjectClass && SubobjectClass->IsChildOf(InSupportedClass)) { Context = InSubobject; return false; } return true; } , EGetObjectsFlags::IncludeNestedObjects)
56 Возвращает Context
```

<a id="sym-891577"></a>

## UE::RemoteControl::Private::FindContext::__anon45d5320d0102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCSignature.cpp, строка 43 · function

```
bool UE::RemoteControl::Private::FindContext::__anon45d5320d0102(UObject* InSubobject)
```

Лямбда AST · строки 43–51

```
42 Захват лямбды — [&Context, InSupportedClass]
44 Объявляет — UClass* SubobjectClass = InSubobject->GetClass();
45 Если (SubobjectClass && SubobjectClass->IsChildOf(InSupportedClass))
47   Записывает в Context значение InSubobject
48   Возвращает false
50 Возвращает true
```

<a id="sym-891578"></a>

## FRCSignatureField::CreateField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCSignature.cpp, строка 60 · function

```
FRCSignatureField FRCSignatureField::CreateField(const FRCFieldPathInfo & InFieldPathInfo,const UObject * InOwnerObject,const FProperty * InProperty)
```

AST · строки 60–92

```
62 Объявляет — const UClass* SupportedClass = nullptr;
63 Если (InProperty)
65   Записывает в SupportedClass значение InProperty->GetOwnerClass()
68 Если (!SupportedClass && InFieldPathInfo.GetSegmentCount() > 0 && InFieldPathInfo.GetFieldSegment(0).IsResolved())
70   Записывает в SupportedClass значение InFieldPathInfo.GetFieldSegment(0).ResolvedData.Field->GetOwnerClass()
73 Объявляет — FRCSignatureField Field;
74 Записывает в Field.bEnabled значение true
75 Записывает в Field.FieldPath значение InFieldPathInfo
76 Записывает в Field.SupportedClass значение SupportedClass
78 Если (InProperty)
80   Записывает в Field.PropertyDesc значение FPropertyBagPropertyDesc(InProperty->GetFName(), InProperty)
83 Если (InOwnerObject)
85   Если (AActor* ActorOwner = InOwnerObject->GetTypedOuter<AActor>())
87     Записывает в Field.ObjectRelativePath значение InOwnerObject->GetPathName(ActorOwner)
91 Возвращает Field
```

<a id="sym-891579"></a>

## FRCSignatureField::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCSignature.cpp, строка 94 · function

```
void FRCSignatureField::PostLoad()
```

AST · строки 94–100

```
96 Перебор — for (FRCSignatureActionInstance& Action : Actions)
98   Вызывает Action.PostLoad(*this)
```

<a id="sym-891580"></a>

## FRCSignature::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCSignature.cpp, строка 102 · function

```
void FRCSignature::PostLoad()
```

AST · строки 102–108

```
104 Перебор — for (FRCSignatureField& Field : Fields)
106   Вызывает Field.PostLoad()
```

<a id="sym-891581"></a>

## FRCSignature::AddFields

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCSignature.cpp, строка 110 · function

```
int32 FRCSignature::AddFields(TConstArrayView<FRCSignatureField> InFields)
```

AST · строки 110–121

```
112 Объявляет — const int32 PreviousNum = Fields.Num();
113 Вызывает Fields.Reserve(PreviousNum + InFields.Num())
115 Перебор — for (const FRCSignatureField& Field : InFields)
117   Вызывает Fields.AddUnique(Field)
120 Возвращает Fields.Num() - PreviousNum
```

<a id="sym-891582"></a>

## FRCSignature::ApplySignature

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCSignature.cpp, строка 123 · function

```
int32 FRCSignature::ApplySignature(URemoteControlPreset * InPreset,TConstArrayView<TWeakObjectPtr<UObject>> InObjects) const
```

AST · строки 123–192

```
125 Если (!InPreset || InObjects.IsEmpty())
127   Возвращает 0
130 Объявляет — TArray<UObject*> ResolvedObjects = UE::RemoteControl::Private::ResolveObjects(InObjects);
131 Если (ResolvedObjects.IsEmpty())
133   Возвращает false
136 Объявляет — int32 AffectedCount = 0;
138 Объявляет — FRemoteControlPresetExposeArgs ExposeArgs;
140 Перебор — for (const FRCSignatureField& Field : Fields)
142   Если (!Field.bEnabled)
144     Переходит к следующей итерации — continue;
148   Объявляет — UClass* SupportedClass = Field.SupportedClass.ResolveClass();
151   Объявляет — FRCFieldPathInfo Path = Field.FieldPath;
153   Перебор — for (UObject* Object : ResolvedObjects)
155     Объявляет — UObject* Context = UE::RemoteControl::Private::FindContext(Field, Object, SupportedClass);
158     Если (!Context || !Path.Resolve(Context))
160       Переходит к следующей итерации — continue;
164     Объявляет — FRCSignatureActionContext ActionContext;
165     Записывает в ActionContext.Preset значение InPreset
166     Записывает в ActionContext.Object значение Object
167     Записывает в ActionContext.Property значение InPreset->FindExposedProperty(Context, Field.FieldPath)
170     Если (!ActionContext.Property.IsValid())
172       Записывает в ActionContext.Property значение InPreset->ExposeProperty(Context, Field.FieldPath, ExposeArgs).Pin()
175     Если (!ActionContext.Property.IsValid())
177       Переходит к следующей итерации — continue;
181     Операция — ++AffectedCount
184     Перебор — for (const FRCSignatureActionInstance& Action : Field.Actions)
186       Вызывает Action.Execute(ActionContext)
191 Возвращает AffectedCount
```

<a id="sym-891583"></a>

## FRCSignatureActionInstance::FRCSignatureActionInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCSignatureActionInstance.cpp, строка 7 · function

```
FRCSignatureActionInstance::FRCSignatureActionInstance(const UScriptStruct * InScriptStruct,const FRCSignatureField & InFieldOwner)
```

AST · строки 7–16

```
9 Вызывает ActionInstance.InitializeAsScriptStruct(InScriptStruct, /*StructMemory*/nullptr)
11 Если (FRCSignatureAction* Action = ActionInstance.GetMutablePtr())
13   Вызывает checkSlow(Action->IsSupported(InFieldOwner))
14   Вызывает Action->Initialize(InFieldOwner)
```

<a id="sym-891584"></a>

## FRCSignatureActionInstance::GetAction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCSignatureActionInstance.cpp, строка 18 · function

```
const FRCSignatureAction * FRCSignatureActionInstance::GetAction() const
```

Возвращает результат ActionInstance.GetPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает ActionInstance.GetPtr()
```

<a id="sym-891585"></a>

## FRCSignatureActionInstance::MakeStructOnScope

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCSignatureActionInstance.cpp, строка 23 · function

```
TSharedRef<FStructOnScope> FRCSignatureActionInstance::MakeStructOnScope()
```

AST · строки 23–26

```
25 Возвращает MakeShared<FStructOnScope>(ActionInstance.GetScriptStruct(), ActionInstance.GetMutableMemory())
```

<a id="sym-891586"></a>

## FRCSignatureActionInstance::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCSignatureActionInstance.cpp, строка 28 · function

```
void FRCSignatureActionInstance::PostLoad(const FRCSignatureField & InFieldOwner)
```

AST · строки 28–34

```
30 Если (FRCSignatureAction* Action = ActionInstance.GetMutablePtr())
32   Возвращает Action->Initialize(InFieldOwner)
```

<a id="sym-891587"></a>

## FRCSignatureActionInstance::Execute

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCSignatureActionInstance.cpp, строка 36 · function

```
bool FRCSignatureActionInstance::Execute(const FRCSignatureActionContext & InContext) const
```

AST · строки 36–43

```
38 Если (const FRCSignatureAction* Action = ActionInstance.GetPtr())
40   Возвращает Action->Execute(InContext)
42 Возвращает false
```

<a id="sym-891588"></a>

## FRCSignatureActionInstance::PostEditChange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCSignatureActionInstance.cpp, строка 46 · function

```
void FRCSignatureActionInstance::PostEditChange(const FPropertyChangedEvent & InPropertyChangedEvent,FEditPropertyChain * InPropertyThatChanged)
```

AST · строки 46–52

```
48 Если (FRCSignatureAction* Action = ActionInstance.GetMutablePtr())
50   Вызывает Action->PostEditChange(InPropertyChangedEvent, InPropertyThatChanged)
```

<a id="sym-891589"></a>

## URCSignatureRegistry::FindSignature

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCSignatureRegistry.cpp, строка 7 · function

```
const FRCSignature * URCSignatureRegistry::FindSignature(const FGuid & InSignatureId) const
```

Возвращает результат Signatures.FindByKey с аргументами InSignatureId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает Signatures.FindByKey(InSignatureId)
```

<a id="sym-891590"></a>

## URCSignatureRegistry::FindSignatureMutable

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCSignatureRegistry.cpp, строка 12 · function

```
FRCSignature * URCSignatureRegistry::FindSignatureMutable(const FGuid & InSignatureId)
```

Возвращает результат Signatures.FindByKey с аргументами InSignatureId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает Signatures.FindByKey(InSignatureId)
```

<a id="sym-891591"></a>

## URCSignatureRegistry::AddSignature

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCSignatureRegistry.cpp, строка 17 · function

```
FRCSignature & URCSignatureRegistry::AddSignature()
```

Границы Ctags · строки 17–23

```
19 Объявляет — FRCSignature& Signature = Signatures.AddDefaulted_GetRef();
20 Записывает в Signature.DisplayName значение LOCTEXT("NewSignatureDisplayName", "New Signature")
21 Записывает в Signature.Id значение FGuid::NewGuid()
22 Возвращает Signature
```

<a id="sym-891592"></a>

## URCSignatureRegistry::RemoveSignature

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCSignatureRegistry.cpp, строка 25 · function

```
int32 URCSignatureRegistry::RemoveSignature(const FGuid & InSignatureId)
```

AST · строки 25–31

```
27 Возвращает Signatures.RemoveAll([&InSignatureId](const FRCSignature& InSignature) { return InSignature.Id == InSignatureId; })
```

<a id="sym-891593"></a>

## URCSignatureRegistry::RemoveSignature::__anon31f00ca60102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCSignatureRegistry.cpp, строка 28 · function

```
URCSignatureRegistry::RemoveSignature::__anon31f00ca60102(const FRCSignature& InSignature)
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — [&InSignatureId]
29 Возвращает InSignature.Id == InSignatureId
```

<a id="sym-891594"></a>

## URCSignatureRegistry::EmptySignatures

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCSignatureRegistry.cpp, строка 33 · function

```
void URCSignatureRegistry::EmptySignatures()
```

Передаёт управление Signatures.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает Signatures.Empty()
```

<a id="sym-891595"></a>

## URCSignatureRegistry::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCSignatureRegistry.cpp, строка 38 · function

```
void URCSignatureRegistry::PostLoad()
```

AST · строки 38–46

```
40 Вызывает Super::PostLoad()
42 Перебор — for (FRCSignature& Signature : Signatures)
44   Вызывает Signature.PostLoad()
```

<a id="sym-891596"></a>

## URCVirtualPropertyBase::GetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 22 · function

```
const FProperty * URCVirtualPropertyBase::GetProperty() const
```

AST · строки 22–30

```
24 Если (const FPropertyBagPropertyDesc* PropertyBagPropertyDesc = GetBagPropertyDesc())
26   Возвращает PropertyBagPropertyDesc->CachedProperty
29 Возвращает nullptr
```

<a id="sym-891597"></a>

## URCVirtualPropertyBase::GetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 32 · function

```
FProperty * URCVirtualPropertyBase::GetProperty()
```

AST · строки 32–40

```
34 Если (const FPropertyBagPropertyDesc* PropertyBagPropertyDesc = GetBagPropertyDesc())
36   Возвращает const_cast<FProperty*>(PropertyBagPropertyDesc->CachedProperty)
39 Возвращает nullptr
```

<a id="sym-891598"></a>

## URCVirtualPropertyBase::GetContainerPtr

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 42 · function

```
const uint8 * URCVirtualPropertyBase::GetContainerPtr() const
```

AST · строки 42–50

```
44 Если (const FInstancedPropertyBag* InstancedPropertyBag = GetPropertyBagInstance())
46   Возвращает InstancedPropertyBag->GetValue().GetMemory()
49 Возвращает GetContainerPtr()
```

<a id="sym-891599"></a>

## URCVirtualPropertyBase::GetContainerPtr

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 52 · function

```
uint8 * URCVirtualPropertyBase::GetContainerPtr()
```

AST · строки 52–60

```
54 Если (const FInstancedPropertyBag* InstancedPropertyBag = GetPropertyBagInstance())
56   Возвращает const_cast<FInstancedPropertyBag*>(InstancedPropertyBag)->GetMutableValue().GetMemory()
59 Возвращает nullptr
```

<a id="sym-891600"></a>

## URCVirtualPropertyBase::GetValuePtr

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 62 · function

```
const uint8 * URCVirtualPropertyBase::GetValuePtr() const
```

AST · строки 62–73

```
64 Если (const uint8* ContainerPtr = GetContainerPtr())
66   Если (const FProperty* Property = GetProperty())
68     Возвращает Property->ContainerPtrToValuePtr<uint8>(ContainerPtr)
72 Возвращает nullptr
```

<a id="sym-891601"></a>

## URCVirtualPropertyBase::GetValuePtr

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 75 · function

```
uint8 * URCVirtualPropertyBase::GetValuePtr()
```

AST · строки 75–86

```
77 Если (uint8* ContainerPtr = GetContainerPtr())
79   Если (FProperty* Property = GetProperty())
81     Возвращает Property->ContainerPtrToValuePtr<uint8>(ContainerPtr)
85 Возвращает nullptr
```

<a id="sym-891602"></a>

## URCVirtualPropertyBase::GetBagPropertyDesc

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 88 · function

```
const FPropertyBagPropertyDesc * URCVirtualPropertyBase::GetBagPropertyDesc() const
```

AST · строки 88–96

```
90 Если (const FInstancedPropertyBag* InstancedPropertyBag = GetPropertyBagInstance())
92   Возвращает InstancedPropertyBag->FindPropertyDescByName(PropertyName)
95 Возвращает nullptr
```

<a id="sym-891603"></a>

## URCVirtualPropertyBase::GetPropertyBagInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 98 · function

```
const FInstancedPropertyBag * URCVirtualPropertyBase::GetPropertyBagInstance() const
```

AST · строки 98–103

```
101 Вызывает check(false)
102 Возвращает nullptr
```

<a id="sym-891604"></a>

## URCVirtualPropertyBase::GetValueType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 105 · function

```
EPropertyBagPropertyType URCVirtualPropertyBase::GetValueType() const
```

AST · строки 105–113

```
107 Если (const FPropertyBagPropertyDesc* PropertyBagPropertyDesc = GetBagPropertyDesc())
109   Возвращает PropertyBagPropertyDesc->ValueType
112 Возвращает EPropertyBagPropertyType::None
```

<a id="sym-891605"></a>

## URCVirtualPropertyBase::GetMetadataValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 115 · function

```
FString URCVirtualPropertyBase::GetMetadataValue(FName Key) const
```

AST · строки 115–119

```
117 Объявляет — const FString* MapString = Metadata.Find(Key);
118 Возвращает MapString ? *MapString : ""
```

<a id="sym-891606"></a>

## URCVirtualPropertyBase::SetMetadataValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 121 · function

```
void URCVirtualPropertyBase::SetMetadataValue(FName Key,FString Data)
```

AST · строки 121–124

```
123 Записывает в Metadata.FindOrAdd(Key) значение Data
```

<a id="sym-891607"></a>

## URCVirtualPropertyBase::RemoveMetadataValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 126 · function

```
void URCVirtualPropertyBase::RemoveMetadataValue(FName Key)
```

AST · строки 126–130

```
128 Объявляет — FString OutString;
129 Вызывает Metadata.RemoveAndCopyValue(Key, OutString)
```

<a id="sym-891608"></a>

## URCVirtualPropertyBase::GetValueTypeObjectWeakPtr

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 132 · function

```
const UObject * URCVirtualPropertyBase::GetValueTypeObjectWeakPtr() const
```

AST · строки 132–140

```
134 Если (const FPropertyBagPropertyDesc* PropertyBagPropertyDesc = GetBagPropertyDesc())
136   Возвращает PropertyBagPropertyDesc->ValueTypeObject
139 Возвращает nullptr
```

<a id="sym-891609"></a>

## URCVirtualPropertyBase::SerializeToBackend

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 142 · function

```
void URCVirtualPropertyBase::SerializeToBackend(IStructSerializerBackend & OutBackend)
```

AST · строки 142–147

```
144 Объявляет — FStructSerializerPolicies Policies;
145 Записывает в Policies.MapSerialization значение EStructSerializerMapPolicies::Array
146 Вызывает FStructSerializer::SerializeElement(GetContainerPtr(), GetProperty(), INDEX_NONE, OutBackend, Policies)
```

<a id="sym-891610"></a>

## URCVirtualPropertyBase::DeserializeFromBackend

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 149 · function

```
bool URCVirtualPropertyBase::DeserializeFromBackend(IStructDeserializerBackend & InBackend)
```

AST · строки 149–180

```
151 Объявляет — const UPropertyBag* TypeInfo = GetPropertyBagInstance()->GetPropertyBagStruct();
152 Объявляет — UPropertyBag* TypeInfoNonConst = const_cast<UPropertyBag*>(TypeInfo);
154 Объявляет — bool bSuccess = false;
155 Объявляет — FStructDeserializerPolicies Policies;
156 Объявляет — const FProperty* Property = GetProperty();
157 Если (Property->GetClass() == FStructProperty::StaticClass())
159   Записывает в Policies.PropertyFilter значение [&Property](const FProperty* CurrentProp, const FProperty* ParentProp) { return CurrentProp == Property || ParentProp == Property; }
163   Записывает в bSuccess значение FStructDeserializer::Deserialize(GetContainerPtr(), *TypeInfoNonConst, InBackend, Policies)
165 Иначе
167   Записывает в Policies.PropertyFilter значение [&Property](const FProperty* CurrentProp, const FProperty* ParentProp) { return CurrentProp == Property; }
171   Записывает в bSuccess значение FStructDeserializer::DeserializeElement(GetContainerPtr(), *TypeInfoNonConst, INDEX_NONE, InBackend, Policies)
174 Если (bSuccess)
176   Вызывает OnModifyPropertyValue()
179 Возвращает bSuccess
```

<a id="sym-891611"></a>

## URCVirtualPropertyBase::DeserializeFromBackend::__anon578e2d870102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 160 · function

```
URCVirtualPropertyBase::DeserializeFromBackend::__anon578e2d870102(const FProperty* CurrentProp, const FProperty* ParentProp)
```

Лямбда AST · строки 160–162

```
159 Захват лямбды — [&Property]
161 Возвращает CurrentProp == Property || ParentProp == Property
```

<a id="sym-891612"></a>

## URCVirtualPropertyBase::DeserializeFromBackend::__anon578e2d870202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 168 · function

```
URCVirtualPropertyBase::DeserializeFromBackend::__anon578e2d870202(const FProperty* CurrentProp, const FProperty* ParentProp)
```

Лямбда AST · строки 168–170

```
167 Захват лямбды — [&Property]
169 Возвращает CurrentProp == Property
```

<a id="sym-891613"></a>

## URCVirtualPropertyBase::IsNumericType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 182 · function

```
bool URCVirtualPropertyBase::IsNumericType() const
```

AST · строки 182–187

```
184 Объявляет — const FProperty* Property = GetProperty();
186 Возвращает Property && Property->IsA(FNumericProperty::StaticClass())
```

<a id="sym-891614"></a>

## URCVirtualPropertyBase::IsVectorType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 189 · function

```
bool URCVirtualPropertyBase::IsVectorType() const
```

AST · строки 189–198

```
191 Объявляет — const FProperty* Property = GetProperty();
192 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
194   Возвращает StructProperty->Struct == TBaseStructure<FVector>::Get()
197 Возвращает false
```

<a id="sym-891615"></a>

## URCVirtualPropertyBase::IsVector2DType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 200 · function

```
bool URCVirtualPropertyBase::IsVector2DType() const
```

AST · строки 200–209

```
202 Объявляет — const FProperty* Property = GetProperty();
203 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
205   Возвращает StructProperty->Struct == TBaseStructure<FVector2D>::Get()
208 Возвращает false
```

<a id="sym-891616"></a>

## URCVirtualPropertyBase::IsColorType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 211 · function

```
bool URCVirtualPropertyBase::IsColorType() const
```

AST · строки 211–220

```
213 Объявляет — const FProperty* Property = GetProperty();
214 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
216   Возвращает StructProperty->Struct == TBaseStructure<FColor>::Get()
219 Возвращает false
```

<a id="sym-891617"></a>

## URCVirtualPropertyBase::IsLinearColorType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 222 · function

```
bool URCVirtualPropertyBase::IsLinearColorType() const
```

AST · строки 222–231

```
224 Объявляет — const FProperty* Property = GetProperty();
225 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
227   Возвращает StructProperty->Struct == TBaseStructure<FLinearColor>::Get()
230 Возвращает false
```

<a id="sym-891618"></a>

## URCVirtualPropertyBase::IsRotatorType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 233 · function

```
bool URCVirtualPropertyBase::IsRotatorType() const
```

AST · строки 233–242

```
235 Объявляет — const FProperty* Property = GetProperty();
236 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
238   Возвращает StructProperty->Struct == TBaseStructure<FRotator>::Get()
241 Возвращает false
```

<a id="sym-891619"></a>

## URCVirtualPropertyBase::IsValueEqual

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 244 · function

```
bool URCVirtualPropertyBase::IsValueEqual(URCVirtualPropertyBase * InVirtualProperty) const
```

AST · строки 244–269

```
246 Объявляет — const FProperty* ThisProperty = GetProperty();
247 Объявляет — const uint8* ThisContainerPtr = GetContainerPtr();
248 Если (ThisProperty == nullptr || ThisContainerPtr == nullptr)
250   Возвращает false
253 Объявляет — const FProperty* CompareProperty = InVirtualProperty->GetProperty();
253 Операция — ;
254 Объявляет — const uint8* CompareContainerPtr = InVirtualProperty->GetContainerPtr();
255 Если (CompareProperty == nullptr || CompareContainerPtr == nullptr)
257   Возвращает false
260 Если (ThisProperty->GetClass() != CompareProperty->GetClass())
262   Возвращает false
265 Объявляет — const uint8* ThisValuePtr = ThisProperty->ContainerPtrToValuePtr<uint8>(ThisContainerPtr);
266 Объявляет — const uint8* CompareValuePtr = CompareProperty->ContainerPtrToValuePtr<uint8>(CompareContainerPtr);
268 Возвращает ThisProperty->Identical(ThisValuePtr, CompareValuePtr)
```

<a id="sym-891620"></a>

## URCVirtualPropertyBase::CopyCompleteValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 271 · function

```
bool URCVirtualPropertyBase::CopyCompleteValue(const FProperty * InTargetProperty,uint8 * InTargetValuePtr)
```

AST · строки 271–293

```
273 Объявляет — const FProperty* SourceProperty = GetProperty();
275 Если (SourceProperty == nullptr || InTargetProperty == nullptr || InTargetValuePtr == nullptr)
277   Вызывает ensureMsgf(false, TEXT("Invalid input passed to CopyCompleteValue"))
279   Возвращает false
282 Если (SourceProperty->GetClass() != InTargetProperty->GetClass())
284   Вызывает ensureMsgf(false, TEXT("Invalid property type passed to CopyCompleteValue.\nExpected: %s, Found: %s"), *SourceProperty->GetClass()->GetName(), *InTargetProperty->GetClass()->GetName())
286   Возвращает false
289 Вызывает SourceProperty->CopyCompleteValue(InTargetValuePtr /*Dest*/, GetValuePtr() /*Source*/)
291 Возвращает true
```

<a id="sym-891621"></a>

## URCVirtualPropertyBase::CopyCompleteValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 295 · function

```
bool URCVirtualPropertyBase::CopyCompleteValue(const FProperty * InTargetProperty,uint8 * InTargetValuePtr,bool bPassByteEnumPropertyComparison)
```

AST · строки 295–338

```
297 Объявляет — const FProperty* SourceProperty = GetProperty();
299 Если (SourceProperty == nullptr || InTargetProperty == nullptr || InTargetValuePtr == nullptr)
301   Вызывает ensureMsgf(false, TEXT("Invalid input passed to CopyCompleteValue"))
303   Возвращает false
306 Объявляет — bool bAreClassDifferent = SourceProperty->GetClass() != InTargetProperty->GetClass();
310 Если (bAreClassDifferent)
312   Объявляет — bool bShouldIgnore = false;
313   Если (bPassByteEnumPropertyComparison)
315     Если (const FEnumProperty* SourceEnumProperty = CastField<FEnumProperty>(SourceProperty))
317       Если (const FByteProperty* ByteTargetProperty = CastField<FByteProperty>(InTargetProperty))
319         Если (SourceEnumProperty->GetEnum() && ByteTargetProperty->Enum)
321           Записывает в bShouldIgnore значение SourceEnumProperty->GetEnum()->GetFName() == ByteTargetProperty->Enum->GetFName()
326   Если (bShouldIgnore == false)
328     Вызывает ensureMsgf(false, TEXT("Invalid property type passed to CopyCompleteValue.\nExpected: %s, Found: %s"), *SourceProperty->GetClass()->GetName(), *InTargetProperty->GetClass()->GetName())
330     Возвращает false
334 Вызывает SourceProperty->CopyCompleteValue(InTargetValuePtr /*Dest*/, GetValuePtr() /*Source*/)
336 Возвращает true
```

<a id="sym-891622"></a>

## URCVirtualPropertyBase::CopyCompleteValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 340 · function

```
bool URCVirtualPropertyBase::CopyCompleteValue(URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 340–343

```
342 Возвращает CopyCompleteValue(InVirtualProperty->GetProperty(), InVirtualProperty->GetValuePtr())
```

<a id="sym-891623"></a>

## FRCVirtualPropertyCastHelpers::GetPrimitiveValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 348 · function

```
bool FRCVirtualPropertyCastHelpers::GetPrimitiveValue(const URCVirtualPropertyBase * InVirtualProperty,TValueType & OutValue)
```

AST · строки 348–377

```
350 Объявляет — const uint8* ContainerPtr = InVirtualProperty->GetContainerPtr();
351 Если (!ContainerPtr)
353   Возвращает false
356 Объявляет — const FProperty* Property = InVirtualProperty->GetProperty();
358 Если (const TPropertyType* CastProperty = CastField<TPropertyType>(Property))
360   Если (CHasMethodGetPropertyValueInContainer<TPropertyType>)
362     Записывает в OutValue значение CastProperty->GetPropertyValue_InContainer(ContainerPtr)
364   Иначе
366     Вызывает FMemory::Memcpy( &OutValue, CastProperty->template ContainerPtrToValuePtr<void>(ContainerPtr), sizeof(OutValue) )
373   Возвращает true
376 Возвращает false
```

<a id="sym-891624"></a>

## FRCVirtualPropertyCastHelpers::SetPrimitiveValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 380 · function

```
bool FRCVirtualPropertyCastHelpers::SetPrimitiveValue(URCVirtualPropertyBase * InVirtualProperty,const TValueType & InValue)
```

AST · строки 380–397

```
382 Объявляет — uint8* ValuePtr = InVirtualProperty->GetValuePtr();
383 Если (!ValuePtr)
385   Возвращает false
388 Объявляет — const FProperty* Property = InVirtualProperty->GetProperty();
390 Если (const TPropertyType* CastProperty = CastField<TPropertyType>(Property))
392   Вызывает CastProperty->SetPropertyValue(ValuePtr, InValue)
393   Возвращает true
396 Возвращает false
```

<a id="sym-891625"></a>

## FRCVirtualPropertyCastHelpers::GetStructValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 400 · function

```
bool FRCVirtualPropertyCastHelpers::GetStructValue(const URCVirtualPropertyBase * InVirtualProperty,UScriptStruct * InScriptStruct,TValueType * OutValuePtr)
```

AST · строки 400–419

```
402 Объявляет — const uint8* ValuePtr = InVirtualProperty->GetValuePtr();
403 Если (!ValuePtr)
405   Возвращает false
408 Объявляет — const FProperty* Property = InVirtualProperty->GetProperty();
409 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
411   Если (InScriptStruct == StructProperty->Struct)
413     Вызывает StructProperty->Struct->CopyScriptStruct(OutValuePtr, ValuePtr)
414     Возвращает true
418 Возвращает false
```

<a id="sym-891626"></a>

## FRCVirtualPropertyCastHelpers::SetStructValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 422 · function

```
bool FRCVirtualPropertyCastHelpers::SetStructValue(URCVirtualPropertyBase * InVirtualProperty,UScriptStruct * InScriptStruct,const TValueType & InValue)
```

AST · строки 422–441

```
424 Объявляет — uint8* ValuePtr = InVirtualProperty->GetValuePtr();
425 Если (!ValuePtr)
427   Возвращает false
430 Объявляет — const FProperty* Property = InVirtualProperty->GetProperty();
431 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
433   Если (InScriptStruct == StructProperty->Struct)
435     Вызывает StructProperty->Struct->CopyScriptStruct(ValuePtr, &InValue)
436     Возвращает true
440 Возвращает false
```

<a id="sym-891627"></a>

## FRCVirtualPropertyCastHelpers::GetObjectValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 443 · function

```
UObject * FRCVirtualPropertyCastHelpers::GetObjectValue(const URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 443–456

```
445 Если (InVirtualProperty)
447   Объявляет — const FProperty* Property = InVirtualProperty->GetProperty();
448   Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
450     Объявляет — const void* SrcAddress = Property->ContainerPtrToValuePtr<void>(InVirtualProperty->GetContainerPtr());
451     Возвращает ObjectProperty->GetObjectPropertyValue(SrcAddress)
455 Возвращает nullptr
```

<a id="sym-891628"></a>

## FRCVirtualPropertyCastHelpers::SetObjectValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 458 · function

```
bool FRCVirtualPropertyCastHelpers::SetObjectValue(URCVirtualPropertyBase * InVirtualProperty,UObject * InValue)
```

AST · строки 458–468

```
460 Объявляет — const FProperty* Property = InVirtualProperty->GetProperty();
461 Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
463   Вызывает ObjectProperty->SetObjectPropertyValue(InVirtualProperty->GetContainerPtr(), InValue)
464   Возвращает true
467 Возвращает false
```

<a id="sym-891629"></a>

## URCVirtualPropertyBase::GetValueBool

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 471 · function

```
bool URCVirtualPropertyBase::GetValueBool(bool & OutBoolValue) const
```

AST · строки 471–474

```
473 Возвращает FRCVirtualPropertyCastHelpers::GetPrimitiveValue<FBoolProperty, bool>(this, OutBoolValue)
```

<a id="sym-891630"></a>

## URCVirtualPropertyBase::GetValueInt8

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 476 · function

```
bool URCVirtualPropertyBase::GetValueInt8(int8 & OutInt8) const
```

AST · строки 476–479

```
478 Возвращает FRCVirtualPropertyCastHelpers::GetPrimitiveValue<FInt8Property, int8>(this, OutInt8)
```

<a id="sym-891631"></a>

## URCVirtualPropertyBase::GetValueByte

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 481 · function

```
bool URCVirtualPropertyBase::GetValueByte(uint8 & OutByte) const
```

AST · строки 481–484

```
483 Возвращает FRCVirtualPropertyCastHelpers::GetPrimitiveValue<FByteProperty, uint8&>(this, OutByte)
```

<a id="sym-891632"></a>

## URCVirtualPropertyBase::GetValueEnum

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 486 · function

```
bool URCVirtualPropertyBase::GetValueEnum(uint8 & OutByte) const
```

AST · строки 486–489

```
488 Возвращает FRCVirtualPropertyCastHelpers::GetPrimitiveValue<FEnumProperty, uint8&>(this, OutByte)
```

<a id="sym-891633"></a>

## URCVirtualPropertyBase::GetValueInt16

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 491 · function

```
bool URCVirtualPropertyBase::GetValueInt16(int16 & OutInt16) const
```

AST · строки 491–494

```
493 Возвращает FRCVirtualPropertyCastHelpers::GetPrimitiveValue<FInt16Property, int16&>(this, OutInt16)
```

<a id="sym-891634"></a>

## URCVirtualPropertyBase::GetValueUint16

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 496 · function

```
bool URCVirtualPropertyBase::GetValueUint16(uint16 & OutUInt16) const
```

AST · строки 496–499

```
498 Возвращает FRCVirtualPropertyCastHelpers::GetPrimitiveValue<FUInt16Property, uint16&>(this, OutUInt16)
```

<a id="sym-891635"></a>

## URCVirtualPropertyBase::GetValueInt32

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 501 · function

```
bool URCVirtualPropertyBase::GetValueInt32(int32 & OutInt32) const
```

AST · строки 501–504

```
503 Возвращает FRCVirtualPropertyCastHelpers::GetPrimitiveValue<FIntProperty, int32&>(this, OutInt32)
```

<a id="sym-891636"></a>

## URCVirtualPropertyBase::GetValueUInt32

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 506 · function

```
bool URCVirtualPropertyBase::GetValueUInt32(uint32 & OutUInt32) const
```

AST · строки 506–509

```
508 Возвращает FRCVirtualPropertyCastHelpers::GetPrimitiveValue<FUInt32Property, uint32&>(this, OutUInt32)
```

<a id="sym-891637"></a>

## URCVirtualPropertyBase::GetValueInt64

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 511 · function

```
bool URCVirtualPropertyBase::GetValueInt64(int64 & OuyInt64) const
```

AST · строки 511–514

```
513 Возвращает FRCVirtualPropertyCastHelpers::GetPrimitiveValue<FInt64Property, int64>(this, OuyInt64)
```

<a id="sym-891638"></a>

## URCVirtualPropertyBase::GetValueUint64

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 516 · function

```
bool URCVirtualPropertyBase::GetValueUint64(uint64 & OuyUInt64) const
```

AST · строки 516–519

```
518 Возвращает FRCVirtualPropertyCastHelpers::GetPrimitiveValue<FUInt64Property, uint64>(this, OuyUInt64)
```

<a id="sym-891639"></a>

## URCVirtualPropertyBase::GetValueFloat

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 521 · function

```
bool URCVirtualPropertyBase::GetValueFloat(float & OutFloat) const
```

AST · строки 521–524

```
523 Возвращает FRCVirtualPropertyCastHelpers::GetPrimitiveValue<FFloatProperty, float>(this, OutFloat)
```

<a id="sym-891640"></a>

## URCVirtualPropertyBase::GetValueDouble

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 526 · function

```
bool URCVirtualPropertyBase::GetValueDouble(double & OutDouble) const
```

AST · строки 526–529

```
528 Возвращает FRCVirtualPropertyCastHelpers::GetPrimitiveValue<FDoubleProperty, double>(this, OutDouble)
```

<a id="sym-891641"></a>

## URCVirtualPropertyBase::GetValueString

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 531 · function

```
bool URCVirtualPropertyBase::GetValueString(FString & OutStringValue) const
```

AST · строки 531–534

```
533 Возвращает FRCVirtualPropertyCastHelpers::GetPrimitiveValue<FStrProperty, FString>(this, OutStringValue)
```

<a id="sym-891642"></a>

## URCVirtualPropertyBase::GetValueName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 536 · function

```
bool URCVirtualPropertyBase::GetValueName(FName & OutNameValue) const
```

AST · строки 536–539

```
538 Возвращает FRCVirtualPropertyCastHelpers::GetPrimitiveValue<FNameProperty, FName>(this, OutNameValue)
```

<a id="sym-891643"></a>

## URCVirtualPropertyBase::GetValueText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 541 · function

```
bool URCVirtualPropertyBase::GetValueText(FText & OutTextValue) const
```

AST · строки 541–544

```
543 Возвращает FRCVirtualPropertyCastHelpers::GetPrimitiveValue<FTextProperty, FText>(this, OutTextValue)
```

<a id="sym-891644"></a>

## URCVirtualPropertyBase::GetValueNumericInteger

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 546 · function

```
bool URCVirtualPropertyBase::GetValueNumericInteger(int64 & OutInt64Value) const
```

AST · строки 546–567

```
548 Объявляет — const uint8* ContainerPtr = GetContainerPtr();
549 Если (!ContainerPtr)
551   Возвращает false
554 Объявляет — const FProperty* Property = GetProperty();
556 Если (const FNumericProperty* NumericProperty = CastField<FNumericProperty>(Property))
558   Если (NumericProperty->IsInteger())
560     Объявляет — const void* DataResult = NumericProperty->ContainerPtrToValuePtr<void>(ContainerPtr);
561     Записывает в OutInt64Value значение reinterpret_cast<int64>(DataResult)
562     Возвращает true
566 Возвращает false
```

<a id="sym-891645"></a>

## URCVirtualPropertyBase::GetValueVector

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 569 · function

```
bool URCVirtualPropertyBase::GetValueVector(FVector & OutVector) const
```

AST · строки 569–572

```
571 Возвращает FRCVirtualPropertyCastHelpers::GetStructValue<FVector>(this, TBaseStructure<FVector>::Get(), &OutVector)
```

<a id="sym-891646"></a>

## URCVirtualPropertyBase::GetValueVector2D

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 574 · function

```
bool URCVirtualPropertyBase::GetValueVector2D(FVector2D & OutVector2D) const
```

AST · строки 574–577

```
576 Возвращает FRCVirtualPropertyCastHelpers::GetStructValue<FVector2D>(this, TBaseStructure<FVector2D>::Get(), &OutVector2D)
```

<a id="sym-891647"></a>

## URCVirtualPropertyBase::GetValueRotator

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 579 · function

```
bool URCVirtualPropertyBase::GetValueRotator(FRotator & OutRotator) const
```

AST · строки 579–582

```
581 Возвращает FRCVirtualPropertyCastHelpers::GetStructValue<FRotator>(this, TBaseStructure<FRotator>::Get(), &OutRotator)
```

<a id="sym-891648"></a>

## URCVirtualPropertyBase::GetValueColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 584 · function

```
bool URCVirtualPropertyBase::GetValueColor(FColor & OutColor) const
```

AST · строки 584–587

```
586 Возвращает FRCVirtualPropertyCastHelpers::GetStructValue<FColor>(this, TBaseStructure<FColor>::Get(), &OutColor)
```

<a id="sym-891649"></a>

## URCVirtualPropertyBase::GetValueLinearColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 589 · function

```
bool URCVirtualPropertyBase::GetValueLinearColor(FLinearColor & OutLinearColor) const
```

AST · строки 589–592

```
591 Возвращает FRCVirtualPropertyCastHelpers::GetStructValue<FLinearColor>(this, TBaseStructure<FLinearColor>::Get(), &OutLinearColor)
```

<a id="sym-891650"></a>

## URCVirtualPropertyBase::GetValueObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 594 · function

```
UObject * URCVirtualPropertyBase::GetValueObject() const
```

Возвращает результат FRCVirtualPropertyCastHelpers::GetObjectValue с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 594–597

```
596 Возвращает FRCVirtualPropertyCastHelpers::GetObjectValue(this)
```

<a id="sym-891651"></a>

## URCVirtualPropertyBase::GetDisplayValueAsString

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 599 · function

```
FString URCVirtualPropertyBase::GetDisplayValueAsString() const
```

AST · строки 599–722

```
601 Объявляет — const FProperty* Property = GetProperty();
603 Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
605   Объявляет — bool Value;
606   Вызывает GetValueBool(Value)
608   Возвращает Value ? TEXT("true") : TEXT("false")
610 Иначе
610   Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
612     Объявляет — uint8 Value;
613     Вызывает GetValueByte(Value)
615     Возвращает FString::Printf(TEXT("%d"), Value)
617   Иначе
617     Если (const FTextProperty* TextProperty = CastField<FTextProperty>(Property))
619       Объявляет — FText Value;
620       Вызывает GetValueText(Value)
622       Возвращает Value.ToString()
624     Иначе
624       Если (const FStrProperty* StringProperty = CastField<FStrProperty>(Property))
626         Объявляет — FString Value;
627         Вызывает GetValueString(Value)
629         Возвращает Value
631       Иначе
631         Если (const FNameProperty* NameProperty = CastField<FNameProperty>(Property))
633           Объявляет — FName Value;
634           Вызывает GetValueName(Value)
636           Возвращает Value.ToString()
638         Иначе
638           Если (const FIntProperty* IntProperty = CastField<FIntProperty>(Property))
640             Объявляет — int32 Value;
641             Вызывает GetValueInt32(Value)
643             Возвращает FString::Printf(TEXT("%d"), Value)
645           Иначе
645             Если (const FFloatProperty* FloatProperty = CastField<FFloatProperty>(Property))
647               Объявляет — float Value;
648               Вызывает GetValueFloat(Value)
650               Возвращает FString::Printf(TEXT("%f"), Value)
652             Иначе
652               Если (const FDoubleProperty* DoubleProperty = CastField<FDoubleProperty>(Property))
654                 Объявляет — double Value;
655                 Вызывает GetValueDouble(Value)
657                 Возвращает FString::Printf(TEXT("%lf"), Value)
659               Иначе
659                 Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
661                   Если (const UObject* Object = GetValueObject())
663                     Возвращает Object->GetPathName()
666                 Иначе
666                   Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
668                     Если (UEnum* Enum = EnumProperty->GetEnum())
670                       Объявляет — uint8 Value;
671                       Вызывает GetValueEnum(Value)
673                       Возвращает Enum->GetDisplayNameTextByValue(static_cast<int64>(Value)).ToString()
676                   Иначе
676                     Если (IsVectorType())
678                       Объявляет — FVector Vector;
679                       Вызывает GetValueVector(Vector)
681                       Возвращает Vector.ToString()
683                     Иначе
683                       Если (IsVector2DType())
685                         Объявляет — FVector2D Vector2D;
686                         Вызывает GetValueVector2D(Vector2D)
688                         Возвращает Vector2D.ToString()
690                       Иначе
690                         Если (IsRotatorType())
692                           Объявляет — FRotator Rotator;
693                           Вызывает GetValueRotator(Rotator)
695                           Возвращает Rotator.ToString()
697                         Иначе
697                           Если (IsColorType())
699                             Объявляет — FColor Color;
700                             Вызывает GetValueColor(Color)
702                             Возвращает Color.ToString()
704                           Иначе
704                             Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
706                               Объявляет — FString Value;
707                               Вызывает StructProperty->ExportTextItem_Direct( Value, GetValuePtr(), /* Default value ptr */ nullptr, /* Parent */ nullptr, /* Port flags */ 0 )
715                               Возвращает Value
719 Вызывает ensureAlwaysMsgf(false, TEXT("Unimplemented type %s passed to GetDisplayValueAsString"), *Property->GetName())
721 Возвращает "Unimplemented type"
```

<a id="sym-891652"></a>

## URCVirtualPropertyBase::SetValueBool

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 724 · function

```
bool URCVirtualPropertyBase::SetValueBool(bool InBoolValue)
```

AST · строки 724–727

```
726 Возвращает FRCVirtualPropertyCastHelpers::SetPrimitiveValue<FBoolProperty, bool>(this, InBoolValue)
```

<a id="sym-891653"></a>

## URCVirtualPropertyBase::SetValueInt8

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 729 · function

```
bool URCVirtualPropertyBase::SetValueInt8(const int8 InInt8)
```

AST · строки 729–732

```
731 Возвращает FRCVirtualPropertyCastHelpers::SetPrimitiveValue<FInt8Property, int8>(this, InInt8)
```

<a id="sym-891654"></a>

## URCVirtualPropertyBase::SetValueByte

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 734 · function

```
bool URCVirtualPropertyBase::SetValueByte(const uint8 InByte)
```

AST · строки 734–737

```
736 Возвращает FRCVirtualPropertyCastHelpers::SetPrimitiveValue<FByteProperty, uint8>(this, InByte)
```

<a id="sym-891655"></a>

## URCVirtualPropertyBase::SetValueInt16

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 739 · function

```
bool URCVirtualPropertyBase::SetValueInt16(const int16 InInt16)
```

AST · строки 739–742

```
741 Возвращает FRCVirtualPropertyCastHelpers::SetPrimitiveValue<FInt16Property, int16>(this, InInt16)
```

<a id="sym-891656"></a>

## URCVirtualPropertyBase::SetValueUint16

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 744 · function

```
bool URCVirtualPropertyBase::SetValueUint16(const uint16 InUInt16)
```

AST · строки 744–747

```
746 Возвращает FRCVirtualPropertyCastHelpers::SetPrimitiveValue<FUInt16Property, uint16>(this, InUInt16)
```

<a id="sym-891657"></a>

## URCVirtualPropertyBase::SetValueInt32

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 749 · function

```
bool URCVirtualPropertyBase::SetValueInt32(const int32 InInt32)
```

AST · строки 749–752

```
751 Возвращает FRCVirtualPropertyCastHelpers::SetPrimitiveValue<FIntProperty, int32>(this, InInt32)
```

<a id="sym-891658"></a>

## URCVirtualPropertyBase::SetValueUInt32

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 754 · function

```
bool URCVirtualPropertyBase::SetValueUInt32(const uint32 InUInt32)
```

AST · строки 754–757

```
756 Возвращает FRCVirtualPropertyCastHelpers::SetPrimitiveValue<FUInt32Property, uint32>(this, InUInt32)
```

<a id="sym-891659"></a>

## URCVirtualPropertyBase::SetValueInt64

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 759 · function

```
bool URCVirtualPropertyBase::SetValueInt64(const int64 InInt64)
```

AST · строки 759–762

```
761 Возвращает FRCVirtualPropertyCastHelpers::SetPrimitiveValue<FInt64Property, int64>(this, InInt64)
```

<a id="sym-891660"></a>

## URCVirtualPropertyBase::SetValueUint64

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 764 · function

```
bool URCVirtualPropertyBase::SetValueUint64(const uint64 InUInt64)
```

AST · строки 764–767

```
766 Возвращает FRCVirtualPropertyCastHelpers::SetPrimitiveValue<FUInt64Property, uint64>(this, InUInt64)
```

<a id="sym-891661"></a>

## URCVirtualPropertyBase::SetValueFloat

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 769 · function

```
bool URCVirtualPropertyBase::SetValueFloat(const float InFloat)
```

AST · строки 769–772

```
771 Возвращает FRCVirtualPropertyCastHelpers::SetPrimitiveValue<FFloatProperty, float>(this, InFloat)
```

<a id="sym-891662"></a>

## URCVirtualPropertyBase::SetValueDouble

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 774 · function

```
bool URCVirtualPropertyBase::SetValueDouble(const double InDouble)
```

AST · строки 774–777

```
776 Возвращает FRCVirtualPropertyCastHelpers::SetPrimitiveValue<FDoubleProperty, double>(this, InDouble)
```

<a id="sym-891663"></a>

## URCVirtualPropertyBase::SetValueString

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 779 · function

```
bool URCVirtualPropertyBase::SetValueString(const FString & InStringValue)
```

AST · строки 779–782

```
781 Возвращает FRCVirtualPropertyCastHelpers::SetPrimitiveValue<FStrProperty, FString>(this, InStringValue)
```

<a id="sym-891664"></a>

## URCVirtualPropertyBase::SetValueName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 784 · function

```
bool URCVirtualPropertyBase::SetValueName(const FName & InNameValue)
```

AST · строки 784–787

```
786 Возвращает FRCVirtualPropertyCastHelpers::SetPrimitiveValue<FNameProperty, FName>(this, InNameValue)
```

<a id="sym-891665"></a>

## URCVirtualPropertyBase::SetValueText

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 789 · function

```
bool URCVirtualPropertyBase::SetValueText(const FText & InTextValue)
```

AST · строки 789–792

```
791 Возвращает FRCVirtualPropertyCastHelpers::SetPrimitiveValue<FTextProperty, FText>(this, InTextValue)
```

<a id="sym-891666"></a>

## URCVirtualPropertyBase::SetValueNumericInteger

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 794 · function

```
bool URCVirtualPropertyBase::SetValueNumericInteger(const int64 InInt64Value)
```

AST · строки 794–813

```
796 Объявляет — uint8* ValuePtr = GetValuePtr();
797 Если (!ValuePtr)
799   Возвращает false
802 Объявляет — const FProperty* Property = GetProperty();
804 Если (const FNumericProperty* NumericProperty = CastField<FNumericProperty>(Property))
806   Если (NumericProperty->IsInteger())
808     Вызывает NumericProperty->SetIntPropertyValue(ValuePtr, InInt64Value)
812 Возвращает false
```

<a id="sym-891667"></a>

## URCVirtualPropertyBase::SetValueVector

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 815 · function

```
bool URCVirtualPropertyBase::SetValueVector(const FVector & InVector)
```

AST · строки 815–818

```
817 Возвращает FRCVirtualPropertyCastHelpers::SetStructValue<FVector>(this, TBaseStructure<FVector>::Get(), InVector)
```

<a id="sym-891668"></a>

## URCVirtualPropertyBase::SetValueVector2D

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 820 · function

```
bool URCVirtualPropertyBase::SetValueVector2D(const FVector2D & InVector2D)
```

AST · строки 820–823

```
822 Возвращает FRCVirtualPropertyCastHelpers::SetStructValue<FVector2D>(this, TBaseStructure<FVector2D>::Get(), InVector2D)
```

<a id="sym-891669"></a>

## URCVirtualPropertyBase::SetValueRotator

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 825 · function

```
bool URCVirtualPropertyBase::SetValueRotator(const FRotator & InRotator)
```

AST · строки 825–828

```
827 Возвращает FRCVirtualPropertyCastHelpers::SetStructValue<FRotator>(this, TBaseStructure<FRotator>::Get(), InRotator)
```

<a id="sym-891670"></a>

## URCVirtualPropertyBase::SetValueColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 830 · function

```
bool URCVirtualPropertyBase::SetValueColor(const FColor & InColor)
```

AST · строки 830–833

```
832 Возвращает FRCVirtualPropertyCastHelpers::SetStructValue<FColor>(this, TBaseStructure<FColor>::Get(), InColor)
```

<a id="sym-891671"></a>

## URCVirtualPropertyBase::SetValueLinearColor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 835 · function

```
bool URCVirtualPropertyBase::SetValueLinearColor(const FLinearColor & InLinearColor)
```

AST · строки 835–838

```
837 Возвращает FRCVirtualPropertyCastHelpers::SetStructValue<FLinearColor>(this, TBaseStructure<FLinearColor>::Get(), InLinearColor)
```

<a id="sym-891672"></a>

## URCVirtualPropertyBase::GetPropertyName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 840 · function

```
FName URCVirtualPropertyBase::GetPropertyName() const
```

AST · строки 840–843

```
842 Возвращает PropertyName
```

<a id="sym-891673"></a>

## URCVirtualPropertyBase::GetVirtualPropertyTypeDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 845 · function

```
FName URCVirtualPropertyBase::GetVirtualPropertyTypeDisplayName(const EPropertyBagPropertyType InValueType,UObject * InValueTypeObject)
```

AST · строки 845–878

```
847 Объявляет — const UEnum* Enum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/StructUtils.EPropertyBagPropertyType"));
848 Объявляет — FString PropertyTypeString = Enum->GetValueAsName(InValueType).ToString();
849 Вызывает PropertyTypeString.RemoveFromStart("EPropertyBagPropertyType::")
852 Если (PropertyTypeString == "Bool")
854   Записывает в PropertyTypeString значение "Boolean"
856 Иначе
856   Если (PropertyTypeString == "Int32")
858     Записывает в PropertyTypeString значение TEXT("Integer")
863 Если (InValueTypeObject)
865   Записывает в PropertyTypeString значение InValueTypeObject->GetName()
867   Если (PropertyTypeString == TEXT("StaticMesh"))
869     Записывает в PropertyTypeString значение TEXT("Mesh")
871   Иначе
871     Если (PropertyTypeString == TEXT("MaterialInterface"))
873       Записывает в PropertyTypeString значение TEXT("Material")
877 Возвращает *PropertyTypeString
```

<a id="sym-891674"></a>

## URCVirtualPropertyBase::SetDisplayIndex

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 880 · function

```
void URCVirtualPropertyBase::SetDisplayIndex(const int32 InDisplayIndex)
```

Выполняет присваивание DisplayIndex из InDisplayIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 880–883

```
882 Записывает в DisplayIndex значение InDisplayIndex
```

<a id="sym-891675"></a>

## URCVirtualPropertyInContainer::GetPropertyBagInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 885 · function

```
const FInstancedPropertyBag * URCVirtualPropertyInContainer::GetPropertyBagInstance() const
```

AST · строки 885–893

```
887 Если (ContainerWeakPtr.Get())
889   Возвращает &ContainerWeakPtr->Bag
892 Возвращает Super::GetPropertyBagInstance()
```

<a id="sym-891676"></a>

## URCVirtualPropertySelfContainer::AddProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 895 · function

```
void URCVirtualPropertySelfContainer::AddProperty(const FName InPropertyName,const EPropertyBagPropertyType InValueType,UObject * InValueTypeObject)
```

AST · строки 895–906

```
897 Если (Bag.GetNumPropertiesInBag() > 0)
899   Завершает вызов без значения
902 Записывает в PropertyName значение InPropertyName
903 Записывает в Id значение FGuid::NewGuid()
905 Вызывает Bag.AddProperty(PropertyName, InValueType, InValueTypeObject)
```

<a id="sym-891677"></a>

## URCVirtualPropertySelfContainer::DuplicateProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 908 · function

```
bool URCVirtualPropertySelfContainer::DuplicateProperty(const FName & InPropertyName,const FProperty * InSourceProperty)
```

AST · строки 908–923

```
910 Если (Bag.GetNumPropertiesInBag() > 0)
912   Возвращает false
915 Записывает в PropertyName значение InPropertyName
916 Записывает в Id значение FGuid::NewGuid()
918 Вызывает Bag.AddProperty(InPropertyName, InSourceProperty)
919 Объявляет — const FPropertyBagPropertyDesc* BagPropertyDesc = Bag.FindPropertyDescByName(InPropertyName);
920 Вызывает check(BagPropertyDesc)
922 Возвращает true
```

<a id="sym-891678"></a>

## URCVirtualPropertySelfContainer::DuplicatePropertyWithCopy

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 925 · function

```
bool URCVirtualPropertySelfContainer::DuplicatePropertyWithCopy(const FName & InPropertyName,const FProperty * InSourceProperty,const uint8 * InSourceContainerPtr)
```

AST · строки 925–937

```
927 Если (!DuplicateProperty(InPropertyName, InSourceProperty))
929   Возвращает false
932 Если (InSourceContainerPtr)
934   Возвращает Bag.SetValue(PropertyName, InSourceProperty, InSourceContainerPtr) == EPropertyBagResult::Success
936 Возвращает false
```

<a id="sym-891679"></a>

## URCVirtualPropertySelfContainer::DuplicatePropertyWithCopy

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 939 · function

```
bool URCVirtualPropertySelfContainer::DuplicatePropertyWithCopy(URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 939–952

```
941 Если (!DuplicateProperty(InVirtualProperty->PropertyName, InVirtualProperty->GetProperty()))
943   Возвращает false
946 Если (InVirtualProperty->GetContainerPtr())
948   Возвращает Bag.SetValue(PropertyName, InVirtualProperty->GetProperty(), InVirtualProperty->GetContainerPtr()) == EPropertyBagResult::Success
951 Возвращает false
```

<a id="sym-891680"></a>

## URCVirtualPropertySelfContainer::UpdateValueWithProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 954 · function

```
bool URCVirtualPropertySelfContainer::UpdateValueWithProperty(const FProperty * InProperty,const void * InPropertyContainer)
```

AST · строки 954–958

```
956 Объявляет — const EPropertyBagResult Result = Bag.SetValue(PropertyName, InProperty, InPropertyContainer);
957 Возвращает Result == EPropertyBagResult::Success
```

<a id="sym-891681"></a>

## URCVirtualPropertySelfContainer::UpdateValueWithProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 960 · function

```
bool URCVirtualPropertySelfContainer::UpdateValueWithProperty(const URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 960–968

```
962 Если (InVirtualProperty && InVirtualProperty->GetContainerPtr())
964   Возвращает Bag.SetValue(PropertyName, InVirtualProperty->GetProperty(), InVirtualProperty->GetContainerPtr()) == EPropertyBagResult::Success
967 Возвращает false
```

<a id="sym-891682"></a>

## URCVirtualPropertySelfContainer::Reset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 970 · function

```
void URCVirtualPropertySelfContainer::Reset()
```

AST · строки 970–976

```
972 Записывает в PropertyName значение NAME_None
973 Записывает в FieldId значение NAME_None
974 Записывает в Id значение FGuid()
975 Вызывает Bag.Reset()
```

<a id="sym-891683"></a>

## URCVirtualPropertySelfContainer::GetPropertyBagInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 978 · function

```
const FInstancedPropertyBag * URCVirtualPropertySelfContainer::GetPropertyBagInstance() const
```

Применяет унарный оператор & к Bag и возвращает результат.

AST · строки 978–981

```
980 Возвращает &Bag
```

<a id="sym-891684"></a>

## URCVirtualPropertySelfContainer::CreateStructOnScope

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualProperty.cpp, строка 983 · function

```
TSharedPtr<FStructOnScope> URCVirtualPropertySelfContainer::CreateStructOnScope()
```

AST · строки 983–991

```
985 Объявляет — TSharedRef<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>(Bag.GetPropertyBagStruct(), Bag.GetMutableValue().GetMemory());
986 Если (PresetWeakPtr.IsValid() && PresetWeakPtr->GetPackage())
988   Вызывает StructOnScope->SetPackage(PresetWeakPtr->GetPackage())
990 Возвращает StructOnScope
```

<a id="sym-891685"></a>

## UE::RemoteControl::Private::SplitNameAndNumber

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 17 · function

```
void UE::RemoteControl::Private::SplitNameAndNumber(FString & InOutName,FString & OutNumber)
```

AST · строки 17–41

```
19 Цикл — for (int32 Index = InOutName.Len() - 1; Index >= 0; Index--)
22   Если (!FChar::IsDigit(InOutName[Index]))
24     Объявляет — const FStringView NumberView = FStringView(InOutName).RightChop(Index + 1);
25     Если (NumberView.Len() > 0)
28       Записывает в OutNumber значение NumberView
29       Вызывает InOutName.LeftInline(Index + 1)
30       Завершает вызов без значения
33     Записывает в OutNumber значение TEXT("1")
34     Завершает вызов без значения
39 Записывает в OutNumber значение MoveTemp(InOutName)
40 Вызывает InOutName.Reset()
```

<a id="sym-891686"></a>

## UE::RemoteControl::Private::IncrementNumber

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 43 · function

```
const FString::ElementType * UE::RemoteControl::Private::IncrementNumber(FString & InNumber)
```

AST · строки 43–74

```
45 Объявляет — int32 LeadingZeros = 0;
48 Перебор — for (const FString::ElementType& Digit : InNumber)
50   Если (Digit == TEXT('0'))
52     Операция — ++LeadingZeros
54   Иначе
56     Выходит из ближайшего цикла или switch — break;
61 Если (LeadingZeros < InNumber.Len() && InNumber[LeadingZeros] == TEXT('9'))
63   Операция — --LeadingZeros
66 Объявляет — TArray<FString::ElementType> LeadingZeroString;
67 Если (LeadingZeros > 0)
69   Вызывает LeadingZeroString.Init(TEXT('0'), LeadingZeros)
72 Записывает в InNumber значение FString(MoveTemp(LeadingZeroString)) + FString::FromInt(FCString::Atoi(*InNumber) + 1)
73 Возвращает *InNumber
```

<a id="sym-891687"></a>

## URCVirtualPropertyContainerBase::AddVirtualProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 77 · function

```
void URCVirtualPropertyContainerBase::AddVirtualProperty(URCVirtualPropertyBase * InVirtualProperty)
```

AST · строки 77–84

```
79 Если (ensure(InVirtualProperty))
82   Вызывает VirtualProperties.Add(InVirtualProperty)
```

<a id="sym-891688"></a>

## URCVirtualPropertyContainerBase::AddProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 86 · function

```
URCVirtualPropertyInContainer * URCVirtualPropertyContainerBase::AddProperty(const FName & InPropertyName,TSubclassOf<URCVirtualPropertyInContainer> InPropertyClass,const EPropertyBagPropertyType InValueType,UObject * InValueTypeObject,TArray<FPropertyBagPropertyDescMetaData> MetaData)
```

AST · строки 86–119

```
88 Объявляет — const FName PropertyName = GenerateUniquePropertyName(InPropertyName, InValueType, InValueTypeObject, this);
90 Объявляет — FPropertyBagPropertyDesc PropertyBagDesc = FPropertyBagPropertyDesc(PropertyName, InValueType, InValueTypeObject);
92 Ветка препроцессора — #if WITH_EDITORONLY_DATA
93   Записывает в PropertyBagDesc.MetaData значение MetaData
97 Объявляет — URCVirtualPropertyInContainer* VirtualPropertyInContainer = NewObject<URCVirtualPropertyInContainer>(this, InPropertyClass.Get(), NAME_None, RF_Transactional);
98 Записывает в VirtualPropertyInContainer->PropertyName значение PropertyName
99 Записывает в VirtualPropertyInContainer->DisplayName значение PropertyName
100 Записывает в VirtualPropertyInContainer->PresetWeakPtr значение PresetWeakPtr
101 Записывает в VirtualPropertyInContainer->ContainerWeakPtr значение this
102 Записывает в VirtualPropertyInContainer->Id значение FGuid::NewGuid()
104 Вызывает VirtualPropertyInContainer->InitPropertyBagPropertyDescription(PropertyBagDesc)
106 Вызывает Bag.AddProperties({ PropertyBagDesc })
109 Объявляет — const FPropertyBagPropertyDesc* BagPropertyDesc = Bag.FindPropertyDescByName(PropertyName);
110 Если (!ensure(BagPropertyDesc))
112   Возвращает nullptr
115 Вызывает ControllerLabelToIdCache.Add(PropertyName, VirtualPropertyInContainer->Id)
116 Вызывает AddVirtualProperty(VirtualPropertyInContainer)
118 Возвращает VirtualPropertyInContainer
```

<a id="sym-891689"></a>

## URCVirtualPropertyContainerBase::DuplicateProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 121 · function

```
URCVirtualPropertyInContainer * URCVirtualPropertyContainerBase::DuplicateProperty(const FName & InPropertyName,const FProperty * InSourceProperty,TSubclassOf<URCVirtualPropertyInContainer> InPropertyClass)
```

AST · строки 121–143

```
124 Объявляет — const FPropertyBagPropertyDesc* BagPropertyDesc = Bag.FindPropertyDescByName(InPropertyName);
125 Если (!ensure(!BagPropertyDesc))
127   Возвращает nullptr
130 Вызывает Bag.AddProperty(InPropertyName, InSourceProperty)
132 Объявляет — URCVirtualPropertyInContainer* VirtualPropertyInContainer = NewObject<URCVirtualPropertyInContainer>(this, InPropertyClass.Get());
133 Записывает в VirtualPropertyInContainer->PropertyName значение InPropertyName
134 Записывает в VirtualPropertyInContainer->DisplayName значение GenerateUniqueDisplayName(VirtualPropertyInContainer->DisplayName, this)
134 Операция — ;
135 Записывает в VirtualPropertyInContainer->PresetWeakPtr значение PresetWeakPtr
136 Записывает в VirtualPropertyInContainer->ContainerWeakPtr значение this
137 Записывает в VirtualPropertyInContainer->Id значение FGuid::NewGuid()
139 Вызывает ControllerLabelToIdCache.Add(InPropertyName, VirtualPropertyInContainer->Id)
140 Вызывает AddVirtualProperty(VirtualPropertyInContainer)
142 Возвращает VirtualPropertyInContainer
```

<a id="sym-891690"></a>

## URCVirtualPropertyContainerBase::DuplicatePropertyWithCopy

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 145 · function

```
URCVirtualPropertyInContainer * URCVirtualPropertyContainerBase::DuplicatePropertyWithCopy(const FName & InPropertyName,const FProperty * InSourceProperty,const uint8 * InSourceContainerPtr,TSubclassOf<URCVirtualPropertyInContainer> InPropertyClass)
```

AST · строки 145–164

```
147 Если (InSourceContainerPtr == nullptr)
149   Возвращает nullptr
152 Объявляет — URCVirtualPropertyInContainer* VirtualPropertyInContainer = DuplicateProperty(InPropertyName, InSourceProperty, InPropertyClass);
153 Если (VirtualPropertyInContainer == nullptr)
155   Возвращает nullptr
158 Объявляет — const FPropertyBagPropertyDesc* BagPropertyDesc = Bag.FindPropertyDescByName(InPropertyName);
159 Вызывает check(BagPropertyDesc)
161 Вызывает ensure(Bag.SetValue(InPropertyName, InSourceProperty, InSourceContainerPtr) == EPropertyBagResult::Success)
163 Возвращает VirtualPropertyInContainer
```

<a id="sym-891691"></a>

## URCVirtualPropertyContainerBase::DuplicateVirtualProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 166 · function

```
URCVirtualPropertyInContainer * URCVirtualPropertyContainerBase::DuplicateVirtualProperty(URCVirtualPropertyInContainer * InVirtualProperty)
```

AST · строки 166–194

```
168 Если (URCVirtualPropertyInContainer* NewVirtualProperty = DuplicateObject<URCVirtualPropertyInContainer>(InVirtualProperty, InVirtualProperty->GetOuter()))
170   Записывает в NewVirtualProperty->PropertyName значение GenerateUniquePropertyName(InVirtualProperty->PropertyName, this)
171   Записывает в NewVirtualProperty->DisplayName значение GenerateUniqueDisplayName(InVirtualProperty->DisplayName, this)
172   Записывает в NewVirtualProperty->Id значение FGuid::NewGuid()
175   Вызывает Bag.AddProperty(NewVirtualProperty->PropertyName, InVirtualProperty->GetProperty())
178   Объявляет — const FPropertyBagPropertyDesc* BagPropertyDesc = Bag.FindPropertyDescByName(NewVirtualProperty->PropertyName);
179   Если (!ensure(BagPropertyDesc))
181     Возвращает nullptr
185   Вызывает AddVirtualProperty(NewVirtualProperty)
188   Вызывает ControllerLabelToIdCache.Add(NewVirtualProperty->DisplayName, NewVirtualProperty->Id)
190   Возвращает NewVirtualProperty
193 Возвращает nullptr
```

<a id="sym-891692"></a>

## URCVirtualPropertyContainerBase::HasVirtualProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 196 · function

```
bool URCVirtualPropertyContainerBase::HasVirtualProperty(const URCVirtualPropertyBase * InVirtualProperty) const
```

AST · строки 196–199

```
198 Возвращает InVirtualProperty && VirtualProperties.Contains(InVirtualProperty)
```

<a id="sym-891693"></a>

## URCVirtualPropertyContainerBase::RemoveProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 201 · function

```
bool URCVirtualPropertyContainerBase::RemoveProperty(const FName & InPropertyName)
```

AST · строки 201–219

```
203 Вызывает Bag.RemovePropertyByName(InPropertyName)
205 Цикл — for (TSet<TObjectPtr<URCVirtualPropertyBase>>::TIterator PropertiesIt = VirtualProperties.CreateIterator(); PropertiesIt; ++PropertiesIt)
207   Если (const URCVirtualPropertyBase* VirtualProperty = *PropertiesIt)
209     Если (VirtualProperty->PropertyName == InPropertyName)
211       Вызывает ControllerLabelToIdCache.Remove(VirtualProperty->DisplayName)
212       Вызывает PropertiesIt.RemoveCurrent()
213       Возвращает true
218 Возвращает false
```

<a id="sym-891694"></a>

## URCVirtualPropertyContainerBase::Reset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 221 · function

```
void URCVirtualPropertyContainerBase::Reset()
```

AST · строки 221–226

```
223 Вызывает VirtualProperties.Empty()
224 Вызывает ControllerLabelToIdCache.Reset()
225 Вызывает Bag.Reset()
```

<a id="sym-891695"></a>

## URCVirtualPropertyContainerBase::GetVirtualProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 228 · function

```
URCVirtualPropertyBase * URCVirtualPropertyContainerBase::GetVirtualProperty(const FName InPropertyName) const
```

AST · строки 228–244

```
230 Перебор — for (URCVirtualPropertyBase* VirtualProperty : VirtualProperties)
232   Если (!ensure(VirtualProperty))
234     Переходит к следующей итерации — continue;
237   Если (VirtualProperty->PropertyName == InPropertyName)
239     Возвращает VirtualProperty
243 Возвращает nullptr
```

<a id="sym-891696"></a>

## URCVirtualPropertyContainerBase::GetVirtualProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 246 · function

```
URCVirtualPropertyBase * URCVirtualPropertyContainerBase::GetVirtualProperty(const FGuid & InId) const
```

AST · строки 246–257

```
248 Перебор — for (URCVirtualPropertyBase* VirtualProperty : VirtualProperties)
250   Если (VirtualProperty->Id == InId)
252     Возвращает VirtualProperty
256 Возвращает nullptr
```

<a id="sym-891697"></a>

## URCVirtualPropertyContainerBase::GetVirtualPropertyByDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 259 · function

```
URCVirtualPropertyBase * URCVirtualPropertyContainerBase::GetVirtualPropertyByDisplayName(const FName InDisplayName) const
```

AST · строки 259–278

```
261 Если (const FGuid* ControllerId = ControllerLabelToIdCache.Find(InDisplayName))
263   Если (URCVirtualPropertyBase* Controller = GetVirtualProperty(*ControllerId))
265     Возвращает Controller
269 Перебор — for (URCVirtualPropertyBase* VirtualProperty : VirtualProperties)
271   Если (VirtualProperty->DisplayName == InDisplayName)
273     Возвращает VirtualProperty
277 Возвращает nullptr
```

<a id="sym-891698"></a>

## URCVirtualPropertyContainerBase::GetVirtualPropertyByFieldId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 280 · function

```
URCVirtualPropertyBase * URCVirtualPropertyContainerBase::GetVirtualPropertyByFieldId(const FName InFieldId) const
```

AST · строки 280–291

```
282 Перебор — for (URCVirtualPropertyBase* VirtualProperty : VirtualProperties)
284   Если (VirtualProperty->FieldId == InFieldId)
286     Возвращает VirtualProperty
290 Возвращает nullptr
```

<a id="sym-891699"></a>

## URCVirtualPropertyContainerBase::GetVirtualPropertyByFieldId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 293 · function

```
URCVirtualPropertyBase * URCVirtualPropertyContainerBase::GetVirtualPropertyByFieldId(const FName InFieldId,const EPropertyBagPropertyType InType) const
```

AST · строки 293–306

```
295 Объявляет — const TArray<URCVirtualPropertyBase*>& VirtualPropertiesByFieldId = GetVirtualPropertiesByFieldId(InFieldId);
297 Перебор — for (URCVirtualPropertyBase* VirtualProperty : VirtualPropertiesByFieldId)
299   Если (VirtualProperty->GetValueType() == InType)
301     Возвращает VirtualProperty
305 Возвращает nullptr
```

<a id="sym-891700"></a>

## URCVirtualPropertyContainerBase::GetVirtualPropertiesByFieldId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 308 · function

```
TArray<URCVirtualPropertyBase * > URCVirtualPropertyContainerBase::GetVirtualPropertiesByFieldId(const FName InFieldId) const
```

AST · строки 308–321

```
310 Объявляет — TArray<URCVirtualPropertyBase*> VirtualPropertiesByFieldId;
312 Перебор — for (URCVirtualPropertyBase* VirtualProperty : VirtualProperties)
314   Если (VirtualProperty->FieldId == InFieldId)
316     Вызывает VirtualPropertiesByFieldId.Add(VirtualProperty)
320 Возвращает VirtualPropertiesByFieldId
```

<a id="sym-891701"></a>

## URCVirtualPropertyContainerBase::GetNumVirtualProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 323 · function

```
int32 URCVirtualPropertyContainerBase::GetNumVirtualProperties() const
```

AST · строки 323–331

```
325 Объявляет — const int32 NumPropertiesInBag = Bag.GetNumPropertiesInBag();
326 Объявляет — const int32 NumVirtualProperties = VirtualProperties.Num();
328 Вызывает check(NumPropertiesInBag == NumVirtualProperties)
330 Возвращает NumPropertiesInBag
```

<a id="sym-891702"></a>

## URCVirtualPropertyContainerBase::GetPropertyBagStruct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 333 · function

```
const UPropertyBag * URCVirtualPropertyContainerBase::GetPropertyBagStruct() const
```

Возвращает результат Bag.GetPropertyBagStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает Bag.GetPropertyBagStruct()
```

<a id="sym-891703"></a>

## URCVirtualPropertyContainerBase::GetPropertyBagMutableValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 338 · function

```
FStructView URCVirtualPropertyContainerBase::GetPropertyBagMutableValue()
```

Возвращает результат Bag.GetMutableValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает Bag.GetMutableValue()
```

<a id="sym-891704"></a>

## URCVirtualPropertyContainerBase::CreateStructOnScope

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 343 · function

```
TSharedPtr<FStructOnScope> URCVirtualPropertyContainerBase::CreateStructOnScope()
```

AST · строки 343–346

```
345 Возвращает MakeShared<FStructOnScope>(Bag.GetPropertyBagStruct(), Bag.GetMutableValue().GetMemory())
```

<a id="sym-891705"></a>

## URCVirtualPropertyContainerBase::SetControllerDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 348 · function

```
FName URCVirtualPropertyContainerBase::SetControllerDisplayName(FGuid InGuid,FName InNewName)
```

AST · строки 348–362

```
350 Если (URCVirtualPropertyBase* Controller = GetVirtualProperty(InGuid))
352   Вызывает Controller->Modify()
354   Вызывает ControllerLabelToIdCache.Remove(Controller->DisplayName)
355   Записывает в Controller->DisplayName значение GenerateUniqueDisplayName(InNewName, this)
356   Вызывает ControllerLabelToIdCache.Add(Controller->DisplayName, Controller->Id)
358   Возвращает Controller->DisplayName
361 Возвращает NAME_None
```

<a id="sym-891706"></a>

## URCVirtualPropertyContainerBase::GenerateUniquePropertyName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 364 · function

```
FName URCVirtualPropertyContainerBase::GenerateUniquePropertyName(const FName & InPropertyName,const EPropertyBagPropertyType InValueType,UObject * InValueTypeObject,const URCVirtualPropertyContainerBase * InContainer)
```

AST · строки 364–373

```
366 Объявляет — FName BaseName = InPropertyName;
367 Если (BaseName.IsNone())
369   Записывает в BaseName значение URCVirtualPropertyBase::GetVirtualPropertyTypeDisplayName(InValueType, InValueTypeObject)
372 Возвращает GenerateUniquePropertyName(BaseName, InContainer)
```

<a id="sym-891707"></a>

## URCVirtualPropertyContainerBase::GenerateUniquePropertyName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 375 · function

```
FName URCVirtualPropertyContainerBase::GenerateUniquePropertyName(const FName & InPropertyName,const URCVirtualPropertyContainerBase * InContainer)
```

AST · строки 375–391

```
377 Объявляет — using namespace UE::RemoteControl;
379 Объявляет — FString PropertyName = InPropertyName.ToString();
380 Объявляет — FString Prefix = PropertyName;
381 Объявляет — FString Number;
382 Вызывает Private::SplitNameAndNumber(Prefix, Number)
385 Цикл с условием — while (InContainer->Bag.FindPropertyDescByName(*PropertyName))
387   Записывает в PropertyName значение FString::Printf(TEXT("%s%s"), *Prefix, Private::IncrementNumber(Number))
390 Возвращает *PropertyName
```

<a id="sym-891708"></a>

## URCVirtualPropertyContainerBase::GenerateUniqueDisplayName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 393 · function

```
FName URCVirtualPropertyContainerBase::GenerateUniqueDisplayName(const FName & InPropertyName,const URCVirtualPropertyContainerBase * InContainer)
```

AST · строки 393–409

```
395 Объявляет — using namespace UE::RemoteControl;
397 Объявляет — FString DisplayName = InPropertyName.ToString();
398 Объявляет — FString Prefix = DisplayName;
399 Объявляет — FString Number;
400 Вызывает Private::SplitNameAndNumber(Prefix, Number)
403 Цикл с условием — while (InContainer->ControllerLabelToIdCache.Contains(*DisplayName))
405   Записывает в DisplayName значение FString::Printf(TEXT("%s%s"), *Prefix, Private::IncrementNumber(Number))
408 Возвращает *DisplayName
```

<a id="sym-891709"></a>

## URCVirtualPropertyContainerBase::UpdateEntityIds

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 411 · function

```
void URCVirtualPropertyContainerBase::UpdateEntityIds(const TMap<FGuid,FGuid> & InEntityIdMap)
```

AST · строки 411–420

```
413 Перебор — for (const TObjectPtr<URCVirtualPropertyBase>& VirtualProperty : VirtualProperties)
415   Если (VirtualProperty)
417     Вызывает VirtualProperty->UpdateEntityIds(InEntityIdMap)
```

<a id="sym-891710"></a>

## URCVirtualPropertyContainerBase::CacheControllersLabels

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 422 · function

```
void URCVirtualPropertyContainerBase::CacheControllersLabels()
```

AST · строки 422–435

```
424 Вызывает ControllerLabelToIdCache.Reset()
425 Перебор — for (const URCVirtualPropertyBase* Controller : VirtualProperties)
427   Если (Controller)
429     Если (!ControllerLabelToIdCache.Contains(Controller->DisplayName))
431       Вызывает ControllerLabelToIdCache.Add(Controller->DisplayName, Controller->Id)
```

<a id="sym-891711"></a>

## URCVirtualPropertyContainerBase::FixAndCacheControllersLabels

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 437 · function

```
void URCVirtualPropertyContainerBase::FixAndCacheControllersLabels()
```

AST · строки 437–457

```
439 Вызывает ControllerLabelToIdCache.Reset()
440 Перебор — for (URCVirtualPropertyBase* Controller : VirtualProperties)
442   Если (Controller)
444     Если (!ControllerLabelToIdCache.Contains(Controller->DisplayName))
446       Вызывает ControllerLabelToIdCache.Add(Controller->DisplayName, Controller->Id)
449     Иначе
451       Объявляет — const FName NewControllerName = GenerateUniqueDisplayName(Controller->DisplayName, this);
452       Записывает в Controller->DisplayName значение NewControllerName
453       Вызывает ControllerLabelToIdCache.Add(NewControllerName, Controller->Id)
```

<a id="sym-891712"></a>

## URCVirtualPropertyContainerBase::PostEditUndo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 460 · function

```
void URCVirtualPropertyContainerBase::PostEditUndo()
```

AST · строки 460–465

```
462 Вызывает Super::PostEditUndo()
464 Вызывает OnVirtualPropertyContainerModifiedDelegate.Broadcast()
```

<a id="sym-891713"></a>

## URCVirtualPropertyContainerBase::OnModifyPropertyValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RCVirtualPropertyContainer.cpp, строка 467 · function

```
void URCVirtualPropertyContainerBase::OnModifyPropertyValue(const FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление MarkPackageDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 467–470

```
469 Вызывает MarkPackageDirty()
```

<a id="sym-891714"></a>

## UE::RemoteControlBinding::IsValidObjectForRebinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 30 · function

```
bool UE::RemoteControlBinding::IsValidObjectForRebinding(UObject * InObject,UWorld * PresetWorld)
```

AST · строки 30–37

```
32 Возвращает InObject && !InObject->IsA<UBillboardComponent>() && InObject->GetName().Find(TEXT("TRASH_")) == INDEX_NONE && InObject->GetPackage() != GetTransientPackage() && InObject->GetWorld() == PresetWorld
```

<a id="sym-891715"></a>

## UE::RemoteControlBinding::IsValidActorForRebinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 39 · function

```
bool UE::RemoteControlBinding::IsValidActorForRebinding(AActor * InActor,UWorld * PresetWorld)
```

AST с фрагментами · строки 39–49

```
41 Фрагмент с неоднозначным синтаксисом — return IsValidObjectForRebinding(InActor, PresetWorld) &&
42 Ветка препроцессора — #if WITH_EDITOR
43   Операция — InActor->IsEditable() && InActor->IsListedInSceneOutliner() && #endif !InActor->IsTemplate() && InActor->GetClass() != ABrush::StaticClass() && // Workaround Brush being listed as visible in the scene outliner even though it's not. !InActor->HasAnyFlags(RF_Transient)
```

<a id="sym-891716"></a>

## UE::RemoteControlBinding::IsValidSubObjectForRebinding

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 51 · function

```
bool UE::RemoteControlBinding::IsValidSubObjectForRebinding(UObject * InComponent,UWorld * PresetWorld)
```

AST · строки 51–67

```
53 Если (!IsValidObjectForRebinding(InComponent, PresetWorld))
55   Возвращает false
58 Если (AActor* OuterActor = InComponent->GetTypedOuter<AActor>())
60   Если (!IsValidActorForRebinding(OuterActor, PresetWorld))
62     Возвращает false
66 Возвращает true
```

<a id="sym-891717"></a>

## UE::RemoteControlBinding::ExtractObjectFromPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 69 · function

```
FString UE::RemoteControlBinding::ExtractObjectFromPath(const FSoftObjectPath & OriginalObjectPath)
```

AST · строки 69–82

```
71 Объявляет — const static FString PersistentLevelString("PersistentLevel.");
72 Объявляет — const int32 PersistentLevelStringLength = PersistentLevelString.Len();
74 Объявляет — const FString& SubPathString = OriginalObjectPath.GetSubPathString();
75 Объявляет — const int32 IndexOfPersistentLevelInfo = SubPathString.Find(PersistentLevelString, ESearchCase::CaseSensitive);
76 Если (IndexOfPersistentLevelInfo == INDEX_NONE)
78   Возвращает TEXT("")
81 Возвращает SubPathString.RightChop(PersistentLevelStringLength)
```

<a id="sym-891718"></a>

## __anon20a17a8e0111::FindObjectInEditorWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 93 · function

```
UObject * __anon20a17a8e0111::FindObjectInEditorWorld(UObject * InObject)
```

AST · строки 93–113

```
95 Объявляет — UObject* CounterpartObject = nullptr;
96 Ветка препроцессора — #if WITH_EDITOR
97   Если (InObject && GEditor)
99     Если (AActor* Actor = Cast<AActor>(InObject))
101       Записывает в CounterpartObject значение EditorUtilities::GetEditorWorldCounterpartActor(Actor)
103     Иначе
103       Если (AActor* Owner = InObject->GetTypedOuter<AActor>())
105         Если (AActor* CounterpartWorldOwner = EditorUtilities::GetEditorWorldCounterpartActor(Owner))
107           Записывает в CounterpartObject значение FindObject<UObject>(CounterpartWorldOwner, *InObject->GetName())
112 Возвращает CounterpartObject ? CounterpartObject : InObject
```

<a id="sym-891719"></a>

## __anon20a17a8e0111::DumpBindings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 115 · function

```
void __anon20a17a8e0111::DumpBindings(const TArray<FString> & Args)
```

AST · строки 115–131

```
117 Если (Args.Num())
119   Если (URemoteControlPreset* Preset = FindFirstObject<URemoteControlPreset>(*Args[0], EFindFirstObjectOptions::EnsureIfAmbiguous))
121     Объявляет — TStringBuilder<1000> Output;
122     Перебор — for (URemoteControlBinding* Binding : Preset->Bindings)
124       Если (GEngine)
126         Вызывает GEngine->Exec(nullptr, *FString::Format(TEXT("obj dump {0} hide=\"actor,object,lighting,movement\""), { Binding->GetPathName() }))
```

<a id="sym-891720"></a>

## URemoteControlBinding::GetLastBoundObjectPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 140 · function

```
FSoftObjectPath URemoteControlBinding::GetLastBoundObjectPath() const
```

AST · строки 140–143

```
142 Возвращает LastBoundObjectPath
```

<a id="sym-891721"></a>

## URemoteControlLevelIndependantBinding::SetBoundObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 145 · function

```
void URemoteControlLevelIndependantBinding::SetBoundObject(const TSoftObjectPtr<UObject> & InObject)
```

Выполняет присваивание BoundObject из InObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 145–148

```
147 Записывает в BoundObject значение InObject
```

<a id="sym-891722"></a>

## URemoteControlLevelIndependantBinding::UnbindObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 150 · function

```
void URemoteControlLevelIndependantBinding::UnbindObject(const TSoftObjectPtr<UObject> & InBoundObject)
```

AST · строки 150–156

```
152 Если (BoundObject == InBoundObject)
154   Вызывает BoundObject.Reset()
```

<a id="sym-891723"></a>

## URemoteControlLevelIndependantBinding::Resolve

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 158 · function

```
UObject * URemoteControlLevelIndependantBinding::Resolve() const
```

Возвращает результат BoundObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает BoundObject.Get()
```

<a id="sym-891724"></a>

## URemoteControlLevelIndependantBinding::ResolveForWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 163 · function

```
UObject * URemoteControlLevelIndependantBinding::ResolveForWorld(const UWorld * InWorld) const
```

Возвращает результат BoundObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает BoundObject.Get()
```

<a id="sym-891725"></a>

## URemoteControlLevelIndependantBinding::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 168 · function

```
bool URemoteControlLevelIndependantBinding::IsValid() const
```

Возвращает результат BoundObject.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает BoundObject.IsValid()
```

<a id="sym-891726"></a>

## URemoteControlLevelIndependantBinding::IsBound

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 173 · function

```
bool URemoteControlLevelIndependantBinding::IsBound(const TSoftObjectPtr<UObject> & Object) const
```

Результат определяет оператор == для левого операнда BoundObject и правого операнда Object.

AST · строки 173–176

```
175 Возвращает BoundObject == Object
```

<a id="sym-891727"></a>

## URemoteControlLevelIndependantBinding::PruneDeletedObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 178 · function

```
bool URemoteControlLevelIndependantBinding::PruneDeletedObjects()
```

AST · строки 178–188

```
180 Если (!BoundObject.IsValid())
182   Вызывает Modify()
183   Вызывает BoundObject.ResetWeakPtr()
184   Возвращает true
187 Возвращает false
```

<a id="sym-891728"></a>

## URemoteControlLevelIndependantBinding::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 190 · function

```
void URemoteControlLevelIndependantBinding::PostLoad()
```

AST · строки 190–197

```
192 Вызывает Super::PostLoad()
193 Если (!LastBoundObjectPath.IsValid())
195   Записывает в LastBoundObjectPath значение BoundObject.ToSoftObjectPath()
```

<a id="sym-891729"></a>

## URemoteControlLevelDependantBinding::SetBoundObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 199 · function

```
void URemoteControlLevelDependantBinding::SetBoundObject(const TSoftObjectPtr<UObject> & InObject)
```

AST · строки 199–213

```
201 Если (ensure(InObject))
203   Объявляет — UObject* EditorObject = FindObjectInEditorWorld(InObject.Get());
204   Объявляет — ULevel* OuterLevel = EditorObject->GetTypedOuter<ULevel>();
205   Записывает в BoundObjectMapByPath.FindOrAdd(OuterLevel) значение EditorObject
206   Записывает в SubLevelSelectionMapByPath.FindOrAdd(OuterLevel->GetWorld()) значение OuterLevel
208   Записывает в Name значение EditorObject->GetName()
209   Записывает в LastBoundObjectPath значение InObject.ToSoftObjectPath()
211   Вызывает UpdateBindingContext(InObject.Get())
```

<a id="sym-891730"></a>

## URemoteControlLevelDependantBinding::SetBoundObject_OverrideContext

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 215 · function

```
void URemoteControlLevelDependantBinding::SetBoundObject_OverrideContext(const TSoftObjectPtr<UObject> & InObject)
```

Передаёт управление SetBoundObject с аргументами InObject. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает SetBoundObject(InObject)
```

<a id="sym-891731"></a>

## URemoteControlLevelDependantBinding::InitializeForNewLevel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 220 · function

```
void URemoteControlLevelDependantBinding::InitializeForNewLevel()
```

AST · строки 220–246

```
222 Объявляет — static const int32 PersistentLevelStrLength = FCString::Strlen(TEXT("PersistentLevel"));
224 Если (!LevelWithLastSuccessfulResolve.IsNull())
226   Если (UWorld* CurrentWorld = GetCurrentWorld())
228     Объявляет — ULevel* CurrentLevel = CurrentWorld->PersistentLevel;
229     Если (BoundObjectMapByPath.Contains(CurrentLevel))
232       Завершает вызов без значения
235     Если (TSoftObjectPtr<UObject>* BoundObjectPtr = BoundObjectMapByPath.Find(LevelWithLastSuccessfulResolve.ToSoftObjectPath()))
238       Объявляет — FSoftObjectPath NewPath = CurrentLevel->GetPathName() + BoundObjectPtr->ToSoftObjectPath().GetSubPathString().RightChop(PersistentLevelStrLength);
239       Если (NewPath.ResolveObject())
241         Вызывает BoundObjectMapByPath.Add(CurrentLevel, TSoftObjectPtr<UObject>{NewPath})
```

<a id="sym-891732"></a>

## URemoteControlLevelDependantBinding::UnbindObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 248 · function

```
void URemoteControlLevelDependantBinding::UnbindObject(const TSoftObjectPtr<UObject> & InBoundObject)
```

AST · строки 248–262

```
250 Цикл — for (auto It = BoundObjectMapByPath.CreateIterator(); It; ++It)
252   Если (It.Value() == InBoundObject)
254     Если (InBoundObject)
256       Вызывает SubLevelSelectionMapByPath.Remove(InBoundObject->GetWorld())
259     Вызывает It.RemoveCurrent()
```

<a id="sym-891733"></a>

## URemoteControlLevelDependantBinding::Resolve

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 264 · function

```
UObject * URemoteControlLevelDependantBinding::Resolve() const
```

AST · строки 264–318

```
266 Объявляет — bool bAllowPIE = true;
269 Объявляет — const URemoteControlPreset* Preset = Cast<URemoteControlPreset>(GetOuter());
270 Если (Preset && Preset->IsEmbeddedPreset())
272   Записывает в bAllowPIE значение false
275 Объявляет — UObject* Object = ResolveForCurrentWorld(bAllowPIE).Get();
277 Если (Object)
279   Если (Object->GetWorld() && Object->GetWorld()->WorldType == EWorldType::PIE)
282     Возвращает Object
285   Если (const AActor* OwnerActor = Object->GetTypedOuter<AActor>())
287     Если (!::IsValid(OwnerActor))
289       Возвращает nullptr
293   Записывает в LevelWithLastSuccessfulResolve значение Object->GetTypedOuter<ULevel>()
294   Если (!LastBoundObjectPath.IsValid())
296     Записывает в LastBoundObjectPath значение FSoftObjectPath(Object)
299   Если (BindingContext.OwnerActorName.IsNone() || (!Object->IsA<AActor>() && !BindingContext.HasValidSubObjectPath()))
301     Вызывает UpdateBindingContext(Object)
305 Ветка препроцессора — #if WITH_EDITOR
306   Если (bAllowPIE)
308     Если (Preset && Preset->SelectedWorld.IsValid())
310       Если (UObject* ObjectToReturn = ResolveForWorld(Preset->SelectedWorld.Get()))
312         Возвращает ObjectToReturn
317 Возвращает Object
```

<a id="sym-891734"></a>

## URemoteControlLevelDependantBinding::ResolveForWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 320 · function

```
UObject * URemoteControlLevelDependantBinding::ResolveForWorld(const UWorld * InWorld) const
```

AST · строки 320–345

```
322 Если (!InWorld)
324   Возвращает nullptr
327 Если (const UPackage* WorldPackage = InWorld->GetPackage())
329   Объявляет — const UObject* CurrentResolvedObject = ResolveForCurrentWorld(true).Get();
330   Объявляет — FSoftObjectPath ObjectPath = CurrentResolvedObject;
331   Записывает в ObjectPath значение FSoftObjectPath(FTopLevelAssetPath(WorldPackage->GetFName(), ObjectPath.GetAssetFName()), ObjectPath.GetSubPathString())
333   Если (UObject* ResolvedObject = ObjectPath.ResolveObject())
335     Возвращает ResolvedObject
338   Если (UObject* LoadedObject = ObjectPath.TryLoad())
340     Возвращает LoadedObject
344 Возвращает nullptr
```

<a id="sym-891735"></a>

## URemoteControlLevelDependantBinding::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 347 · function

```
bool URemoteControlLevelDependantBinding::IsValid() const
```

AST · строки 347–350

```
349 Возвращает BoundObjectMapByPath.Num() > 0
```

<a id="sym-891736"></a>

## URemoteControlLevelDependantBinding::IsBound

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 352 · function

```
bool URemoteControlLevelDependantBinding::IsBound(const TSoftObjectPtr<UObject> & Object) const
```

AST · строки 352–363

```
354 Перебор — for (const TPair<FSoftObjectPath, TSoftObjectPtr<UObject>>& Pair : BoundObjectMapByPath)
356   Если (Pair.Value == Object)
358     Возвращает true
362 Возвращает false
```

<a id="sym-891737"></a>

## URemoteControlLevelDependantBinding::PruneDeletedObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 365 · function

```
bool URemoteControlLevelDependantBinding::PruneDeletedObjects()
```

AST · строки 365–388

```
367 Если (!ResolveForCurrentWorld())
369   Если (UWorld* World = GetCurrentWorld())
371     Если (const TSoftObjectPtr<ULevel>* LastLevelForBinding = SubLevelSelectionMapByPath.Find(World))
373       Объявляет — const FSoftObjectPath& LevelPath = LastLevelForBinding->ToSoftObjectPath();
374       Объявляет — const TSoftObjectPtr<UObject>* BoundObject = BoundObjectMapByPath.Find(LevelPath);
376       Если (!BoundObject || !*BoundObject)
378         Вызывает Modify()
379         Вызывает BoundObjectMapByPath.Remove(LevelPath)
380         Вызывает SubLevelSelectionMapByPath.Remove(World)
381         Возвращает true
387 Возвращает false
```

<a id="sym-891738"></a>

## URemoteControlLevelDependantBinding::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 390 · function

```
void URemoteControlLevelDependantBinding::PostLoad()
```

AST с фрагментами · строки 390–422

```
392 Вызывает Super::PostLoad()
394 Ветка препроцессора — #if WITH_EDITOR
395   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (BoundObjectMap_DEPRECATED.Num() > 0)
399   Перебор — for (const TPair<TSoftObjectPtr<ULevel>, TSoftObjectPtr<UObject>>& Pair : BoundObjectMap_DEPRECATED)
401     Вызывает BoundObjectMapByPath.Add(Pair.Key.ToSoftObjectPath(), Pair.Value)
403   Вызывает BoundObjectMap_DEPRECATED.Empty()
406   Если (SubLevelSelectionMap_DEPRECATED.Num() > 0)
408     Перебор — for (const TPair<TSoftObjectPtr<UWorld>, TSoftObjectPtr<ULevel>>& Pair : SubLevelSelectionMap_DEPRECATED)
410       Вызывает SubLevelSelectionMapByPath.Add(Pair.Key.ToSoftObjectPath(), Pair.Value)
412     Вызывает SubLevelSelectionMap_DEPRECATED.Empty()
415   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
418 Если (!LastBoundObjectPath.IsValid())
420   Записывает в LastBoundObjectPath значение BoundObjectMapByPath.FindRef(LevelWithLastSuccessfulResolve.ToSoftObjectPath()).ToSoftObjectPath()
```

<a id="sym-891739"></a>

## URemoteControlLevelDependantBinding::ResolveForCurrentWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 424 · function

```
TSoftObjectPtr<UObject> URemoteControlLevelDependantBinding::ResolveForCurrentWorld(bool bAllowPIE) const
```

AST · строки 424–495

```
430 Если (UWorld* World = GetCurrentWorld(bAllowPIE))
432   Объявляет — FSoftObjectPath LevelPath = World;
433   Ветка препроцессора — #if WITH_EDITOR
435     Если (bAllowPIE && World->WorldType == EWorldType::PIE)
437       Объявляет — FString PIEPackageName = World->GetPackage()->GetPathName();
438       Объявляет — FString OriginalPackage = UWorld::StripPIEPrefixFromPackageName(PIEPackageName, World->StreamingLevelsPrefix);
439       Объявляет — FTopLevelAssetPath TopLevelAssetPath(FName(OriginalPackage), World->GetFName());
441       Записывает в LevelPath значение FSoftObjectPath(TopLevelAssetPath)
445   Если (TSoftObjectPtr<ULevel>* LastBindingLevel = SubLevelSelectionMapByPath.Find(LevelPath))
447     Если (const TSoftObjectPtr<UObject>* ObjectPtr = BoundObjectMapByPath.Find(LastBindingLevel->ToSoftObjectPath()))
449       Если (*ObjectPtr)
451         Возвращает *ObjectPtr
454       Ветка препроцессора — #if WITH_EDITOR
455         Если (bAllowPIE && World->WorldType == EWorldType::PIE)
457           Объявляет — bool bPathToActor = true;
459           Объявляет — FString ActorName = UE::RemoteControlBinding::ExtractObjectFromPath(ObjectPtr->ToSoftObjectPath());
460           Если (!ActorName.IsEmpty())
462             Если (UObject* SimWorldObject = FindObject<UObject>(World->PersistentLevel, *ActorName, EFindObjectFlags::None))
464               Если ((SimWorldObject->IsA<AActor>() && GEditor->ObjectsThatExistInEditorWorld.Get(SimWorldObject)) || (GEditor->ObjectsThatExistInEditorWorld.Get(SimWorldObject->GetTypedOuter<AActor>())))
467                 Возвращает SimWorldObject
480   Цикл — for (auto LevelIt = World->GetLevelIterator(); LevelIt; ++LevelIt)
482     Объявляет — const TSoftObjectPtr<ULevel>& WeakLevel = *LevelIt;
483     Если (const TSoftObjectPtr<UObject>* ObjectPtr = BoundObjectMapByPath.Find(WeakLevel.ToSoftObjectPath()))
485       Если (*ObjectPtr)
487         Записывает в SubLevelSelectionMapByPath.FindOrAdd(World) значение WeakLevel
488         Возвращает *ObjectPtr
494 Возвращает nullptr
```

<a id="sym-891740"></a>

## URemoteControlLevelDependantBinding::UpdateBindingContext

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 497 · function

```
void URemoteControlLevelDependantBinding::UpdateBindingContext(UObject * InObject) const
```

AST · строки 497–518

```
499 Если (InObject)
501   Записывает в BindingContext.SupportedClass значение InObject->GetClass()
503   Если (InObject->IsA<AActor>())
505     Записывает в BindingContext.OwnerActorClass значение InObject->GetClass()
506     Записывает в BindingContext.OwnerActorName значение InObject->GetFName()
508   Иначе
510     Объявляет — AActor* Owner = InObject->GetTypedOuter<AActor>();
511     Вызывает check(Owner)
512     Записывает в BindingContext.ComponentName значение InObject->GetFName()
513     Записывает в BindingContext.SubObjectPath значение InObject->GetPathName(Owner)
514     Записывает в BindingContext.OwnerActorClass значение Owner->GetClass()
515     Записывает в BindingContext.OwnerActorName значение Owner->GetFName()
```

<a id="sym-891741"></a>

## URemoteControlLevelDependantBinding::GetSupportedOwnerClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 520 · function

```
UClass * URemoteControlLevelDependantBinding::GetSupportedOwnerClass() const
```

Возвращает результат BindingContext.OwnerActorClass.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 520–523

```
522 Возвращает BindingContext.OwnerActorClass.LoadSynchronous()
```

<a id="sym-891742"></a>

## URemoteControlLevelDependantBinding::GetCurrentWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 525 · function

```
UWorld * URemoteControlLevelDependantBinding::GetCurrentWorld(bool bAllowPIE) const
```

AST · строки 525–530

```
527 Объявляет — URemoteControlPreset* Preset = Cast<URemoteControlPreset>(GetOuter());
529 Возвращает URemoteControlPreset::GetWorld(Preset, bAllowPIE)
```

<a id="sym-891743"></a>

## URemoteControlLevelDependantBinding::SetBoundObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlBinding.cpp, строка 532 · function

```
void URemoteControlLevelDependantBinding::SetBoundObject(const TSoftObjectPtr<ULevel> & Level,const TSoftObjectPtr<UObject> & BoundObject)
```

AST · строки 532–543

```
534 Записывает в BoundObjectMapByPath.FindOrAdd(Level.ToSoftObjectPath()) значение BoundObject
535 Объявляет — const FSoftObjectPath& Path = BoundObject.ToSoftObjectPath();
536 Объявляет — const FString& SubPath = Path.GetSubPathString();
537 Объявляет — FString LeftPart;
538 Объявляет — FString ObjectName;
539 Вызывает SubPath.Split(TEXT("."), &LeftPart, &ObjectName, ESearchCase::Type::IgnoreCase, ESearchDir::FromEnd)
540 Вызывает ensure(ObjectName.Len())
541 Записывает в Name значение MoveTemp(ObjectName)
542 Записывает в LastBoundObjectPath значение BoundObject.ToSoftObjectPath()
```

<a id="sym-891744"></a>

## FRemoteControlEntity::GetBoundObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlEntity.cpp, строка 9 · function

```
TArray<UObject * > FRemoteControlEntity::GetBoundObjects() const
```

AST · строки 9–19

```
11 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRemoteControlEntity::GetBoundObjects)
12 Объявляет — TArray<UObject*> ResolvedObjects;
13 Вызывает ResolvedObjects.Reserve(Bindings.Num())
14 Вызывает Algo::TransformIf(Bindings, ResolvedObjects, [](TWeakObjectPtr<URemoteControlBinding> WeakBinding) { return WeakBinding.IsValid(); }, [](TWeakObjectPtr<URemoteControlBinding> WeakBinding) { return WeakBinding->Resolve(); })
18 Возвращает ResolvedObjects.FilterByPredicate([](const UObject* Object){ return !!Object; })
```

<a id="sym-891745"></a>

## FRemoteControlEntity::GetBoundObjects::__anon327931d00102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlEntity.cpp, строка 15 · function

```
FRemoteControlEntity::GetBoundObjects::__anon327931d00102(TWeakObjectPtr<URemoteControlBinding> WeakBinding)
```

Лямбда AST · строки 15–15

```
15 Захват лямбды — []
15 Возвращает WeakBinding.IsValid()
```

<a id="sym-891746"></a>

## FRemoteControlEntity::GetBoundObjects::__anon327931d00202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlEntity.cpp, строка 16 · function

```
FRemoteControlEntity::GetBoundObjects::__anon327931d00202(TWeakObjectPtr<URemoteControlBinding> WeakBinding)
```

Лямбда AST · строки 16–16

```
16 Захват лямбды — []
16 Возвращает WeakBinding->Resolve()
```

<a id="sym-891747"></a>

## FRemoteControlEntity::GetBoundObjects::__anon327931d00302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlEntity.cpp, строка 18 · function

```
FRemoteControlEntity::GetBoundObjects::__anon327931d00302(const UObject* Object)
```

Лямбда AST · строки 18–18

```
18 Захват лямбды — []
18 Возвращает !!Object
```

<a id="sym-891748"></a>

## FRemoteControlEntity::GetBoundObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlEntity.cpp, строка 21 · function

```
UObject * FRemoteControlEntity::GetBoundObject() const
```

AST · строки 21–31

```
23 Объявляет — TArray<UObject*> ResolvedObjects;
24 Вызывает ResolvedObjects.Reserve(Bindings.Num())
25 Вызывает Algo::TransformIf(Bindings, ResolvedObjects, [](TWeakObjectPtr<URemoteControlBinding> WeakBinding) { return WeakBinding.IsValid(); }, [](TWeakObjectPtr<URemoteControlBinding> WeakBinding) { return WeakBinding->Resolve(); })
29 Объявляет — UObject** Obj = ResolvedObjects.FindByPredicate([](const UObject* Object) { return !!Object; });
30 Возвращает Obj ? *Obj : nullptr
```

<a id="sym-891749"></a>

## FRemoteControlEntity::GetBoundObject::__anon327931d00402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlEntity.cpp, строка 26 · function

```
FRemoteControlEntity::GetBoundObject::__anon327931d00402(TWeakObjectPtr<URemoteControlBinding> WeakBinding)
```

Лямбда AST · строки 26–26

```
26 Захват лямбды — []
26 Возвращает WeakBinding.IsValid()
```

<a id="sym-891750"></a>

## FRemoteControlEntity::GetBoundObject::__anon327931d00502

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlEntity.cpp, строка 27 · function

```
FRemoteControlEntity::GetBoundObject::__anon327931d00502(TWeakObjectPtr<URemoteControlBinding> WeakBinding)
```

Лямбда AST · строки 27–27

```
27 Захват лямбды — []
27 Возвращает WeakBinding->Resolve()
```

<a id="sym-891751"></a>

## FRemoteControlEntity::GetBoundObject::__anon327931d00602

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlEntity.cpp, строка 29 · function

```
FRemoteControlEntity::GetBoundObject::__anon327931d00602(const UObject* Object)
```

Лямбда AST · строки 29–29

```
29 Захват лямбды — []
29 Возвращает !!Object
```

<a id="sym-891752"></a>

## FRemoteControlEntity::GetBoundObjectForWorld

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlEntity.cpp, строка 33 · function

```
UObject * FRemoteControlEntity::GetBoundObjectForWorld(const UWorld * InWorld) const
```

AST · строки 33–46

```
35 Если (Bindings.IsEmpty())
37   Возвращает nullptr
40 Если (!Bindings[0].IsValid() || Bindings[0].IsStale())
42   Возвращает nullptr
45 Возвращает Bindings[0]->ResolveForWorld(InWorld)
```

<a id="sym-891753"></a>

## FRemoteControlEntity::GetBindings

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlEntity.cpp, строка 48 · function

```
const TArray<TWeakObjectPtr<URemoteControlBinding>> & FRemoteControlEntity::GetBindings() const
```

Границы Ctags · строки 48–51

```
50 Возвращает Bindings
```

<a id="sym-891754"></a>

## FRemoteControlEntity::GetMetadata

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlEntity.cpp, строка 53 · function

```
const TMap<FName,FString> & FRemoteControlEntity::GetMetadata() const
```

Границы Ctags · строки 53–56

```
55 Возвращает UserMetadata
```

<a id="sym-891755"></a>

## FRemoteControlEntity::RemoveMetadataEntry

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlEntity.cpp, строка 58 · function

```
void FRemoteControlEntity::RemoveMetadataEntry(FName Key)
```

AST · строки 58–62

```
60 Вызывает UserMetadata.Remove(Key)
61 Вызывает OnEntityModifiedDelegate.ExecuteIfBound(Id)
```

<a id="sym-891756"></a>

## FRemoteControlEntity::SetMetadataValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlEntity.cpp, строка 64 · function

```
void FRemoteControlEntity::SetMetadataValue(FName Key,FString Value)
```

AST · строки 64–68

```
66 Записывает в UserMetadata.FindOrAdd(Key) значение Value
67 Вызывает OnEntityModifiedDelegate.ExecuteIfBound(Id)
```

<a id="sym-891757"></a>

## FRemoteControlEntity::BindObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlEntity.cpp, строка 70 · function

```
void FRemoteControlEntity::BindObject(UObject * InObjectToBind)
```

AST · строки 70–103

```
72 Если (!InObjectToBind)
74   Завершает вызов без значения
77 Если (Bindings.Num() == 0)
79   Вызывает Bindings.Emplace(Owner->FindOrAddBinding(InObjectToBind))
81 Иначе
85   Если (URemoteControlBinding* MatchingBinding = Owner->FindMatchingBinding(Bindings[0].Get(), InObjectToBind))
87     Записывает в Bindings[0] значение MatchingBinding
89   Иначе
91     Записывает в Bindings[0] значение DuplicateObject<URemoteControlBinding>(Bindings[0].Get(), Owner.Get())
92     Вызывает Owner->Bindings.Add(Bindings[0].Get())
93     Вызывает Bindings[0]->SetBoundObject(InObjectToBind)
101 Вызывает Owner->OnEntityRebind().Broadcast(Id)
102 Вызывает OnEntityModifiedDelegate.ExecuteIfBound(Id)
```

<a id="sym-891758"></a>

## FRemoteControlEntity::IsBound

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlEntity.cpp, строка 105 · function

```
bool FRemoteControlEntity::IsBound() const
```

AST · строки 105–108

```
107 Возвращает GetBoundObjects().Num() > 0
```

<a id="sym-891759"></a>

## FRemoteControlEntity::GetLastBindingPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlEntity.cpp, строка 110 · function

```
FSoftObjectPath FRemoteControlEntity::GetLastBindingPath() const
```

AST · строки 110–123

```
112 Объявляет — FSoftObjectPath Path;
113 Перебор — for (const TWeakObjectPtr<URemoteControlBinding>& Binding : Bindings)
115   Если (Binding.IsValid())
117     Записывает в Path значение Binding->GetLastBoundObjectPath()
118     Выходит из ближайшего цикла или switch — break;
122 Возвращает Path
```

<a id="sym-891760"></a>

## FRemoteControlEntity::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlEntity.cpp, строка 125 · function

```
bool FRemoteControlEntity::operator ==(const FRemoteControlEntity & InEntity) const
```

Результат определяет оператор == для левого операнда Id и правого операнда InEntity.Id.

AST · строки 125–128

```
127 Возвращает Id == InEntity.Id
```

<a id="sym-891761"></a>

## FRemoteControlEntity::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlEntity.cpp, строка 130 · function

```
bool FRemoteControlEntity::operator ==(FGuid InEntityId) const
```

Результат определяет оператор == для левого операнда Id и правого операнда InEntityId.

AST · строки 130–133

```
132 Возвращает Id == InEntityId
```

<a id="sym-891762"></a>

## FRemoteControlEntity::FRemoteControlEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlEntity.cpp, строка 135 · function

```
FRemoteControlEntity::FRemoteControlEntity(URemoteControlPreset * InPreset,FName InLabel,const TArray<URemoteControlBinding * > & InBindings)
```

AST · строки 135–141

```
136 Инициализирует — : Owner(InPreset) , Label(InLabel) , Id(FGuid::NewGuid())
140 Вызывает Bindings.Append(InBindings)
```

<a id="sym-891763"></a>

## FRemoteControlEntity::GetStruct

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlEntity.cpp, строка 143 · function

```
const UScriptStruct * FRemoteControlEntity::GetStruct() const
```

AST · строки 143–150

```
145 Если (URemoteControlPreset* Preset = Owner.Get())
147   Возвращает Preset->GetExposedEntityType(Id)
149 Возвращает nullptr
```

<a id="sym-891764"></a>

## FRemoteControlEntity::Rename

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlEntity.cpp, строка 152 · function

```
FName FRemoteControlEntity::Rename(FName NewLabel)
```

AST · строки 152–163

```
154 Если (URemoteControlPreset* Preset = Owner.Get())
156   Вызывает Preset->Modify()
157   Объявляет — FName NewName = Preset->RenameExposedEntity(Id, NewLabel);
158   Возвращает NewName
161 Вызывает checkNoEntry()
162 Возвращает NAME_None
```

<a id="sym-891765"></a>

## GetTypeHash

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlEntity.cpp, строка 165 · function

```
uint32 GetTypeHash(const FRemoteControlEntity & InEntity)
```

Возвращает результат GetTypeHash с аргументами InEntity.Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает GetTypeHash(InEntity.Id)
```

<a id="sym-891766"></a>

## URemoteControlExposeRegistry::GetExposedEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 15 · function

```
TArray<TSharedPtr<const FRemoteControlEntity>> URemoteControlExposeRegistry::GetExposedEntities() const
```

AST · строки 15–30

```
17 Объявляет — TArray<TSharedPtr<const FRemoteControlEntity>> Entities;
19 Вызывает Algo::TransformIf(ExposedEntitiesArray, Entities, [](const FRCEntityWrapper& Wrapper) { return Wrapper.IsValid(); }, [](const FRCEntityWrapper& Wrapper) { return Wrapper.Get(); })
29 Возвращает Entities
```

<a id="sym-891767"></a>

## URemoteControlExposeRegistry::GetExposedEntities::__anonb19af6c00102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 21 · function

```
URemoteControlExposeRegistry::GetExposedEntities::__anonb19af6c00102(const FRCEntityWrapper& Wrapper)
```

Лямбда AST · строки 21–23

```
20 Захват лямбды — []
22 Возвращает Wrapper.IsValid()
```

<a id="sym-891768"></a>

## URemoteControlExposeRegistry::GetExposedEntities::__anonb19af6c00202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 25 · function

```
URemoteControlExposeRegistry::GetExposedEntities::__anonb19af6c00202(const FRCEntityWrapper& Wrapper)
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — []
26 Возвращает Wrapper.Get()
```

<a id="sym-891769"></a>

## URemoteControlExposeRegistry::GetExposedEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 32 · function

```
TArray<TSharedPtr<const FRemoteControlEntity>> URemoteControlExposeRegistry::GetExposedEntities(UScriptStruct * EntityType) const
```

AST · строки 32–46

```
34 Вызывает check(EntityType->IsChildOf(FRemoteControlEntity::StaticStruct()))
35 Объявляет — TArray<TSharedPtr<const FRemoteControlEntity>> Entities;
37 Перебор — for (const FRCEntityWrapper& Wrapper : ExposedEntitiesArray)
39   Если (Wrapper.IsValid() && Wrapper.GetType()->IsChildOf(EntityType))
41     Вызывает Entities.Add(Wrapper.Get())
45 Возвращает Entities
```

<a id="sym-891770"></a>

## URemoteControlExposeRegistry::GetExposedEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 48 · function

```
TArray<TSharedPtr<FRemoteControlEntity>> URemoteControlExposeRegistry::GetExposedEntities(UScriptStruct * EntityType)
```

AST · строки 48–62

```
50 Вызывает check(EntityType->IsChildOf(FRemoteControlEntity::StaticStruct()))
51 Объявляет — TArray<TSharedPtr<FRemoteControlEntity>> Entities;
53 Перебор — for (FRCEntityWrapper& Wrapper : ExposedEntitiesArray)
55   Если (Wrapper.IsValid() && Wrapper.GetType()->IsChildOf(EntityType))
57     Вызывает Entities.Add(Wrapper.Get())
61 Возвращает Entities
```

<a id="sym-891771"></a>

## URemoteControlExposeRegistry::GetExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 64 · function

```
TSharedPtr<const FRemoteControlEntity> URemoteControlExposeRegistry::GetExposedEntity(const FGuid & ExposedEntityId,const UScriptStruct * EntityType) const
```

AST · строки 64–67

```
66 Возвращает const_cast<URemoteControlExposeRegistry*>(this)->GetExposedEntity(ExposedEntityId, EntityType)
```

<a id="sym-891772"></a>

## URemoteControlExposeRegistry::GetExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 69 · function

```
TSharedPtr<FRemoteControlEntity> URemoteControlExposeRegistry::GetExposedEntity(const FGuid & ExposedEntityId,const UScriptStruct * EntityType)
```

AST · строки 69–80

```
71 Если (FRCEntityWrapper* Wrapper = Algo::Find(ExposedEntitiesArray, ExposedEntityId))
73   Если (Wrapper->IsValid() && Wrapper->GetType()->IsChildOf(EntityType))
75     Возвращает Wrapper->Get()
79 Возвращает nullptr
```

<a id="sym-891773"></a>

## URemoteControlExposeRegistry::GetExposedEntityType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 82 · function

```
const UScriptStruct * URemoteControlExposeRegistry::GetExposedEntityType(const FGuid & ExposedEntityId) const
```

AST · строки 82–90

```
84 Если (const FRCEntityWrapper* Wrapper = Algo::Find(ExposedEntitiesArray, ExposedEntityId))
86   Возвращает Wrapper->GetType()
89 Возвращает nullptr
```

<a id="sym-891774"></a>

## URemoteControlExposeRegistry::IsEmpty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 92 · function

```
const bool URemoteControlExposeRegistry::IsEmpty() const
```

Возвращает результат ExposedEntitiesArray.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает ExposedEntitiesArray.IsEmpty()
```

<a id="sym-891775"></a>

## URemoteControlExposeRegistry::AddExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 97 · function

```
TSharedPtr<FRemoteControlEntity> URemoteControlExposeRegistry::AddExposedEntity(FRemoteControlEntity && EntityToExpose,UScriptStruct * EntityType)
```

AST · строки 97–105

```
99 Вызывает LabelToIdCache.Add(EntityToExpose.GetLabel(), EntityToExpose.GetId())
100 Объявляет — FRCEntityWrapper Wrapper{ MoveTemp(EntityToExpose), EntityType};
101 Объявляет — TSharedPtr<FRemoteControlEntity> Entity = Wrapper.Get();
102 Вызывает ExposedEntitiesArray.Add(MoveTemp(Wrapper))
103 Вызывает ExposedTypes.Add(EntityType)
104 Возвращает Entity
```

<a id="sym-891776"></a>

## URemoteControlExposeRegistry::RemoveExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 107 · function

```
void URemoteControlExposeRegistry::RemoveExposedEntity(const FGuid & Id)
```

AST · строки 107–122

```
109 Объявляет — uint32 Hash = GetTypeHash(Id);
110 Если (const FRCEntityWrapper* Wrapper = Algo::Find(ExposedEntitiesArray, Id))
112   Если (TSharedPtr<const FRemoteControlEntity> Entity = Wrapper->Get())
114     Вызывает LabelToIdCache.Remove(Entity->GetLabel())
116   Вызывает ExposedEntitiesArray.SetNum(Algo::StableRemoveIf(ExposedEntitiesArray, [&Id](const FRCEntityWrapper& EntityWrapper) { return EntityWrapper.Get()->GetId() == Id; }))
```

<a id="sym-891777"></a>

## URemoteControlExposeRegistry::RemoveExposedEntity::__anonb19af6c00302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 118 · function

```
URemoteControlExposeRegistry::RemoveExposedEntity::__anonb19af6c00302(const FRCEntityWrapper& EntityWrapper)
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — [&Id]
119 Возвращает EntityWrapper.Get()->GetId() == Id
```

<a id="sym-891778"></a>

## URemoteControlExposeRegistry::RenameExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 124 · function

```
FName URemoteControlExposeRegistry::RenameExposedEntity(const FGuid & Id,FName NewLabel)
```

AST · строки 124–134

```
126 Если (TSharedPtr<FRemoteControlEntity> Entity = GetEntity(Id))
128   Вызывает LabelToIdCache.Remove(Entity->GetLabel())
129   Записывает в Entity->Label значение GenerateUniqueLabel(NewLabel)
130   Вызывает LabelToIdCache.Add(Entity->GetLabel(), Id)
131   Возвращает Entity->GetLabel()
133 Возвращает NAME_None
```

<a id="sym-891779"></a>

## URemoteControlExposeRegistry::GetExposedEntityId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 136 · function

```
FGuid URemoteControlExposeRegistry::GetExposedEntityId(FName EntityLabel) const
```

AST · строки 136–143

```
138 Если (const FGuid* EntityId = LabelToIdCache.Find(EntityLabel))
140   Возвращает *EntityId
142 Возвращает FGuid()
```

<a id="sym-891780"></a>

## URemoteControlExposeRegistry::GenerateUniqueLabel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 145 · function

```
FName URemoteControlExposeRegistry::GenerateUniqueLabel(FName BaseName) const
```

AST · строки 145–166

```
148 Если (!LabelToIdCache.Contains(BaseName))
150   Возвращает BaseName
154 Цикл — for (uint32 Index = 1; Index < 1000; ++Index)
156   Объявляет — const FName Candidate = FName(*FString::Printf(TEXT("%s (%d)"), *BaseName.ToString(), Index));
157   Если (!LabelToIdCache.Contains(Candidate))
159     Возвращает Candidate
164 Вызывает checkNoEntry()
165 Возвращает NAME_None
```

<a id="sym-891781"></a>

## URemoteControlExposeRegistry::Serialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 168 · function

```
void URemoteControlExposeRegistry::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 168–189

```
170 Вызывает Super::Serialize(Ar)
172 Вызывает Ar.UsingCustomVersion(FRemoteControlObjectVersion::GUID)
174 Ветка препроцессора — #if WITH_EDITORONLY_DATA
175   Если (Ar.IsLoading())
177     Если (Ar.CustomVer(FRemoteControlObjectVersion::GUID) < FRemoteControlObjectVersion::ChangedExposedEntitiesSetToAnOrderedTArray)
179       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Algo::Transform(ExposedEntities_DEPRECATED, ExposedEntitiesArray, [](const FRCEntityWrapper& EntityWrapper) { return EntityWrapper; });
185       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-891782"></a>

## URemoteControlExposeRegistry::Serialize::__anonb19af6c00402

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 182 · function

```
URemoteControlExposeRegistry::Serialize::__anonb19af6c00402(const FRCEntityWrapper& EntityWrapper)
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — []
183 Возвращает EntityWrapper
```

<a id="sym-891783"></a>

## URemoteControlExposeRegistry::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 191 · function

```
void URemoteControlExposeRegistry::PostLoad()
```

AST · строки 191–195

```
193 Вызывает Super::PostLoad()
194 Вызывает CacheLabels()
```

<a id="sym-891784"></a>

## URemoteControlExposeRegistry::PostDuplicate

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 197 · function

```
void URemoteControlExposeRegistry::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 197–201

```
199 Вызывает UObject::PostDuplicate(bDuplicateForPIE)
200 Вызывает CacheLabels()
```

<a id="sym-891785"></a>

## URemoteControlExposeRegistry::GetEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 203 · function

```
TSharedPtr<FRemoteControlEntity> URemoteControlExposeRegistry::GetEntity(const FGuid & EntityId)
```

AST · строки 203–212

```
206 Если (FRCEntityWrapper* Wrapper = Algo::Find(ExposedEntitiesArray, EntityId))
208   Возвращает Wrapper->Get()
211 Возвращает nullptr
```

<a id="sym-891786"></a>

## URemoteControlExposeRegistry::GetEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 214 · function

```
TSharedPtr<const FRemoteControlEntity> URemoteControlExposeRegistry::GetEntity(const FGuid & EntityId) const
```

AST · строки 214–217

```
216 Возвращает const_cast<URemoteControlExposeRegistry*>(this)->GetEntity(EntityId)
```

<a id="sym-891787"></a>

## URemoteControlExposeRegistry::CacheLabels

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 219 · function

```
void URemoteControlExposeRegistry::CacheLabels()
```

AST · строки 219–229

```
221 Вызывает LabelToIdCache.Reset()
222 Перебор — for (const FRCEntityWrapper& Wrapper : ExposedEntitiesArray)
224   Если (TSharedPtr<const FRemoteControlEntity> Entity = Wrapper.Get())
226     Вызывает LabelToIdCache.Add(Entity->GetLabel(), Entity->GetId())
```

<a id="sym-891788"></a>

## FRCEntityWrapper::FRCEntityWrapper

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 231 · function

```
FRCEntityWrapper::FRCEntityWrapper(const FRemoteControlEntity & InEntity,UScriptStruct * InEntityType)
```

AST · строки 231–237

```
233 Записывает в WrappedEntity значение MakeShareable<FRemoteControlEntity>((FRemoteControlEntity*)FMemory::Malloc(InEntityType->GetStructureSize(), InEntityType->GetMinAlignment()))
234 Вызывает InEntityType->InitializeStruct(WrappedEntity.Get())
235 Вызывает InEntityType->CopyScriptStruct(WrappedEntity.Get(), &InEntity)
236 Записывает в EntityType значение InEntityType
```

<a id="sym-891789"></a>

## FRCEntityWrapper::Get

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 239 · function

```
TSharedPtr<FRemoteControlEntity> FRCEntityWrapper::Get()
```

AST · строки 239–242

```
241 Возвращает WrappedEntity
```

<a id="sym-891790"></a>

## FRCEntityWrapper::Get

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 244 · function

```
TSharedPtr<const FRemoteControlEntity> FRCEntityWrapper::Get() const
```

AST · строки 244–247

```
246 Возвращает WrappedEntity
```

<a id="sym-891791"></a>

## FRCEntityWrapper::GetType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 249 · function

```
const UScriptStruct * FRCEntityWrapper::GetType() const
```

AST · строки 249–252

```
251 Возвращает EntityType
```

<a id="sym-891792"></a>

## FRCEntityWrapper::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 254 · function

```
bool FRCEntityWrapper::IsValid() const
```

AST · строки 254–257

```
256 Возвращает WrappedEntity && EntityType
```

<a id="sym-891793"></a>

## FRCEntityWrapper::Serialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 259 · function

```
bool FRCEntityWrapper::Serialize(FArchive & Ar)
```

AST · строки 259–288

```
261 Если (Ar.IsSaving())
263   Если (IsValid())
265     Объявляет — FSoftObjectPath Path{ EntityType };
266     Вызывает Path.Serialize(Ar)
267     Вызывает EntityType->SerializeItem(Ar, (uint8*)WrappedEntity.Get(), nullptr)
270 Иначе
270   Если (Ar.IsLoading())
272     Объявляет — FSoftObjectPath StructPath;
273     Вызывает StructPath.Serialize(Ar)
275     Если (UObject* StructObject = StructPath.TryLoad())
277       Если (UScriptStruct* ScriptStruct = static_cast<UScriptStruct*>(StructObject))
279         Записывает в EntityType значение ScriptStruct
280         Записывает в WrappedEntity значение MakeShareable<FRemoteControlEntity>((FRemoteControlEntity*)FMemory::Malloc(EntityType->GetStructureSize(), EntityType->GetMinAlignment()))
281         Вызывает EntityType->InitializeStruct(WrappedEntity.Get())
282         Вызывает EntityType->SerializeItem(Ar, (uint8*)WrappedEntity.Get(), nullptr)
287 Возвращает true
```

<a id="sym-891794"></a>

## FRCEntityWrapper::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 290 · function

```
bool FRCEntityWrapper::operator ==(const FGuid & WrappedId) const
```

AST · строки 290–298

```
292 Если (!IsValid())
294   Возвращает false
297 Возвращает WrappedEntity->GetId() == WrappedId
```

<a id="sym-891795"></a>

## FRCEntityWrapper::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 300 · function

```
bool FRCEntityWrapper::operator ==(const FRCEntityWrapper & Other) const
```

AST · строки 300–307

```
302 Если (IsValid() && Other.IsValid())
304   Возвращает WrappedEntity->GetId() == Other.WrappedEntity->GetId()
306 Возвращает false
```

<a id="sym-891796"></a>

## GetTypeHash

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.cpp, строка 309 · function

```
uint32 GetTypeHash(const FRCEntityWrapper & Wrapper)
```

AST · строки 309–312

```
311 Возвращает Wrapper.EntityType->GetStructTypeHash(Wrapper.WrappedEntity.Get())
```

<a id="sym-891797"></a>

## FRCEntityWrapper::FRCEntityWrapper

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 22 · prototype

```
FRCEntityWrapper::FRCEntityWrapper()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891798"></a>

## FRCEntityWrapper::FRCEntityWrapper

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 24 · prototype

```
FRCEntityWrapper::FRCEntityWrapper(const FRemoteControlEntity & InEntity,UScriptStruct * InEntityType)
```

[Разбор связанной реализации](symbols-0892.md#sym-891788)

<a id="sym-891799"></a>

## FRCEntityWrapper::Get

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 27 · prototype

```
TSharedPtr<FRemoteControlEntity> FRCEntityWrapper::Get()
```

[Разбор связанной реализации](symbols-0892.md#sym-891789)

Комментарий исходника

```
Get the wrapped entity.
```

<a id="sym-891800"></a>

## FRCEntityWrapper::Get

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 30 · prototype

```
TSharedPtr<const FRemoteControlEntity> FRCEntityWrapper::Get() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891790)

Комментарий исходника

```
Get the wrapped entity.
```

<a id="sym-891801"></a>

## FRCEntityWrapper::GetType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 33 · prototype

```
const UScriptStruct * FRCEntityWrapper::GetType() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891791)

Комментарий исходника

```
Get the type of the wrapped entity.
```

<a id="sym-891802"></a>

## FRCEntityWrapper::IsValid

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 36 · prototype

```
bool FRCEntityWrapper::IsValid() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891792)

Комментарий исходника

```
Returns whether the type and the underlying data is valid.
```

<a id="sym-891803"></a>

## FRCEntityWrapper::Serialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 39 · prototype

```
bool FRCEntityWrapper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0892.md#sym-891793)

<a id="sym-891804"></a>

## FRCEntityWrapper::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 41 · prototype

```
bool FRCEntityWrapper::operator ==(const FGuid & WrappedId) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891794)

<a id="sym-891805"></a>

## FRCEntityWrapper::operator ==

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 42 · prototype

```
bool FRCEntityWrapper::operator ==(const FRCEntityWrapper & Other) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891795)

<a id="sym-891806"></a>

## URemoteControlExposeRegistry::GetExposedEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 70 · prototype

```
TArray<TSharedPtr<const FRemoteControlEntity>> URemoteControlExposeRegistry::GetExposedEntities() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891766)

Комментарий исходника

```
Get all the exposed entities.
```

<a id="sym-891807"></a>

## URemoteControlExposeRegistry::GetExposedEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 75 · prototype

```
TArray<TSharedPtr<const FRemoteControlEntity>> URemoteControlExposeRegistry::GetExposedEntities(UScriptStruct * EntityType) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891769)

Комментарий исходника

```
Get the exposed entities of a certain type.
```

<a id="sym-891808"></a>

## URemoteControlExposeRegistry::GetExposedEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 80 · prototype

```
TArray<TSharedPtr<FRemoteControlEntity>> URemoteControlExposeRegistry::GetExposedEntities(UScriptStruct * EntityType)
```

[Разбор связанной реализации](symbols-0892.md#sym-891770)

Комментарий исходника

```
Get the exposed entities of a certain type.
```

<a id="sym-891809"></a>

## URemoteControlExposeRegistry::GetExposedEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 86 · function

```
TArray<TSharedPtr<EntityType>> URemoteControlExposeRegistry::GetExposedEntities()
```

AST · строки 86–94

```
88 Операция — static_assert(TIsDerivedFrom<EntityType, FRemoteControlEntity>::Value, "EntityType must derive from FRemoteControlEntity.");
89 Объявляет — TArray<TSharedPtr<FRemoteControlEntity>> Entities = GetExposedEntities(EntityType::StaticStruct());
90 Объявляет — TArray<TSharedPtr<EntityType>> CastEntities;
91 Вызывает CastEntities.Reserve(Entities.Num())
92 Вызывает Algo::Transform(Entities, CastEntities, [](const TSharedPtr<FRemoteControlEntity>& InEntity){ return StaticCastSharedPtr<EntityType>(InEntity);})
93 Возвращает CastEntities
```

<a id="sym-891810"></a>

## URemoteControlExposeRegistry::GetExposedEntities::__anonb3ff6fe50202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 92 · function

```
URemoteControlExposeRegistry::GetExposedEntities::__anonb3ff6fe50202(const TSharedPtr<FRemoteControlEntity>& InEntity)
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — []
92 Возвращает StaticCastSharedPtr<EntityType>(InEntity)
```

<a id="sym-891811"></a>

## URemoteControlExposeRegistry::GetExposedEntities

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 100 · function

```
TArray<TSharedPtr<EntityType>> URemoteControlExposeRegistry::GetExposedEntities() const
```

AST · строки 100–103

```
102 Возвращает const_cast<URemoteControlExposeRegistry*>(this)->GetExposedEntities<EntityType>()
```

<a id="sym-891812"></a>

## URemoteControlExposeRegistry::GetExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 111 · prototype

```
TSharedPtr<const FRemoteControlEntity> URemoteControlExposeRegistry::GetExposedEntity(const FGuid & ExposedEntityId,const UScriptStruct * EntityType=FRemoteControlEntity::StaticStruct ()) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891771)

Комментарий исходника

```
Get an exposed entity from the registry.
@param ExposedEntityId the id of the entity to get.
@param EntityType the type of entity to search for.
@return the exposed entity pointer, or an invalid pointer otherwise.
```

<a id="sym-891813"></a>

## URemoteControlExposeRegistry::GetExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 119 · prototype

```
TSharedPtr<FRemoteControlEntity> URemoteControlExposeRegistry::GetExposedEntity(const FGuid & ExposedEntityId,const UScriptStruct * EntityType=FRemoteControlEntity::StaticStruct ())
```

[Разбор связанной реализации](symbols-0892.md#sym-891772)

Комментарий исходника

```
Get an exposed entity from the registry.
@param ExposedEntityId the id of the entity to get.
@param EntityType the type of entity to search for.
@return the exposed entity pointer, or an invalid pointer otherwise.
```

<a id="sym-891814"></a>

## URemoteControlExposeRegistry::GetExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 127 · function

```
TSharedPtr<const EntityType> URemoteControlExposeRegistry::GetExposedEntity(const FGuid & ExposedEntityId) const
```

AST · строки 127–130

```
129 Возвращает const_cast<URemoteControlExposeRegistry*>(this)->GetExposedEntity<EntityType>(ExposedEntityId)
```

<a id="sym-891815"></a>

## URemoteControlExposeRegistry::GetExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 138 · function

```
TSharedPtr<EntityType> URemoteControlExposeRegistry::GetExposedEntity(const FGuid & ExposedEntityId)
```

AST · строки 138–143

```
140 Операция — static_assert(TIsDerivedFrom<EntityType, FRemoteControlEntity>::Value, "EntityType must derive from FRemoteControlEntity.");
141 Объявляет — UScriptStruct* EntityStruct = EntityType::StaticStruct();
142 Возвращает StaticCastSharedPtr<EntityType>(GetExposedEntity(ExposedEntityId, EntityStruct))
```

<a id="sym-891816"></a>

## URemoteControlExposeRegistry::GetExposedEntityType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 150 · prototype

```
const UScriptStruct * URemoteControlExposeRegistry::GetExposedEntityType(const FGuid & ExposedEntityId) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891773)

Комментарий исходника

```
Get the type of an exposed entity.
@param ExposedEntityId The id of the entity to find.
@return the entity type (ie. FRemoteControlActor) or nullptr if not found.
```

<a id="sym-891817"></a>

## URemoteControlExposeRegistry::GetExposedEntityTypes

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 155 · function

```
const TSet<TObjectPtr<UScriptStruct>> & URemoteControlExposeRegistry::GetExposedEntityTypes() const
```

Границы Ctags · строки 155–158

```
157 Возвращает ExposedTypes
```

<a id="sym-891818"></a>

## URemoteControlExposeRegistry::IsEmpty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 161 · prototype

```
const bool URemoteControlExposeRegistry::IsEmpty() const
```

[Разбор связанной реализации](symbols-0892.md#sym-891774)

Комментарий исходника

```
Returns true when Exposed Entities is empty.
```

<a id="sym-891819"></a>

## URemoteControlExposeRegistry::AddExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 168 · prototype

```
TSharedPtr<FRemoteControlEntity> URemoteControlExposeRegistry::AddExposedEntity(FRemoteControlEntity && EntityToExpose,UScriptStruct * EntityType)
```

[Разбор связанной реализации](symbols-0892.md#sym-891775)

Комментарий исходника

```
Add an entity to the set of exposed entities of its type.
@param EntityToExpose the entity to expose.
@param EntityType EntityType the type of the entity to expose.
```

<a id="sym-891820"></a>

## URemoteControlExposeRegistry::RemoveExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 173 · prototype

```
void URemoteControlExposeRegistry::RemoveExposedEntity(const FGuid & Id)
```

[Разбор связанной реализации](symbols-0892.md#sym-891776)

Комментарий исходника

```
Remove an exposed entity from the registry using its id.
```

<a id="sym-891821"></a>

## URemoteControlExposeRegistry::RenameExposedEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 182 · prototype

```
FName URemoteControlExposeRegistry::RenameExposedEntity(const FGuid & Id,FName NewLabel)
```

[Разбор связанной реализации](symbols-0892.md#sym-891778)

Комментарий исходника

```
Rename an exposed entity.
@param Id the entity's id
@param NewLabel the new label to assign to the entity.
@return The assigned label, which might be suffixed if the label already exists in the registry
	   or NAME_None if the entity was not found.
```

<a id="sym-891822"></a>

## URemoteControlExposeRegistry::GetExposedEntityId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 189 · prototype

```
FGuid URemoteControlExposeRegistry::GetExposedEntityId(FName EntityLabel) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891779)

Комментарий исходника

```
Get an entity's id using it's label.
@param EntityLabel the entity's label.
@return The entity's id if found, otherwise an invalid guid.
```

<a id="sym-891823"></a>

## URemoteControlExposeRegistry::GenerateUniqueLabel

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 196 · prototype

```
FName URemoteControlExposeRegistry::GenerateUniqueLabel(FName BaseName) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891780)

Комментарий исходника

```
Generate a unique label using a base name.
@param BaseName The base name to use.
@param The generated name.
```

<a id="sym-891824"></a>

## URemoteControlExposeRegistry::Serialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 199 · prototype

```
void URemoteControlExposeRegistry::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0892.md#sym-891781)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-891825"></a>

## URemoteControlExposeRegistry::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 200 · prototype

```
void URemoteControlExposeRegistry::PostLoad()
```

[Разбор связанной реализации](symbols-0892.md#sym-891783)

<a id="sym-891826"></a>

## URemoteControlExposeRegistry::PostDuplicate

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 201 · prototype

```
void URemoteControlExposeRegistry::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0892.md#sym-891784)

<a id="sym-891827"></a>

## URemoteControlExposeRegistry::CacheLabels

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 205 · prototype

```
void URemoteControlExposeRegistry::CacheLabels()
```

[Разбор связанной реализации](symbols-0892.md#sym-891787)

Комментарий исходника

```
Cache labels for all exposed entities.
```

<a id="sym-891828"></a>

## URemoteControlExposeRegistry::GetEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 209 · prototype

```
TSharedPtr<FRemoteControlEntity> URemoteControlExposeRegistry::GetEntity(const FGuid & EntityId)
```

[Разбор связанной реализации](symbols-0892.md#sym-891785)

Комментарий исходника

```
Get a raw pointer to an entity using its id.
```

<a id="sym-891829"></a>

## URemoteControlExposeRegistry::GetEntity

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlExposeRegistry.h, строка 212 · prototype

```
TSharedPtr<const FRemoteControlEntity> URemoteControlExposeRegistry::GetEntity(const FGuid & EntityId) const
```

[Разбор связанной реализации](symbols-0892.md#sym-891786)

Комментарий исходника

```
Get a raw pointer to an entity using its id.
```

<a id="sym-891830"></a>

## RemoteControlResolvers::NDisplayConfigDataResolver

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 26 · function

```
UObject * RemoteControlResolvers::NDisplayConfigDataResolver(const UObject * NDisplayActor)
```

AST · строки 26–41

```
28 Если (NDisplayActor)
30   Объявляет — UClass* SuperClass = NDisplayActor->GetClass()->GetSuperClass();
31   Если (SuperClass && SuperClass->GetFName() == DisplayClusterActorName)
33     Если (FObjectProperty* ConfigData = CastField<FObjectProperty>(SuperClass->FindPropertyByName(ConfigDataPropertyName)))
35       Возвращает ConfigData->GetObjectPropertyValue_InContainer(NDisplayActor)
40 Возвращает nullptr
```

<a id="sym-891831"></a>

## FRemoteControlField::FRemoteControlField

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 48 · function

```
FRemoteControlField::FRemoteControlField(URemoteControlPreset * InPreset,EExposedFieldType InType,FName InLabel,FRCFieldPathInfo InFieldPathInfo,const TArray<URemoteControlBinding * > InBindings)
```

AST · строки 48–54

```
49 Инициализирует — : FRemoteControlEntity(InPreset, InLabel, InBindings) , FieldType(InType) , FieldName(InFieldPathInfo.GetFieldName()) , FieldPathInfo(MoveTemp(InFieldPathInfo))
53 Пустое тело функции.
```

<a id="sym-891832"></a>

## FRemoteControlField::ResolveFieldOwners

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 56 · function

```
TArray<UObject * > FRemoteControlField::ResolveFieldOwners(const TArray<UObject * > & SectionObjects) const
```

AST с фрагментами · строки 56–71

```
58 Объявляет — TArray<UObject*> ResolvedObjects;
59 Ветка препроцессора — #if WITH_EDITORONLY_DATA
60   Если (ComponentHierarchy_DEPRECATED.Num())
62     Записывает в ResolvedObjects значение ResolveFieldOwnersUsingComponentHierarchy(SectionObjects)
64   Фрагмент с неоднозначным синтаксисом — else
67 Записывает в ResolvedObjects значение SectionObjects
70 Возвращает ResolvedObjects
```

<a id="sym-891833"></a>

## FRemoteControlField::BindObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 73 · function

```
void FRemoteControlField::BindObject(UObject * InObjectToBind)
```

AST · строки 73–115

```
75 Если (!InObjectToBind)
77   Завершает вызов без значения
80 Если (UClass* ResolvedOwnerClass = GetSupportedBindingClass())
82   Если (InObjectToBind->GetClass()->IsChildOf(ResolvedOwnerClass))
84     Вызывает FRemoteControlEntity::BindObject(InObjectToBind)
86   Иначе
86     Если (AActor* Actor = Cast<AActor>(InObjectToBind))
89       Объявляет — const USceneComponent* RootComponent = Actor->GetRootComponent();
90       Если (RootComponent && RootComponent->GetClass() == ResolvedOwnerClass)
92         Вызывает FRemoteControlEntity::BindObject(Actor->GetRootComponent())
94       Иначе
96         Объявляет — UClass* Class = InObjectToBind->GetClass();
97         Если (Class->GetSuperClass())
99           Если (TFunction<UObject* (const UObject*)>* Resolver = RemoteControlResolvers::CustomResolvers.Find(Class->GetSuperClass()->GetFName()))
101             Объявляет — UObject* CustomResolvedObject = (*Resolver)(InObjectToBind);
102             Если (CustomResolvedObject && CustomResolvedObject->GetClass() == ResolvedOwnerClass)
104               Вызывает FRemoteControlEntity::BindObject(CustomResolvedObject)
105               Завершает вызов без значения
111         Вызывает FRemoteControlEntity::BindObject(Actor->GetComponentByClass(ResolvedOwnerClass))
```

<a id="sym-891834"></a>

## FRemoteControlField::CanBindObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 117 · function

```
bool FRemoteControlField::CanBindObject(const UObject * InObjectToBind) const
```

AST · строки 117–149

```
119 Если (InObjectToBind)
121   Если (UClass* ResolvedOwnerClass = GetSupportedBindingClass())
123     Если (InObjectToBind->GetClass()->IsChildOf(ResolvedOwnerClass))
125       Возвращает true
128     Если (ResolvedOwnerClass->IsChildOf<UActorComponent>())
130       Если (const AActor* Actor = Cast<AActor>(InObjectToBind))
132         Возвращает !!Actor->GetComponentByClass(ResolvedOwnerClass)
134       Возвращает false
137     Объявляет — UClass* Class = InObjectToBind->GetClass();
138     Если (Class->GetSuperClass())
140       Если (TFunction<UObject* (const UObject*)>* Resolver = RemoteControlResolvers::CustomResolvers.Find(Class->GetSuperClass()->GetFName()))
142         Объявляет — UObject* CustomResolvedObject = (*Resolver)(InObjectToBind);
143         Возвращает CustomResolvedObject && CustomResolvedObject->GetClass() == ResolvedOwnerClass
148 Возвращает false
```

<a id="sym-891835"></a>

## FRemoteControlField::ClearMask

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 151 · function

```
void FRemoteControlField::ClearMask(ERCMask InMaskBit)
```

AST с фрагментами · строки 151–156

```
153 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ActiveMasks_DEPRECATED &= ~(uint8)InMaskBit;
155 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-891836"></a>

## FRemoteControlField::EnableMask

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 158 · function

```
void FRemoteControlField::EnableMask(ERCMask InMaskBit)
```

AST с фрагментами · строки 158–163

```
160 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ActiveMasks_DEPRECATED |= (uint8)InMaskBit;
162 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-891837"></a>

## FRemoteControlField::HasMask

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 165 · function

```
bool FRemoteControlField::HasMask(ERCMask InMaskBit) const
```

AST с фрагментами · строки 165–170

```
167 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return (ActiveMasks_DEPRECATED & (uint8)InMaskBit) != (uint8)ERCMask::NoMask;
169 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-891838"></a>

## FRemoteControlField::GetActiveMasks

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 172 · function

```
ERCMask FRemoteControlField::GetActiveMasks() const
```

AST с фрагментами · строки 172–177

```
174 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return (ERCMask)
175 Операция — ActiveMasks_DEPRECATED
176 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-891839"></a>

## FRemoteControlField::PostSerialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 179 · function

```
void FRemoteControlField::PostSerialize(const FArchive & Ar)
```

AST · строки 179–192

```
181 Если (Ar.IsLoading())
183   Объявляет — int32 CustomVersion = Ar.CustomVer(FRemoteControlObjectVersion::GUID);
184   Если (CustomVersion < FRemoteControlObjectVersion::AddedRebindingFunctionality)
186     Если (OwnerClass.IsNull())
188       Записывает в OwnerClass значение GetSupportedBindingClass()
```

<a id="sym-891840"></a>

## FRemoteControlField::ResolveFieldOwnersUsingComponentHierarchy

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 195 · function

```
TArray<UObject * > FRemoteControlField::ResolveFieldOwnersUsingComponentHierarchy(const TArray<UObject * > & SectionObjects) const
```

AST · строки 195–236

```
197 Объявляет — TArray<UObject*> FieldOwners;
198 Вызывает FieldOwners.Reserve(SectionObjects.Num())
200 Перебор — for (UObject* Object : SectionObjects)
203   Если (ComponentHierarchy_DEPRECATED.Num() > 0)
205     Объявляет — UObject* Outer = Object;
207     Перебор — for (const FString& Component : ComponentHierarchy_DEPRECATED)
209       Если (UObject* ResolvedFieldOwner = FindObject<UObject>(Outer, *Component))
211         Записывает в Outer значение ResolvedFieldOwner
213       Иначе
217         Вызывает ensureAlwaysMsgf(false, TEXT("Could not resolve field owner for field %s"), *Object->GetName())
218         Записывает в Outer значение nullptr
219         Выходит из ближайшего цикла или switch — break;
224     Если (Outer)
226       Вызывает FieldOwners.Add(Outer)
229   Иначе
231     Вызывает FieldOwners.Add(Object)
235 Возвращает FieldOwners
```

<a id="sym-891841"></a>

## FRemoteControlProperty::FRemoteControlProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 242 · function

```
FRemoteControlProperty::FRemoteControlProperty(FName InLabel,FRCFieldPathInfo FieldPathInfo,TArray<FString> InComponentHierarchy)
```

AST · строки 242–245

```
243 Инициализирует — : FRemoteControlField(nullptr, EExposedFieldType::Property, InLabel, MoveTemp(FieldPathInfo), {})
244 Пустое тело функции.
```

<a id="sym-891842"></a>

## FRemoteControlProperty::FRemoteControlProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 247 · function

```
FRemoteControlProperty::FRemoteControlProperty(URemoteControlPreset * InPreset,FName InLabel,FRCFieldPathInfo InFieldPathInfo,const TArray<URemoteControlBinding * > & InBindings)
```

AST · строки 247–258

```
248 Инициализирует — : FRemoteControlField(InPreset, EExposedFieldType::Property, InLabel, MoveTemp(InFieldPathInfo), InBindings)
250 Вызывает InitializeMetadata()
251 Записывает в OwnerClass значение GetSupportedBindingClass()
253 Если (FProperty* Property = GetProperty())
255   Записывает в bIsEditorOnly значение Property->HasAnyPropertyFlags(CPF_EditorOnly)
256   Записывает в bIsEditableInPackaged значение !Property->HasAnyPropertyFlags(CPF_BlueprintReadOnly)
```

<a id="sym-891843"></a>

## FRemoteControlProperty::GetUnderlyingEntityIdentifier

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 260 · function

```
uint32 FRemoteControlProperty::GetUnderlyingEntityIdentifier() const
```

AST · строки 260–263

```
262 Возвращает FieldPathInfo.PathHash
```

<a id="sym-891844"></a>

## FRemoteControlProperty::GetProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 265 · function

```
FProperty * FRemoteControlProperty::GetProperty() const
```

AST · строки 265–276

```
268 Объявляет — FRCFieldPathInfo FieldPathCopy = FieldPathInfo;
269 Объявляет — TArray<UObject*> Objects = GetBoundObjects();
270 Если (Objects.Num() && FieldPathCopy.Resolve(Objects[0]))
272   Объявляет — FRCFieldResolvedData Data = FieldPathCopy.GetResolvedData();
273   Возвращает Data.Field
275 Возвращает nullptr
```

<a id="sym-891845"></a>

## FRemoteControlProperty::GetFieldContainerAddress

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 278 · function

```
void * FRemoteControlProperty::GetFieldContainerAddress() const
```

AST · строки 278–289

```
281 Объявляет — FRCFieldPathInfo FieldPathCopy = FieldPathInfo;
282 Объявляет — TArray<UObject*> Objects = GetBoundObjects();
283 Если (Objects.Num() && FieldPathCopy.Resolve(Objects[0]))
285   Объявляет — const FRCFieldResolvedData Data = FieldPathCopy.GetResolvedData();
286   Возвращает Data.ContainerAddress
288 Возвращает nullptr
```

<a id="sym-891846"></a>

## FRemoteControlProperty::GetPropertyHandle

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 291 · function

```
TSharedPtr<IRemoteControlPropertyHandle> FRemoteControlProperty::GetPropertyHandle() const
```

AST · строки 291–299

```
293 Объявляет — TSharedPtr<FRemoteControlProperty> ThisPtr = Owner->GetExposedEntity<FRemoteControlProperty>(GetId()).Pin();
294 Объявляет — FProperty* Property = GetProperty();
295 Объявляет — const int32 ArrayIndex = Property->ArrayDim != 1 ? -1 : 0;
296 Объявляет — constexpr FProperty* ParentProperty = nullptr;
297 Объявляет — const TCHAR* ParentFieldPath = TEXT("");
298 Возвращает FRemoteControlPropertyHandle::GetPropertyHandle(ThisPtr, Property, ParentProperty, ParentFieldPath, ArrayIndex)
```

<a id="sym-891847"></a>

## FRemoteControlProperty::EnableEditCondition

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 301 · function

```
void FRemoteControlProperty::EnableEditCondition()
```

AST · строки 301–340

```
303 Ветка препроцессора — #if WITH_EDITOR
304   Если (FProperty* Property = GetProperty())
306     Объявляет — FRCFieldPathInfo EditConditionPath;
308     Если (CachedEditConditionPath.GetSegmentCount())
310       Записывает в EditConditionPath значение CachedEditConditionPath
312     Иначе
314       Объявляет — const FString EditConditionPropertyName = Property->GetMetaData("EditCondition");
315       Если (!EditConditionPropertyName.IsEmpty())
317         Записывает в EditConditionPath значение FieldPathInfo
318         Вызывает EditConditionPath.Segments.Pop()
319         Вызывает EditConditionPath.Segments.Emplace(EditConditionPropertyName)
320         Записывает в CachedEditConditionPath значение EditConditionPath
324     Перебор — for (UObject* Object : GetBoundObjects())
326       Если (EditConditionPath.Resolve(Object))
328         Объявляет — FRCFieldResolvedData Data = EditConditionPath.GetResolvedData();
329         Если (ensure(Data.IsValid() && Data.Field->IsA(FBoolProperty::StaticClass())))
331           Если (!Data.Field->HasAnyPropertyFlags(CPF_EditConst))
333             Вызывает CastFieldChecked<FBoolProperty>(Data.Field)->SetPropertyValue_InContainer(Data.ContainerAddress, true)
```

<a id="sym-891848"></a>

## FRemoteControlProperty::IsEditableInPackaged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 342 · function

```
bool FRemoteControlProperty::IsEditableInPackaged(FString * OutError) const
```

AST · строки 342–346

```
345 Возвращает IRemoteControlModule::Get().PropertySupportsRawModification(GetProperty(), GetBoundObject(), false, OutError)
```

<a id="sym-891849"></a>

## FRemoteControlProperty::IsEditableInEditor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 348 · function

```
bool FRemoteControlProperty::IsEditableInEditor(FString * OutError) const
```

AST · строки 348–351

```
350 Возвращает IRemoteControlModule::Get().PropertySupportsRawModification(GetProperty(), GetBoundObject(), true, OutError)
```

<a id="sym-891850"></a>

## FRemoteControlProperty::IsEditable

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 353 · function

```
bool FRemoteControlProperty::IsEditable(FString * OutError) const
```

AST · строки 353–360

```
355 Если (FApp::IsGame())
357   Возвращает IsEditableInPackaged(OutError)
359 Возвращает IsEditableInEditor(OutError)
```

<a id="sym-891851"></a>

## FRemoteControlProperty::Serialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 362 · function

```
bool FRemoteControlProperty::Serialize(FArchive & Ar)
```

AST · строки 362–368

```
364 Вызывает Ar.UsingCustomVersion(FRemoteControlObjectVersion::GUID)
365 Вызывает FRemoteControlProperty::StaticStruct()->SerializeTaggedProperties(Ar, (uint8*)this, FRemoteControlProperty::StaticStruct(), nullptr)
367 Возвращает true
```

<a id="sym-891852"></a>

## FRemoteControlProperty::PostSerialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 370 · function

```
void FRemoteControlProperty::PostSerialize(const FArchive & Ar)
```

AST · строки 370–391

```
372 Вызывает FRemoteControlField::PostSerialize(Ar)
374 Если (Ar.IsLoading())
376   Если (FProperty* Property = GetProperty())
378     Объявляет — int32 CustomVersion = Ar.CustomVer(FRemoteControlObjectVersion::GUID);
379     Если (CustomVersion < FRemoteControlObjectVersion::AddedFieldFlags)
381       Записывает в bIsEditorOnly значение Property->HasAnyPropertyFlags(CPF_EditorOnly)
382       Записывает в bIsEditableInPackaged значение !Property->HasAnyPropertyFlags(CPF_BlueprintReadOnly)
386   Если (UserMetadata.Num() == 0)
388     Вызывает InitializeMetadata()
```

<a id="sym-891853"></a>

## FRemoteControlProperty::GetSupportedBindingClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 393 · function

```
UClass * FRemoteControlProperty::GetSupportedBindingClass() const
```

AST · строки 393–412

```
395 Если (UClass* Class = OwnerClass.TryLoadClass<UObject>())
397   Возвращает Class
400 Если (FProperty* Property = GetProperty())
402   Если (UClass* PropertyOwnerClass = Property->GetOwnerClass())
404     Возвращает PropertyOwnerClass
406   Иначе
406     Если (!OwnerClass.IsValid() && FieldPathInfo.GetSegmentCount() > 0 && FieldPathInfo.GetFieldSegment(0).IsResolved())
408       Возвращает FieldPathInfo.GetFieldSegment(0).ResolvedData.Field->GetOwnerClass()
411 Возвращает nullptr
```

<a id="sym-891854"></a>

## FRemoteControlProperty::IsBound

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 414 · function

```
bool FRemoteControlProperty::IsBound() const
```

AST · строки 414–417

```
416 Возвращает !!GetProperty()
```

<a id="sym-891855"></a>

## FRemoteControlProperty::SupportsMasking

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 419 · function

```
bool FRemoteControlProperty::SupportsMasking() const
```

AST · строки 419–422

```
421 Возвращает IRemoteControlModule::Get().SupportsMasking(GetProperty())
```

<a id="sym-891856"></a>

## FRemoteControlProperty::CheckIsBoundToPropertyPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 424 · function

```
bool FRemoteControlProperty::CheckIsBoundToPropertyPath(const FString & InPath) const
```

AST · строки 424–427

```
426 Возвращает FieldPathInfo.ToPathPropertyString() == InPath
```

<a id="sym-891857"></a>

## FRemoteControlProperty::CheckIsBoundToString

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 429 · function

```
bool FRemoteControlProperty::CheckIsBoundToString(const FString & InPath) const
```

AST · строки 429–432

```
431 Возвращает FieldPathInfo.ToString() == InPath
```

<a id="sym-891858"></a>

## FRemoteControlProperty::ContainsBoundObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 434 · function

```
bool FRemoteControlProperty::ContainsBoundObjects(TArray<UObject * > InObjects) const
```

AST · строки 434–452

```
436 Объявляет — const TArray<UObject*> BoundObjects = GetBoundObjects();
438 Если (BoundObjects.Num() == 0 || InObjects.Num() == 0)
440   Возвращает false
443 Перебор — for (UObject* BoundObject : BoundObjects)
445   Если (InObjects.Contains(BoundObject))
447     Возвращает true
451 Возвращает false
```

<a id="sym-891859"></a>

## FRemoteControlProperty::InitializeMetadata

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 454 · function

```
void FRemoteControlProperty::InitializeMetadata()
```

AST · строки 454–498

```
456 Ветка препроцессора — #if WITH_EDITOR
457   Объявляет — auto SupportsMinMax = [] (FProperty* Property) { if (!Property) { return false; } if (Property->IsA<FNumericProperty>()) { return !(Property->IsA<FByteProperty>() && CastFieldChecked<FByteProperty>(Property)->IsEnum()); } if (Property->IsA<FStructProperty>()) { UStruct* Struct = CastFieldChecked<FStructProperty>(Property)->Struct; return Struct->IsChildOf(TBaseStructure<FVector>::Get()) || Struct->IsChildOf(TBaseStructure<FVector2D>::Get()) || Struct->IsChildOf(TBaseStructure<FRotator>::Get()); } return false; };
480   Если (FProperty* Property = GetProperty())
482     Если (SupportsMinMax(Property))
484       Объявляет — const FString& UIMin = Property->GetMetaData(TEXT("UIMin"));
485       Объявляет — const FString& UIMax = Property->GetMetaData(TEXT("UIMax"));
486       Объявляет — const FString& ClampMin = Property->GetMetaData(TEXT("ClampMin"));
487       Объявляет — const FString& ClampMax = Property->GetMetaData(TEXT("ClampMax"));
489       Объявляет — const FString& NewMinEntry = !UIMin.IsEmpty() ? UIMin : ClampMin;
490       Объявляет — const FString& NewMaxEntry = !UIMax.IsEmpty() ? UIMax : ClampMax;
493       Записывает в UserMetadata.FindOrAdd(MetadataKey_Min) значение NewMinEntry
494       Записывает в UserMetadata.FindOrAdd(MetadataKey_Max) значение NewMaxEntry
```

<a id="sym-891860"></a>

## FRemoteControlProperty::InitializeMetadata::__anondfa7f3370102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 458 · function

```
FRemoteControlProperty::InitializeMetadata::__anondfa7f3370102(FProperty* Property)
```

Лямбда AST · строки 458–478

```
457 Захват лямбды — []
459 Если (!Property)
461   Возвращает false
464 Если (Property->IsA<FNumericProperty>())
466   Возвращает !(Property->IsA<FByteProperty>() && CastFieldChecked<FByteProperty>(Property)->IsEnum())
469 Если (Property->IsA<FStructProperty>())
471   Объявляет — UStruct* Struct = CastFieldChecked<FStructProperty>(Property)->Struct;
472   Возвращает Struct->IsChildOf(TBaseStructure<FVector>::Get()) || Struct->IsChildOf(TBaseStructure<FVector2D>::Get()) || Struct->IsChildOf(TBaseStructure<FRotator>::Get())
477 Возвращает false
```

<a id="sym-891861"></a>

## FRemoteControlFunction::FRemoteControlFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 500 · function

```
FRemoteControlFunction::FRemoteControlFunction(FName InLabel,FRCFieldPathInfo FieldPathInfo,UFunction * InFunction)
```

AST · строки 500–513

```
501 Инициализирует — : FRemoteControlField(nullptr, EExposedFieldType::Function, InLabel, MoveTemp(FieldPathInfo), {}) , FunctionPath(InFunction)
504 Вызывает checkSlow(InFunction)
505 Записывает в FunctionArguments значение MakeShared<FStructOnScope>(InFunction)
506 Вызывает InFunction->InitializeStruct(FunctionArguments->GetStructMemory())
507 Вызывает AssignDefaultFunctionArguments()
508 Записывает в OwnerClass значение GetSupportedBindingClass()
510 Ветка препроцессора — #if WITH_EDITOR
511   Записывает в CachedFunctionArgsHash значение HashFunctionArguments(InFunction)
```

<a id="sym-891862"></a>

## FRemoteControlFunction::FRemoteControlFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 515 · function

```
FRemoteControlFunction::FRemoteControlFunction(URemoteControlPreset * InPreset,FName InLabel,FRCFieldPathInfo InFieldPathInfo,UFunction * InFunction,const TArray<URemoteControlBinding * > & InBindings)
```

AST · строки 515–532

```
516 Инициализирует — : FRemoteControlField(InPreset, EExposedFieldType::Function, InLabel, MoveTemp(InFieldPathInfo), InBindings) , FunctionPath(InFunction)
519 Вызывает check(InFunction)
520 Записывает в FunctionArguments значение MakeShared<FStructOnScope>(InFunction)
521 Вызывает InFunction->InitializeStruct(FunctionArguments->GetStructMemory())
522 Записывает в CachedFunction значение InFunction
523 Вызывает AssignDefaultFunctionArguments()
524 Записывает в OwnerClass значение GetSupportedBindingClass()
526 Записывает в bIsEditorOnly значение InFunction->HasAnyFunctionFlags(FUNC_EditorOnly)
527 Записывает в bIsCallableInPackaged значение InFunction->HasAnyFunctionFlags(FUNC_BlueprintCallable)
529 Ветка препроцессора — #if WITH_EDITOR
530   Записывает в CachedFunctionArgsHash значение HashFunctionArguments(InFunction)
```

<a id="sym-891863"></a>

## FRemoteControlFunction::GetUnderlyingEntityIdentifier

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 534 · function

```
uint32 FRemoteControlFunction::GetUnderlyingEntityIdentifier() const
```

AST · строки 534–542

```
536 Если (UFunction* Function = GetFunction())
538   Возвращает GetTypeHash(Function->GetName())
541 Возвращает 0
```

<a id="sym-891864"></a>

## FRemoteControlFunction::Serialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 544 · function

```
bool FRemoteControlFunction::Serialize(FArchive & Ar)
```

AST · строки 544–551

```
546 Если (Ar.IsLoading() || Ar.IsSaving())
548   Операция — Ar << *this
550 Возвращает true
```

<a id="sym-891865"></a>

## FRemoteControlFunction::PostSerialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 553 · function

```
void FRemoteControlFunction::PostSerialize(const FArchive & Ar)
```

AST · строки 553–574

```
555 Вызывает FRemoteControlField::PostSerialize(Ar)
557 Если (Ar.IsLoading())
559   Объявляет — int32 CustomVersion = Ar.CustomVer(FRemoteControlObjectVersion::GUID);
561   Если (CustomVersion < FRemoteControlObjectVersion::AddedFieldFlags)
563     Если (UFunction* Function = GetFunction())
565       Записывает в bIsEditorOnly значение Function->HasAnyFunctionFlags(FUNC_EditorOnly)
566       Записывает в bIsCallableInPackaged значение Function->HasAnyFunctionFlags(FUNC_BlueprintCallable)
570   Ветка препроцессора — #if WITH_EDITOR
571     Записывает в CachedFunctionArgsHash значение HashFunctionArguments(GetFunction())
```

<a id="sym-891866"></a>

## FRemoteControlFunction::GetSupportedBindingClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 576 · function

```
UClass * FRemoteControlFunction::GetSupportedBindingClass() const
```

AST · строки 576–588

```
578 Если (UClass* Class = OwnerClass.TryLoadClass<UObject>())
580   Возвращает Class
583 Если (UFunction* Function = GetFunction())
585   Возвращает Function->GetOwnerClass()
587 Возвращает nullptr
```

<a id="sym-891867"></a>

## FRemoteControlFunction::IsBound

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 590 · function

```
bool FRemoteControlFunction::IsBound() const
```

AST · строки 590–607

```
592 Если (UFunction* Function = GetFunction())
594   Объявляет — TArray<UObject*> BoundObjects = GetBoundObjects();
595   Если (!BoundObjects.Num())
597     Возвращает false
600   Если (UClass* SupportedClass = GetSupportedBindingClass())
602     Возвращает BoundObjects.ContainsByPredicate([SupportedClass](UObject* Object){ return Object->GetClass() && Object->GetClass()->IsChildOf(SupportedClass);})
606 Возвращает false
```

<a id="sym-891868"></a>

## FRemoteControlFunction::IsBound::__anondfa7f3370202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 602 · function

```
FRemoteControlFunction::IsBound::__anondfa7f3370202(UObject* Object)
```

Лямбда AST · строки 602–602

```
602 Захват лямбды — [SupportedClass]
602 Возвращает Object->GetClass() && Object->GetClass()->IsChildOf(SupportedClass)
```

<a id="sym-891869"></a>

## FRemoteControlFunction::GetFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 609 · function

```
UFunction * FRemoteControlFunction::GetFunction() const
```

AST · строки 609–625

```
611 Объявляет — UObject* ResolvedObject = FunctionPath.ResolveObject();
613 Если (!ResolvedObject)
615   Записывает в ResolvedObject значение FunctionPath.TryLoad()
618 Объявляет — UFunction* ResolvedFunction = Cast<UFunction>(ResolvedObject);
619 Если (ResolvedFunction)
621   Записывает в CachedFunction значение ResolvedFunction
624 Возвращает ResolvedFunction
```

<a id="sym-891870"></a>

## FRemoteControlFunction::RegenerateArguments

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 628 · function

```
void FRemoteControlFunction::RegenerateArguments()
```

AST · строки 628–652

```
631 Если (UFunction* Function = GetFunction())
633   Объявляет — FStructOnScope NewFunctionOnScope{ Function };
637   Объявляет — const uint32 NewHash = HashFunctionArguments(Function);
638   Если (CachedFunctionArgsHash == NewHash)
640     Цикл — for (TFieldIterator<FProperty> It(Function); It; ++It)
642       Вызывает It->CopyCompleteValue_InContainer(NewFunctionOnScope.GetStructMemory(), FunctionArguments->GetStructMemory())
645   Иначе
647     Записывает в CachedFunctionArgsHash значение NewHash
650   Записывает в *FunctionArguments значение MoveTemp(NewFunctionOnScope)
```

<a id="sym-891871"></a>

## FRemoteControlFunction::AssignDefaultFunctionArguments

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 655 · function

```
void FRemoteControlFunction::AssignDefaultFunctionArguments()
```

AST · строки 655–674

```
657 Ветка препроцессора — #if WITH_EDITOR
658   Если (UFunction* Function = GetFunction())
660     Цикл — for (TFieldIterator<FProperty> It(Function); It; ++It)
662       Если (!It->HasAnyPropertyFlags(CPF_ReturnParm))
664         Объявляет — const FName DefaultPropertyKey = *FString::Printf(TEXT("CPP_Default_%s"), *It->GetName());
665         Объявляет — const FString& PropertyDefaultValue = Function->GetMetaData(DefaultPropertyKey);
666         Если (!PropertyDefaultValue.IsEmpty())
668           Вызывает It->ImportText_Direct(*PropertyDefaultValue, It->ContainerPtrToValuePtr<uint8>(FunctionArguments->GetStructMemory()), NULL, PPF_None)
```

<a id="sym-891872"></a>

## FRemoteControlFunction::HashFunctionArguments

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 677 · function

```
uint32 FRemoteControlFunction::HashFunctionArguments(UFunction * InFunction)
```

AST · строки 677–702

```
679 Если (!InFunction)
681   Возвращает 0
684 Объявляет — uint32 Hash = GetTypeHash(InFunction->NumParms);
686 Цикл — for (TFieldIterator<FProperty> It(InFunction); It; ++It)
688   Объявляет — const bool Param = It->HasAnyPropertyFlags(CPF_Parm);
689   Объявляет — const bool OutParam = It->HasAnyPropertyFlags(CPF_OutParm) && !It->HasAnyPropertyFlags(CPF_ConstParm);
690   Объявляет — const bool ReturnParam = It->HasAnyPropertyFlags(CPF_ReturnParm);
692   Если (!Param || OutParam || ReturnParam)
694     Переходит к следующей итерации — continue;
697   Записывает в Hash значение HashCombine(Hash, GetTypeHash(It->GetClass()->GetFName()))
698   Записывает в Hash значение HashCombine(Hash, GetTypeHash(It->GetSize()))
701 Возвращает Hash
```

<a id="sym-891873"></a>

## operator <<

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlField.cpp, строка 705 · function

```
FArchive & operator <<(FArchive & Ar,FRemoteControlFunction & RCFunction)
```

Границы Ctags · строки 705–785

```
707 Вызывает Ar.UsingCustomVersion(FRemoteControlObjectVersion::GUID)
708 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
710 Вызывает FRemoteControlFunction::StaticStruct()->SerializeTaggedProperties(Ar, (uint8*)&RCFunction, FRemoteControlFunction::StaticStruct(), nullptr)
712 Если (Ar.IsLoading())
714   Ветка препроцессора — #if WITH_EDITOR
715     Если (RCFunction.Function_DEPRECATED && RCFunction.FunctionPath.IsValid())
717       Записывает в RCFunction.FunctionPath значение RCFunction.Function_DEPRECATED
721   Объявляет — int32 CustomVersion = Ar.CustomVer(FReleaseObjectVersion::GUID);
722   Объявляет — int64 NumSerializedBytesFromArchive = 0;
724   Если (CustomVersion >= FReleaseObjectVersion::RemoteControlSerializeFunctionArgumentsSize)
726     Операция — Ar << NumSerializedBytesFromArchive
729   Объявляет — int64 ArgsBegin = Ar.Tell();
730   Если (UFunction* Function = RCFunction.GetFunction())
732     Записывает в RCFunction.FunctionArguments значение MakeShared<FStructOnScope>(Function)
733     Вызывает Function->SerializeTaggedProperties(Ar, RCFunction.FunctionArguments->GetStructMemory(), Function, nullptr)
735     Если (ArgsBegin != INDEX_NONE && NumSerializedBytesFromArchive != 0 && (Ar.Tell() - ArgsBegin) != NumSerializedBytesFromArchive)
739       Вызывает UE_LOGF(LogRemoteControl, Warning, "Arguments size mismatch from size serialized in asset. Expected %lld, Actual: %lld", NumSerializedBytesFromArchive, Ar.Tell() - ArgsBegin)
740       Вызывает Ar.SetError()
743   Иначе
745     Вызывает UE_LOGF(LogRemoteControl, Warning, "%ls could not be loaded while deserialzing a Remote Control Function.", *RCFunction.FunctionPath.ToString())
746     Если (NumSerializedBytesFromArchive > 0)
749       Вызывает Ar.Seek(Ar.Tell() + NumSerializedBytesFromArchive)
753 Иначе
757   Объявляет — const int64 ArgumentsSizePos = Ar.Tell();
760   Объявляет — int64 ArgumentsSize = 0;
761   Операция — Ar << ArgumentsSize
764   Объявляет — const int64 ArgsBegin = Ar.Tell();
765   Если (UFunction* Function = RCFunction.CachedFunction.Get())
767     Вызывает Function->SerializeTaggedProperties(Ar, RCFunction.FunctionArguments->GetStructMemory(), Function, nullptr)
771   Если (ArgumentsSizePos != INDEX_NONE)
773     Объявляет — const int64 ArgsEnd = Ar.Tell();
774     Записывает в ArgumentsSize значение (ArgsEnd - ArgsBegin)
777     Вызывает Ar.Seek(ArgumentsSizePos)
778     Операция — Ar << ArgumentsSize
781     Вызывает Ar.Seek(ArgsEnd)
784 Возвращает Ar
```

<a id="sym-891874"></a>

## RemoteControlFieldUtils::ResolveSegment

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFieldPath.cpp, строка 8 · function

```
void RemoteControlFieldUtils::ResolveSegment(const FRCFieldPathSegment & Segment,UStruct * Owner,void * ContainerAddress,FRCFieldResolvedData & OutResolvedData)
```

AST · строки 8–37

```
11 Если (Owner == TBaseStructure<FInstancedStruct>::Get())
13   Объявляет — FInstancedStruct& InstancedStruct = *static_cast<FInstancedStruct*>(ContainerAddress);
14   Записывает в Owner значение const_cast<UScriptStruct*>(InstancedStruct.GetScriptStruct())
15   Записывает в ContainerAddress значение InstancedStruct.GetMutableMemory()
18 Если (FProperty* FoundField = FindFProperty<FProperty>(Owner, Segment.Name))
20   Записывает в OutResolvedData.ContainerAddress значение ContainerAddress
21   Записывает в OutResolvedData.Field значение FoundField
22   Записывает в OutResolvedData.Struct значение Owner
25   Если (!Segment.MapKey.IsEmpty() && FoundField->IsA<FMapProperty>())
27     Объявляет — FScriptMapHelper_InContainer MapHelper(CastField<FMapProperty>(FoundField), ContainerAddress);
28     Записывает в OutResolvedData.MapIndex значение MapHelper.FindMapIndexWithKey(&Segment.MapKey)
31 Иначе
33   Записывает в OutResolvedData.ContainerAddress значение nullptr
34   Записывает в OutResolvedData.Field значение nullptr
35   Записывает в OutResolvedData.Struct значение nullptr
```

<a id="sym-891875"></a>

## FRCFieldPathInfo::ResolveInternalRecursive

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFieldPath.cpp, строка 41 · function

```
bool FRCFieldPathInfo::ResolveInternalRecursive(UStruct * OwnerType,void * ContainerAddress,int32 SegmentIndex)
```

AST · строки 41–118

```
44 Если (OwnerType == TBaseStructure<FInstancedStruct>::Get() && Segments[SegmentIndex].Name == TEXT("Struct"))
49   Операция — ++SegmentIndex
50   Если (!ensureMsgf(SegmentIndex < Segments.Num(), TEXT("Instanced Structs expect more segments after 'Struct'. Index: %d, Num: %d"), SegmentIndex, Segments.Num()))
52     Возвращает false
56 Объявляет — const bool bLastSegment = (SegmentIndex == Segments.Num() - 1);
59 Объявляет — FRCFieldPathSegment& Segment = Segments[SegmentIndex];
60 Вызывает RemoteControlFieldUtils::ResolveSegment(Segment, OwnerType, ContainerAddress, Segment.ResolvedData)
62 Если (bLastSegment == false)
64   Если (Segment.IsResolved())
66     Объявляет — const int32 ArrayIndex = Segment.ArrayIndex == INDEX_NONE ? 0 : Segment.ArrayIndex;
69     Объявляет — FProperty* Property = Segment.ResolvedData.Field;
70     Если (FStructProperty* StructureProperty = CastField<FStructProperty>(Property))
72       Возвращает ResolveInternalRecursive(StructureProperty->Struct, StructureProperty->ContainerPtrToValuePtr<void>(ContainerAddress, ArrayIndex), SegmentIndex + 1)
74     Иначе
74       Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
77         Если (FStructProperty* ArrayInnerStructureProperty = CastField<FStructProperty>(ArrayProperty->Inner))
79           Объявляет — FScriptArrayHelper_InContainer ArrayHelper(ArrayProperty, ContainerAddress);
80           Если (ArrayHelper.IsValidIndex(ArrayIndex))
82             Возвращает ResolveInternalRecursive(ArrayInnerStructureProperty->Struct, reinterpret_cast<void*>(ArrayHelper.GetRawPtr(ArrayIndex)), SegmentIndex + 1)
86       Иначе
86         Если (FSetProperty* SetProperty = CastField<FSetProperty>(Property))
89           Если (FStructProperty* SetInnerStructureProperty = CastField<FStructProperty>(SetProperty->ElementProp))
91             Объявляет — FScriptSetHelper_InContainer SetHelper(SetProperty, ContainerAddress);
92             Если (SetHelper.IsValidIndex(ArrayIndex))
94               Возвращает ResolveInternalRecursive(SetInnerStructureProperty->Struct, reinterpret_cast<void*>(SetHelper.GetElementPtr(ArrayIndex)), SegmentIndex + 1)
98         Иначе
98           Если (FMapProperty* MapProperty = CastField<FMapProperty>(Property))
101             Если (FStructProperty* MapInnerStructureProperty = CastField<FStructProperty>(MapProperty->ValueProp))
103               Объявляет — FScriptMapHelper_InContainer MapHelper(MapProperty, ContainerAddress);
104               Объявляет — int32 MapIndex = Segment.ResolvedData.MapIndex != INDEX_NONE ? Segment.ResolvedData.MapIndex : ArrayIndex;
105               Если (MapHelper.IsValidIndex(MapIndex))
107                 Возвращает ResolveInternalRecursive(MapInnerStructureProperty->Struct, reinterpret_cast<void*>(MapHelper.GetValuePtr(MapIndex)), SegmentIndex + 1)
113     Возвращает false
117 Возвращает Segment.IsResolved()
```

<a id="sym-891876"></a>

## FRCFieldPathInfo::FRCFieldPathInfo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFieldPath.cpp, строка 120 · function

```
FRCFieldPathInfo::FRCFieldPathInfo(const FString & PathInfo,bool bCleanDuplicates)
```

Передаёт управление Initialize с аргументами PathInfo, bCleanDuplicates. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает Initialize(PathInfo, bCleanDuplicates)
```

<a id="sym-891877"></a>

## FRCFieldPathInfo::FRCFieldPathInfo

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFieldPath.cpp, строка 125 · function

```
FRCFieldPathInfo::FRCFieldPathInfo(FProperty * Property)
```

AST · строки 125–131

```
127 Если (ensure(Property))
129   Вызывает Initialize(Property->GetName(), false)
```

<a id="sym-891878"></a>

## FRCFieldPathInfo::Resolve

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFieldPath.cpp, строка 133 · function

```
bool FRCFieldPathInfo::Resolve(UObject * Owner)
```

AST · строки 133–148

```
135 Если (Owner == nullptr)
137   Возвращает false
140 Если (Segments.Num() <= 0)
142   Возвращает false
145 Объявляет — void* ContainerAddress = reinterpret_cast<void*>(Owner);
146 Объявляет — UStruct* Type = Owner->GetClass();
147 Возвращает ResolveInternalRecursive(Type, ContainerAddress, 0)
```

<a id="sym-891879"></a>

## FRCFieldPathInfo::IsResolved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFieldPath.cpp, строка 150 · function

```
bool FRCFieldPathInfo::IsResolved() const
```

AST · строки 150–159

```
152 Объявляет — const int32 SegmentCount = GetSegmentCount();
153 Если (SegmentCount <= 0)
155   Возвращает false
158 Возвращает GetFieldSegment(SegmentCount - 1).IsResolved()
```

<a id="sym-891880"></a>

## FRCFieldPathInfo::IsEqual

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFieldPath.cpp, строка 161 · function

```
bool FRCFieldPathInfo::IsEqual(FStringView OtherPath) const
```

AST · строки 161–164

```
163 Возвращает GetTypeHash(OtherPath) == PathHash
```

<a id="sym-891881"></a>

## FRCFieldPathInfo::IsEqual

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFieldPath.cpp, строка 166 · function

```
bool FRCFieldPathInfo::IsEqual(const FRCFieldPathInfo & OtherPath) const
```

Результат определяет оператор == для левого операнда OtherPath.PathHash и правого операнда PathHash.

AST · строки 166–169

```
168 Возвращает OtherPath.PathHash == PathHash
```

<a id="sym-891882"></a>

## FRCFieldPathInfo::ToString

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFieldPath.cpp, строка 171 · function

```
FString FRCFieldPathInfo::ToString(int32 EndSegment) const
```

AST · строки 171–190

```
173 Объявляет — const int32 LastSegment = EndSegment == INDEX_NONE ? Segments.Num() : FMath::Min(Segments.Num(), EndSegment);
174 Объявляет — FString FullPath;
175 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < LastSegment; ++SegmentIndex)
177   Объявляет — const FRCFieldPathSegment& Segment = GetFieldSegment(SegmentIndex);
180   Обновляет FullPath операцией += с Segment.ToString()
183   Если (SegmentIndex < GetSegmentCount() - 1)
185     Обновляет FullPath операцией += с TEXT(".")
189 Возвращает FullPath
```

<a id="sym-891883"></a>

## FRCFieldPathInfo::ToPathPropertyString

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFieldPath.cpp, строка 192 · function

```
FString FRCFieldPathInfo::ToPathPropertyString(int32 EndSegment) const
```

AST · строки 192–211

```
194 Объявляет — const int32 LastSegment = EndSegment == INDEX_NONE ? Segments.Num() : FMath::Min(Segments.Num(), EndSegment);
195 Объявляет — FString FullPath;
196 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < LastSegment; ++SegmentIndex)
198   Объявляет — const FRCFieldPathSegment& Segment = GetFieldSegment(SegmentIndex);
201   Обновляет FullPath операцией += с Segment.ToString(true /*bDuplicateContainer*/)
204   Если (SegmentIndex < GetSegmentCount() - 1)
206     Обновляет FullPath операцией += с TEXT(".")
210 Возвращает FullPath
```

<a id="sym-891884"></a>

## FRCFieldPathInfo::GetFieldSegment

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFieldPath.cpp, строка 213 · function

```
const FRCFieldPathSegment & FRCFieldPathInfo::GetFieldSegment(int32 Index) const
```

Границы Ctags · строки 213–217

```
215 Вызывает check(Segments.IsValidIndex(Index))
216 Возвращает Segments[Index]
```

<a id="sym-891885"></a>

## FRCFieldPathInfo::GetResolvedData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFieldPath.cpp, строка 219 · function

```
FRCFieldResolvedData FRCFieldPathInfo::GetResolvedData() const
```

AST · строки 219–227

```
221 Если (IsResolved())
223   Возвращает GetFieldSegment(GetSegmentCount() - 1).ResolvedData
226 Возвращает FRCFieldResolvedData()
```

<a id="sym-891886"></a>

## FRCFieldPathInfo::GetFieldName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFieldPath.cpp, строка 229 · function

```
FName FRCFieldPathInfo::GetFieldName() const
```

AST · строки 229–237

```
231 Если (GetSegmentCount() <= 0)
233   Возвращает NAME_None
236 Возвращает *GetFieldSegment(GetSegmentCount() - 1).ToString()
```

<a id="sym-891887"></a>

## FRCFieldPathSegment::FRCFieldPathSegment

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFieldPath.cpp, строка 239 · function

```
FRCFieldPathSegment::FRCFieldPathSegment(FStringView SegmentName)
```

AST · строки 239–300

```
241 Объявляет — bool bValidSegment = false;
243 Объявляет — int32 FieldNameEnd = MAX_int32;
244 Объявляет — int32 OpenBracketIndex;
245 Если (SegmentName.FindChar('[', OpenBracketIndex))
247   Если (OpenBracketIndex > 0)
249     Записывает в FieldNameEnd значение OpenBracketIndex
252     Объявляет — int32 CloseBracketIndex;
253     Если (SegmentName.FindChar(']', CloseBracketIndex) && (CloseBracketIndex > OpenBracketIndex + 1))
255       Если (SegmentName[OpenBracketIndex + 1] == TEXT('\"') && SegmentName[CloseBracketIndex - 1] == TEXT('\"'))
258         Объявляет — const int32 KeyStartIndex = OpenBracketIndex + 2;
259         Объявляет — const int32 KeyEndIndex = CloseBracketIndex - 2;
261         Записывает в MapKey значение SegmentName.Mid(KeyStartIndex, KeyEndIndex - OpenBracketIndex - 1)
262         Записывает в bValidSegment значение true
264       Иначе
267         Объявляет — FStringView IndexString = SegmentName.Mid(OpenBracketIndex + 1, CloseBracketIndex - OpenBracketIndex - 1);
268         Записывает в ArrayIndex значение FCString::Atoi(IndexString.GetData())
271         Объявляет — const bool bInvalidIndex = (ArrayIndex == INDEX_NONE) || (ArrayIndex == 0 && IndexString.Len() != 1);
274         Если (!bInvalidIndex)
276           Записывает в bValidSegment значение true
280         Объявляет — FStringView OnlyName = SegmentName.Left(FieldNameEnd);
281         Объявляет — static const FString ValueSuffix = TEXT("_Value");
282         Если (OnlyName.EndsWith(ValueSuffix))
284           Записывает в ValuePropertyName значение OnlyName.LeftChop(ValueSuffix.Len())
290 Иначе
292   Записывает в bValidSegment значение true
295 Если (bValidSegment)
297   Объявляет — FStringView FieldName = SegmentName.Mid(0, FieldNameEnd);
298   Записывает в Name значение FName(FieldName)
```

<a id="sym-891888"></a>

## FRCFieldPathSegment::IsResolved

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFieldPath.cpp, строка 302 · function

```
bool FRCFieldPathSegment::IsResolved() const
```

AST · строки 302–307

```
304 Объявляет — const bool bMapKeyResolved = MapKey.IsEmpty() || (!MapKey.IsEmpty() && ResolvedData.MapIndex != INDEX_NONE);
305 Возвращает ResolvedData.IsValid() && bMapKeyResolved
```

<a id="sym-891889"></a>

## FRCFieldPathSegment::ToString

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFieldPath.cpp, строка 309 · function

```
FString FRCFieldPathSegment::ToString(bool bDuplicateContainer) const
```

AST · строки 309–354

```
311 Объявляет — FString Output;
312 Объявляет — FString IndexString = ArrayIndex != INDEX_NONE ? FString::FromInt(ArrayIndex) : MapKey;
314 Если (ArrayIndex == INDEX_NONE && MapKey.IsEmpty())
316   Записывает в Output значение FString::Printf(TEXT("%s"), *Name.ToString())
318 Иначе
321   Если (bDuplicateContainer)
323     Если (ValuePropertyName.IsEmpty())
325       Записывает в Output значение FString::Printf(TEXT("%s.%s[%s]"), *Name.ToString(), *Name.ToString(), *IndexString)
327     Иначе
329       Если (ArrayIndex != INDEX_NONE)
331         Записывает в Output значение FString::Printf(TEXT("%s.%s_Value[%d]"), *Name.ToString(), *ValuePropertyName, ArrayIndex)
333       Иначе
333         Если (!MapKey.IsEmpty())
336           Если (IsResolved() && ResolvedData.Field->IsA<FMapProperty>())
338             Объявляет — FScriptMapHelper_InContainer MapHelper(CastField<FMapProperty>(ResolvedData.Field), ResolvedData.ContainerAddress);
339             Объявляет — int32 ElementIndex = MapHelper.FindMapIndexWithKey(&MapKey);
340             Если (ElementIndex != INDEX_NONE)
342               Записывает в Output значение FString::Printf(TEXT("%s.%s_Value[%d]"), *Name.ToString(), *ValuePropertyName, ElementIndex)
348   Иначе
350     Записывает в Output значение FString::Printf(TEXT("%s[%s]"), *Name.ToString(), *IndexString)
353 Возвращает Output
```

<a id="sym-891890"></a>

## FRCFieldPathSegment::ClearResolvedData

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFieldPath.cpp, строка 356 · function

```
void FRCFieldPathSegment::ClearResolvedData()
```

AST · строки 356–359

```
358 Записывает в ResolvedData значение FRCFieldResolvedData()
```

<a id="sym-891891"></a>

## FRCFieldPathInfo::ToPropertyChangedEvent

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFieldPath.cpp, строка 361 · function

```
FPropertyChangedEvent FRCFieldPathInfo::ToPropertyChangedEvent(EPropertyChangeType::Type InChangeType) const
```

AST · строки 361–374

```
363 Вызывает check(IsResolved())
365 Объявляет — FPropertyChangedEvent PropertyChangedEvent(GetFieldSegment(GetSegmentCount() - 1).ResolvedData.Field, InChangeType);
368 Если (GetSegmentCount() > 1)
370   Вызывает PropertyChangedEvent.SetActiveMemberProperty(GetFieldSegment(0).ResolvedData.Field)
373 Возвращает PropertyChangedEvent
```

<a id="sym-891892"></a>

## FRCFieldPathInfo::ToEditPropertyChain

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFieldPath.cpp, строка 376 · function

```
void FRCFieldPathInfo::ToEditPropertyChain(FEditPropertyChain & OutPropertyChain) const
```

AST · строки 376–392

```
378 Вызывает check(IsResolved())
381 Цикл — for (int32 Index = 0; Index < GetSegmentCount(); ++Index)
383   Объявляет — const FRCFieldPathSegment& Segment = GetFieldSegment(Index);
384   Вызывает OutPropertyChain.AddTail(Segment.ResolvedData.Field)
387 Вызывает OutPropertyChain.SetActivePropertyNode(OutPropertyChain.GetTail()->GetValue())
388 Если (GetSegmentCount() > 1)
390   Вызывает OutPropertyChain.SetActiveMemberPropertyNode(OutPropertyChain.GetHead()->GetValue())
```

<a id="sym-891893"></a>

## FRCFieldPathInfo::ToPropertyPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFieldPath.cpp, строка 395 · function

```
TSharedRef<FPropertyPath> FRCFieldPathInfo::ToPropertyPath() const
```

AST · строки 395–434

```
397 Объявляет — TSharedRef<FPropertyPath> Path = FPropertyPath::CreateEmpty();
398 Вызывает check(IsResolved())
400 Перебор — for (const FRCFieldPathSegment& Segment : Segments)
402   Если (!Segment.Name.IsNone())
405     Если (!Segment.MapKey.IsEmpty())
407       Вызывает Path->AddProperty(FPropertyInfo(Segment.ResolvedData.Field))
410     Если (Segment.ArrayIndex != -1)
412       Если (FArrayProperty* Property = CastField<FArrayProperty>(Segment.ResolvedData.Field))
414         Объявляет — FPropertyInfo Info;
415         Записывает в Info.Property значение Segment.ResolvedData.Field
417         Вызывает Path->AddProperty(FPropertyInfo(Property))
418         Вызывает Path->AddProperty(FPropertyInfo(Property->Inner, Segment.ArrayIndex))
420         Переходит к следующей итерации — continue;
425     Объявляет — FPropertyInfo Info;
426     Записывает в Info.Property значение Segment.ResolvedData.Field
427     Записывает в Info.ArrayIndex значение Segment.ArrayIndex
429     Вызывает Path->AddProperty(Info)
433 Возвращает Path
```

<a id="sym-891894"></a>

## FRCFieldPathInfo::Initialize

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFieldPath.cpp, строка 437 · function

```
void FRCFieldPathInfo::Initialize(const FString & PathInfo,bool bCleanDuplicates)
```

AST · строки 437–472

```
439 Объявляет — TArray<FString> PathSegment;
440 Вызывает PathInfo.ParseIntoArray(PathSegment, TEXT("."))
442 Вызывает Segments.Reserve(PathSegment.Num())
443 Цикл — for (int32 Index = 0; Index < PathSegment.Num(); ++Index)
445   Объявляет — const FString& SegmentString = PathSegment[Index];
446   Объявляет — FRCFieldPathSegment NewSegment(SegmentString);
448   Если (bCleanDuplicates && Index > 0 && NewSegment.ArrayIndex != INDEX_NONE)
450     Объявляет — FRCFieldPathSegment& PreviousSegment = Segments[Segments.Num() - 1];
452     Если (PreviousSegment.Name == NewSegment.Name)
455       Записывает в PreviousSegment.ArrayIndex значение NewSegment.ArrayIndex
456       Переходит к следующей итерации — continue;
458     Иначе
458       Если (!NewSegment.ValuePropertyName.IsEmpty())
461         Записывает в PreviousSegment.ValuePropertyName значение NewSegment.ValuePropertyName
462         Записывает в PreviousSegment.ArrayIndex значение NewSegment.ArrayIndex
463         Переходит к следующей итерации — continue;
468   Вызывает Segments.Emplace(MoveTemp(NewSegment))
471 Записывает в PathHash значение GetTypeHash(PathInfo)
```

<a id="sym-891895"></a>

## RemoteControlFunctionLibrary::GetOrCreateGroup

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFunctionLibrary.cpp, строка 8 · function

```
FGuid RemoteControlFunctionLibrary::GetOrCreateGroup(URemoteControlPreset * Preset,const FString & GroupName)
```

AST · строки 8–27

```
10 Объявляет — FGuid GroupId;
11 Если (GroupName.IsEmpty())
13   Записывает в GroupId значение Preset->Layout.GetDefaultGroup().Id
15 Иначе
17   Если (FRemoteControlPresetGroup* Group = Preset->Layout.GetGroupByName(*GroupName))
19     Записывает в GroupId значение Group->Id
21   Иначе
23     Записывает в GroupId значение Preset->Layout.CreateGroup(*GroupName).Id
26 Возвращает GroupId
```

<a id="sym-891896"></a>

## RemoteControlFunctionLibrary::TransformLinearColorRangeToColorGradingRange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFunctionLibrary.cpp, строка 30 · function

```
void RemoteControlFunctionLibrary::TransformLinearColorRangeToColorGradingRange(FVector4 & Value,float MinValue,float MaxValue)
```

AST · строки 30–36

```
32 Вызывает check(MaxValue > MinValue)
34 Обновляет Value операцией *= с (MaxValue - MinValue)
35 Обновляет Value операцией += с FVector4(MinValue, MinValue, MinValue, MinValue)
```

<a id="sym-891897"></a>

## RemoteControlFunctionLibrary::TransformColorGradingRangeToLinearColorRange

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFunctionLibrary.cpp, строка 39 · function

```
void RemoteControlFunctionLibrary::TransformColorGradingRangeToLinearColorRange(FVector4 & Value,float MinValue,float MaxValue)
```

AST · строки 39–45

```
41 Вызывает check(MaxValue > MinValue)
43 Обновляет Value операцией -= с FVector4(MinValue, MinValue, MinValue, MinValue)
44 Обновляет Value операцией /= с (MaxValue - MinValue)
```

<a id="sym-891898"></a>

## RemoteControlFunctionLibrary::ApplyWheelColorBaseDelta

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFunctionLibrary.cpp, строка 50 · function

```
void RemoteControlFunctionLibrary::ApplyWheelColorBaseDelta(FLinearColor & InOutColor,const FColorWheelColorBase & DeltaValue,const FColorWheelColorBase & ReferenceColor,float MinValue,float MaxValue)
```

AST · строки 50–83

```
53 Записывает в InOutColor значение InOutColor.LinearRGBToHSV()
55 Объявляет — FVector2D Position;
57 Если (InOutColor.B > UE_DOUBLE_KINDA_SMALL_NUMBER)
60   Объявляет — const double HueRadians = FMath::DegreesToRadians(InOutColor.R);
61   Записывает в Position значение FVector2D(FMath::Cos(HueRadians), FMath::Sin(HueRadians))
64   Обновляет Position операцией *= с InOutColor.G
66 Иначе
69   Записывает в Position значение ReferenceColor.Position
73 Обновляет Position операцией += с FVector2D(DeltaValue.Position.X, DeltaValue.Position.Y)
74 Записывает в InOutColor.R значение FMath::Fmod(FMath::RadiansToDegrees(FMath::Atan2(Position.Y, Position.X)) + 360.0, 360.0)
75 Записывает в InOutColor.G значение FMath::Clamp(Position.Length(), MinValue, MaxValue)
78 Вызывает check(MaxValue > MinValue)
79 Объявляет — float ScaledDeltaValue = DeltaValue.Value / (MaxValue - MinValue);
80 Записывает в InOutColor.B значение FMath::Clamp(InOutColor.B + ScaledDeltaValue, MinValue, MaxValue)
82 Записывает в InOutColor значение InOutColor.HSVToLinearRGB()
```

<a id="sym-891899"></a>

## RemoteControlFunctionLibrary::SetPropertyAndFireEvents

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFunctionLibrary.cpp, строка 86 · function

```
void RemoteControlFunctionLibrary::SetPropertyAndFireEvents(const FRCObjectReference & InObjectRef,const void * InValue,bool bIsInteractive)
```

AST · строки 86–106

```
88 Ветка препроцессора — #if WITH_EDITOR
89   Объявляет — FEditPropertyChain PropertyChain;
90   Вызывает InObjectRef.PropertyPathInfo.ToEditPropertyChain(PropertyChain)
91   Вызывает InObjectRef.Object->PreEditChange(PropertyChain)
92   Вызывает InObjectRef.Object->Modify()
95 Вызывает InObjectRef.Property->SetValue_InContainer(InObjectRef.ContainerAdress, InValue)
97 Ветка препроцессора — #if WITH_EDITOR
98   Вызывает SnapshotTransactionBuffer(InObjectRef.Object.Get())
100   Объявляет — FPropertyChangedEvent PropertyEvent = InObjectRef.PropertyPathInfo.ToPropertyChangedEvent();
101   Записывает в PropertyEvent.ChangeType значение bIsInteractive ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet
103   Объявляет — FPropertyChangedChainEvent PropertyChainEvent(PropertyChain, PropertyEvent);
104   Вызывает InObjectRef.Object->PostEditChangeChainProperty(PropertyChainEvent)
```

<a id="sym-891900"></a>

## URemoteControlFunctionLibrary::ExposeProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFunctionLibrary.cpp, строка 109 · function

```
bool URemoteControlFunctionLibrary::ExposeProperty(URemoteControlPreset * Preset,UObject * SourceObject,const FString & Property,FRemoteControlOptionalExposeArgs Args)
```

AST · строки 109–116

```
111 Если (Preset && SourceObject)
113   Возвращает Preset->ExposeProperty(SourceObject, Property, {Args.DisplayName, RemoteControlFunctionLibrary::GetOrCreateGroup(Preset, Args.GroupName)}).IsValid()
115 Возвращает false
```

<a id="sym-891901"></a>

## URemoteControlFunctionLibrary::ExposeFunction

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFunctionLibrary.cpp, строка 118 · function

```
bool URemoteControlFunctionLibrary::ExposeFunction(URemoteControlPreset * Preset,UObject * SourceObject,const FString & Function,FRemoteControlOptionalExposeArgs Args)
```

AST · строки 118–128

```
120 Если (Preset && SourceObject)
122   Если (UFunction* TargetFunction = SourceObject->FindFunction(*Function))
124     Возвращает Preset->ExposeFunction(SourceObject, TargetFunction, { Args.DisplayName, RemoteControlFunctionLibrary::GetOrCreateGroup(Preset, Args.GroupName) }).IsValid()
127 Возвращает false
```

<a id="sym-891902"></a>

## URemoteControlFunctionLibrary::ExposeActor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFunctionLibrary.cpp, строка 130 · function

```
bool URemoteControlFunctionLibrary::ExposeActor(URemoteControlPreset * Preset,AActor * Actor,FRemoteControlOptionalExposeArgs Args)
```

AST · строки 130–137

```
132 Если (Preset && Actor)
134   Возвращает Preset->ExposeActor(Actor, {Args.DisplayName, RemoteControlFunctionLibrary::GetOrCreateGroup(Preset, Args.GroupName)}).IsValid()
136 Возвращает false
```

<a id="sym-891903"></a>

## URemoteControlFunctionLibrary::ApplyColorWheelDelta

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFunctionLibrary.cpp, строка 139 · function

```
bool URemoteControlFunctionLibrary::ApplyColorWheelDelta(UObject * TargetObject,const FString & PropertyName,const FColorWheelColor & DeltaValue,const FColorWheelColor & ReferenceColor,bool bIsInteractive)
```

AST · строки 139–171

```
141 Объявляет — FRCObjectReference ObjectRef;
142 Вызывает IRemoteControlModule::Get().ResolveObject(ERCAccess::WRITE_ACCESS, TargetObject->GetPathName(), PropertyName, ObjectRef)
144 Если (!ObjectRef.IsValid())
146   Возвращает false
149 Если (const FStructProperty* ColorProperty = CastField<FStructProperty>(ObjectRef.Property.Get()))
151   Если (ColorProperty->Struct != TBaseStructure<FLinearColor>::Get())
154     Возвращает false
157   Объявляет — FLinearColor Color;
158   Вызывает ColorProperty->GetValue_InContainer(ObjectRef.ContainerAdress, &Color)
160   Вызывает RemoteControlFunctionLibrary::ApplyWheelColorBaseDelta(Color, DeltaValue, ReferenceColor, 0.f, 1.f)
163   Записывает в Color.A значение FMath::Clamp(Color.A + DeltaValue.Alpha, 0.f, 1.f)
165   Вызывает RemoteControlFunctionLibrary::SetPropertyAndFireEvents(ObjectRef, &Color, bIsInteractive)
167   Возвращает true
170 Возвращает false
```

<a id="sym-891904"></a>

## URemoteControlFunctionLibrary::ApplyColorGradingWheelDelta

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlFunctionLibrary.cpp, строка 173 · function

```
bool URemoteControlFunctionLibrary::ApplyColorGradingWheelDelta(UObject * TargetObject,const FString & PropertyName,const FColorGradingWheelColor & DeltaValue,const FColorGradingWheelColor & ReferenceColor,bool bIsInteractive,float MinValue,float MaxValue)
```

AST · строки 173–217

```
175 Если (MinValue >= MaxValue || !TargetObject)
177   Возвращает false
180 Объявляет — FRCObjectReference ObjectRef;
181 Вызывает IRemoteControlModule::Get().ResolveObject(ERCAccess::WRITE_ACCESS, TargetObject->GetPathName(), PropertyName, ObjectRef)
183 Если (!ObjectRef.IsValid())
185   Возвращает false
188 Если (const FStructProperty* ColorProperty = CastField<FStructProperty>(ObjectRef.Property.Get()))
190   Если (ColorProperty->Struct != TBaseStructure<FVector4>::Get())
193     Возвращает false
197   Объявляет — FVector4 VectorValue;
198   Вызывает ColorProperty->GetValue_InContainer(ObjectRef.ContainerAdress, &VectorValue)
200   Объявляет — const float OldLuminance = VectorValue.W;
202   Вызывает RemoteControlFunctionLibrary::TransformColorGradingRangeToLinearColorRange(VectorValue, MinValue, MaxValue)
204   Объявляет — FLinearColor Color(VectorValue.X, VectorValue.Y, VectorValue.Z);
205   Вызывает RemoteControlFunctionLibrary::ApplyWheelColorBaseDelta(Color, DeltaValue, ReferenceColor, MinValue, MaxValue)
206   Записывает в VectorValue значение FVector4(Color)
208   Вызывает RemoteControlFunctionLibrary::TransformLinearColorRangeToColorGradingRange(VectorValue, MinValue, MaxValue)
209   Записывает в VectorValue.W значение OldLuminance + DeltaValue.Luminance
211   Вызывает RemoteControlFunctionLibrary::SetPropertyAndFireEvents(ObjectRef, &VectorValue, bIsInteractive)
213   Возвращает true
216 Возвращает false
```

<a id="sym-891905"></a>

## FMaterialHelper::GetFieldPathCallback

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInstanceMaterial.cpp, строка 23 · function

```
FString FMaterialHelper::GetFieldPathCallback(const FName & InPropertyName,const FRCFieldPathInfo & InOriginalFieldPath,const int32 InIndex)
```

AST · строки 23–33

```
25 Объявляет — FString FieldPathString = FString::Printf(TEXT("%s[%d].ParameterValue"), *InPropertyName.ToString(), InIndex);
27 Если (InOriginalFieldPath.Segments.Num() > 1)
29   Обновляет FieldPathString операцией += с TEXT(".") + InOriginalFieldPath.Segments[1].ToString()
32 Возвращает FieldPathString
```

<a id="sym-891906"></a>

## FMaterialHelper::GetFontFieldPathCallback

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInstanceMaterial.cpp, строка 36 · function

```
FString FMaterialHelper::GetFontFieldPathCallback(const FName & InPropertyName,const FRCFieldPathInfo & InOriginalFieldPath,const int32 InIndex)
```

AST · строки 36–50

```
38 Объявляет — FString FieldPathString;
40 Если (InOriginalFieldPath.Segments.Num() > 1)
42   Записывает в FieldPathString значение FString::Printf(TEXT("%s[%d].%s"), *InPropertyName.ToString(), InIndex, *InOriginalFieldPath.Segments[1].ToString())
44 Иначе
46   Записывает в FieldPathString значение FString::Printf(TEXT("%s[%d].FontValue"), *InPropertyName.ToString(), InIndex)
49 Возвращает FieldPathString
```

<a id="sym-891907"></a>

## FMaterialHelper::FindParameterIndexByName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInstanceMaterial.cpp, строка 58 · function

```
int32 FMaterialHelper::FindParameterIndexByName(const TArray<ParameterType> & Parameters,const FHashedMaterialParameterInfo & ParameterInfo)
```

AST · строки 58–70

```
60 Цикл — for (int32 ParameterIndex = 0; ParameterIndex < Parameters.Num(); ++ParameterIndex)
62   Объявляет — const ParameterType* Parameter = &Parameters[ParameterIndex];
63   Если (Parameter->ParameterInfo == ParameterInfo)
65     Возвращает ParameterIndex
69 Возвращает INDEX_NONE
```

<a id="sym-891908"></a>

## FMaterialHelper::ReplaceFieldPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInstanceMaterial.cpp, строка 74 · function

```
bool FMaterialHelper::ReplaceFieldPath(FFieldPathCallback InFieldPathCallback,const FName & InPropertyName,const TArray<ParameterType> & Parameters,const FHashedMaterialParameterInfo & ParameterInfo,const FRCFieldPathInfo & OriginalFieldPath,FRCFieldPathInfo & OutFieldPath)
```

AST · строки 74–90

```
79 Объявляет — const int32 Index = FindParameterIndexByName(Parameters, ParameterInfo);
80 Если (Index == INDEX_NONE)
82   Возвращает false
85 Объявляет — const FString FieldPathString = InFieldPathCallback(InPropertyName, OriginalFieldPath, Index);
87 Записывает в OutFieldPath значение FieldPathString
89 Возвращает true
```

<a id="sym-891909"></a>

## FMaterialHelper::ReplaceFieldPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInstanceMaterial.cpp, строка 94 · function

```
bool FMaterialHelper::ReplaceFieldPath(UMaterialInstance * InMaterialInstance,UDEditorParameterValue * InEditorParameterValue,const FRCFieldPathInfo & OriginalFieldPath,FRCFieldPathInfo & OutFieldPath)
```

AST · строки 94–126

```
96 Объявляет — bool bReplaced = false;
98 Объявляет — const FMaterialParameterInfo& ParameterInfo = InEditorParameterValue->ParameterInfo;
100 Если (InEditorParameterValue->IsA<UDEditorScalarParameterValue>())
102   Записывает в bReplaced значение ReplaceFieldPath(GetFieldPathCallback, GET_MEMBER_NAME_STRING_CHECKED(UMaterialInstance, ScalarParameterValues), InMaterialInstance->ScalarParameterValues, ParameterInfo, OriginalFieldPath, OutFieldPath)
106 Иначе
106   Если (InEditorParameterValue->IsA<UDEditorVectorParameterValue>())
108     Записывает в bReplaced значение ReplaceFieldPath(GetFieldPathCallback, GET_MEMBER_NAME_STRING_CHECKED(UMaterialInstance, VectorParameterValues), InMaterialInstance->VectorParameterValues, ParameterInfo, OriginalFieldPath, OutFieldPath)
112   Иначе
112     Если (InEditorParameterValue->IsA<UDEditorTextureParameterValue>())
114       Записывает в bReplaced значение ReplaceFieldPath(GetFieldPathCallback, GET_MEMBER_NAME_STRING_CHECKED(UMaterialInstance, TextureParameterValues), InMaterialInstance->TextureParameterValues, ParameterInfo, OriginalFieldPath, OutFieldPath)
118     Иначе
118       Если (InEditorParameterValue->IsA<UDEditorFontParameterValue>())
120         Записывает в bReplaced значение ReplaceFieldPath(GetFontFieldPathCallback, GET_MEMBER_NAME_STRING_CHECKED(UMaterialInstance, FontParameterValues), InMaterialInstance->FontParameterValues, ParameterInfo, OriginalFieldPath, OutFieldPath)
125 Возвращает bReplaced
```

<a id="sym-891910"></a>

## FMaterialHelper::FindParameterValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInstanceMaterial.cpp, строка 129 · function

```
const ParameterType * FMaterialHelper::FindParameterValue(const TArray<ParameterType> & Parameters,const FName & InName)
```

AST · строки 129–135

```
131 Возвращает Parameters.FindByPredicate([&InName](const ParameterType& InValue) { return InValue.ParameterInfo.Name == InName; })
```

<a id="sym-891911"></a>

## FMaterialHelper::FindParameterValue::__anonfacad3170102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInstanceMaterial.cpp, строка 132 · function

```
FMaterialHelper::FindParameterValue::__anonfacad3170102(const ParameterType& InValue)
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — [&InName]
133 Возвращает InValue.ParameterInfo.Name == InName
```

<a id="sym-891912"></a>

## FRemoteControlInstanceMaterial::FRemoteControlInstanceMaterial

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInstanceMaterial.cpp, строка 142 · function

```
FRemoteControlInstanceMaterial::FRemoteControlInstanceMaterial(URemoteControlPreset * InPreset,FName InLabel,UDEditorParameterValue * InEditorParameterValue,const FRCFieldPathInfo & InOriginalFieldPathInfo,UObject * InInstance,const FRCFieldPathInfo & InFieldPath,const TArray<URemoteControlBinding * > & InBindings)
```

AST · строки 142–152

```
146 Инициализирует — : FRemoteControlProperty(InPreset, InLabel, InFieldPath, InBindings) , OriginalFieldPathInfo(InOriginalFieldPathInfo) , InstancePath(InInstance)
150 Записывает в OriginalClass значение InEditorParameterValue->GetClass()
151 Записывает в ParameterInfo значение InEditorParameterValue->ParameterInfo
```

<a id="sym-891913"></a>

## FRemoteControlInstanceMaterial::OnObjectPropertyChanged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInstanceMaterial.cpp, строка 156 · function

```
void FRemoteControlInstanceMaterial::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent &)
```

AST · строки 156–251

```
158 Объявляет — UMaterialInstance* InputMaterialInstance = Cast<UMaterialInstance>(InObject);
159 Объявляет — UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(InstancePath.ResolveObject());
161 Если (!InputMaterialInstance || !MaterialInstance || InputMaterialInstance != MaterialInstance)
163   Завершает вызов без значения
166 Объявляет — UDEditorParameterValue* DEditorParameterValue = [InputMaterialInstance, this]() { UDEditorParameterValue* ReturnParameterValue = nullptr; for (TObjectIterator<UDEditorParameterValue> It; It; ++It) { UDEditorParameterValue* ParameterValue = *It; if (!ParameterValue || !ParameterValue->IsValidLowLevelFast()) { continue; } if (ParameterValue->ParameterInfo.Name != ParameterInfo.Name) { continue; } if(UMaterialEditorInstanceConstant* MaterialEditorInstanceConstant = Cast<UMaterialEditorInstanceConstant>(ParameterValue->GetOuter())) { if (MaterialEditorInstanceConstant->SourceInstance == InputMaterialInstance) { ReturnParameterValue = ParameterValue; } } } return ReturnParameterValue; }();
195 Если (!DEditorParameterValue)
197   Завершает вызов без значения
200 Объявляет — const FName EditorValueParameterName = DEditorParameterValue->ParameterInfo.Name;
202 Если (UDEditorScalarParameterValue* ScalarParameterValue = Cast<UDEditorScalarParameterValue>(DEditorParameterValue))
204   Объявляет — const FScalarParameterValue* FoundScalarParameterValue = FMaterialHelper::FindParameterValue(MaterialInstance->ScalarParameterValues, EditorValueParameterName);
206   Если (FoundScalarParameterValue)
208     Если (!FMath::IsNearlyEqual(ScalarParameterValue->ParameterValue ,FoundScalarParameterValue->ParameterValue))
210       Записывает в ScalarParameterValue->ParameterValue значение FoundScalarParameterValue->ParameterValue
214 Иначе
214   Если (UDEditorVectorParameterValue* VectorParameterValue = Cast<UDEditorVectorParameterValue>(DEditorParameterValue))
216     Объявляет — const FVectorParameterValue* FoundVectorParameterValue = FMaterialHelper::FindParameterValue(MaterialInstance->VectorParameterValues, EditorValueParameterName);
218     Если (FoundVectorParameterValue)
220       Если (VectorParameterValue->ParameterValue != FoundVectorParameterValue->ParameterValue)
222         Записывает в VectorParameterValue->ParameterValue значение FoundVectorParameterValue->ParameterValue
226   Иначе
226     Если (UDEditorTextureParameterValue* TextureParameterValue = Cast<UDEditorTextureParameterValue>(DEditorParameterValue))
228       Объявляет — const FTextureParameterValue* FoundTextureParameterValue = FMaterialHelper::FindParameterValue(MaterialInstance->TextureParameterValues, EditorValueParameterName);
230       Если (FoundTextureParameterValue)
232         Если (TextureParameterValue->ParameterValue != FoundTextureParameterValue->ParameterValue)
234           Записывает в TextureParameterValue->ParameterValue значение FoundTextureParameterValue->ParameterValue
238     Иначе
238       Если (UDEditorFontParameterValue* FontParameterValue = Cast<UDEditorFontParameterValue>(DEditorParameterValue))
240         Объявляет — const FFontParameterValue* FoundFontParameterValue = FMaterialHelper::FindParameterValue(MaterialInstance->FontParameterValues, EditorValueParameterName);
242         Если (FoundFontParameterValue)
244           Если (FontParameterValue->ParameterValue.FontValue != FoundFontParameterValue->FontValue)
246             Записывает в FontParameterValue->ParameterValue.FontValue значение FoundFontParameterValue->FontValue
247             Записывает в FontParameterValue->ParameterValue.FontPage значение FoundFontParameterValue->FontPage
```

<a id="sym-891914"></a>

## FRemoteControlInstanceMaterial::OnObjectPropertyChanged::__anonfacad3170202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInstanceMaterial.cpp, строка 167 · function

```
FRemoteControlInstanceMaterial::OnObjectPropertyChanged::__anonfacad3170202()
```

Лямбда AST · строки 167–193

```
166 Захват лямбды — [InputMaterialInstance, this]
168 Объявляет — UDEditorParameterValue* ReturnParameterValue = nullptr;
170 Цикл — for (TObjectIterator<UDEditorParameterValue> It; It; ++It)
172   Объявляет — UDEditorParameterValue* ParameterValue = *It;
173   Если (!ParameterValue || !ParameterValue->IsValidLowLevelFast())
175     Переходит к следующей итерации — continue;
178   Если (ParameterValue->ParameterInfo.Name != ParameterInfo.Name)
180     Переходит к следующей итерации — continue;
183   Если (UMaterialEditorInstanceConstant* MaterialEditorInstanceConstant = Cast<UMaterialEditorInstanceConstant>(ParameterValue->GetOuter()))
185     Если (MaterialEditorInstanceConstant->SourceInstance == InputMaterialInstance)
187       Записывает в ReturnParameterValue значение ParameterValue
192 Возвращает ReturnParameterValue
```

<a id="sym-891915"></a>

## FRemoteControlInstanceMaterial::CheckIsBoundToPropertyPath

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInstanceMaterial.cpp, строка 254 · function

```
bool FRemoteControlInstanceMaterial::CheckIsBoundToPropertyPath(const FString & InPath) const
```

AST · строки 254–257

```
256 Возвращает OriginalFieldPathInfo.ToString() == InPath
```

<a id="sym-891916"></a>

## FRemoteControlInstanceMaterial::ContainsBoundObjects

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInstanceMaterial.cpp, строка 259 · function

```
bool FRemoteControlInstanceMaterial::ContainsBoundObjects(TArray<UObject * > InObjects) const
```

AST · строки 259–302

```
261 Ветка препроцессора — #if WITH_EDITOR
262   Объявляет — TArray<UObject*> ReplacesObjects;
264   Перебор — for (UObject* Object : InObjects)
266     Объявляет — UDEditorParameterValue* EditorParameterValue = Cast<UDEditorParameterValue>(Object);
268     Если (!EditorParameterValue)
270       Возвращает false
273     Если (OriginalClass != EditorParameterValue->GetClass())
275       Возвращает false
278     Объявляет — UMaterialInstance* ParameterMaterialInstance = nullptr;
279     Если (UMaterialEditorInstanceConstant* MaterialEditorInstanceConstant = Cast<UMaterialEditorInstanceConstant>(EditorParameterValue->GetOuter()))
281       Записывает в ParameterMaterialInstance значение MaterialEditorInstanceConstant->SourceInstance
284     Если (!ParameterMaterialInstance)
286       Возвращает false
289     Объявляет — UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(InstancePath.ResolveObject());
290     Если (!MaterialInstance || MaterialInstance != ParameterMaterialInstance)
292       Возвращает false
295     Вызывает ReplacesObjects.Add(MaterialInstance)
298   Возвращает FRemoteControlProperty::ContainsBoundObjects(ReplacesObjects)
299   Ветка препроцессора — #else
300     Возвращает false
```

<a id="sym-891917"></a>

## FRemoteControlInstanceMaterial::PostLoad

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInstanceMaterial.cpp, строка 304 · function

```
void FRemoteControlInstanceMaterial::PostLoad()
```

AST · строки 304–310

```
306 Ветка препроцессора — #if WITH_EDITOR
308   Вызывает InstancePath.TryLoad()
```

<a id="sym-891918"></a>

## FRemoteControlInstanceMaterialFactory::MakeInstance

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInstanceMaterial.cpp, строка 312 · function

```
TSharedRef<IRemoteControlPropertyFactory> FRemoteControlInstanceMaterialFactory::MakeInstance()
```

AST · строки 312–315

```
314 Возвращает MakeShared<FRemoteControlInstanceMaterialFactory>()
```

<a id="sym-891919"></a>

## FRemoteControlInstanceMaterialFactory::CreateRemoteControlProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInstanceMaterial.cpp, строка 317 · function

```
TSharedPtr<FRemoteControlProperty> FRemoteControlInstanceMaterialFactory::CreateRemoteControlProperty(URemoteControlPreset * Preset,UObject * Object,FRCFieldPathInfo FieldPath,FRemoteControlPresetExposeArgs Args)
```

AST · строки 317–378

```
319 Ветка препроцессора — #if WITH_EDITOR
320   Если (UDEditorParameterValue* EditorParameterValue = Cast<UDEditorParameterValue>(Object))
322     Объявляет — FRCFieldPathInfo OriginalFieldPath = FieldPath;
324     Объявляет — UMaterialEditorInstanceConstant* MaterialEditorInstanceConstant = Cast<UMaterialEditorInstanceConstant>(EditorParameterValue->GetOuter());
325     Если (!MaterialEditorInstanceConstant)
327       Возвращает nullptr
330     Объявляет — UMaterialInstance* MaterialInstance = MaterialEditorInstanceConstant->SourceInstance;
331     Если (!MaterialInstance)
333       Возвращает nullptr
336     Если (EditorParameterValue->bOverride == false)
339       Записывает в EditorParameterValue->bOverride значение true
340       Вызывает EditorParameterValue->PostEditChange()
342       Объявляет — FPropertyChangedEvent OverrideEvent(nullptr);
343       Вызывает MaterialEditorInstanceConstant->PostEditChangeProperty( OverrideEvent )
348     Объявляет — FRCFieldPathInfo ReplacedFieldPath;
349     Если (ensure(FMaterialHelper::ReplaceFieldPath(MaterialInstance, EditorParameterValue, FieldPath, ReplacedFieldPath)))
351       Если (!ReplacedFieldPath.Resolve(MaterialInstance))
353         Возвращает nullptr
356       Объявляет — FName DesiredName = *Args.Label;
357       Если (OriginalFieldPath.Segments.Num() > 1)
359         Записывает в DesiredName значение Preset->GetEntityName(DesiredName, MaterialInstance, ReplacedFieldPath)
361       Если (DesiredName == NAME_None)
363         Записывает в DesiredName значение *FString::Printf(TEXT("%s (%s)"), *EditorParameterValue->ParameterInfo.Name.ToString(), *MaterialInstance->GetName())
366       Объявляет — FRemoteControlInstanceMaterial RCProperty{ Preset, Preset->GenerateUniqueLabel(DesiredName), EditorParameterValue, MoveTemp(OriginalFieldPath), MaterialInstance, MoveTemp(ReplacedFieldPath), {Preset->FindOrAddBinding(MaterialInstance)} };
371       Возвращает StaticCastSharedPtr<FRemoteControlProperty>(Preset->Expose(MoveTemp(RCProperty), FRemoteControlInstanceMaterial::StaticStruct(), Args.GroupId))
377 Возвращает nullptr
```

<a id="sym-891920"></a>

## FRemoteControlInstanceMaterialFactory::PostSetObjectProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInstanceMaterial.cpp, строка 380 · function

```
void FRemoteControlInstanceMaterialFactory::PostSetObjectProperties(UObject * InObject,bool bInSuccess) const
```

AST · строки 380–390

```
382 Если (bInSuccess && !GIsEditor)
384   Если (UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(InObject))
387     Вызывает MaterialInstance->InitStaticPermutation()
```

<a id="sym-891921"></a>

## FRemoteControlInstanceMaterialFactory::SupportExposedClass

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInstanceMaterial.cpp, строка 392 · function

```
bool FRemoteControlInstanceMaterialFactory::SupportExposedClass(UClass * InClass) const
```

AST · строки 392–399

```
394 Ветка препроцессора — #if WITH_EDITOR
395   Возвращает InClass->IsChildOf(UDEditorParameterValue::StaticClass())
396   Ветка препроцессора — #else
397     Возвращает false
```

<a id="sym-891922"></a>

## ToInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInterceptionHelpers.h, строка 10 · function

```
ERCAccess ToInternal(ERCIAccess Value)
```

AST · строки 10–31

```
12 Выбор ветви — switch (Value)
14   Ветка ERCIAccess::NO_ACCESS
15     Возвращает ERCAccess::NO_ACCESS
17   Ветка ERCIAccess::READ_ACCESS
18     Возвращает ERCAccess::READ_ACCESS
20   Ветка ERCIAccess::WRITE_ACCESS
21     Возвращает ERCAccess::WRITE_ACCESS
23   Ветка ERCIAccess::WRITE_TRANSACTION_ACCESS
24     Возвращает ERCAccess::WRITE_TRANSACTION_ACCESS
26   Ветка ERCIAccess::WRITE_MANUAL_TRANSACTION_ACCESS
27     Возвращает ERCAccess::WRITE_MANUAL_TRANSACTION_ACCESS
30 Возвращает ERCAccess::NO_ACCESS
```

<a id="sym-891923"></a>

## ToInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInterceptionHelpers.h, строка 34 · function

```
ERCPayloadType ToInternal(ERCIPayloadType Value)
```

AST · строки 34–46

```
36 Выбор ветви — switch (Value)
38   Ветка ERCIPayloadType::Cbor
39     Возвращает ERCPayloadType::Cbor
41   Ветка ERCIPayloadType::Json
42     Возвращает ERCPayloadType::Json
45 Возвращает ERCPayloadType::Cbor
```

<a id="sym-891924"></a>

## ToInternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInterceptionHelpers.h, строка 49 · function

```
ERCModifyOperation ToInternal(ERCIModifyOperation Value)
```

AST · строки 49–70

```
51 Выбор ветви — switch (Value)
53   Ветка ERCIModifyOperation::EQUAL
54     Возвращает ERCModifyOperation::EQUAL
56   Ветка ERCIModifyOperation::ADD
57     Возвращает ERCModifyOperation::ADD
59   Ветка ERCIModifyOperation::SUBTRACT
60     Возвращает ERCModifyOperation::SUBTRACT
62   Ветка ERCIModifyOperation::MULTIPLY
63     Возвращает ERCModifyOperation::MULTIPLY
65   Ветка ERCIModifyOperation::DIVIDE
66     Возвращает ERCModifyOperation::DIVIDE
69 Возвращает ERCModifyOperation::EQUAL
```

<a id="sym-891925"></a>

## ToExternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInterceptionHelpers.h, строка 73 · function

```
ERCIAccess ToExternal(ERCAccess Value)
```

AST · строки 73–94

```
75 Выбор ветви — switch (Value)
77   Ветка ERCAccess::NO_ACCESS
78     Возвращает ERCIAccess::NO_ACCESS
80   Ветка ERCAccess::READ_ACCESS
81     Возвращает ERCIAccess::READ_ACCESS
83   Ветка ERCAccess::WRITE_ACCESS
84     Возвращает ERCIAccess::WRITE_ACCESS
86   Ветка ERCAccess::WRITE_TRANSACTION_ACCESS
87     Возвращает ERCIAccess::WRITE_TRANSACTION_ACCESS
89   Ветка ERCAccess::WRITE_MANUAL_TRANSACTION_ACCESS
90     Возвращает ERCIAccess::WRITE_MANUAL_TRANSACTION_ACCESS
93 Возвращает ERCIAccess::NO_ACCESS
```

<a id="sym-891926"></a>

## ToExternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInterceptionHelpers.h, строка 97 · function

```
ERCIPayloadType ToExternal(ERCPayloadType Value)
```

AST · строки 97–109

```
99 Выбор ветви — switch (Value)
101   Ветка ERCPayloadType::Cbor
102     Возвращает ERCIPayloadType::Cbor
104   Ветка ERCPayloadType::Json
105     Возвращает ERCIPayloadType::Json
108 Возвращает ERCIPayloadType::Cbor
```

<a id="sym-891927"></a>

## ToExternal

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInterceptionHelpers.h, строка 112 · function

```
ERCIModifyOperation ToExternal(ERCModifyOperation Value)
```

AST · строки 112–133

```
114 Выбор ветви — switch (Value)
116   Ветка ERCModifyOperation::EQUAL
117     Возвращает ERCIModifyOperation::EQUAL
119   Ветка ERCModifyOperation::ADD
120     Возвращает ERCIModifyOperation::ADD
122   Ветка ERCModifyOperation::SUBTRACT
123     Возвращает ERCIModifyOperation::SUBTRACT
125   Ветка ERCModifyOperation::MULTIPLY
126     Возвращает ERCIModifyOperation::MULTIPLY
128   Ветка ERCModifyOperation::DIVIDE
129     Возвращает ERCIModifyOperation::DIVIDE
132 Возвращает ERCIModifyOperation::EQUAL
```

<a id="sym-891928"></a>

## FRemoteControlInterceptionProcessor::SetObjectProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInterceptionProcessor.cpp, строка 14 · function

```
void FRemoteControlInterceptionProcessor::SetObjectProperties(FRCIPropertiesMetadata & PropsMetadata)
```

AST · строки 14–46

```
17 Объявляет — FRCObjectReference ObjectRef;
18 Записывает в ObjectRef.Property значение TFieldPath<FProperty>(*PropsMetadata.PropertyPath).Get()
19 Записывает в ObjectRef.Access значение ToInternal(PropsMetadata.Access)
20 Записывает в ObjectRef.PropertyPathInfo значение FRCFieldPathInfo(PropsMetadata.PropertyPathInfo)
21 Объявляет — UObject* LoadedObject = StaticLoadObject(UObject::StaticClass(), nullptr, *PropsMetadata.ObjectPath, nullptr, LOAD_None, nullptr, true);
22 Вызывает check(ObjectRef.Property.IsValid())
23 Вызывает check(LoadedObject)
26 Объявляет — const bool bResult = IRemoteControlModule::Get().ResolveObjectProperty(ObjectRef.Access, LoadedObject, ObjectRef.PropertyPathInfo, ObjectRef);
27 Если (bResult)
30   Объявляет — FMemoryReader BackendMemoryReader(PropsMetadata.Payload);
31   Объявляет — TSharedPtr<IStructDeserializerBackend> StructDeserializerBackend = nullptr;
32   Если (PropsMetadata.PayloadType == ERCIPayloadType::Cbor)
34     Записывает в StructDeserializerBackend значение MakeShared<FCborStructDeserializerBackend>(BackendMemoryReader)
36   Иначе
36     Если (PropsMetadata.PayloadType == ERCIPayloadType::Json)
38       Записывает в StructDeserializerBackend значение MakeShared<FJsonStructDeserializerBackend>(BackendMemoryReader)
41   Вызывает check(StructDeserializerBackend.IsValid())
44   Вызывает IRemoteControlModule::Get().SetObjectProperties(ObjectRef, *StructDeserializerBackend, ERCPayloadType::Json, TArray<uint8>(), ToInternal(PropsMetadata.Operation))
```

<a id="sym-891929"></a>

## FRemoteControlInterceptionProcessor::ResetObjectProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInterceptionProcessor.cpp, строка 48 · function

```
void FRemoteControlInterceptionProcessor::ResetObjectProperties(FRCIObjectMetadata & InObject)
```

AST · строки 48–66

```
51 Объявляет — FRCObjectReference ObjectRef;
52 Записывает в ObjectRef.Property значение TFieldPath<FProperty>(*InObject.PropertyPath).Get()
53 Записывает в ObjectRef.Access значение ToInternal(InObject.Access)
54 Записывает в ObjectRef.PropertyPathInfo значение FRCFieldPathInfo(InObject.PropertyPathInfo)
55 Объявляет — UObject* LoadedObject = StaticLoadObject(UObject::StaticClass(), nullptr, *InObject.ObjectPath, nullptr, LOAD_None, nullptr, true);
56 Вызывает check(ObjectRef.Property.IsValid())
57 Вызывает check(LoadedObject)
60 Объявляет — const bool bResult = IRemoteControlModule::Get().ResolveObjectProperty(ObjectRef.Access, LoadedObject, ObjectRef.PropertyPathInfo, ObjectRef);
61 Если (bResult)
64   Вызывает IRemoteControlModule::Get().ResetObjectProperties(ObjectRef, false)
```

<a id="sym-891930"></a>

## FRemoteControlInterceptionProcessor::InvokeCall

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInterceptionProcessor.cpp, строка 68 · function

```
void FRemoteControlInterceptionProcessor::InvokeCall(FRCIFunctionMetadata & InFunction)
```

AST · строки 68–111

```
71 Объявляет — UObject* LoadedObject = StaticLoadObject(UObject::StaticClass(), nullptr, *InFunction.ObjectPath, nullptr, LOAD_None, nullptr, true);
72 Объявляет — UFunction* LoadedFunction = Cast<UFunction>(StaticLoadObject(UObject::StaticClass(), nullptr, *InFunction.FunctionPath, nullptr, LOAD_None, nullptr, true));
74 Если (!ensure(LoadedObject) || !ensure(LoadedFunction))
76   Завершает вызов без значения
79 Объявляет — FStructOnScope FunctionArgs{ LoadedFunction };
82 Объявляет — FMemoryReader BackendMemoryReader(InFunction.Payload);
83 Объявляет — TSharedPtr<IStructDeserializerBackend> StructDeserializerBackend = nullptr;
84 Если (InFunction.PayloadType == ERCIPayloadType::Cbor)
86   Записывает в StructDeserializerBackend значение MakeShared<FCborStructDeserializerBackend>(BackendMemoryReader)
88 Иначе
88   Если (InFunction.PayloadType == ERCIPayloadType::Json)
90     Записывает в StructDeserializerBackend значение MakeShared<FJsonStructDeserializerBackend>(BackendMemoryReader)
92   Иначе
95     Вызывает checkNoEntry()
98 Если (FStructDeserializer::Deserialize(FunctionArgs.GetStructMemory(), *const_cast<UStruct*>(FunctionArgs.GetStruct()), *StructDeserializerBackend, FStructDeserializerPolicies()))
100   Объявляет — FRCCallReference CallRef;
101   Записывает в CallRef.Object значение LoadedObject
102   Записывает в CallRef.Function значение LoadedFunction
104   Объявляет — FRCCall Call;
105   Записывает в Call.CallRef значение MoveTemp(CallRef)
106   Записывает в Call.TransactionMode значение InFunction.bGenerateTransaction ? ERCTransactionMode::AUTOMATIC : ERCTransactionMode::NONE
107   Записывает в Call.ParamStruct значение FStructOnScope(FunctionArgs.GetStruct(), FunctionArgs.GetStructMemory())
109   Вызывает IRemoteControlModule::Get().InvokeCall(Call)
```

<a id="sym-891931"></a>

## FRemoteControlInterceptionProcessor::SetPresetController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInterceptionProcessor.cpp, строка 113 · function

```
void FRemoteControlInterceptionProcessor::SetPresetController(FRCIControllerMetadata & InController)
```

AST · строки 113–121

```
115 Объявляет — FMemoryReader Reader(InController.Payload);
116 Объявляет — FJsonStructDeserializerBackend Backend(Reader);
118 Объявляет — constexpr bool bAllowIntercept = false;
120 Вызывает IRemoteControlModule::Get().SetPresetController(InController.Preset, InController.Controller, Backend, TArray<uint8>(), bAllowIntercept)
```

<a id="sym-891932"></a>

## FRemoteControlInterceptionProcessor::FRemoteControlInterceptionProcessor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInterceptionProcessor.h, строка 15 · prototype

```
FRemoteControlInterceptionProcessor::FRemoteControlInterceptionProcessor()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891933"></a>

## FRemoteControlInterceptionProcessor::~FRemoteControlInterceptionProcessor

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInterceptionProcessor.h, строка 16 · prototype

```
FRemoteControlInterceptionProcessor::~FRemoteControlInterceptionProcessor()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-891934"></a>

## FRemoteControlInterceptionProcessor::SetObjectProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInterceptionProcessor.h, строка 20 · prototype

```
void FRemoteControlInterceptionProcessor::SetObjectProperties(FRCIPropertiesMetadata & InProperties)
```

[Разбор связанной реализации](symbols-0892.md#sym-891928)

Комментарий исходника

```
IRemoteControlInterceptionCommands interface
```

<a id="sym-891935"></a>

## FRemoteControlInterceptionProcessor::ResetObjectProperties

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInterceptionProcessor.h, строка 21 · prototype

```
void FRemoteControlInterceptionProcessor::ResetObjectProperties(FRCIObjectMetadata & InObject)
```

[Разбор связанной реализации](symbols-0892.md#sym-891929)

<a id="sym-891936"></a>

## FRemoteControlInterceptionProcessor::InvokeCall

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInterceptionProcessor.h, строка 22 · prototype

```
void FRemoteControlInterceptionProcessor::InvokeCall(FRCIFunctionMetadata & InFunction)
```

[Разбор связанной реализации](symbols-0892.md#sym-891930)

<a id="sym-891937"></a>

## FRemoteControlInterceptionProcessor::SetPresetController

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlInterceptionProcessor.h, строка 23 · prototype

```
void FRemoteControlInterceptionProcessor::SetPresetController(FRCIControllerMetadata & InController)
```

[Разбор связанной реализации](symbols-0892.md#sym-891931)

<a id="sym-891938"></a>

## FRemoteControlLogger::FRemoteControlLogger

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlLogger.cpp, строка 15 · function

```
FRemoteControlLogger::FRemoteControlLogger()
```

AST · строки 15–30

```
17 Ветка препроцессора — #if WITH_EDITOR
18   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
20   Объявляет — FMessageLogInitializationOptions LogOptions;
23   Записывает в LogOptions.bShowPages значение false
24   Записывает в LogOptions.bShowFilters значение false
25   Записывает в LogOptions.bAllowClear значение true
26   Записывает в LogOptions.MaxPageCount значение 1
28   Записывает в MessageLogListing значение MessageLogModule.CreateLogListing("Remote control logging", LogOptions)
```

<a id="sym-891939"></a>

## FRemoteControlLogger::Log

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlLogger.cpp, строка 32 · function

```
void FRemoteControlLogger::Log(const FName & InputType,FLogCallback InLogTextCallback,EVerbosityLevel Verbosity)
```

AST · строки 32–64

```
34 Ветка препроцессора — #if WITH_EDITOR
35   Если (!bIsEnabled)
37     Завершает вызов без значения
40   Если (!ensure(MessageLogListing.IsValid()))
42     Завершает вызов без значения
45   Объявляет — TArray<TSharedRef<FTokenizedMessage>> Messages;
46   Объявляет — TSharedRef<FTokenizedMessage> Line = FTokenizedMessage::Create( Verbosity == EVerbosityLevel::Log ? EMessageSeverity::Info : (Verbosity == EVerbosityLevel::Warning ? EMessageSeverity::Warning : EMessageSeverity::Error));
50   Объявляет — const FText Message = InLogTextCallback();
51   Вызывает Line->AddToken(FTextToken::Create( FText::Format(LOCTEXT("null", "{0}"), FText::FromString(FDateTime::Now().ToString(TEXT("%H:%M:%S - "))))))
53   Вызывает Line->AddToken(FTextToken::Create(FText::Format(LOCTEXT("null", "{0}"), FText::FromName(InputType))))
54   Вызывает Line->AddToken(FTextToken::Create(Message))
55   Вызывает Messages.Add(Line)
57   Объявляет — constexpr bool bMirrorToOutputLog = false;
58   Вызывает MessageLogListing->AddMessages(MoveTemp(Messages), bMirrorToOutputLog)
61   Объявляет — constexpr bool bSelected = true;
62   Вызывает MessageLogListing->SelectMessage(Line, bSelected)
```

<a id="sym-891940"></a>

## FRemoteControlLogger::EnableLog

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlLogger.cpp, строка 66 · function

```
void FRemoteControlLogger::EnableLog(const bool bEnable)
```

Выполняет присваивание bIsEnabled из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в bIsEnabled значение bEnable
```

<a id="sym-891941"></a>

## FRemoteControlLogger::ClearLog

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlLogger.cpp, строка 71 · function

```
void FRemoteControlLogger::ClearLog() const
```

AST · строки 71–76

```
73 Ветка препроцессора — #if WITH_EDITOR
74   Вызывает MessageLogListing->ClearMessages()
```

<a id="sym-891942"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 55 · prototype

```
DEFINE_LOG_CATEGORY(LogRemoteControl)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-891943"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 58 · prototype

```
IMPLEMENT_MODULE(FRemoteControlModule,RemoteControl)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-891944"></a>

## RemoteControlUtil::CompareFunctionName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 83 · function

```
bool RemoteControlUtil::CompareFunctionName(const FString & FunctionName,const FString & ScriptName)
```

AST · строки 83–91

```
85 Объявляет — int32 SemiColonIndex = INDEX_NONE;
86 Если (ScriptName.FindChar(TEXT(';'), SemiColonIndex))
88   Возвращает FCString::Strncmp(*ScriptName, *FunctionName, SemiColonIndex) == 0
90 Возвращает ScriptName.Equals(FunctionName)
```

<a id="sym-891945"></a>

## RemoteControlUtil::FindFunctionByNameOrMetaDataName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 93 · function

```
UFunction * RemoteControlUtil::FindFunctionByNameOrMetaDataName(UObject * Object,const FString & FunctionName)
```

AST · строки 93–118

```
95 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RemoteControl::FindFunctionByNameOrMetaDataName)
97 Объявляет — UFunction* Function = Object->FindFunction(FName(*FunctionName));
98 Ветка препроцессора — #if WITH_EDITOR
100   Если (Function == nullptr)
102     Цикл — for (TFieldIterator<UFunction> FuncIt(Object->GetClass(), EFieldIteratorFlags::IncludeSuper, EFieldIteratorFlags::ExcludeDeprecated, EFieldIteratorFlags::IncludeInterfaces); FuncIt; ++FuncIt)
104       Если (FuncIt->HasMetaData(NAME_ScriptName) && CompareFunctionName(FunctionName, FuncIt->GetMetaData(NAME_ScriptName)))
106         Записывает в Function значение *FuncIt
107         Выходит из ближайшего цикла или switch — break;
109       Иначе
109         Если (FuncIt->HasMetaData(NAME_DisplayName) && CompareFunctionName(FunctionName, FuncIt->GetMetaData(NAME_DisplayName)))
111           Записывает в Function значение *FuncIt
112           Выходит из ближайшего цикла или switch — break;
117 Возвращает Function
```

<a id="sym-891946"></a>

## RemoteControlUtil::IsWriteAccess

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 121 · function

```
bool RemoteControlUtil::IsWriteAccess(ERCAccess Access)
```

AST · строки 121–124

```
123 Возвращает Access == ERCAccess::WRITE_ACCESS || Access == ERCAccess::WRITE_TRANSACTION_ACCESS || Access == ERCAccess::WRITE_MANUAL_TRANSACTION_ACCESS
```

<a id="sym-891947"></a>

## RemoteControlUtil::IsReadAccess

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 127 · function

```
bool RemoteControlUtil::IsReadAccess(ERCAccess Access)
```

Результат определяет оператор == для левого операнда Access и правого операнда ERCAccess::READ_ACCESS.

AST · строки 127–130

```
129 Возвращает Access == ERCAccess::READ_ACCESS
```

<a id="sym-891948"></a>

## RemoteControlUtil::IsEmulatePackaged

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 138 · function

```
bool RemoteControlUtil::IsEmulatePackaged()
```

AST · строки 138–141

```
140 Возвращает GEmulatePackagedAccess
```

<a id="sym-891949"></a>

## RemoteControlUtil::FindSetterFunctionInternal_TMP

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 145 · function

```
UFunction * RemoteControlUtil::FindSetterFunctionInternal_TMP(const FProperty * Property,UClass * OwnerClass)
```

AST · строки 145–233

```
147 Объявляет — using namespace RemoteControlPropertyUtilities;
150 Объявляет — const TWeakObjectPtr<UFunction> SetterPtr = CachedSetterFunctions.FindRef(Property);
151 Если (SetterPtr.IsValid())
153   Возвращает SetterPtr.Get()
156 Объявляет — static const FName RelativeLocationPropertyName = USceneComponent::GetRelativeLocationPropertyName();
157 Объявляет — static const FName RelativeRotationPropertyName = USceneComponent::GetRelativeRotationPropertyName();
158 Объявляет — static const FName RelativeScalePropertyName = USceneComponent::GetRelativeScale3DPropertyName();
160 Объявляет — static TMap<FName, FName> CommonPropertiesToFunctions = { { RelativeLocationPropertyName, "K2_SetRelativeLocation"}, { RelativeRotationPropertyName, "K2_SetRelativeRotation" }, { RelativeScalePropertyName, "SetRelativeScale3D" } };
166 Объявляет — FString SetterName;
167 Объявляет — UFunction* SetterFunction = nullptr;
168 Если (OwnerClass->IsChildOf<ULightComponent>())
170   Объявляет — const FName FoundSetterName = FindLightSetterFunctionInternal(Property, OwnerClass);
171   Если (!FoundSetterName.IsNone())
173     Записывает в SetterName значение FoundSetterName.ToString()
176 Ветка препроцессора — #if WITH_EDITOR
177   Если (!IsEmulatePackaged())
179     Если (SetterName.IsEmpty())
181       Записывает в SetterName значение Property->GetMetaData(*NAME_BlueprintSetter.ToString())
183     Если (!SetterName.IsEmpty())
185       Записывает в SetterFunction значение OwnerClass->FindFunctionByName(*SetterName)
187     Иначе
189       Если (CommonPropertiesToFunctions.Contains(Property->GetFName()))
191         Записывает в SetterFunction значение OwnerClass->FindFunctionByName(*CommonPropertiesToFunctions[Property->GetFName()].ToString())
197 Если (!SetterFunction)
199   Объявляет — FString PropertyName = Property->GetName();
200   Если (Property->IsA<FBoolProperty>())
202     Вызывает PropertyName.RemoveFromStart("b", ESearchCase::CaseSensitive)
205   Объявляет — static const TArray<FString> SetterPrefixes = { FString("Set"), FString("K2_Set"), FString("BP_Set") };
211   Перебор — for (const FString& Prefix : SetterPrefixes)
213     Объявляет — const FName SetterFunctionName = FName(Prefix + PropertyName);
214     Записывает в SetterFunction значение OwnerClass->FindFunctionByName(SetterFunctionName)
215     Если (SetterFunction)
217       Выходит из ближайшего цикла или switch — break;
222 Если (SetterFunction && FindSetterArgument(SetterFunction, Property))
224   Вызывает CachedSetterFunctions.Add(Property, SetterFunction)
226 Иначе
229   Записывает в SetterFunction значение nullptr
232 Возвращает SetterFunction
```

<a id="sym-891950"></a>

## RemoteControlUtil::FindSetterFunction_TMP

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 236 · function

```
UFunction * RemoteControlUtil::FindSetterFunction_TMP(const FProperty * Property,UClass * OwnerClass)
```

AST · строки 236–256

```
239 Если (!ensure(Property) || !Property->GetOwnerClass())
241   Возвращает nullptr
244 Объявляет — UFunction* SetterFunction = nullptr;
245 Если (OwnerClass && OwnerClass != Property->GetOwnerClass())
247   Записывает в SetterFunction значение FindSetterFunctionInternal_TMP(Property, OwnerClass)
250 Если (!SetterFunction)
252   Записывает в SetterFunction значение FindSetterFunctionInternal_TMP(Property, Property->GetOwnerClass())
255 Возвращает SetterFunction
```

<a id="sym-891951"></a>

## RemoteControlUtil::PropertyModificationShouldUseSetter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 258 · function

```
bool RemoteControlUtil::PropertyModificationShouldUseSetter(const UObject * Object,FProperty * Property)
```

AST · строки 258–266

```
260 Если (!Property || !Object)
262   Возвращает false
265 Возвращает Property->HasSetter() || !!FindSetterFunction_TMP(Property, Object->GetClass())
```

<a id="sym-891952"></a>

## RemoteControlUtil::IsPropertyAllowed

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 268 · function

```
bool RemoteControlUtil::IsPropertyAllowed(const FProperty * InProperty,ERCAccess InAccessType,const UObject * InObject,bool bObjectInGamePackage,FString * OutError)
```

AST с фрагментами · строки 268–433

```
270 Объявляет — FTextBuilder Error;
271 Операция — ON_SCOPE_EXIT { if (OutError) { *OutError = Error.ToText().ToString(); }
279 Объявляет — auto PreError = [InAccessType]()-> FText { if (IsWriteAccess(InAccessType)) { return LOCTEXT("RCWritingAccess", "Property is not writeable because"); } if (IsReadAccess(InAccessType)) { return LOCTEXT("RCReadingAccess", "Property is not readable because"); } return LOCTEXT("RCNoAccess", "Property"); };
292 Ветка препроцессора — #if WITH_EDITOR
293   Объявляет — const URemoteControlSettings* RCSettings = GetMutableDefault<URemoteControlSettings>();
295   Если (!IsEmulatePackaged())
298     Записывает в bObjectInGamePackage значение false
303 Если (!InProperty)
305   Если (OutError)
307     Вызывает Error.AppendLine(FText::Format(LOCTEXT("RCPropertyNotValid", "{0} it is not valid."), PreError()))
309   Возвращает false
312 Ветка препроцессора — #if WITH_EDITOR
314   Объявляет — const bool bHasBlueprintGetterOrSetterOrIgnored = !InProperty->HasMetaData(RemoteControlUtil::NAME_BlueprintGetter) || !InProperty->HasMetaData(RemoteControlUtil::NAME_BlueprintSetter) || RCSettings->bIgnoreGetterSetterCheck;
317   Если (!bHasBlueprintGetterOrSetterOrIgnored && OutError)
319     Вызывает Error.AppendLine(FText::Format(LOCTEXT("RCBlueprintHasGetterSetterOrNotIgnored", "{0} it has blueprint getter and setter to use.\nEnable in the RemoteControl settings IgnoreGetterSetterCheck if you want to ignore it."), PreError()))
323   Объявляет — const bool bAllowPrivateAccessForPrivate = !InProperty->HasAnyPropertyFlags(CPF_NativeAccessSpecifierPrivate) || InProperty->GetBoolMetaData(RemoteControlUtil::NAME_AllowPrivateAccess);
326   Объявляет — const bool bAllowPrivateAccessForProtected = !InProperty->HasAnyPropertyFlags(CPF_NativeAccessSpecifierProtected) || RCSettings->bIgnoreProtectedCheck || InProperty->GetBoolMetaData(RemoteControlUtil::NAME_AllowPrivateAccess);
330   Объявляет — const bool bIsAccessibleEditor = !IsEmulatePackaged() ? bHasBlueprintGetterOrSetterOrIgnored && bAllowPrivateAccessForPrivate && bAllowPrivateAccessForProtected : true;
337 Объявляет — const bool bPropertyHasSetterToUse = IsWriteAccess(InAccessType) ? PropertyModificationShouldUseSetter(InObject, const_cast<FProperty*>(InProperty)) : true;
338 Объявляет — const bool bPropertyHasGetterToUse = IsReadAccess(InAccessType) ? InProperty->HasGetter() : true;
340 Объявляет — bool bAppendSettingInformation = false;
341 Если (!bPropertyHasSetterToUse && OutError)
343   Ветка препроцессора — #if WITH_EDITOR
344     Если (!IsEmulatePackaged())
346       Если (!bAllowPrivateAccessForPrivate)
348         Вызывает Error.AppendLine(FText::Format(LOCTEXT("RCPropertyPrivateWithoutSetter", "{0} it is private without the AllowPrivateAccess specifier set to true or a setter assigned."), PreError()))
351       Если (!bAllowPrivateAccessForProtected)
353         Вызывает Error.AppendLine(FText::Format(LOCTEXT("RCPropertyProtectedWithoutSetterOrIgnored", "{0} it is protected without the AllowPrivateAccess specifier set to true or a setter assigned."), PreError()))
354         Записывает в bAppendSettingInformation значение true
357     Фрагмент с неоднозначным синтаксисом — else
360   Вызывает Error.AppendLine(FText::Format(LOCTEXT("RCPropertyNoSetter", "{0} it doesn't have a setter specifier assigned to it."), PreError()))
364 Если (!bPropertyHasGetterToUse && OutError)
366   Ветка препроцессора — #if WITH_EDITOR
367     Если (!IsEmulatePackaged())
369       Если (!bAllowPrivateAccessForPrivate)
371         Вызывает Error.AppendLine(FText::Format(LOCTEXT("RCPropertyPrivateWithoutGetter", "{0} it is private without the AllowPrivateAccess specifier set to true or a getter assigned."), PreError()))
374       Если (!bAllowPrivateAccessForProtected)
376         Вызывает Error.AppendLine(FText::Format(LOCTEXT("RCPropertyProtectedWithoutGetterOrIgnored", "{0} it is protected without the AllowPrivateAccess specifier set to true or a getter assigned."), PreError()))
377         Записывает в bAppendSettingInformation значение true
380     Фрагмент с неоднозначным синтаксисом — else
383   Вызывает Error.AppendLine(FText::Format(LOCTEXT("RCPropertyNoGetter", "{0} it doesn't have a getter specifier assigned to it."), PreError()))
387 Ветка препроцессора — #if WITH_EDITOR
388   Если (bAppendSettingInformation && OutError)
390     Вызывает Error.AppendLine(LOCTEXT("RCSettingsIgnoreProtected","You can enable the RemoteControl setting IgnoreProtectedCheck to ignore it for protected properties."))
394 Объявляет — const bool bIsBlueprintPublic = !InProperty->HasAnyPropertyFlags(CPF_DisableEditOnInstance);
396 Если (!bIsBlueprintPublic && OutError)
398   Вызывает Error.AppendLine(FText::Format(LOCTEXT("RCBlueprintPropertyPrivate", "{0} it has flag DisableEditOnInstance.\nEnable the InstanceEditable flag of the property in the blueprint editor."), PreError()))
402 Объявляет — bool bIsAccessible;
404 Если (bObjectInGamePackage)
406   Записывает в bIsAccessible значение InProperty->HasAnyPropertyFlags(CPF_BlueprintVisible) && (InAccessType == ERCAccess::READ_ACCESS || !InProperty->HasAnyPropertyFlags(CPF_BlueprintReadOnly))
410   Если (!bIsAccessible && OutError)
412     Вызывает Error.AppendLine(FText::Format(LOCTEXT("RCBlueprintNotAccessibleInGamePackage", "{0} it doesn't have the BlueprintVisible flag and/or you are trying to write to it but it has the BlueprintReadOnly flag."), PreError()))
415 Иначе
417   Записывает в bIsAccessible значение InAccessType == ERCAccess::READ_ACCESS || (InProperty->HasAnyPropertyFlags(CPF_Edit) && !InProperty->HasAnyPropertyFlags(CPF_EditConst))
421   Если (!bIsAccessible && OutError)
423     Вызывает Error.AppendLine(FText::Format(LOCTEXT("RCBlueprintNotAccessibleInNonGamePackage", "{0} it has the EditConst flag."), PreError()))
427 Фрагмент с неоднозначным синтаксисом — return (bIsAccessible &&
428 Ветка препроцессора — #if WITH_EDITOR
429   Операция — bIsAccessibleEditor && #endif bIsBlueprintPublic) || (bPropertyHasGetterToUse && bPropertyHasSetterToUse)
```

<a id="sym-891953"></a>

## RemoteControlUtil::IsPropertyAllowed::__anon8ad487b90102

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 280 · function

```
FText RemoteControlUtil::IsPropertyAllowed::__anon8ad487b90102()
```

Лямбда AST · строки 280–290

```
279 Захват лямбды — [InAccessType]
281 Если (IsWriteAccess(InAccessType))
283   Возвращает LOCTEXT("RCWritingAccess", "Property is not writeable because")
285 Если (IsReadAccess(InAccessType))
287   Возвращает LOCTEXT("RCReadingAccess", "Property is not readable because")
289 Возвращает LOCTEXT("RCNoAccess", "Property")
```

<a id="sym-891954"></a>

## RemoteControlUtil::GetBasePresetFilter

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 435 · function

```
FARFilter RemoteControlUtil::GetBasePresetFilter()
```

AST · строки 435–443

```
437 Объявляет — FARFilter Filter;
438 Записывает в Filter.bIncludeOnlyOnDiskAssets значение false
439 Записывает в Filter.ClassPaths значение {URemoteControlPreset::StaticClass()->GetClassPathName()}
440 Записывает в Filter.bRecursivePaths значение true
442 Возвращает Filter
```

<a id="sym-891955"></a>

## RemoteControlUtil::GetAllPresetAssets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 445 · function

```
void RemoteControlUtil::GetAllPresetAssets(TArray<FAssetData> & OutAssets)
```

AST · строки 445–449

```
447 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
448 Вызывает AssetRegistry.GetAssets(GetBasePresetFilter(), OutAssets)
```

<a id="sym-891956"></a>

## RemoteControlUtil::GetFirstPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 451 · function

```
URemoteControlPreset * RemoteControlUtil::GetFirstPreset(const FARFilter & Filter)
```

AST · строки 451–460

```
453 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRemoteControlModule::GetFirstPreset)
454 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
456 Объявляет — TArray<FAssetData> Assets;
457 Вызывает AssetRegistry.GetAssets(Filter, Assets)
459 Возвращает Assets.Num() ? CastChecked<URemoteControlPreset>(Assets[0].GetAsset()) : nullptr
```

<a id="sym-891957"></a>

## RemoteControlUtil::GetPresetById

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 462 · function

```
URemoteControlPreset * RemoteControlUtil::GetPresetById(const FGuid & Id)
```

AST · строки 462–468

```
464 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRemoteControlModule::GetPresetId)
465 Объявляет — FARFilter Filter = GetBasePresetFilter();
466 Вызывает Filter.TagsAndValues.Add(FName("PresetId"), Id.ToString())
467 Возвращает GetFirstPreset(Filter)
```

<a id="sym-891958"></a>

## RemoteControlUtil::FindPresetByName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 470 · function

```
URemoteControlPreset * RemoteControlUtil::FindPresetByName(FName PresetName)
```

AST · строки 470–483

```
472 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
474 Объявляет — TArray<FAssetData> Assets;
475 Вызывает AssetRegistry.GetAssetsByClass(URemoteControlPreset::StaticClass()->GetClassPathName(), Assets)
477 Объявляет — FAssetData* FoundAsset = Assets.FindByPredicate([&PresetName](const FAssetData& InAsset) { return InAsset.AssetName == PresetName; });
482 Возвращает FoundAsset ? Cast<URemoteControlPreset>(FoundAsset->GetAsset()) : nullptr
```

<a id="sym-891959"></a>

## RemoteControlUtil::FindPresetByName::__anon8ad487b90202

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 478 · function

```
RemoteControlUtil::FindPresetByName::__anon8ad487b90202(const FAssetData& InAsset)
```

Лямбда AST · строки 478–480

```
477 Захват лямбды — [&PresetName]
479 Возвращает InAsset.AssetName == PresetName
```

<a id="sym-891960"></a>

## RemoteControlUtil::GetPresetByName

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 485 · function

```
URemoteControlPreset * RemoteControlUtil::GetPresetByName(FName PresetName)
```

AST · строки 485–491

```
487 Объявляет — FARFilter Filter = GetBasePresetFilter();
488 Записывает в Filter.PackageNames значение {PresetName}
489 Объявляет — URemoteControlPreset* FoundPreset = GetFirstPreset(Filter);
490 Возвращает FoundPreset ? FoundPreset : FindPresetByName(PresetName)
```

<a id="sym-891961"></a>

## RemoteControlUtil::GetPresetId

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 493 · function

```
FGuid RemoteControlUtil::GetPresetId(const FAssetData & PresetAsset)
```

AST · строки 493–504

```
495 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRemoteControlModule::GetPresetId)
496 Объявляет — FGuid Id;
497 Объявляет — FAssetDataTagMapSharedView::FFindTagResult Result = PresetAsset.TagsAndValues.FindTag(FName("PresetId"));
498 Если (Result.IsSet())
500   Записывает в Id значение FGuid{Result.GetValue()}
503 Возвращает Id
```

<a id="sym-891962"></a>

## RemoteControlUtil::IsNearlyZero

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 508 · function

```
bool RemoteControlUtil::IsNearlyZero(T Value)
```

Результат определяет оператор == для левого операнда Value и правого операнда 0.

AST · строки 508–511

```
510 Возвращает Value == 0
```

<a id="sym-891963"></a>

## RemoteControlUtil::IsNearlyZero

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 514 · function

```
bool RemoteControlUtil::IsNearlyZero(double Value)
```

Возвращает результат FMath::IsNearlyZero с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 514–517

```
516 Возвращает FMath::IsNearlyZero(Value)
```

<a id="sym-891964"></a>

## RemoteControlUtil::ApplySimpleDeltaOperation

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 529 · function

```
bool RemoteControlUtil::ApplySimpleDeltaOperation(ERCModifyOperation Operation,const void * BasePropertyData,void * DeltaPropertyData,FProperty * Property,TFunction<T (const void *)> Getter,TFunction<void (void *,T)> Setter)
```

AST · строки 529–584

```
531 Объявляет — const T BaseValue = Getter(BasePropertyData);
532 Объявляет — const T DeltaValue = Getter(DeltaPropertyData);
534 Объявляет — T NewValue;
536 Выбор ветви — switch (Operation)
538   Ветка ERCModifyOperation::ADD
539     Записывает в NewValue значение BaseValue + DeltaValue
540     Выходит из ближайшего цикла или switch — break;
542   Ветка ERCModifyOperation::SUBTRACT
543     Записывает в NewValue значение BaseValue - DeltaValue
544     Выходит из ближайшего цикла или switch — break;
546   Ветка ERCModifyOperation::MULTIPLY
547     Записывает в NewValue значение BaseValue * DeltaValue
548     Выходит из ближайшего цикла или switch — break;
550   Ветка ERCModifyOperation::DIVIDE
551     Если (IsNearlyZero<T>(DeltaValue))
553       Возвращает false
555     Записывает в NewValue значение BaseValue / DeltaValue
556     Выходит из ближайшего цикла или switch — break;
558   Ветка default
560     Возвращает false
563 Ветка препроцессора — #if WITH_EDITORONLY_DATA
565   Объявляет — const FString& ClampMinString = Property->GetMetaData(TEXT("ClampMin"));
566   Если (!ClampMinString.IsEmpty())
568     Объявляет — T ClampMin;
569     Вызывает TTypeFromString<T>::FromString(ClampMin, *ClampMinString)
570     Записывает в NewValue значение FMath::Max(NewValue, ClampMin)
573   Объявляет — const FString& ClampMaxString = Property->GetMetaData(TEXT("ClampMax"));
574   Если (!ClampMaxString.IsEmpty())
576     Объявляет — T ClampMax;
577     Вызывает TTypeFromString<T>::FromString(ClampMax, *ClampMaxString)
578     Записывает в NewValue значение FMath::Min(NewValue, ClampMax)
582 Вызывает Setter(DeltaPropertyData, NewValue)
583 Возвращает true
```

<a id="sym-891965"></a>

## RemoteControlSetterUtils::FConvertToFunctionCallArgs::FConvertToFunctionCallArgs

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 591 · function

```
RemoteControlSetterUtils::FConvertToFunctionCallArgs::FConvertToFunctionCallArgs(const FRCObjectReference & InObjectReference,IStructDeserializerBackend & InReaderBackend,FRCCall & OutCall,const void * InValuePtrOverride=nullptr)
```

AST · строки 591–596

```
592 Инициализирует — : ObjectReference(InObjectReference) , ReaderBackend(InReaderBackend) , Call(OutCall) , ValuePtrOverride(InValuePtrOverride)
596 Пустое тело функции.
```

<a id="sym-891966"></a>

## RemoteControlSetterUtils::CreateRCCall

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 604 · function

```
void RemoteControlSetterUtils::CreateRCCall(FConvertToFunctionCallArgs & InOutArgs,UFunction * InFunction,FStructOnScope && InFunctionArguments,FRCInterceptionPayload & OutPayload)
```

AST · строки 604–632

```
606 Вызывает ensure(InFunctionArguments.GetStruct() && InFunctionArguments.GetStruct()->IsA<UFunction>())
609 Объявляет — FMemoryWriter Writer{OutPayload.Payload};
610 Объявляет — FCborStructSerializerBackend WriterBackend{Writer, EStructSerializerBackendFlags::Default};
611 Вызывает FStructSerializer::Serialize(InFunctionArguments.GetStructMemory(), *const_cast<UStruct*>(InFunctionArguments.GetStruct()), WriterBackend, FStructSerializerPolicies())
612 Записывает в OutPayload.Type значение ERCPayloadType::Cbor
614 Выбор ветви — switch (InOutArgs.ObjectReference.Access)
616   Ветка ERCAccess::WRITE_TRANSACTION_ACCESS
617     Записывает в InOutArgs.Call.TransactionMode значение ERCTransactionMode::AUTOMATIC
618     Выходит из ближайшего цикла или switch — break;
620   Ветка ERCAccess::WRITE_MANUAL_TRANSACTION_ACCESS
621     Записывает в InOutArgs.Call.TransactionMode значение ERCTransactionMode::MANUAL
622     Выходит из ближайшего цикла или switch — break;
624   Ветка default
625     Записывает в InOutArgs.Call.TransactionMode значение ERCTransactionMode::NONE
626     Выходит из ближайшего цикла или switch — break;
629 Записывает в InOutArgs.Call.CallRef.Function значение InFunction
630 Записывает в InOutArgs.Call.CallRef.Object значение InOutArgs.ObjectReference.Object
631 Записывает в InOutArgs.Call.ParamStruct значение MoveTemp(InFunctionArguments)
```

<a id="sym-891967"></a>

## RemoteControlSetterUtils::CreateRCCall

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 634 · function

```
void RemoteControlSetterUtils::CreateRCCall(FConvertToFunctionCallArgs & InOutArgs,UFunction * InFunction,FStructOnScope && InFunctionArguments)
```

AST · строки 634–656

```
636 Вызывает ensure(InFunctionArguments.GetStruct() && InFunctionArguments.GetStruct()->IsA<UFunction>())
638 Выбор ветви — switch (InOutArgs.ObjectReference.Access)
640   Ветка ERCAccess::WRITE_TRANSACTION_ACCESS
641     Записывает в InOutArgs.Call.TransactionMode значение ERCTransactionMode::AUTOMATIC
642     Выходит из ближайшего цикла или switch — break;
644   Ветка ERCAccess::WRITE_MANUAL_TRANSACTION_ACCESS
645     Записывает в InOutArgs.Call.TransactionMode значение ERCTransactionMode::MANUAL
646     Выходит из ближайшего цикла или switch — break;
648   Ветка default
649     Записывает в InOutArgs.Call.TransactionMode значение ERCTransactionMode::NONE
650     Выходит из ближайшего цикла или switch — break;
653 Записывает в InOutArgs.Call.CallRef.Function значение InFunction
654 Записывает в InOutArgs.Call.CallRef.Object значение InOutArgs.ObjectReference.Object
655 Записывает в InOutArgs.Call.ParamStruct значение MoveTemp(InFunctionArguments)
```

<a id="sym-891968"></a>

## RemoteControlSetterUtils::CreateRCCall

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 658 · function

```
void RemoteControlSetterUtils::CreateRCCall(FConvertToFunctionCallArgs & InOutArgs,FProperty * InPropertyWithSetter,FStructOnScope && InFunctionArguments,FRCInterceptionPayload & OutPayload)
```

AST · строки 658–692

```
660 Вызывает ensure(InFunctionArguments.GetStruct())
663 Объявляет — FMemoryWriter Writer{OutPayload.Payload};
664 Объявляет — FCborStructSerializerBackend WriterBackend{Writer, EStructSerializerBackendFlags::Default};
665 Вызывает FStructSerializer::Serialize(InFunctionArguments.GetStructMemory(), *const_cast<UStruct*>(InFunctionArguments.GetStruct()), WriterBackend, FStructSerializerPolicies())
666 Записывает в OutPayload.Type значение ERCPayloadType::Cbor
669 Выбор ветви — switch (InOutArgs.ObjectReference.Access)
671   Ветка ERCAccess::WRITE_TRANSACTION_ACCESS
672     Записывает в InOutArgs.Call.TransactionMode значение ERCTransactionMode::AUTOMATIC
673     Выходит из ближайшего цикла или switch — break;
675   Ветка ERCAccess::WRITE_MANUAL_TRANSACTION_ACCESS
676     Записывает в InOutArgs.Call.TransactionMode значение ERCTransactionMode::MANUAL
677     Выходит из ближайшего цикла или switch — break;
679   Ветка default
680     Записывает в InOutArgs.Call.TransactionMode значение ERCTransactionMode::NONE
681     Выходит из ближайшего цикла или switch — break;
684 Записывает в InOutArgs.Call.CallRef.PropertyWithSetter значение InPropertyWithSetter
685 Записывает в InOutArgs.Call.CallRef.Object значение InOutArgs.ObjectReference.Object
686 Записывает в InOutArgs.Call.ParamStruct значение MoveTemp(InFunctionArguments)
688 Вызывает InOutArgs.Call.ParamData.SetNumUninitialized(InPropertyWithSetter->GetSize())
689 Вызывает InPropertyWithSetter->InitializeValue(InOutArgs.Call.ParamData.GetData())
690 Объявляет — const void* ValuePtr = InPropertyWithSetter->ContainerPtrToValuePtr<uint8>(InOutArgs.Call.ParamStruct.GetStructMemory());
691 Вызывает InPropertyWithSetter->CopyCompleteValue(InOutArgs.Call.ParamData.GetData(), ValuePtr)
```

<a id="sym-891969"></a>

## RemoteControlSetterUtils::CreateRCCall

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 694 · function

```
void RemoteControlSetterUtils::CreateRCCall(FConvertToFunctionCallArgs & InOutArgs,FProperty * InPropertyWithSetter,FStructOnScope && InFunctionArguments)
```

AST · строки 694–721

```
696 Вызывает ensure(InFunctionArguments.GetStruct())
698 Выбор ветви — switch (InOutArgs.ObjectReference.Access)
700   Ветка ERCAccess::WRITE_TRANSACTION_ACCESS
701     Записывает в InOutArgs.Call.TransactionMode значение ERCTransactionMode::AUTOMATIC
702     Выходит из ближайшего цикла или switch — break;
704   Ветка ERCAccess::WRITE_MANUAL_TRANSACTION_ACCESS
705     Записывает в InOutArgs.Call.TransactionMode значение ERCTransactionMode::MANUAL
706     Выходит из ближайшего цикла или switch — break;
708   Ветка default
709     Записывает в InOutArgs.Call.TransactionMode значение ERCTransactionMode::NONE
710     Выходит из ближайшего цикла или switch — break;
713 Записывает в InOutArgs.Call.CallRef.PropertyWithSetter значение InPropertyWithSetter
714 Записывает в InOutArgs.Call.CallRef.Object значение InOutArgs.ObjectReference.Object
715 Записывает в InOutArgs.Call.ParamStruct значение MoveTemp(InFunctionArguments)
717 Вызывает InOutArgs.Call.ParamData.SetNumUninitialized(InPropertyWithSetter->GetSize())
718 Вызывает InPropertyWithSetter->InitializeValue(InOutArgs.Call.ParamData.GetData())
719 Объявляет — const void* ValuePtr = InPropertyWithSetter->ContainerPtrToValuePtr<uint8>(InOutArgs.Call.ParamStruct.GetStructMemory());
720 Вызывает InPropertyWithSetter->CopyCompleteValue(InOutArgs.Call.ParamData.GetData(), ValuePtr)
```

<a id="sym-891970"></a>

## RemoteControlSetterUtils::CreateSetterFunctionPayload

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 724 · function

```
TOptional<FStructOnScope> RemoteControlSetterUtils::CreateSetterFunctionPayload(UFunction * InSetterFunction,FConvertToFunctionCallArgs & InOutArgs)
```

AST с фрагментами · строки 724–776

```
726 Объявляет — TOptional<FStructOnScope> OptionalArgsOnScope;
728 Объявляет — bool bSuccess = false;
729 Если (FProperty* SetterArgument = RemoteControlPropertyUtilities::FindSetterArgument(InSetterFunction, InOutArgs.ObjectReference.Property.Get()))
731   Объявляет — FStructOnScope ArgsOnScope{ InSetterFunction };
735   Объявляет — FName OldSetterArgumentName = SetterArgument->GetFName();
736   Вызывает SetterArgument->Rename(InOutArgs.ObjectReference.Property->GetFName())
738   Операция — ON_SCOPE_EXIT { SetterArgument->Rename(OldSetterArgumentName); }
743   Если (InOutArgs.ValuePtrOverride)
746     Объявляет — const UStruct* ArgsStruct = ArgsOnScope.GetStruct();
748     Вызывает check(ArgsStruct)
750     Объявляет — uint8* SetterArgData = SetterArgument->ContainerPtrToValuePtr<uint8>(ArgsOnScope.GetStructMemory());
751     Вызывает InOutArgs.ObjectReference.Property->CopyCompleteValue(SetterArgData, InOutArgs.ValuePtrOverride)
753     Записывает в bSuccess значение true
755   Иначе
761     Объявляет — const uint8* ContainerAddress = InOutArgs.ObjectReference.Property->ContainerPtrToValuePtr<uint8>(InOutArgs.ObjectReference.ContainerAdress);
762     Вызывает InOutArgs.ObjectReference.Property->CopyCompleteValue(ArgsOnScope.GetStructMemory(), ContainerAddress)
765     Записывает в bSuccess значение FStructDeserializer::Deserialize((void*)ArgsOnScope.GetStructMemory(), *const_cast<UStruct*>(ArgsOnScope.GetStruct()), InOutArgs.ReaderBackend, FStructDeserializerPolicies())
768   Если (bSuccess)
770     Записывает в OptionalArgsOnScope значение MoveTemp(ArgsOnScope)
775 Возвращает OptionalArgsOnScope
```

<a id="sym-891971"></a>

## RemoteControlSetterUtils::CreateSetterFunctionPayload

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 779 · function

```
TOptional<FStructOnScope> RemoteControlSetterUtils::CreateSetterFunctionPayload(FProperty * InPropertyWithSetter,FConvertToFunctionCallArgs & InOutArgs)
```

AST · строки 779–817

```
781 Объявляет — TOptional<FStructOnScope> OptionalArgsOnScope;
783 Объявляет — FStructOnScope ArgsOnScope{ InOutArgs.ObjectReference.ContainerType.Get() };
785 Объявляет — bool bSuccess = false;
786 Если (InOutArgs.ValuePtrOverride)
789   Объявляет — const UStruct* ArgsStruct = ArgsOnScope.GetStruct();
791   Вызывает check(ArgsStruct)
793   Объявляет — uint8* SetterArgData = InOutArgs.ObjectReference.Property->ContainerPtrToValuePtr<uint8>(ArgsOnScope.GetStructMemory());
794   Вызывает InOutArgs.ObjectReference.Property->CopyCompleteValue(SetterArgData, InOutArgs.ValuePtrOverride)
796   Записывает в bSuccess значение true
798 Иначе
804   Объявляет — const uint8* ContainerAddress = InOutArgs.ObjectReference.Property->ContainerPtrToValuePtr<uint8>(InOutArgs.ObjectReference.ContainerAdress);
805   Вызывает InOutArgs.ObjectReference.Property->CopyCompleteValue(ArgsOnScope.GetStructMemory(), ContainerAddress)
808   Записывает в bSuccess значение FStructDeserializer::Deserialize((void*)ArgsOnScope.GetStructMemory(), *const_cast<UStruct*>(ArgsOnScope.GetStruct()), InOutArgs.ReaderBackend, FStructDeserializerPolicies())
811 Если (bSuccess)
813   Записывает в OptionalArgsOnScope значение MoveTemp(ArgsOnScope)
816 Возвращает OptionalArgsOnScope
```

<a id="sym-891972"></a>

## RemoteControlSetterUtils::ConvertModificationToFunctionCall

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 819 · function

```
bool RemoteControlSetterUtils::ConvertModificationToFunctionCall(FConvertToFunctionCallArgs & InOutArgs,UFunction * InSetterFunction,FRCInterceptionPayload & OutPayload)
```

AST · строки 819–828

```
821 Если (TOptional<FStructOnScope> ArgsOnScope = CreateSetterFunctionPayload(InSetterFunction, InOutArgs))
823   Вызывает CreateRCCall(InOutArgs, InSetterFunction, MoveTemp(*ArgsOnScope), OutPayload)
824   Возвращает true
827 Возвращает false
```

<a id="sym-891973"></a>

## RemoteControlSetterUtils::ConvertModificationToFunctionCall

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 830 · function

```
bool RemoteControlSetterUtils::ConvertModificationToFunctionCall(FConvertToFunctionCallArgs & InOutArgs,UFunction * InSetterFunction)
```

AST · строки 830–839

```
832 Если (TOptional<FStructOnScope> ArgsOnScope = CreateSetterFunctionPayload(InSetterFunction, InOutArgs))
834   Вызывает CreateRCCall(InOutArgs, InSetterFunction, MoveTemp(*ArgsOnScope))
835   Возвращает true
838 Возвращает false
```

<a id="sym-891974"></a>

## RemoteControlSetterUtils::ConvertModificationToFunctionCall

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 841 · function

```
bool RemoteControlSetterUtils::ConvertModificationToFunctionCall(FConvertToFunctionCallArgs & InOutArgs,FProperty * InPropertyWithSetter,FRCInterceptionPayload & OutPayload)
```

AST · строки 841–850

```
843 Если (TOptional<FStructOnScope> ArgsOnScope = CreateSetterFunctionPayload(InPropertyWithSetter, InOutArgs))
845   Вызывает CreateRCCall(InOutArgs, InPropertyWithSetter, MoveTemp(*ArgsOnScope), OutPayload)
846   Возвращает true
849 Возвращает false
```

<a id="sym-891975"></a>

## RemoteControlSetterUtils::ConvertModificationToFunctionCall

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 852 · function

```
bool RemoteControlSetterUtils::ConvertModificationToFunctionCall(FConvertToFunctionCallArgs & InOutArgs,FProperty * InPropertyWithSetter)
```

AST · строки 852–861

```
854 Если (TOptional<FStructOnScope> ArgsOnScope = CreateSetterFunctionPayload(InPropertyWithSetter, InOutArgs))
856   Вызывает CreateRCCall(InOutArgs, InPropertyWithSetter, MoveTemp(*ArgsOnScope))
857   Возвращает true
860 Возвращает false
```

<a id="sym-891976"></a>

## RemoteControlSetterUtils::ConvertModificationToFunctionCall

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 863 · function

```
bool RemoteControlSetterUtils::ConvertModificationToFunctionCall(FConvertToFunctionCallArgs & InOutArgs)
```

AST · строки 863–881

```
865 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RemoteControlSetterUtils::ConvertModificationToFunctionCall)
866 Если (!InOutArgs.ObjectReference.Object.IsValid() || !InOutArgs.ObjectReference.Property.IsValid())
868   Возвращает false
871 Если (InOutArgs.ObjectReference.Property->HasSetter())
873   Возвращает ConvertModificationToFunctionCall(InOutArgs, InOutArgs.ObjectReference.Property.Get())
875 Иначе
875   Если (UFunction* SetterFunction = RemoteControlPropertyUtilities::FindSetterFunction(InOutArgs.ObjectReference.Property.Get(), InOutArgs.ObjectReference.Object->GetClass()))
877     Возвращает ConvertModificationToFunctionCall(InOutArgs, SetterFunction)
880 Возвращает false
```

<a id="sym-891977"></a>

## RemoteControlSetterUtils::ConvertModificationToFunctionCall

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 883 · function

```
bool RemoteControlSetterUtils::ConvertModificationToFunctionCall(FConvertToFunctionCallArgs & InArgs,FRCInterceptionPayload & OutPayload)
```

AST · строки 883–901

```
885 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RemoteControlSetterUtils::ConvertModificationToFunctionCall)
886 Если (!InArgs.ObjectReference.Object.IsValid() || !InArgs.ObjectReference.Property.IsValid())
888   Возвращает false
891 Если (InArgs.ObjectReference.Property->HasSetter())
893   Возвращает ConvertModificationToFunctionCall(InArgs, InArgs.ObjectReference.Property.Get(), OutPayload)
895 Если (UFunction* SetterFunction = RemoteControlPropertyUtilities::FindSetterFunction(InArgs.ObjectReference.Property.Get(), InArgs.ObjectReference.Object->GetClass()))
897   Возвращает ConvertModificationToFunctionCall(InArgs, SetterFunction, OutPayload)
900 Возвращает false
```

<a id="sym-891978"></a>

## FRemoteControlModule::StartupModule

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 906 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FRemoteControlModule::StartupModule()
```

AST с фрагментами · строки 906–964

```
908 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
910 Вызывает AssetRegistry.OnAssetAdded().AddRaw(this, &FRemoteControlModule::OnAssetAdded)
911 Вызывает AssetRegistry.OnAssetRemoved().AddRaw(this, &FRemoteControlModule::OnAssetRemoved)
912 Вызывает AssetRegistry.OnAssetRenamed().AddRaw(this, &FRemoteControlModule::OnAssetRenamed)
915 Записывает в RCIProcessor значение MakeUnique<FRemoteControlInterceptionProcessor>()
917 Вызывает IModularFeatures::Get().RegisterModularFeature(IRemoteControlInterceptionFeatureProcessor::GetName(), RCIProcessor.Get())
919 Если (AssetRegistry.IsLoadingAssets())
921   Вызывает AssetRegistry.OnFilesLoaded().AddRaw(this, &FRemoteControlModule::CachePresets)
924 Ветка препроцессора — #if WITH_EDITOR
925   Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FRemoteControlModule::HandleEnginePostInit)
926   Вызывает FCoreUObjectDelegates::PreLoadMap.AddRaw(this, &FRemoteControlModule::HandleMapPreLoad)
930 Вызывает RegisterDefaultValueFactories()
933 Вызывает RegisterEntityFactory(FRemoteControlInstanceMaterial::StaticStruct()->GetFName(), FRemoteControlInstanceMaterialFactory::MakeInstance())
936 Вызывает RegisterMaskingFactories()
939 Вызывает RegisterPropertyIdHandler()
941 Вызывает PopulateDisallowedFunctions()
943 Вызывает ConsoleObjects.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("RemoteControl.EnableLocalForwardingInterceptor"), TEXT("Enables/Disables the local forwarding interceptor debugging mode.\n") TEXT("This allows to emulate remote control interception and processing locally.\n") TEXT("Usage: \"RemoteControl.EnableLocalForwardingInterceptor [true/false] or [0/1]\""), FConsoleCommandWithArgsDelegate::CreateLambda([this](const TArray<FString>& InArgs) { const bool bEnable = InArgs.Num() > 0 ? InArgs[0].ToBool() : true; if (bEnable) { RegisterLocalForwardingInterceptor(); UE_LOGF(LogRemoteControl, Log, "Local Forwarding Interception is enabled."); } else { UnregisterLocalForwardingInterceptor(); UE_LOGF(LogRemoteControl, Log, "Local Forwarding Interception is disabled."); } }), ECVF_Default ))
```

<a id="sym-891979"></a>

## FRemoteControlModule::StartupModule::__anon8ad487b90302

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 949 · function

```
FRemoteControlModule::StartupModule::__anon8ad487b90302(const TArray<FString>& InArgs)
```

Лямбда AST · строки 949–961

```
948 Захват лямбды — [this]
950 Объявляет — const bool bEnable = InArgs.Num() > 0 ? InArgs[0].ToBool() : true;
951 Если (bEnable)
953   Вызывает RegisterLocalForwardingInterceptor()
954   Вызывает UE_LOGF(LogRemoteControl, Log, "Local Forwarding Interception is enabled.")
956 Иначе
958   Вызывает UnregisterLocalForwardingInterceptor()
959   Вызывает UE_LOGF(LogRemoteControl, Log, "Local Forwarding Interception is disabled.")
```

<a id="sym-891980"></a>

## FRemoteControlModule::ShutdownModule

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 966 · function

```
void FRemoteControlModule::ShutdownModule()
```

AST · строки 966–1000

```
968 Вызывает UnregisterConsoleObjects()
970 Ветка препроцессора — #if WITH_EDITOR
971   Вызывает FCoreUObjectDelegates::PreLoadMap.RemoveAll(this)
972   Вызывает UnregisterEditorDelegates()
973   Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
975 Если (FModuleManager::Get().IsModuleLoaded(AssetRegistryConstants::ModuleName))
977   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
978   Вызывает AssetRegistry.OnFilesLoaded().RemoveAll(this)
979   Вызывает AssetRegistry.OnAssetRenamed().RemoveAll(this)
980   Вызывает AssetRegistry.OnAssetAdded().RemoveAll(this)
981   Вызывает AssetRegistry.OnAssetRemoved().RemoveAll(this)
985 Вызывает IModularFeatures::Get().UnregisterModularFeature(IRemoteControlInterceptionFeatureProcessor::GetName(), RCIProcessor.Get())
987 Вызывает UnregisterLocalForwardingInterceptor()
989 Если (UObjectInitialized())
992   Вызывает UnregisterEntityFactory(FRemoteControlInstanceMaterial::StaticStruct()->GetFName())
995   Вызывает DefaultValueFactories.Empty()
998   Вызывает MaskingFactories.Empty()
```

<a id="sym-891981"></a>

## FRemoteControlModule::OnPresetRegistered

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1002 · function

```
IRemoteControlModule::FOnPresetRegistered & FRemoteControlModule::OnPresetRegistered()
```

Границы Ctags · строки 1002–1005

```
1004 Возвращает OnPresetRegisteredDelegate
```

<a id="sym-891982"></a>

## FRemoteControlModule::OnPresetUnregistered

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1007 · function

```
IRemoteControlModule::FOnPresetUnregistered & FRemoteControlModule::OnPresetUnregistered()
```

Границы Ctags · строки 1007–1010

```
1009 Возвращает OnPresetUnregisteredDelegate
```

<a id="sym-891983"></a>

## FRemoteControlModule::OnError

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1012 · function

```
IRemoteControlModule::FOnError & FRemoteControlModule::OnError()
```

Границы Ctags · строки 1012–1015

```
1014 Возвращает OnErrorDelegate
```

<a id="sym-891984"></a>

## FRemoteControlModule::RegisterPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1018 · function

```
bool FRemoteControlModule::RegisterPreset(FName Name,URemoteControlPreset * Preset)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1018–1021

```
1020 Возвращает false
```

<a id="sym-891985"></a>

## FRemoteControlModule::UnregisterPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1024 · function

```
void FRemoteControlModule::UnregisterPreset(FName Name)
```

AST · строки 1024–1026

```
1025 Пустое тело функции.
```

<a id="sym-891986"></a>

## FRemoteControlModule::RegisterEmbeddedPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1028 · function

```
bool FRemoteControlModule::RegisterEmbeddedPreset(URemoteControlPreset * Preset,bool bReplaceExisting)
```

AST · строки 1028–1060

```
1030 Если (!Preset)
1032   Возвращает false
1035 Объявляет — FName PresetName = Preset->GetPresetName();
1037 Если (PresetName == NAME_None)
1039   Возвращает false
1042 Если (const TWeakObjectPtr<URemoteControlPreset>* FoundPreset = EmbeddedPresets.Find(PresetName))
1044   Если (FoundPreset->IsValid() && !bReplaceExisting)
1046     Возвращает false
1050 Вызывает EmbeddedPresets.Emplace(PresetName, TWeakObjectPtr<URemoteControlPreset>(Preset))
1052 Объявляет — FGuid PresetId = Preset->GetPresetId();
1054 Если (PresetId.IsValid())
1056   Вызывает CachedPresetNamesById.Emplace(PresetId, PresetName)
1059 Возвращает true
```

<a id="sym-891987"></a>

## FRemoteControlModule::UnregisterEmbeddedPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1062 · function

```
void FRemoteControlModule::UnregisterEmbeddedPreset(FName Name)
```

AST · строки 1062–1077

```
1064 Если (Name == NAME_None)
1066   Завершает вызов без значения
1070 Объявляет — TWeakObjectPtr<URemoteControlPreset>* FoundPreset = EmbeddedPresets.Find(Name);
1073 Если (FoundPreset && FoundPreset->IsValid())
1075   Вызывает UnregisterEmbeddedPreset(FoundPreset->Get())
```

<a id="sym-891988"></a>

## FRemoteControlModule::UnregisterEmbeddedPreset

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1079 · function

```
void FRemoteControlModule::UnregisterEmbeddedPreset(URemoteControlPreset * Preset)
```

AST · строки 1079–1115

```
1081 Если (!Preset)
1083   Завершает вызов без значения
1092 Объявляет — const FName PresetName = Preset->GetPresetName();
1093 Объявляет — bool bPresetRemoved = false;
1095 Если (PresetName != NAME_None)
1098   Записывает в bPresetRemoved значение (EmbeddedPresets.Remove(PresetName) > 0) ? true : false
1101 Объявляет — const FGuid PresetId = Preset->GetPresetId();
1103 Если (PresetId.IsValid())
1105   Если (!bPresetRemoved)
1107     Если (const FName* FoundPresetName = CachedPresetNamesById.Find(PresetId))
1110       Вызывает EmbeddedPresets.Remove(*FoundPresetName)
1113   Вызывает CachedPresetNamesById.Remove(PresetId)
```

<a id="sym-891989"></a>

## FRemoteControlModule::CanResetToDefaultValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1117 · function

```
bool FRemoteControlModule::CanResetToDefaultValue(UObject * InObject,const FRCResetToDefaultArgs & InArgs) const
```

AST · строки 1117–1136

```
1119 Если (!InObject || !InArgs.Property)
1121   Возвращает false
1125 Если (UClass* OwningClass = InArgs.Property->GetOwnerClass())
1127   Объявляет — const FString DefaultValueKey = OwningClass->GetName() + TEXT(".") + InArgs.Property->GetName();
1129   Если (const TSharedPtr<IRCDefaultValueFactory>* DefaultValueFactory = DefaultValueFactories.Find(*DefaultValueKey))
1131     Возвращает (*DefaultValueFactory)->CanResetToDefaultValue(InObject, InArgs)
1135 Возвращает false
```

<a id="sym-891990"></a>

## FRemoteControlModule::HasDefaultValueCustomization

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1138 · function

```
bool FRemoteControlModule::HasDefaultValueCustomization(const UObject * InObject,const FProperty * InProperty) const
```

AST · строки 1138–1157

```
1140 Если (!InObject || !InProperty)
1142   Возвращает false
1146 Если (UClass* OwningClass = InProperty->GetOwnerClass())
1148   Объявляет — const FString DefaultValueKey = OwningClass->GetName() + TEXT(".") + InProperty->GetName();
1150   Если (const TSharedPtr<IRCDefaultValueFactory>* DefaultValueFactory = DefaultValueFactories.Find(*DefaultValueKey))
1152     Возвращает (*DefaultValueFactory)->SupportsClass(InObject->GetClass()) && (*DefaultValueFactory)->SupportsProperty(InProperty)
1156 Возвращает false
```

<a id="sym-891991"></a>

## FRemoteControlModule::ResetToDefaultValue

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1159 · function

```
void FRemoteControlModule::ResetToDefaultValue(UObject * InObject,FRCResetToDefaultArgs & InArgs)
```

AST · строки 1159–1194

```
1161 Если (!InObject || !InArgs.Property)
1163   Завершает вызов без значения
1167 Если (UClass* OwningClass = InArgs.Property->GetOwnerClass())
1169   Объявляет — const FString DefaultValueKey = OwningClass->GetName() + TEXT(".") + InArgs.Property->GetName();
1171   Если (const TSharedPtr<IRCDefaultValueFactory>* DefaultValueFactory = DefaultValueFactories.Find(*DefaultValueKey))
1173     Ветка препроцессора — #if WITH_EDITOR
1175       Если (InArgs.bCreateTransaction && GEditor)
1177         Вызывает GEditor->BeginTransaction(LOCTEXT("RemoteControlModule","Remote Control Custom Reset To Default"))
1182     Вызывает (*DefaultValueFactory)->ResetToDefaultValue(InObject, InArgs)
1184     Ветка препроцессора — #if WITH_EDITOR
1186       Если (InArgs.bCreateTransaction && GEditor)
1188         Вызывает GEditor->EndTransaction()
```

<a id="sym-891992"></a>

## FRemoteControlModule::PerformMasking

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1196 · function

```
void FRemoteControlModule::PerformMasking(const TSharedRef<FRCMaskingOperation> & InMaskingOperation)
```

AST · строки 1196–1232

```
1199 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRemoteControlModule::PerformMasking)
1201 Если (!InMaskingOperation->IsValid())
1203   Завершает вызов без значения
1207 Если (InMaskingOperation->Masks == ERCMask::NoMask || !SupportsMasking(InMaskingOperation->ObjectRef.Property.Get()))
1209   Завершает вызов без значения
1212 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InMaskingOperation->ObjectRef.Property.Get()))
1214   Если (const TSharedPtr<IRemoteControlMaskingFactory>* MaskingFactory = MaskingFactories.Find(StructProperty->Struct))
1216     Если (ActiveMaskingOperations.Contains(InMaskingOperation))
1218       Объявляет — constexpr bool bIsInteractive = true;
1220       Вызывает (*MaskingFactory)->ApplyMaskedValues(InMaskingOperation, bIsInteractive)
1222       Вызывает ActiveMaskingOperations.Remove(InMaskingOperation)
1224     Иначе
1226       Вызывает ActiveMaskingOperations.Add(InMaskingOperation)
1228       Вызывает (*MaskingFactory)->CacheRawValues(InMaskingOperation)
```

<a id="sym-891993"></a>

## FRemoteControlModule::RegisterMaskingFactoryForType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1234 · function

```
void FRemoteControlModule::RegisterMaskingFactoryForType(UScriptStruct * RemoteControlPropertyType,const TSharedPtr<IRemoteControlMaskingFactory> & InMaskingFactory)
```

AST · строки 1234–1241

```
1237 Если (!MaskingFactories.Contains(RemoteControlPropertyType))
1239   Вызывает MaskingFactories.Add(RemoteControlPropertyType, InMaskingFactory)
```

<a id="sym-891994"></a>

## FRemoteControlModule::UnregisterMaskingFactoryForType

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1243 · function

```
void FRemoteControlModule::UnregisterMaskingFactoryForType(UScriptStruct * RemoteControlPropertyType)
```

Передаёт управление MaskingFactories.Remove с аргументами RemoteControlPropertyType. Сам вызов записан как отдельная инструкция.

AST · строки 1243–1247

```
1246 Вызывает MaskingFactories.Remove(RemoteControlPropertyType)
```

<a id="sym-891995"></a>

## FRemoteControlModule::SupportsMasking

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1249 · function

```
bool FRemoteControlModule::SupportsMasking(const UScriptStruct * InStruct) const
```

AST · строки 1249–1253

```
1251 Объявляет — using namespace UE::RemoteControl;
1252 Возвращает ProtocolEntityProcessor::DoesScriptStructSupportMasking(InStruct)
```

<a id="sym-891996"></a>

## FRemoteControlModule::SupportsMasking

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1255 · function

```
bool FRemoteControlModule::SupportsMasking(const FProperty * InProperty) const
```

AST · строки 1255–1259

```
1257 Объявляет — using namespace UE::RemoteControl;
1258 Возвращает ProtocolEntityProcessor::DoesPropertySupportMasking(InProperty)
```

<a id="sym-891997"></a>

## FRemoteControlModule::ResolveCall

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1261 · function

```
bool FRemoteControlModule::ResolveCall(const FString & ObjectPath,const FString & FunctionName,FRCCallReference & OutCallRef,FString * OutErrorText)
```

AST с фрагментами · строки 1261–1327

```
1263 Объявляет — bool bSuccess = true;
1264 Объявляет — FString ErrorText;
1265 Если (!UE::IsSavingPackage() && !IsGarbageCollecting())
1268   Объявляет — UObject* Object = StaticFindObject(UObject::StaticClass(), nullptr, *ObjectPath);
1269   Если (Object)
1271     Если (CanBeAccessedRemotely(Object))
1274       Объявляет — UFunction* Function = RemoteControlUtil::FindFunctionByNameOrMetaDataName(Object, FunctionName);
1276       Если (!Function)
1278         Записывает в ErrorText значение FString::Printf(TEXT("Function: %s does not exist on object: %s"), *FunctionName, *ObjectPath)
1279         Записывает в bSuccess значение false
1281       Иначе
1281         Если (!IsFunctionAllowed(Function) || (!Function->HasAllFunctionFlags(FUNC_BlueprintCallable | FUNC_Public) && !Function->HasAllFunctionFlags(FUNC_BlueprintEvent)) #if WITH_EDITOR || Function->HasMetaData(RemoteControlUtil::NAME_DeprecatedFunction) || Function->HasMetaData(RemoteControlUtil::NAME_ScriptNoExport) #endif )
1289           Записывает в ErrorText значение FString::Printf(TEXT("Function: %s is deprecated or unavailable remotely on object: %s"), *FunctionName, *ObjectPath)
1290           Записывает в bSuccess значение false
1292         Иначе
1294           Записывает в OutCallRef.Object значение Object
1295           Записывает в OutCallRef.Function значение Function
1298     Иначе
1300       Записывает в ErrorText значение FString::Printf(TEXT("Object %s cannot be accessed remotely, check remote control project settings."), *Object->GetName())
1301       Записывает в bSuccess значение false
1304   Иначе
1306     Записывает в ErrorText значение FString::Printf(TEXT("Object: %s does not exist."), *ObjectPath)
1307     Записывает в bSuccess значение false
1310 Иначе
1312   Записывает в ErrorText значение FString::Printf(TEXT("Can't resolve object: %s while saving or garbage collecting."), *ObjectPath)
1313   Записывает в bSuccess значение false
1316 Если (!bSuccess && !ErrorText.IsEmpty())
1318   Вызывает IRemoteControlModule::BroadcastError(ErrorText)
1321 Если (OutErrorText && !ErrorText.IsEmpty())
1323   Записывает в *OutErrorText значение MoveTemp(ErrorText)
1326 Возвращает bSuccess
```

<a id="sym-891998"></a>

## FRemoteControlModule::InvokeCall

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1329 · function

```
bool FRemoteControlModule::InvokeCall(FRCCall & InCall,ERCPayloadType InPayloadType,const TArray<uint8> & InInterceptPayload)
```

AST · строки 1329–1433

```
1331 Вызывает UE_LOGF(LogRemoteControl, VeryVerbose, "Invoke function")
1333 Если (InCall.IsValid())
1335   Объявляет — const bool bGenerateTransaction = InCall.TransactionMode == ERCTransactionMode::AUTOMATIC;
1338   Если (InInterceptPayload.Num() != 0 && CanInterceptFunction(InCall))
1340     Объявляет — FRCIFunctionMetadata FunctionMetadata(InCall.CallRef.Object->GetPathName(), InCall.CallRef.Function->GetPathName(), bGenerateTransaction, ToExternal(InPayloadType), InInterceptPayload);
1343     Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
1344     Объявляет — const FName InterceptorFeatureName = IRemoteControlInterceptionFeatureInterceptor::GetName();
1345     Объявляет — const int32 InterceptorsAmount = ModularFeatures.GetModularFeatureImplementationCount(IRemoteControlInterceptionFeatureInterceptor::GetName());
1348     Объявляет — bool bShouldIntercept = false;
1349     Цикл — for (int32 InterceptorIdx = 0; InterceptorIdx < InterceptorsAmount; ++InterceptorIdx)
1351       Объявляет — IRemoteControlInterceptionFeatureInterceptor* const Interceptor = static_cast<IRemoteControlInterceptionFeatureInterceptor*>(ModularFeatures.GetModularFeatureImplementation(InterceptorFeatureName, InterceptorIdx));
1352       Если (Interceptor)
1355         Вызывает UE_LOGF(LogRemoteControl, VeryVerbose, "Invoke function - Intercepted")
1356         Обновляет bShouldIntercept операцией |= с (Interceptor->InvokeCall(FunctionMetadata) == ERCIResponse::Intercept)
1361     Если (bShouldIntercept)
1363       Возвращает true
1367   Ветка препроцессора — #if WITH_EDITOR
1368     Объявляет — const bool bUseOngoingChangeOptimization = CVarRemoteControlEnableOngoingChangeOptimization.GetValueOnAnyThread() == 1;
1369     Если (bUseOngoingChangeOptimization)
1371       Вызывает EndOngoingModificationIfMismatched(GetTypeHash(InCall.CallRef))
1374     Объявляет — const bool bIsNewTransaction = bGenerateTransaction && (!bUseOngoingChangeOptimization || !OngoingModification);
1375     Если (bIsNewTransaction && GEditor)
1377       Вызывает GEditor->BeginTransaction(LOCTEXT("RemoteCallTransaction", "Remote Call Transaction Wrap"))
1380     Объявляет — const bool bIsManualTransaction = InCall.TransactionMode == ERCTransactionMode::MANUAL;
1381     Если ((bIsNewTransaction || bIsManualTransaction) && ensure(InCall.CallRef.Object.IsValid()))
1383       Вызывает InCall.CallRef.Object->Modify()
1387   Объявляет — FEditorScriptExecutionGuard ScriptGuard;
1388   Если (ensure(InCall.CallRef.Object.IsValid()))
1390     Если (InCall.CallRef.PropertyWithSetter.IsValid())
1392       Вызывает InCall.CallRef.PropertyWithSetter->CallSetter(InCall.CallRef.Object.Get(), InCall.ParamData.GetData())
1394     Иначе
1396       Вызывает InCall.CallRef.Object->ProcessEvent(InCall.CallRef.Function.Get(), InCall.ParamStruct.GetStructMemory())
1400   Ветка препроцессора — #if WITH_EDITOR
1401     Если (bUseOngoingChangeOptimization)
1404       Если (OngoingModification && GetTypeHash(*OngoingModification) == GetTypeHash(InCall.CallRef))
1406         Записывает в OngoingModification->bWasTriggeredSinceLastPass значение true
1407         Если (OngoingModification->bHasStartedTransaction)
1409           Вызывает SnapshotTransactionBuffer(InCall.CallRef.Object.Get())
1411           Если (UActorComponent* Component = Cast<UActorComponent>(InCall.CallRef.Object.Get()))
1413             Вызывает SnapshotTransactionBuffer(Component->GetOwner())
1414             Вызывает Component->MarkRenderStateDirty()
1415             Вызывает Component->UpdateComponentToWorld()
1419       Иначе
1419         Если (!bIsManualTransaction)
1421           Записывает в OngoingModification значение InCall.CallRef
1422           Записывает в OngoingModification->bHasStartedTransaction значение bGenerateTransaction
1425     Иначе
1425       Если (GEditor && bGenerateTransaction)
1427         Вызывает GEditor->EndTransaction()
1430   Возвращает true
1432 Возвращает false
```

<a id="sym-891999"></a>

## FRemoteControlModule::ResolveObject

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1435 · function

```
bool FRemoteControlModule::ResolveObject(ERCAccess AccessType,const FString & ObjectPath,const FString & PropertyName,FRCObjectReference & OutObjectRef,FString * OutErrorText)
```

AST · строки 1435–1478

```
1437 Объявляет — bool bSuccess = true;
1438 Объявляет — FString ErrorText;
1439 Если (!UE::IsSavingPackage() && !IsGarbageCollecting())
1442   Объявляет — UObject* Object = StaticFindObject(UObject::StaticClass(), nullptr, *ObjectPath);
1443   Если (Object)
1445     Если (CanBeAccessedRemotely(Object))
1447       Записывает в bSuccess значение ResolveObjectProperty(AccessType, Object, PropertyName, OutObjectRef, OutErrorText)
1449     Иначе
1451       Записывает в ErrorText значение FString::Printf(TEXT("Object %s cannot be accessed remotely, check remote control project settings."), *Object->GetName())
1452       Записывает в bSuccess значение false
1455   Иначе
1457     Записывает в ErrorText значение FString::Printf(TEXT("Object: %s does not exist when trying to resolve property: %s"), *ObjectPath, *PropertyName)
1458     Записывает в bSuccess значение false
1461 Иначе
1463   Записывает в ErrorText значение FString::Printf(TEXT("Can't resolve object: %s while saving or garbage collecting."), *ObjectPath)
1464   Записывает в bSuccess значение false
1467 Если (!bSuccess && !ErrorText.IsEmpty())
1469   Вызывает IRemoteControlModule::BroadcastError(ErrorText)
1472 Если (OutErrorText && !ErrorText.IsEmpty())
1474   Записывает в *OutErrorText значение MoveTemp(ErrorText)
1477 Возвращает bSuccess
```

<a id="sym-892000"></a>

## FRemoteControlModule::ResolveObjectProperty

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/Private/RemoteControlModule.cpp, строка 1480 · function

```
bool FRemoteControlModule::ResolveObjectProperty(ERCAccess AccessType,UObject * Object,FRCFieldPathInfo PropertyPath,FRCObjectReference & OutObjectRef,FString * OutErrorText)
```

AST · строки 1480–1541

```
1482 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRemoteControlModule::ResolveObjectProperty)
1483 Объявляет — bool bSuccess = true;
1484 Объявляет — FString ErrorText;
1485 Если (!UE::IsSavingPackage() && !IsGarbageCollecting())
1487   Если (Object)
1489     Объявляет — const bool bObjectInGame = !GIsEditor || IsRunningGame();
1491     Если (PropertyPath.GetSegmentCount() != 0)
1494       Если (PropertyPath.Resolve(Object))
1496         Объявляет — FProperty* ResolvedProperty = PropertyPath.GetResolvedData().Field;
1498         Если (RemoteControlUtil::IsPropertyAllowed(ResolvedProperty, AccessType, Object, bObjectInGame, &ErrorText))
1500           Записывает в OutObjectRef значение FRCObjectReference{AccessType, Object, MoveTemp(PropertyPath)}
1502         Иначе
1504           Записывает в bSuccess значение false
1507       Иначе
1509         Записывает в ErrorText значение FString::Printf(TEXT("Object property: %s could not be resolved on object: %s"), *PropertyPath.GetFieldName().ToString(), *Object->GetPathName())
1510         Записывает в bSuccess значение false
1513     Иначе
1515       Записывает в OutObjectRef значение FRCObjectReference{AccessType, Object}
1518   Иначе
1520     Записывает в ErrorText значение FString::Printf(TEXT("Invalid object to resolve property '%s'"), *PropertyPath.GetFieldName().ToString())
1521     Записывает в bSuccess значение false
1524 Иначе
1526   Записывает в ErrorText значение FString::Printf(TEXT("Can't resolve object '%s' properties: %s while saving or garbage collecting."), *Object->GetPathName(), *PropertyPath.GetFieldName().ToString())
1527   Записывает в bSuccess значение false
1530 Если (!bSuccess && !ErrorText.IsEmpty())
1532   Вызывает IRemoteControlModule::BroadcastError(ErrorText)
1534   Если (OutErrorText != nullptr)
1536     Записывает в *OutErrorText значение MoveTemp(ErrorText)
1540 Возвращает bSuccess
```

