# Записи 617001–618000

[По модулям](README.md) · [Предыдущий том](symbols-0617.md) · [Следующий том](symbols-0619.md)

<a id="sym-617001"></a>

## UGameplayAbilitiesDeveloperSettings::OverrideConfigSection

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitiesDeveloperSettings.h, строка 125 · function

```
void UGameplayAbilitiesDeveloperSettings::OverrideConfigSection(FString & InOutSectionName)
```

AST · строки 125–132

```
131 Записывает в InOutSectionName значение TEXT("/Script/GameplayAbilities.AbilitySystemGlobals")
```

<a id="sym-617002"></a>

## IGameplayAbilitiesModule::Get

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitiesModule.h, строка 24 · function

```
IGameplayAbilitiesModule & IGameplayAbilitiesModule::Get()
```

Границы Ctags · строки 24–28

```
26 Объявляет — static IGameplayAbilitiesModule& Singleton = FModuleManager::LoadModuleChecked< IGameplayAbilitiesModule >("GameplayAbilities");
27 Возвращает Singleton
```

<a id="sym-617003"></a>

## IGameplayAbilitiesModule::IsAvailable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitiesModule.h, строка 35 · function

```
bool IGameplayAbilitiesModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "GameplayAbilities" )
```

<a id="sym-617004"></a>

## IGameplayAbilitiesModule::GetAbilitySystemGlobals

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitiesModule.h, строка 40 · prototype

```
class:UAbilitySystemGlobals * IGameplayAbilitiesModule::GetAbilitySystemGlobals()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-617005"></a>

## IGameplayAbilitiesModule::IsAbilitySystemGlobalsAvailable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitiesModule.h, строка 42 · prototype

```
bool IGameplayAbilitiesModule::IsAbilitySystemGlobalsAvailable()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-617006"></a>

## IGameplayAbilitiesModule::CallOrRegister_OnAbilitySystemGlobalsReady

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitiesModule.h, строка 44 · prototype

```
void IGameplayAbilitiesModule::CallOrRegister_OnAbilitySystemGlobalsReady(FSimpleMulticastDelegate::FDelegate Delegate)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-617007"></a>

## UGameplayAbilityBlueprint::SupportedByDefaultBlueprintFactory

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilityBlueprint.h, строка 25 · function

```
bool UGameplayAbilityBlueprint::SupportedByDefaultBlueprintFactory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–28

```
27 Возвращает false
```

<a id="sym-617008"></a>

## UGameplayAbilityBlueprint::FindRootGameplayAbilityBlueprint

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilityBlueprint.h, строка 32 · prototype

```
UE_API UGameplayAbilityBlueprint * UGameplayAbilityBlueprint::FindRootGameplayAbilityBlueprint(UGameplayAbilityBlueprint * DerivedBlueprint)
```

[Разбор связанной реализации](symbols-0615.md#sym-614203)

Комментарий исходника

```
Returns the most base gameplay ability blueprint for a given blueprint (if it is inherited from another ability blueprint, returning null if only native / non-ability BP classes are it's parent)
```

<a id="sym-617009"></a>

## FGameplayAbilityBindInfo::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySet.h, строка 47 · prototype

```
FGameplayAbilityBindInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-617010"></a>

## UGameplayAbilitySet::GiveAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySet.h, строка 71 · prototype

```
UE_API void UGameplayAbilitySet::GiveAbilities(UAbilitySystemComponent * AbilitySystemComponent) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613074)

<a id="sym-617011"></a>

## FGameplayAbilitySpecDef::FGameplayAbilitySpecDef

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 63 · function

```
FGameplayAbilitySpecDef::FGameplayAbilitySpecDef()
```

AST · строки 63–69

```
64 Инициализирует — : InputID(INDEX_NONE) , RemovalPolicy(EGameplayEffectGrantedAbilityRemovePolicy::CancelAbilityImmediately) , SourceObject(nullptr)
68 Вызывает LevelScalableFloat.SetValue(1.f)
```

<a id="sym-617012"></a>

## FGameplayAbilitySpecDef::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 71 · prototype

```
FGameplayAbilitySpecDef::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-617013"></a>

## FGameplayAbilitySpecDef::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 100 · prototype

```
bool FGameplayAbilitySpecDef::operator ==(const FGameplayAbilitySpecDef & Other) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614234)

<a id="sym-617014"></a>

## FGameplayAbilitySpecDef::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 101 · prototype

```
bool FGameplayAbilitySpecDef::operator !=(const FGameplayAbilitySpecDef & Other) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614235)

<a id="sym-617015"></a>

## FGameplayAbilityActivationInfo::FGameplayAbilityActivationInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 118 · function

```
GENERATED_USTRUCT_BODY () FGameplayAbilityActivationInfo::FGameplayAbilityActivationInfo()
```

AST · строки 118–122

```
119 Инициализирует — : ActivationMode(EGameplayAbilityActivationMode::Authority) , bCanBeEndedByOtherInstance(false)
121 Пустое тело функции.
```

<a id="sym-617016"></a>

## FGameplayAbilityActivationInfo::FGameplayAbilityActivationInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 124 · prototype

```
UE_API FGameplayAbilityActivationInfo::FGameplayAbilityActivationInfo(AActor * InActor)
```

[Разбор связанной реализации](symbols-0615.md#sym-614229)

<a id="sym-617017"></a>

## FGameplayAbilityActivationInfo::FGameplayAbilityActivationInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 126 · function

```
FGameplayAbilityActivationInfo::FGameplayAbilityActivationInfo(EGameplayAbilityActivationMode::Type InType)
```

AST · строки 126–130

```
127 Инициализирует — : ActivationMode(InType) , bCanBeEndedByOtherInstance(false)
129 Пустое тело функции.
```

<a id="sym-617018"></a>

## FGameplayAbilityActivationInfo::SetActivationConfirmed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 141 · prototype

```
UE_API void FGameplayAbilityActivationInfo::SetActivationConfirmed()
```

[Разбор связанной реализации](symbols-0615.md#sym-614232)

Комментарий исходника

```
Called on client when activation is confirmed on server
```

<a id="sym-617019"></a>

## FGameplayAbilityActivationInfo::SetActivationRejected

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 144 · prototype

```
UE_API void FGameplayAbilityActivationInfo::SetActivationRejected()
```

[Разбор связанной реализации](symbols-0615.md#sym-614233)

Комментарий исходника

```
Called when activation was rejected by the server
```

<a id="sym-617020"></a>

## FGameplayAbilityActivationInfo::SetPredicting

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 147 · prototype

```
UE_API void FGameplayAbilityActivationInfo::SetPredicting(FPredictionKey PredictionKey)
```

[Разбор связанной реализации](symbols-0615.md#sym-614230)

Комментарий исходника

```
Called on client to set this as a predicted ability
```

<a id="sym-617021"></a>

## FGameplayAbilityActivationInfo::ServerSetActivationPredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 150 · prototype

```
UE_API void FGameplayAbilityActivationInfo::ServerSetActivationPredictionKey(FPredictionKey PredictionKey)
```

[Разбор связанной реализации](symbols-0615.md#sym-614231)

Комментарий исходника

```
Called on the server to set the key used by the client to predict this ability
```

<a id="sym-617022"></a>

## FGameplayAbilityActivationInfo::GetActivationPredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 153 · function

```
const FPredictionKey & FGameplayAbilityActivationInfo::GetActivationPredictionKey() const
```

Границы Ctags · строки 153–153

```
153 Возвращает PredictionKeyWhenActivated
```

<a id="sym-617023"></a>

## FGameplayAbilitySpec::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 170 · prototype

```
FGameplayAbilitySpec::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-617024"></a>

## FGameplayAbilitySpec::FGameplayAbilitySpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 174 · prototype

```
FGameplayAbilitySpec::FGameplayAbilitySpec(FGameplayAbilitySpec &&)
```

Явное объявление · строки 174–174

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-617025"></a>

## FGameplayAbilitySpec::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 175 · prototype

```
FGameplayAbilitySpec & FGameplayAbilitySpec::operator =(const FGameplayAbilitySpec &)
```

Явное объявление · строки 175–175

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-617026"></a>

## FGameplayAbilitySpec::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 176 · prototype

```
FGameplayAbilitySpec & FGameplayAbilitySpec::operator =(FGameplayAbilitySpec &&)
```

Явное объявление · строки 176–176

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-617027"></a>

## FGameplayAbilitySpec::~FGameplayAbilitySpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 177 · prototype

```
FGameplayAbilitySpec::~FGameplayAbilitySpec()
```

Явное объявление · строки 177–177

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-617028"></a>

## FGameplayAbilitySpec::FGameplayAbilitySpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 180 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FGameplayAbilitySpec::FGameplayAbilitySpec()
```

AST · строки 180–182

```
181 Инициализирует — : Ability(nullptr), Level(1), InputID(INDEX_NONE), SourceObject(nullptr), ActiveCount(0), InputPressed(false), RemoveAfterActivation(false), PendingRemove(false), bActivateOnce(false)
182 Пустое тело функции.
```

<a id="sym-617029"></a>

## FGameplayAbilitySpec::FGameplayAbilitySpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 185 · prototype

```
UE_API FGameplayAbilitySpec::FGameplayAbilitySpec(TSubclassOf<UGameplayAbility> InAbilityClass,int32 InLevel=1,int32 InInputID=INDEX_NONE,UObject * InSourceObject=nullptr)
```

[Разбор связанной реализации](symbols-0615.md#sym-614246)

Комментарий исходника

```
Version that takes an ability class
```

<a id="sym-617030"></a>

## FGameplayAbilitySpec::FGameplayAbilitySpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 188 · prototype

```
UE_API FGameplayAbilitySpec::FGameplayAbilitySpec(UGameplayAbility * InAbility,int32 InLevel=1,int32 InInputID=INDEX_NONE,UObject * InSourceObject=nullptr)
```

[Разбор связанной реализации](symbols-0615.md#sym-614245)

Комментарий исходника

```
Version that takes an ability CDO, this exists for backward compatibility
```

<a id="sym-617031"></a>

## FGameplayAbilitySpec::FGameplayAbilitySpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 191 · prototype

```
UE_API FGameplayAbilitySpec::FGameplayAbilitySpec(FGameplayAbilitySpecDef & InDef,int32 InGameplayEffectLevel,FActiveGameplayEffectHandle InGameplayEffectHandle=FActiveGameplayEffectHandle ())
```

[Разбор связанной реализации](symbols-0615.md#sym-614247)

Комментарий исходника

```
Version that takes an existing spec def
```

<a id="sym-617032"></a>

## FGameplayAbilitySpec::GetDynamicSpecSourceTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 248 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FGameplayTagContainer & FGameplayAbilitySpec::GetDynamicSpecSourceTags()
```

Границы Ctags · строки 248–248

```
248 Возвращает DynamicAbilityTags
```

<a id="sym-617033"></a>

## FGameplayAbilitySpec::GetDynamicSpecSourceTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 249 · function

```
const FGameplayTagContainer & FGameplayAbilitySpec::GetDynamicSpecSourceTags() const
```

Границы Ctags · строки 249–249

```
249 Возвращает DynamicAbilityTags
```

<a id="sym-617034"></a>

## FGameplayAbilitySpec::GetPrimaryInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 275 · prototype

```
UE_API UGameplayAbility * FGameplayAbilitySpec::GetPrimaryInstance() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614237)

Комментарий исходника

```
Returns the primary instance, only valid on InstancedPerActor abilities (returns nullptr otherwise)
```

<a id="sym-617035"></a>

## FGameplayAbilitySpec::ShouldReplicateAbilitySpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 278 · prototype

```
UE_API bool FGameplayAbilitySpec::ShouldReplicateAbilitySpec() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614238)

Комментарий исходника

```
interface function to see if the ability should replicated the ability spec or not
```

<a id="sym-617036"></a>

## FGameplayAbilitySpec::GetAbilityInstances

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 281 · function

```
TArray<UGameplayAbility * > FGameplayAbilitySpec::GetAbilityInstances() const
```

AST · строки 281–287

```
283 Объявляет — TArray<UGameplayAbility*> Abilities;
284 Вызывает Abilities.Append(ReplicatedInstances)
285 Вызывает Abilities.Append(NonReplicatedInstances)
286 Возвращает Abilities
```

<a id="sym-617037"></a>

## FGameplayAbilitySpec::IsActive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 290 · prototype

```
UE_API bool FGameplayAbilitySpec::IsActive() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614236)

Комментарий исходника

```
Returns true if this ability is active in any way
```

<a id="sym-617038"></a>

## FGameplayAbilitySpec::PreReplicatedRemove

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 292 · prototype

```
UE_API void FGameplayAbilitySpec::PreReplicatedRemove(const struct FGameplayAbilitySpecContainer & InArraySerializer)
```

[Разбор связанной реализации](symbols-0615.md#sym-614239)

<a id="sym-617039"></a>

## FGameplayAbilitySpec::PostReplicatedChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 293 · prototype

```
UE_API void FGameplayAbilitySpec::PostReplicatedChange(const struct FGameplayAbilitySpecContainer & InArraySerializer)
```

[Разбор связанной реализации](symbols-0615.md#sym-614240)

<a id="sym-617040"></a>

## FGameplayAbilitySpec::PostReplicatedAdd

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 294 · prototype

```
UE_API void FGameplayAbilitySpec::PostReplicatedAdd(const struct FGameplayAbilitySpecContainer & InArraySerializer)
```

[Разбор связанной реализации](symbols-0615.md#sym-614241)

<a id="sym-617041"></a>

## FGameplayAbilitySpec::GetDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 296 · prototype

```
UE_API FString FGameplayAbilitySpec::GetDebugString()
```

[Разбор связанной реализации](symbols-0615.md#sym-614242)

<a id="sym-617042"></a>

## FGameplayAbilitySpecContainer::FGameplayAbilitySpecContainer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 305 · function

```
GENERATED_USTRUCT_BODY () FGameplayAbilitySpecContainer::FGameplayAbilitySpecContainer()
```

AST · строки 305–308

```
306 Инициализирует — : Owner(nullptr)
307 Пустое тело функции.
```

<a id="sym-617043"></a>

## FGameplayAbilitySpecContainer::RegisterWithOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 319 · prototype

```
void FGameplayAbilitySpecContainer::RegisterWithOwner(UAbilitySystemComponent * Owner)
```

[Разбор связанной реализации](symbols-0615.md#sym-614243)

Комментарий исходника

```
Initializes Owner variable
```

<a id="sym-617044"></a>

## FGameplayAbilitySpecContainer::NetDeltaSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 321 · prototype

```
bool FGameplayAbilitySpecContainer::NetDeltaSerialize(FNetDeltaSerializeInfo & DeltaParms)
```

[Разбор связанной реализации](symbols-0615.md#sym-614244)

<a id="sym-617045"></a>

## FGameplayAbilitySpecContainer::ShouldWriteFastArrayItem

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 324 · function

```
bool FGameplayAbilitySpecContainer::ShouldWriteFastArrayItem(const Type & Item,const bool bIsWritingOnClient)
```

AST · строки 324–338

```
327 Если (!Item.ShouldReplicateAbilitySpec())
329   Возвращает false
332 Если (bIsWritingOnClient)
334   Возвращает Item.ReplicationID != INDEX_NONE
337 Возвращает true
```

<a id="sym-617046"></a>

## FScopedAbilityListLock::FScopedAbilityListLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 353 · prototype

```
UE_API FScopedAbilityListLock::FScopedAbilityListLock(UAbilitySystemComponent & InContainer)
```

[Разбор связанной реализации](symbols-0615.md#sym-614248)

<a id="sym-617047"></a>

## FScopedAbilityListLock::~FScopedAbilityListLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 354 · prototype

```
UE_API FScopedAbilityListLock::~FScopedAbilityListLock()
```

[Разбор связанной реализации](symbols-0615.md#sym-614249)

<a id="sym-617048"></a>

## FScopedTargetListLock::FScopedTargetListLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 365 · prototype

```
UE_API FScopedTargetListLock::FScopedTargetListLock(UAbilitySystemComponent & InAbilitySystemComponent,const UGameplayAbility & InAbility)
```

[Разбор связанной реализации](symbols-0615.md#sym-614250)

<a id="sym-617049"></a>

## FScopedTargetListLock::~FScopedTargetListLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpec.h, строка 366 · prototype

```
UE_API FScopedTargetListLock::~FScopedTargetListLock()
```

[Разбор связанной реализации](symbols-0615.md#sym-614251)

<a id="sym-617050"></a>

## FGameplayAbilitySpecHandle::FGameplayAbilitySpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpecHandle.h, строка 19 · function

```
GENERATED_USTRUCT_BODY () FGameplayAbilitySpecHandle::FGameplayAbilitySpecHandle()
```

AST · строки 19–22

```
20 Инициализирует — : Handle(INDEX_NONE)
21 Пустое тело функции.
```

<a id="sym-617051"></a>

## FGameplayAbilitySpecHandle::IsValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpecHandle.h, строка 25 · function

```
bool FGameplayAbilitySpecHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Handle и правого операнда INDEX_NONE.

AST · строки 25–28

```
27 Возвращает Handle != INDEX_NONE
```

<a id="sym-617052"></a>

## FGameplayAbilitySpecHandle::GenerateNewHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpecHandle.h, строка 31 · prototype

```
void FGameplayAbilitySpecHandle::GenerateNewHandle()
```

[Разбор связанной реализации](symbols-0615.md#sym-614207)

Комментарий исходника

```
Sets this to a valid handle
```

<a id="sym-617053"></a>

## FGameplayAbilitySpecHandle::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpecHandle.h, строка 33 · function

```
bool FGameplayAbilitySpecHandle::operator ==(const FGameplayAbilitySpecHandle & Other) const
```

Результат определяет оператор == для левого операнда Handle и правого операнда Other.Handle.

AST · строки 33–36

```
35 Возвращает Handle == Other.Handle
```

<a id="sym-617054"></a>

## FGameplayAbilitySpecHandle::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpecHandle.h, строка 38 · function

```
bool FGameplayAbilitySpecHandle::operator !=(const FGameplayAbilitySpecHandle & Other) const
```

Результат определяет оператор != для левого операнда Handle и правого операнда Other.Handle.

AST · строки 38–41

```
40 Возвращает Handle != Other.Handle
```

<a id="sym-617055"></a>

## operator <<

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpecHandle.h, строка 44 · function

```
FArchive & operator <<(FArchive & Ar,FGameplayAbilitySpecHandle & Value)
```

Границы Ctags · строки 44–49

```
46 Операция — static_assert(sizeof(FGameplayAbilitySpecHandle) == 4, "If properties of FGameplayAbilitySpecHandle change, consider updating this operator implementation.");
47 Операция — Ar << Value.Handle
48 Возвращает Ar
```

<a id="sym-617056"></a>

## GetTypeHash

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpecHandle.h, строка 51 · function

```
uint32 GetTypeHash(const FGameplayAbilitySpecHandle & SpecHandle)
```

AST · строки 51–54

```
53 Возвращает ::GetTypeHash(SpecHandle.Handle)
```

<a id="sym-617057"></a>

## FGameplayAbilitySpecHandle::ToString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitySpecHandle.h, строка 56 · function

```
FString FGameplayAbilitySpecHandle::ToString() const
```

AST · строки 56–59

```
58 Возвращает IsValid() ? FString::FromInt(Handle) : TEXT("Invalid")
```

<a id="sym-617058"></a>

## UGameplayCueFunctionLibrary::MakeGameplayCueParametersFromHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueFunctionLibrary.h, строка 31 · prototype

```
UE_API FGameplayCueParameters UGameplayCueFunctionLibrary::MakeGameplayCueParametersFromHitResult(const FHitResult & HitResult)
```

[Разбор связанной реализации](symbols-0615.md#sym-614257)

Комментарий исходника

```
Builds gameplay cue parameters using data from a hit result.
```

<a id="sym-617059"></a>

## UGameplayCueFunctionLibrary::ExecuteGameplayCueOnActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueFunctionLibrary.h, строка 37 · prototype

```
UE_API void UGameplayCueFunctionLibrary::ExecuteGameplayCueOnActor(AActor * Target,const FGameplayTag GameplayCueTag,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614258)

Комментарий исходника

```
Invoke a one time "instant" execute event for a gameplay cue on the target actor.
* If the actor has an ability system, the event will fire on authority only and will be replicated.
* If the actor does not have an ability system, the event will only be fired locally.
```

<a id="sym-617060"></a>

## UGameplayCueFunctionLibrary::AddGameplayCueOnActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueFunctionLibrary.h, строка 43 · prototype

```
UE_API void UGameplayCueFunctionLibrary::AddGameplayCueOnActor(AActor * Target,const FGameplayTag GameplayCueTag,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614259)

Комментарий исходника

```
Invoke the added event for a gameplay cue on the target actor. This should be paired with a RemoveGameplayCueOnActor call.
* If the actor has an ability system, the event will fire on authority only and will be replicated.
* If the actor does not have an ability system, the event will only be fired locally.
```

<a id="sym-617061"></a>

## UGameplayCueFunctionLibrary::RemoveGameplayCueOnActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueFunctionLibrary.h, строка 49 · prototype

```
UE_API void UGameplayCueFunctionLibrary::RemoveGameplayCueOnActor(AActor * Target,const FGameplayTag GameplayCueTag,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614260)

Комментарий исходника

```
Invoke the removed event for a gameplay cue on the target actor. This should be paired with an AddGameplayCueOnActor call.
* If the actor has an ability system, the event will fire on authority only and will be replicated.
* If the actor does not have an ability system, the event will only be fired locally.
```

<a id="sym-617062"></a>

## IGameplayCueInterface::HandleGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 37 · prototype

```
UE_API void IGameplayCueInterface::HandleGameplayCue(UObject * Self,FGameplayTag GameplayCueTag,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614272)

Комментарий исходника

```
Handle a single gameplay cue
```

<a id="sym-617063"></a>

## IGameplayCueInterface::HandleGameplayCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 40 · prototype

```
UE_API void IGameplayCueInterface::HandleGameplayCues(UObject * Self,const FGameplayTagContainer & GameplayCueTags,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614268)

Комментарий исходника

```
Wrapper that handles multiple cues
```

<a id="sym-617064"></a>

## IGameplayCueInterface::ShouldAcceptGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 46 · prototype

```
UE_API bool IGameplayCueInterface::ShouldAcceptGameplayCue(UObject * Self,FGameplayTag GameplayCueTag,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614270)

Комментарий исходника

```
Returns true if the object can currently accept gameplay cues associated with the given tag. Returns true by default.
Allows objects to opt out of cues in cases such as pending death
```

<a id="sym-617065"></a>

## IGameplayCueInterface::HandleGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 52 · prototype

```
UE_API void IGameplayCueInterface::HandleGameplayCue(AActor * Self,FGameplayTag GameplayCueTag,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614271)

Комментарий исходника

```
Handle a single gameplay cue
```

<a id="sym-617066"></a>

## IGameplayCueInterface::HandleGameplayCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 55 · prototype

```
UE_API void IGameplayCueInterface::HandleGameplayCues(AActor * Self,const FGameplayTagContainer & GameplayCueTags,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614267)

Комментарий исходника

```
Wrapper that handles multiple cues
```

<a id="sym-617067"></a>

## IGameplayCueInterface::ShouldAcceptGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 58 · prototype

```
UE_API bool IGameplayCueInterface::ShouldAcceptGameplayCue(AActor * Self,FGameplayTag GameplayCueTag,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614269)

Комментарий исходника

```
Returns true if the actor can currently accept gameplay cues associated with the given tag. Returns true by default. Allows actors to opt out of cues in cases such as pending death
```

<a id="sym-617068"></a>

## IGameplayCueInterface::GetGameplayCueSets

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 64 · function

```
void IGameplayCueInterface::GetGameplayCueSets(TArray<class UGameplayCueSet * > & OutSets) const
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-617069"></a>

## IGameplayCueInterface::GameplayCueDefaultHandler

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 67 · prototype

```
UE_API void IGameplayCueInterface::GameplayCueDefaultHandler(EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614273)

Комментарий исходника

```
Default native handler, called if no tag matches found
```

<a id="sym-617070"></a>

## IGameplayCueInterface::BlueprintCustomHandler

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 71 · prototype

```
UE_API void IGameplayCueInterface::BlueprintCustomHandler(EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

Явное объявление · строки 71–71

```
71 Объявляет событие IGameplayCueInterface::BlueprintCustomHandler для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-617071"></a>

## IGameplayCueInterface::ForwardGameplayCueToParent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 75 · prototype

```
UE_API void IGameplayCueInterface::ForwardGameplayCueToParent()
```

[Разбор связанной реализации](symbols-0615.md#sym-614274)

Комментарий исходника

```
Call from a Cue handler event to continue checking for additional, more generic handlers. Called from the ability system blueprint library
```

<a id="sym-617072"></a>

## IGameplayCueInterface::DispatchBlueprintCustomHandler

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 78 · prototype

```
UE_API void IGameplayCueInterface::DispatchBlueprintCustomHandler(UObject * Object,UFunction * Func,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614265)

Комментарий исходника

```
Calls the UFunction override for a specific gameplay cue
```

<a id="sym-617073"></a>

## IGameplayCueInterface::ClearTagToFunctionMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 81 · prototype

```
UE_API void IGameplayCueInterface::ClearTagToFunctionMap()
```

[Разбор связанной реализации](symbols-0615.md#sym-614266)

Комментарий исходника

```
Clears internal cache of what classes implement which functions
```

<a id="sym-617074"></a>

## IGameplayCueInterface::IGameplayCueInterface

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 83 · function

```
IGameplayCueInterface::IGameplayCueInterface()
```

AST · строки 83–83

```
83 Инициализирует — : bForwardToParent(false)
83 Пустое тело функции.
```

<a id="sym-617075"></a>

## FActiveGameplayCue::FActiveGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 105 · function

```
GENERATED_USTRUCT_BODY () FActiveGameplayCue::FActiveGameplayCue()
```

Выполняет присваивание bPredictivelyRemoved из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–108

```
107 Записывает в bPredictivelyRemoved значение false
```

<a id="sym-617076"></a>

## FActiveGameplayCue::PreReplicatedRemove

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 123 · prototype

```
void FActiveGameplayCue::PreReplicatedRemove(const struct FActiveGameplayCueContainer & InArray)
```

[Разбор связанной реализации](symbols-0615.md#sym-614275)

<a id="sym-617077"></a>

## FActiveGameplayCue::PostReplicatedAdd

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 124 · prototype

```
void FActiveGameplayCue::PostReplicatedAdd(const struct FActiveGameplayCueContainer & InArray)
```

[Разбор связанной реализации](symbols-0615.md#sym-614276)

<a id="sym-617078"></a>

## FActiveGameplayCue::PostReplicatedChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 125 · function

```
void FActiveGameplayCue::PostReplicatedChange(const struct FActiveGameplayCueContainer & InArray)
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-617079"></a>

## FActiveGameplayCue::GetDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 127 · prototype

```
FString FActiveGameplayCue::GetDebugString()
```

[Разбор связанной реализации](symbols-0615.md#sym-614277)

<a id="sym-617080"></a>

## FActiveGameplayCueContainer::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 133 · prototype

```
FActiveGameplayCueContainer::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-617081"></a>

## FActiveGameplayCueContainer::SetOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 138 · prototype

```
UE_API void FActiveGameplayCueContainer::SetOwner(UAbilitySystemComponent * InOwner)
```

[Разбор связанной реализации](symbols-0615.md#sym-614286)

<a id="sym-617082"></a>

## FActiveGameplayCueContainer::GetOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 139 · prototype

```
UE_API UAbilitySystemComponent * FActiveGameplayCueContainer::GetOwner() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614287)

<a id="sym-617083"></a>

## FActiveGameplayCueContainer::AddCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 144 · prototype

```
UE_API void FActiveGameplayCueContainer::AddCue(const FGameplayTag & Tag,const FPredictionKey & PredictionKey,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614278)

<a id="sym-617084"></a>

## FActiveGameplayCueContainer::RemoveCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 145 · prototype

```
UE_API void FActiveGameplayCueContainer::RemoveCue(const FGameplayTag & Tag)
```

[Разбор связанной реализации](symbols-0615.md#sym-614279)

<a id="sym-617085"></a>

## FActiveGameplayCueContainer::PredictiveRemove

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 148 · prototype

```
UE_API void FActiveGameplayCueContainer::PredictiveRemove(const FGameplayTag & Tag)
```

[Разбор связанной реализации](symbols-0615.md#sym-614281)

Комментарий исходника

```
Marks as predictively removed so that we dont invoke remove event twice due to onrep
```

<a id="sym-617086"></a>

## FActiveGameplayCueContainer::PredictiveAdd

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 150 · prototype

```
UE_API void FActiveGameplayCueContainer::PredictiveAdd(const FGameplayTag & Tag,FPredictionKey & PredictionKey)
```

[Разбор связанной реализации](symbols-0615.md#sym-614282)

<a id="sym-617087"></a>

## FActiveGameplayCueContainer::HasCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 153 · prototype

```
UE_API bool FActiveGameplayCueContainer::HasCue(const FGameplayTag & Tag) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614283)

Комментарий исходника

```
Does explicit check for gameplay cue tag
```

<a id="sym-617088"></a>

## FActiveGameplayCueContainer::ShouldReplicate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 156 · prototype

```
UE_API bool FActiveGameplayCueContainer::ShouldReplicate() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614284)

Комментарий исходника

```
Returns true if the instance should be replicated. If false the property is allowed to be disabled for replication.
```

<a id="sym-617089"></a>

## FActiveGameplayCueContainer::NetDeltaSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 158 · prototype

```
UE_API bool FActiveGameplayCueContainer::NetDeltaSerialize(FNetDeltaSerializeInfo & DeltaParms)
```

[Разбор связанной реализации](symbols-0615.md#sym-614285)

<a id="sym-617090"></a>

## FActiveGameplayCueContainer::RemoveAllCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 161 · prototype

```
UE_API void FActiveGameplayCueContainer::RemoveAllCues()
```

[Разбор связанной реализации](symbols-0615.md#sym-614280)

Комментарий исходника

```
Will broadcast the OnRemove event for all currently active cues
```

<a id="sym-617091"></a>

## FActiveGameplayCueContainer::GetGameStateTime

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 165 · prototype

```
UE_API int32 FActiveGameplayCueContainer::GetGameStateTime(const UWorld * World) const
```

Реализация для этой записи пока не установлена.

<a id="sym-617092"></a>

## FGameplayCueTag::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 189 · prototype

```
FGameplayCueTag::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-617093"></a>

## FGameplayCueTag::IsValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 194 · function

```
bool FGameplayCueTag::IsValid() const
```

Возвращает результат GameplayCueTag.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает GameplayCueTag.IsValid()
```

<a id="sym-617094"></a>

## FMinimalGameplayCueReplicationProxy::FMinimalGameplayCueReplicationProxy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 211 · prototype

```
UE_API FMinimalGameplayCueReplicationProxy::FMinimalGameplayCueReplicationProxy()
```

[Разбор связанной реализации](symbols-0615.md#sym-614288)

<a id="sym-617095"></a>

## FMinimalGameplayCueReplicationProxy::SetOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 214 · prototype

```
UE_API void FMinimalGameplayCueReplicationProxy::SetOwner(UAbilitySystemComponent * ASC)
```

[Разбор связанной реализации](symbols-0615.md#sym-614290)

Комментарий исходника

```
Set Owning ASC. This is what the GC callbacks are called on.
```

<a id="sym-617096"></a>

## FMinimalGameplayCueReplicationProxy::PreReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 217 · prototype

```
UE_API void FMinimalGameplayCueReplicationProxy::PreReplication(const FActiveGameplayCueContainer & SourceContainer)
```

[Разбор связанной реализации](symbols-0615.md#sym-614291)

Комментарий исходника

```
Copies data in from an FActiveGameplayCueContainer (such as the one of the ASC). You must call this manually from PreReplication.
```

<a id="sym-617097"></a>

## FMinimalGameplayCueReplicationProxy::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 220 · prototype

```
UE_API bool FMinimalGameplayCueReplicationProxy::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0615.md#sym-614292)

Комментарий исходника

```
Custom NetSerialization to pack the entire array
```

<a id="sym-617098"></a>

## FMinimalGameplayCueReplicationProxy::RemoveAllCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 223 · prototype

```
UE_API void FMinimalGameplayCueReplicationProxy::RemoveAllCues()
```

[Разбор связанной реализации](symbols-0615.md#sym-614293)

Комментарий исходника

```
Will broadcast the OnRemove event for all currently active cues
```

<a id="sym-617099"></a>

## FMinimalGameplayCueReplicationProxy::SetRequireNonOwningNetConnection

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 226 · function

```
void FMinimalGameplayCueReplicationProxy::SetRequireNonOwningNetConnection(bool b)
```

Выполняет присваивание bRequireNonOwningNetConnection из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 226–226

```
226 Записывает в bRequireNonOwningNetConnection значение b
```

<a id="sym-617100"></a>

## FMinimalGameplayCueReplicationProxy::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 231 · function

```
bool FMinimalGameplayCueReplicationProxy::operator ==(const FMinimalGameplayCueReplicationProxy & Other) const
```

Результат определяет оператор == для левого операнда LastSourceArrayReplicationKey и правого операнда Other.LastSourceArrayReplicationKey.

AST · строки 231–231

```
231 Возвращает LastSourceArrayReplicationKey == Other.LastSourceArrayReplicationKey
```

<a id="sym-617101"></a>

## FMinimalGameplayCueReplicationProxy::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 232 · function

```
bool FMinimalGameplayCueReplicationProxy::operator !=(const FMinimalGameplayCueReplicationProxy & Other) const
```

AST · строки 232–232

```
232 Возвращает !(*this == Other)
```

<a id="sym-617102"></a>

## FMinimalGameplayCueReplicationProxy::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 234 · function

```
bool FMinimalGameplayCueReplicationProxy::operator ==(const FActiveGameplayCueContainer & Other) const
```

Результат определяет оператор == для левого операнда LastSourceArrayReplicationKey и правого операнда Other.ArrayReplicationKey.

AST · строки 234–234

```
234 Возвращает LastSourceArrayReplicationKey == Other.ArrayReplicationKey
```

<a id="sym-617103"></a>

## FMinimalGameplayCueReplicationProxy::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueInterface.h, строка 235 · function

```
bool FMinimalGameplayCueReplicationProxy::operator !=(const FActiveGameplayCueContainer & Other) const
```

AST · строки 235–235

```
235 Возвращает !(*this == Other)
```

<a id="sym-617104"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 27 · prototype

```
DECLARE_DELEGATE_OneParam(FOnGameplayCueNotifySetLoaded,TArray<FSoftObjectPath>)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGameplayCueNotifySetLoaded,TArray<FSoftObjectPath>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-617105"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 28 · prototype

```
DECLARE_DELEGATE_OneParam(FGameplayCueProxyTick,float)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FGameplayCueProxyTick,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-617106"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 29 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FShouldLoadGCNotifyDelegate,const FAssetData &,FName)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FShouldLoadGCNotifyDelegate,const FAssetData &,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-617107"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 47 · prototype

```
ENUM_CLASS_FLAGS(EGameplayCueExecutionOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-617108"></a>

## FGameplayCueObjectLibrary::FGameplayCueObjectLibrary

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 54 · function

```
FGameplayCueObjectLibrary::FGameplayCueObjectLibrary()
```

AST · строки 54–64

```
55 Инициализирует — : ActorObjectLibrary(nullptr) , StaticObjectLibrary(nullptr) , CueSet(nullptr) , AsyncPriority(0) , bShouldSyncScan(false) , bShouldAsyncLoad(false) , bShouldSyncLoad(false) , bHasBeenInitialized(false)
63 Пустое тело функции.
```

<a id="sym-617109"></a>

## FAsyncLoadPendingGameplayCue::FAsyncLoadPendingGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 111 · function

```
FAsyncLoadPendingGameplayCue::FAsyncLoadPendingGameplayCue()
```

AST · строки 111–114

```
111 Инициализирует — : OwningSet(nullptr), GameplayCueTag(), TargetActor(nullptr), EventType(EGameplayCueEvent::Type::OnActive), Parameters()
113 Пустое тело функции.
```

<a id="sym-617110"></a>

## FAsyncLoadPendingGameplayCue::FAsyncLoadPendingGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 116 · function

```
FAsyncLoadPendingGameplayCue::FAsyncLoadPendingGameplayCue(TWeakObjectPtr<UGameplayCueSet> OwningSet,FGameplayTag GameplayCueTag,TWeakObjectPtr<AActor> TargetActor,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

AST · строки 116–119

```
116 Инициализирует — : OwningSet(OwningSet), GameplayCueTag(GameplayCueTag), TargetActor(TargetActor), EventType(EventType), Parameters(Parameters)
118 Пустое тело функции.
```

<a id="sym-617111"></a>

## UGameplayCueManager::InvokeGameplayCueExecuted_FromSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 137 · prototype

```
UE_API void UGameplayCueManager::InvokeGameplayCueExecuted_FromSpec(UAbilitySystemComponent * OwningComponent,const FGameplayEffectSpec & Spec,FPredictionKey PredictionKey)
```

[Разбор связанной реализации](symbols-0615.md#sym-614355)

Комментарий исходника

```
-------------------------------------------------------------
Wrappers to handle replicating executed cues
-------------------------------------------------------------
```

<a id="sym-617112"></a>

## UGameplayCueManager::InvokeGameplayCueExecuted

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 138 · prototype

```
UE_API void UGameplayCueManager::InvokeGameplayCueExecuted(UAbilitySystemComponent * OwningComponent,const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayEffectContextHandle EffectContext)
```

[Разбор связанной реализации](symbols-0615.md#sym-614356)

<a id="sym-617113"></a>

## UGameplayCueManager::InvokeGameplayCueExecuted_WithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 139 · prototype

```
UE_API void UGameplayCueManager::InvokeGameplayCueExecuted_WithParams(UAbilitySystemComponent * OwningComponent,const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayCueParameters GameplayCueParameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614357)

<a id="sym-617114"></a>

## UGameplayCueManager::InvokeGameplayCueAddedAndWhileActive_FromSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 141 · prototype

```
UE_API void UGameplayCueManager::InvokeGameplayCueAddedAndWhileActive_FromSpec(UAbilitySystemComponent * OwningComponent,const FGameplayEffectSpec & Spec,FPredictionKey PredictionKey)
```

[Разбор связанной реализации](symbols-0615.md#sym-614354)

<a id="sym-617115"></a>

## UGameplayCueManager::StartGameplayCueSendContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 144 · prototype

```
UE_API void UGameplayCueManager::StartGameplayCueSendContext()
```

[Разбор связанной реализации](symbols-0615.md#sym-614359)

Комментарий исходника

```
Start or stop a gameplay cue send context. Used by FScopedGameplayCueSendContext above, when all contexts are removed the cues are flushed
```

<a id="sym-617116"></a>

## UGameplayCueManager::EndGameplayCueSendContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 145 · prototype

```
UE_API void UGameplayCueManager::EndGameplayCueSendContext()
```

[Разбор связанной реализации](symbols-0615.md#sym-614360)

<a id="sym-617117"></a>

## UGameplayCueManager::FlushPendingCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 148 · prototype

```
UE_API void UGameplayCueManager::FlushPendingCues()
```

[Разбор связанной реализации](symbols-0615.md#sym-614361)

Комментарий исходника

```
Send out any pending cues
```

<a id="sym-617118"></a>

## UGameplayCueManager::OnCreated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 154 · prototype

```
UE_API void UGameplayCueManager::OnCreated()
```

[Разбор связанной реализации](symbols-0615.md#sym-614295)

Комментарий исходника

```
Called when manager is first created
```

<a id="sym-617119"></a>

## UGameplayCueManager::OnEngineInitComplete

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 157 · prototype

```
UE_API void UGameplayCueManager::OnEngineInitComplete()
```

[Разбор связанной реализации](symbols-0615.md#sym-614296)

Комментарий исходника

```
Called when engine has completely loaded, this is a good time to finalize things
```

<a id="sym-617120"></a>

## UGameplayCueManager::ProcessPendingCueExecute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 160 · prototype

```
UE_API bool UGameplayCueManager::ProcessPendingCueExecute(FGameplayCuePendingExecute & PendingCue)
```

[Разбор связанной реализации](symbols-0615.md#sym-614362)

Комментарий исходника

```
Process a pending cue, return false if the cue should be rejected.
```

<a id="sym-617121"></a>

## UGameplayCueManager::DoesPendingCueExecuteMatch

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 163 · prototype

```
UE_API bool UGameplayCueManager::DoesPendingCueExecuteMatch(FGameplayCuePendingExecute & PendingCue,FGameplayCuePendingExecute & ExistingCue)
```

[Разбор связанной реализации](symbols-0615.md#sym-614363)

Комментарий исходника

```
Returns true if two pending cues match, can be overridden in game
```

<a id="sym-617122"></a>

## UGameplayCueManager::HandleGameplayCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 170 · prototype

```
UE_API void UGameplayCueManager::HandleGameplayCues(AActor * TargetActor,const FGameplayTagContainer & GameplayCueTags,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters,EGameplayCueExecutionOptions Options=EGameplayCueExecutionOptions::Default)
```

[Разбор связанной реализации](symbols-0615.md#sym-614298)

Комментарий исходника

```
Main entry point for handling a gameplaycue event. These functions will call the 3 functions below to handle gameplay cues
```

<a id="sym-617123"></a>

## UGameplayCueManager::HandleGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 171 · prototype

```
UE_API void UGameplayCueManager::HandleGameplayCue(AActor * TargetActor,FGameplayTag GameplayCueTag,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters,EGameplayCueExecutionOptions Options=EGameplayCueExecutionOptions::Default)
```

[Разбор связанной реализации](symbols-0615.md#sym-614299)

<a id="sym-617124"></a>

## UGameplayCueManager::ShouldSuppressGameplayCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 174 · prototype

```
UE_API bool UGameplayCueManager::ShouldSuppressGameplayCues(AActor * TargetActor)
```

[Разбор связанной реализации](symbols-0615.md#sym-614300)

Комментарий исходника

```
1. returns true to ignore gameplay cues
```

<a id="sym-617125"></a>

## UGameplayCueManager::TranslateGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 177 · prototype

```
UE_API void UGameplayCueManager::TranslateGameplayCue(FGameplayTag & Tag,AActor * TargetActor,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614302)

Комментарий исходника

```
2. Allows Tag to be translated in place to a different Tag. See FGameplayCueTranslorManager
```

<a id="sym-617126"></a>

## UGameplayCueManager::RouteGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 180 · prototype

```
UE_API void UGameplayCueManager::RouteGameplayCue(AActor * TargetActor,FGameplayTag GameplayCueTag,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters,EGameplayCueExecutionOptions Options=EGameplayCueExecutionOptions::Default)
```

[Разбор связанной реализации](symbols-0615.md#sym-614301)

Комментарий исходника

```
3. Actually routes the gameplaycue event to the right place.
```

<a id="sym-617127"></a>

## UGameplayCueManager::AddGameplayCue_NonReplicated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 194 · prototype

```
UE_API void UGameplayCueManager::AddGameplayCue_NonReplicated(AActor * Target,const FGameplayTag GameplayCueTag,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614303)

Комментарий исходника

```
Convenience methods for invoking non-replicated gameplay cue events. 

We want to avoid exposing designers the choice of "is this gameplay cue replicated or non-replicated?".
We want to make the decision for them in most cases:
- Abilities will always use replicated GameplayCue events because they are not executed on simulated proxies.
- Animations always use non-replicated GameplayCue events because they are always executed on simulated proxies.

 Sometimes it will be useful to give designers both options: in actor classes where there are many possible use cases.
 Still, we should keep the choice confined to the actor class, and not globally.  E.g., Don't add both choices to the function library
 since they would appear everywhere. Add the choices to the actor class so they only appear there.
```

<a id="sym-617128"></a>

## UGameplayCueManager::RemoveGameplayCue_NonReplicated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 195 · prototype

```
UE_API void UGameplayCueManager::RemoveGameplayCue_NonReplicated(AActor * Target,const FGameplayTag GameplayCueTag,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614304)

<a id="sym-617129"></a>

## UGameplayCueManager::ExecuteGameplayCue_NonReplicated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 196 · prototype

```
UE_API void UGameplayCueManager::ExecuteGameplayCue_NonReplicated(AActor * Target,const FGameplayTag GameplayCueTag,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614305)

<a id="sym-617130"></a>

## UGameplayCueManager::EndGameplayCuesFor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 201 · prototype

```
UE_API void UGameplayCueManager::EndGameplayCuesFor(AActor * TargetActor)
```

[Разбор связанной реализации](symbols-0615.md#sym-614306)

Комментарий исходника

```
Force any instanced GameplayCueNotifies to stop
```

<a id="sym-617131"></a>

## UGameplayCueManager::GetInstancedCueActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 204 · prototype

```
UE_API AGameplayCueNotify_Actor * UGameplayCueManager::GetInstancedCueActor(AActor * TargetActor,UClass * GameplayCueNotifyActorClass,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614314)

Комментарий исходника

```
Returns the cached instance cue. Creates it if it doesn't exist.
```

<a id="sym-617132"></a>

## UGameplayCueManager::NotifyGameplayCueActorFinished

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 207 · prototype

```
UE_API void UGameplayCueManager::NotifyGameplayCueActorFinished(AGameplayCueNotify_Actor * Actor)
```

[Разбор связанной реализации](symbols-0615.md#sym-614316)

Комментарий исходника

```
Notify that this actor is finished and should be destroyed or recycled
```

<a id="sym-617133"></a>

## UGameplayCueManager::NotifyGameplayCueActorEndPlay

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 210 · prototype

```
UE_API void UGameplayCueManager::NotifyGameplayCueActorEndPlay(AGameplayCueNotify_Actor * Actor)
```

[Разбор связанной реализации](symbols-0615.md#sym-614317)

Комментарий исходника

```
Notify to say the actor is about to be destroyed and the GC manager needs to remove references to it. This should not happen in normal play with recycling enabled, but could happen in replays.
```

<a id="sym-617134"></a>

## UGameplayCueManager::ResetPreallocation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 213 · prototype

```
UE_API void UGameplayCueManager::ResetPreallocation(UWorld * World)
```

[Разбор связанной реализации](symbols-0615.md#sym-614365)

Комментарий исходника

```
Resets preallocation for a given world
```

<a id="sym-617135"></a>

## UGameplayCueManager::UpdatePreallocation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 216 · prototype

```
UE_API void UGameplayCueManager::UpdatePreallocation(UWorld * World)
```

[Разбор связанной реализации](symbols-0615.md#sym-614366)

Комментарий исходника

```
Prespawns a single actor for gameplaycue notify actor classes that need prespawning (should be called by outside gamecode, such as gamestate)
```

<a id="sym-617136"></a>

## UGameplayCueManager::OnPostWorldCleanup

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 218 · prototype

```
UE_API void UGameplayCueManager::OnPostWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-0615.md#sym-614368)

<a id="sym-617137"></a>

## UGameplayCueManager::OnPreReplayScrub

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 220 · prototype

```
UE_API void UGameplayCueManager::OnPreReplayScrub(UWorld * World)
```

[Разбор связанной реализации](symbols-0615.md#sym-614370)

<a id="sym-617138"></a>

## UGameplayCueManager::DumpPreallocationStats

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 223 · prototype

```
UE_API void UGameplayCueManager::DumpPreallocationStats(const FPreallocationInfo & PreallocationInfo,bool bWarnOnActiveActors=false)
```

[Разбор связанной реализации](symbols-0615.md#sym-614369)

Комментарий исходника

```
Prints what classes exceeded their preallocation sizes during runtime
```

<a id="sym-617139"></a>

## UGameplayCueManager::GetRuntimeCueSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 241 · prototype

```
UE_API UGameplayCueSet * UGameplayCueManager::GetRuntimeCueSet()
```

[Разбор связанной реализации](symbols-0615.md#sym-614338)

Комментарий исходника

```
Returns the Ryntime cueset, which is the global cueset used in runtime, as opposed to the editor cue set which is used only when running the editor
```

<a id="sym-617140"></a>

## UGameplayCueManager::InitializeRuntimeObjectLibrary

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 244 · prototype

```
UE_API void UGameplayCueManager::InitializeRuntimeObjectLibrary()
```

[Разбор связанной реализации](symbols-0615.md#sym-614322)

Комментарий исходника

```
Called to setup and initialize the runtime library. The passed in paths will be scanned and added to the global gameplay cue set where appropriate
```

<a id="sym-617141"></a>

## UGameplayCueManager::GetGlobalCueSets

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 247 · prototype

```
UE_API TArray<UGameplayCueSet * > UGameplayCueManager::GetGlobalCueSets()
```

[Разбор связанной реализации](symbols-0615.md#sym-614339)

Комментарий исходника

```
Will return the Runtime cue set and the EditorCueSet, if the EditorCueSet is available. This is used mainly for handling asset created/deleted in the editor
```

<a id="sym-617142"></a>

## UGameplayCueManager::InitializeEditorObjectLibrary

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 251 · prototype

```
UE_API void UGameplayCueManager::InitializeEditorObjectLibrary()
```

[Разбор связанной реализации](symbols-0615.md#sym-614323)

Комментарий исходника

```
Called from editor to soft load all gameplay cue notifies for the GameplayCueEditor
```

<a id="sym-617143"></a>

## UGameplayCueManager::RequestPeriodicUpdateOfEditorObjectLibraryWhileWaitingOnAssetRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 254 · prototype

```
UE_API void UGameplayCueManager::RequestPeriodicUpdateOfEditorObjectLibraryWhileWaitingOnAssetRegistry()
```

[Разбор связанной реализации](symbols-0615.md#sym-614324)

Комментарий исходника

```
Calling this will make the GC manager periodically refresh the EditorObjectLibrary until the asset registry is finished scanning
```

<a id="sym-617144"></a>

## UGameplayCueManager::GetEditorObjectLibraryGameplayCueNotifyFilenames

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 257 · prototype

```
UE_API void UGameplayCueManager::GetEditorObjectLibraryGameplayCueNotifyFilenames(TArray<FString> & Filenames) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614326)

Комментарий исходника

```
Get filenames of all GC notifies we know about (loaded or not). Useful for cooking
```

<a id="sym-617145"></a>

## UGameplayCueManager::LoadNotifyForEditorPreview

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 260 · prototype

```
UE_API void UGameplayCueManager::LoadNotifyForEditorPreview(FGameplayTag GameplayCueTag)
```

[Разбор связанной реализации](symbols-0615.md#sym-614327)

Комментарий исходника

```
Looks in the EditorObjectLibrary for a notify for this tag, if it finds it, it loads it and puts it in the RuntimeObjectLibrary so that it can be previewed in the editor
```

<a id="sym-617146"></a>

## UGameplayCueManager::GetEditorCueSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 262 · prototype

```
UE_API UGameplayCueSet * UGameplayCueManager::GetEditorCueSet()
```

[Разбор связанной реализации](symbols-0615.md#sym-614340)

<a id="sym-617147"></a>

## UGameplayCueManager::ShouldSyncScanRuntimeObjectLibraries

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 272 · prototype

```
UE_API bool UGameplayCueManager::ShouldSyncScanRuntimeObjectLibraries() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614318)

<a id="sym-617148"></a>

## UGameplayCueManager::ShouldSyncLoadRuntimeObjectLibraries

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 273 · prototype

```
UE_API bool UGameplayCueManager::ShouldSyncLoadRuntimeObjectLibraries() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614319)

<a id="sym-617149"></a>

## UGameplayCueManager::ShouldAsyncLoadRuntimeObjectLibraries

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 274 · prototype

```
UE_API bool UGameplayCueManager::ShouldAsyncLoadRuntimeObjectLibraries() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614320)

<a id="sym-617150"></a>

## UGameplayCueManager::ShouldDeferScanningRuntimeLibraries

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 275 · prototype

```
UE_API bool UGameplayCueManager::ShouldDeferScanningRuntimeLibraries() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614321)

<a id="sym-617151"></a>

## UGameplayCueManager::RefreshObjectLibraries

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 278 · prototype

```
UE_API void UGameplayCueManager::RefreshObjectLibraries()
```

[Разбор связанной реализации](symbols-0615.md#sym-614331)

Комментарий исходника

```
Refreshes the existing, already initialized, object libraries.
```

<a id="sym-617152"></a>

## UGameplayCueManager::InitObjectLibrary

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 281 · prototype

```
UE_API TSharedPtr<FStreamableHandle> UGameplayCueManager::InitObjectLibrary(FGameplayCueObjectLibrary & Library)
```

[Разбор связанной реализации](symbols-0615.md#sym-614332)

Комментарий исходника

```
Internal function to actually init the FGameplayCueObjectLibrary.  Returns StreamableHandle when asset async loading is requested.
```

<a id="sym-617153"></a>

## UGameplayCueManager::GetAlwaysLoadedGameplayCuePaths

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 283 · prototype

```
UE_API TArray<FString> UGameplayCueManager::GetAlwaysLoadedGameplayCuePaths()
```

[Разбор связанной реализации](symbols-0615.md#sym-614328)

<a id="sym-617154"></a>

## UGameplayCueManager::GetValidGameplayCuePaths

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 286 · function

```
TArray<FString> UGameplayCueManager::GetValidGameplayCuePaths()
```

Возвращает результат GetAlwaysLoadedGameplayCuePaths без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–286

```
286 Возвращает GetAlwaysLoadedGameplayCuePaths()
```

<a id="sym-617155"></a>

## UGameplayCueManager::FindExistingCueOnActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 289 · prototype

```
UE_API AGameplayCueNotify_Actor * UGameplayCueManager::FindExistingCueOnActor(const AActor & TargetActor,const TSubclassOf<AGameplayCueNotify_Actor> & CueClass,const FGameplayCueParameters & Parameters) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614313)

Комментарий исходника

```
Given a TargetActor and a CueClass, find an existing instance of the CueNotify Actor that we can reuse
```

<a id="sym-617156"></a>

## UGameplayCueManager::FindRecycledCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 292 · prototype

```
UE_API AGameplayCueNotify_Actor * UGameplayCueManager::FindRecycledCue(const TSubclassOf<AGameplayCueNotify_Actor> & CueClass,const UWorld & FindInWorld)
```

[Разбор связанной реализации](symbols-0615.md#sym-614315)

Комментарий исходника

```
Given a CueClass, find an already spawned (but currently unused) recycled instance that exists in FindInWorld so that we may reuse it. Note: This function also compacts the recycled instances, removing stale ones.
```

<a id="sym-617157"></a>

## UGameplayCueManager::ShouldLoadGameplayCueAssetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 307 · function

```
bool UGameplayCueManager::ShouldLoadGameplayCueAssetData(const FAssetData & Data) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 307–307

```
307 Возвращает true
```

<a id="sym-617158"></a>

## UGameplayCueManager::AddGameplayCueNotifyPath

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 316 · prototype

```
UE_API void UGameplayCueManager::AddGameplayCueNotifyPath(const FString & InPath,const bool bShouldRescanCueAssets=true)
```

[Разбор связанной реализации](symbols-0615.md#sym-614329)

Комментарий исходника

```
Add a path to the GameplayCueNotifyPaths array.
Re-initalizes RuntimeObjectLibrary based on the new paths

@param InPath					The path to the directory that should be added to the scan
@param bShouldRescanCueAssets		If true then the runtime object library will be rebuilt.
```

<a id="sym-617159"></a>

## UGameplayCueManager::RemoveGameplayCueNotifyPath

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 326 · prototype

```
UE_API int32 UGameplayCueManager::RemoveGameplayCueNotifyPath(const FString & InPath,const bool bShouldRescanCueAssets=true)
```

[Разбор связанной реализации](symbols-0615.md#sym-614330)

Комментарий исходника

```
Remove the given gameplay cue notify path from the GameplayCueNotifyPaths array.
Re-initalizes RuntimeObjectLibrary based on the new paths

@param InPath					The path to the directory that should be removed from the scan
@param bShouldRescanCueAssets		If true then the runtime object library will be rebuilt.
@return Number of paths removed.
```

<a id="sym-617160"></a>

## UGameplayCueManager::FinishLoadingGameplayCueNotifies

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 328 · prototype

```
UE_API int32 UGameplayCueManager::FinishLoadingGameplayCueNotifies()
```

[Разбор связанной реализации](symbols-0615.md#sym-614337)

<a id="sym-617161"></a>

## UGameplayCueManager::PrintGameplayCueNotifyMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 332 · prototype

```
UE_API void UGameplayCueManager::PrintGameplayCueNotifyMap()
```

[Разбор связанной реализации](symbols-0615.md#sym-614347)

<a id="sym-617162"></a>

## UGameplayCueManager::PrintLoadedGameplayCueNotifyClasses

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 334 · prototype

```
UE_API void UGameplayCueManager::PrintLoadedGameplayCueNotifyClasses()
```

[Разбор связанной реализации](symbols-0615.md#sym-614348)

<a id="sym-617163"></a>

## UGameplayCueManager::GetWorld

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 336 · prototype

```
UE_API class UWorld * UGameplayCueManager::GetWorld() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614345)

<a id="sym-617164"></a>

## UGameplayCueManager::GetCachedWorldForGameplayCueNotifies

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 338 · prototype

```
UE_API UWorld * UGameplayCueManager::GetCachedWorldForGameplayCueNotifies()
```

[Разбор связанной реализации](symbols-0615.md#sym-614346)

<a id="sym-617165"></a>

## UGameplayCueManager::DECLARE_EVENT_FiveParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 340 · prototype

```
UGameplayCueManager::DECLARE_EVENT_FiveParams(UGameplayCueManager,FOnRouteGameplayCue,AActor *,FGameplayTag,EGameplayCueEvent::Type,const FGameplayCueParameters &,EGameplayCueExecutionOptions)
```

Явное объявление · строки 340–340

```
Объявляет событие. Аргументы объявления — (UGameplayCueManager,FOnRouteGameplayCue,AActor *,FGameplayTag,EGameplayCueEvent::Type,const FGameplayCueParameters &,EGameplayCueExecutionOptions). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:87  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-617166"></a>

## UGameplayCueManager::OnGameplayCueRouted

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 341 · function

```
FOnRouteGameplayCue & UGameplayCueManager::OnGameplayCueRouted()
```

Границы Ctags · строки 341–341

```
341 Возвращает OnRouteGameplayCue
```

<a id="sym-617167"></a>

## UGameplayCueManager::HandleAssetAdded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 346 · prototype

```
UE_API void UGameplayCueManager::HandleAssetAdded(UObject * Object)
```

[Разбор связанной реализации](symbols-0615.md#sym-614341)

Комментарий исходника

```
Handles updating an object library when a new asset is created
```

<a id="sym-617168"></a>

## UGameplayCueManager::HandleAssetDeleted

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 349 · prototype

```
UE_API void UGameplayCueManager::HandleAssetDeleted(UObject * Object)
```

[Разбор связанной реализации](symbols-0615.md#sym-614342)

Комментарий исходника

```
Handles cleaning up an object library if it matches the passed in object
```

<a id="sym-617169"></a>

## UGameplayCueManager::HandleAssetRenamed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 352 · prototype

```
UE_API void UGameplayCueManager::HandleAssetRenamed(const FAssetData & Data,const FString & String)
```

[Разбор связанной реализации](symbols-0615.md#sym-614343)

Комментарий исходника

```
Warns if we move a GameplayCue notify out of the valid search paths
```

<a id="sym-617170"></a>

## UGameplayCueManager::VerifyNotifyAssetIsInValidPath

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 354 · prototype

```
UE_API bool UGameplayCueManager::VerifyNotifyAssetIsInValidPath(FString Path)
```

[Разбор связанной реализации](symbols-0615.md#sym-614344)

<a id="sym-617171"></a>

## UGameplayCueManager::IsGameplayCueRecylingEnabled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 366 · prototype

```
UE_API bool UGameplayCueManager::IsGameplayCueRecylingEnabled()
```

[Разбор связанной реализации](symbols-0615.md#sym-614307)

<a id="sym-617172"></a>

## UGameplayCueManager::ShouldAsyncLoadObjectLibrariesAtStart

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 368 · function

```
bool UGameplayCueManager::ShouldAsyncLoadObjectLibrariesAtStart() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 368–368

```
368 Возвращает true
```

<a id="sym-617173"></a>

## UGameplayCueManager::GetDebugInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 377 · prototype

```
UE_API FGameplayCueDebugInfo * UGameplayCueManager::GetDebugInfo(int32 Handle,bool Reset=false)
```

[Разбор связанной реализации](symbols-0615.md#sym-614371)

<a id="sym-617174"></a>

## UGameplayCueManager::ShouldSyncLoadMissingGameplayCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 381 · prototype

```
UE_API bool UGameplayCueManager::ShouldSyncLoadMissingGameplayCues() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614308)

Комментарий исходника

```
If true, this will synchronously load missing gameplay cues
```

<a id="sym-617175"></a>

## UGameplayCueManager::ShouldAsyncLoadMissingGameplayCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 384 · prototype

```
UE_API bool UGameplayCueManager::ShouldAsyncLoadMissingGameplayCues() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614309)

Комментарий исходника

```
If true, this will asynchronously load missing gameplay cues, and execute cue when the load finishes
```

<a id="sym-617176"></a>

## UGameplayCueManager::IsAsyncLoadingGameplayCueNotifyClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 387 · prototype

```
UE_API bool UGameplayCueManager::IsAsyncLoadingGameplayCueNotifyClass(const FSoftObjectPath & CueNotifyClass) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614310)

Комментарий исходника

```
Whether a GameplayCueNotify class is currently loading (async load requested by this and streaming callback not received yet).
```

<a id="sym-617177"></a>

## UGameplayCueManager::HandleMissingGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 390 · prototype

```
UE_API bool UGameplayCueManager::HandleMissingGameplayCue(UGameplayCueSet * OwningSet,struct FGameplayCueNotifyData & CueData,AActor * TargetActor,EGameplayCueEvent::Type EventType,FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614311)

Комментарий исходника

```
Handles what to do if a missing cue is requested. If return true, this was loaded and execution should continue
```

<a id="sym-617178"></a>

## UGameplayCueManager::ReloadObjectLibrary

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 396 · prototype

```
UE_API void UGameplayCueManager::ReloadObjectLibrary(UWorld * World,const UWorld::InitializationValues IVS)
```

[Разбор связанной реализации](symbols-0615.md#sym-614325)

Комментарий исходника

```
This handles the case where GameplayCueNotifications have changed between sessions, which is possible in editor.
```

<a id="sym-617179"></a>

## UGameplayCueManager::BuildCuesToAddToGlobalSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 399 · prototype

```
UE_API void UGameplayCueManager::BuildCuesToAddToGlobalSet(TConstArrayView<FAssetData> AssetDataList,FName TagPropertyName,TArray<struct FGameplayCueReferencePair> & OutCuesToAdd,TArray<FSoftObjectPath> & OutAssetsToLoad,FShouldLoadGCNotifyDelegate=FShouldLoadGCNotifyDelegate ())
```

[Разбор связанной реализации](symbols-0615.md#sym-614334)

<a id="sym-617180"></a>

## UGameplayCueManager::CheckForTooManyRPCs

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 402 · prototype

```
UE_API void UGameplayCueManager::CheckForTooManyRPCs(FName FuncName,const FGameplayCuePendingExecute & PendingCue,const FString & CueID,const FGameplayEffectContext * EffectContext)
```

[Разбор связанной реализации](symbols-0615.md#sym-614335)

Комментарий исходника

```
The cue manager has a tendency to produce a lot of RPCs. This logs out when we are attempting to fire more RPCs than will actually go off
```

<a id="sym-617181"></a>

## UGameplayCueManager::OnGameplayCueNotifyAsyncLoadComplete

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 404 · prototype

```
UE_API void UGameplayCueManager::OnGameplayCueNotifyAsyncLoadComplete(TArray<FSoftObjectPath> StringRef)
```

[Разбор связанной реализации](symbols-0615.md#sym-614336)

<a id="sym-617182"></a>

## UGameplayCueManager::OnMissingCueAsyncLoadComplete

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 406 · prototype

```
UE_API void UGameplayCueManager::OnMissingCueAsyncLoadComplete(FSoftObjectPath LoadedNotifyClass)
```

[Разбор связанной реализации](symbols-0615.md#sym-614312)

<a id="sym-617183"></a>

## UGameplayCueManager::CheckForPreallocation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 408 · prototype

```
UE_API void UGameplayCueManager::CheckForPreallocation(UClass * GCClass)
```

[Разбор связанной реализации](symbols-0615.md#sym-614364)

<a id="sym-617184"></a>

## UGameplayCueManager::GetPreallocationInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 429 · prototype

```
UE_API FPreallocationInfo & UGameplayCueManager::GetPreallocationInfo(const UWorld * World)
```

[Разбор связанной реализации](symbols-0615.md#sym-614367)

<a id="sym-617185"></a>

## UGameplayCueManager::AddPendingCueExecuteInternal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueManager.h, строка 441 · prototype

```
UE_API void UGameplayCueManager::AddPendingCueExecuteInternal(FGameplayCuePendingExecute & PendingCue)
```

[Разбор связанной реализации](symbols-0615.md#sym-614358)

<a id="sym-617186"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 36 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGameplayCueNotify,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-617187"></a>

## FGameplayCueNotify_SpawnCondition::FGameplayCueNotify_SpawnCondition

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 123 · prototype

```
FGameplayCueNotify_SpawnCondition::FGameplayCueNotify_SpawnCondition()
```

[Разбор связанной реализации](symbols-0615.md#sym-614379)

<a id="sym-617188"></a>

## FGameplayCueNotify_SpawnCondition::ShouldSpawn

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 125 · prototype

```
bool FGameplayCueNotify_SpawnCondition::ShouldSpawn(const FGameplayCueNotify_SpawnContext & SpawnContext) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614380)

<a id="sym-617189"></a>

## FGameplayCueNotify_PlacementInfo::FGameplayCueNotify_PlacementInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 179 · prototype

```
FGameplayCueNotify_PlacementInfo::FGameplayCueNotify_PlacementInfo()
```

[Разбор связанной реализации](symbols-0615.md#sym-614381)

<a id="sym-617190"></a>

## FGameplayCueNotify_PlacementInfo::FindSpawnTransform

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 181 · prototype

```
bool FGameplayCueNotify_PlacementInfo::FindSpawnTransform(const FGameplayCueNotify_SpawnContext & SpawnContext,FTransform & OutTransform) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614382)

<a id="sym-617191"></a>

## FGameplayCueNotify_PlacementInfo::SetComponentTransform

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 183 · prototype

```
void FGameplayCueNotify_PlacementInfo::SetComponentTransform(USceneComponent * Component,const FTransform & Transform) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614383)

<a id="sym-617192"></a>

## FGameplayCueNotify_PlacementInfo::TryComponentAttachment

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 184 · prototype

```
void FGameplayCueNotify_PlacementInfo::TryComponentAttachment(USceneComponent * Component,USceneComponent * AttachComponent) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614384)

<a id="sym-617193"></a>

## FGameplayCueNotify_SpawnContext::FGameplayCueNotify_SpawnContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 227 · prototype

```
FGameplayCueNotify_SpawnContext::FGameplayCueNotify_SpawnContext(UWorld * InWorld,AActor * InTargetActor,const FGameplayCueParameters & InCueParameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614385)

<a id="sym-617194"></a>

## FGameplayCueNotify_SpawnContext::SetDefaultSpawnCondition

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 229 · function

```
void FGameplayCueNotify_SpawnContext::SetDefaultSpawnCondition(const FGameplayCueNotify_SpawnCondition * InSpawnCondition)
```

Выполняет присваивание DefaultSpawnCondition из InSpawnCondition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–229

```
229 Записывает в DefaultSpawnCondition значение InSpawnCondition
```

<a id="sym-617195"></a>

## FGameplayCueNotify_SpawnContext::SetDefaultPlacementInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 230 · function

```
void FGameplayCueNotify_SpawnContext::SetDefaultPlacementInfo(const FGameplayCueNotify_PlacementInfo * InPlacementInfo)
```

Выполняет присваивание DefaultPlacementInfo из InPlacementInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 230–230

```
230 Записывает в DefaultPlacementInfo значение InPlacementInfo
```

<a id="sym-617196"></a>

## FGameplayCueNotify_SpawnContext::GetPlacementInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 232 · function

```
const FGameplayCueNotify_PlacementInfo & FGameplayCueNotify_SpawnContext::GetPlacementInfo(bool bUseOverride,const FGameplayCueNotify_PlacementInfo & PlacementInfoOverride) const
```

Границы Ctags · строки 232–235

```
234 Возвращает (!bUseOverride && DefaultPlacementInfo) ? *DefaultPlacementInfo : PlacementInfoOverride
```

<a id="sym-617197"></a>

## FGameplayCueNotify_SpawnContext::GetSpawnCondition

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 237 · function

```
const FGameplayCueNotify_SpawnCondition & FGameplayCueNotify_SpawnContext::GetSpawnCondition(bool bUseOverride,const FGameplayCueNotify_SpawnCondition & SpawnConditionOverride) const
```

Границы Ctags · строки 237–240

```
239 Возвращает (!bUseOverride && DefaultSpawnCondition) ? *DefaultSpawnCondition : SpawnConditionOverride
```

<a id="sym-617198"></a>

## FGameplayCueNotify_SpawnContext::FindLocalPlayerController

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 242 · prototype

```
APlayerController * FGameplayCueNotify_SpawnContext::FindLocalPlayerController(EGameplayCueNotify_LocallyControlledSource Source) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614387)

<a id="sym-617199"></a>

## FGameplayCueNotify_SpawnContext::InitializeContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 246 · prototype

```
void FGameplayCueNotify_SpawnContext::InitializeContext()
```

[Разбор связанной реализации](symbols-0615.md#sym-614386)

<a id="sym-617200"></a>

## FGameplayCueNotify_SpawnResult::FGameplayCueNotify_SpawnResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 274 · prototype

```
FGameplayCueNotify_SpawnResult::FGameplayCueNotify_SpawnResult()
```

[Разбор связанной реализации](symbols-0615.md#sym-614388)

<a id="sym-617201"></a>

## FGameplayCueNotify_SpawnResult::Reset

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 276 · prototype

```
void FGameplayCueNotify_SpawnResult::Reset()
```

[Разбор связанной реализации](symbols-0615.md#sym-614389)

<a id="sym-617202"></a>

## FGameplayCueNotify_ParticleInfo::FGameplayCueNotify_ParticleInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 318 · prototype

```
FGameplayCueNotify_ParticleInfo::FGameplayCueNotify_ParticleInfo()
```

[Разбор связанной реализации](symbols-0615.md#sym-614390)

<a id="sym-617203"></a>

## FGameplayCueNotify_ParticleInfo::PlayParticleEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 320 · prototype

```
bool FGameplayCueNotify_ParticleInfo::PlayParticleEffect(const FGameplayCueNotify_SpawnContext & SpawnContext,FGameplayCueNotify_SpawnResult & OutSpawnResult) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614391)

<a id="sym-617204"></a>

## FGameplayCueNotify_ParticleInfo::ValidateBurstAssets

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 323 · prototype

```
void FGameplayCueNotify_ParticleInfo::ValidateBurstAssets(const UObject * ContainingAsset,const FString & Context,class FDataValidationContext & ValidationContext) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614392)

<a id="sym-617205"></a>

## FGameplayCueNotify_SoundParameterInterfaceInfo::FGameplayCueNotify_SoundParameterInterfaceInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 362 · prototype

```
FGameplayCueNotify_SoundParameterInterfaceInfo::FGameplayCueNotify_SoundParameterInterfaceInfo()
```

[Разбор связанной реализации](symbols-0615.md#sym-614393)

<a id="sym-617206"></a>

## FGameplayCueNotify_SoundInfo::FGameplayCueNotify_SoundInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 379 · prototype

```
FGameplayCueNotify_SoundInfo::FGameplayCueNotify_SoundInfo()
```

[Разбор связанной реализации](symbols-0615.md#sym-614394)

<a id="sym-617207"></a>

## FGameplayCueNotify_SoundInfo::PlaySound

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 381 · prototype

```
bool FGameplayCueNotify_SoundInfo::PlaySound(const FGameplayCueNotify_SpawnContext & SpawnContext,FGameplayCueNotify_SpawnResult & OutSpawnResult) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614395)

<a id="sym-617208"></a>

## FGameplayCueNotify_SoundInfo::ValidateBurstAssets

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 384 · prototype

```
void FGameplayCueNotify_SoundInfo::ValidateBurstAssets(const UObject * ContainingAsset,const FString & Context,class FDataValidationContext & ValidationContext) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614396)

<a id="sym-617209"></a>

## FGameplayCueNotify_CameraShakeInfo::FGameplayCueNotify_CameraShakeInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 440 · prototype

```
FGameplayCueNotify_CameraShakeInfo::FGameplayCueNotify_CameraShakeInfo()
```

[Разбор связанной реализации](symbols-0615.md#sym-614397)

<a id="sym-617210"></a>

## FGameplayCueNotify_CameraShakeInfo::PlayCameraShake

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 442 · prototype

```
bool FGameplayCueNotify_CameraShakeInfo::PlayCameraShake(const FGameplayCueNotify_SpawnContext & SpawnContext,FGameplayCueNotify_SpawnResult & OutSpawnResult) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614398)

<a id="sym-617211"></a>

## FGameplayCueNotify_CameraShakeInfo::ValidateBurstAssets

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 445 · prototype

```
void FGameplayCueNotify_CameraShakeInfo::ValidateBurstAssets(const UObject * ContainingAsset,const FString & Context,class FDataValidationContext & ValidationContext) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614399)

<a id="sym-617212"></a>

## FGameplayCueNotify_CameraLensEffectInfo::FGameplayCueNotify_CameraLensEffectInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 503 · prototype

```
FGameplayCueNotify_CameraLensEffectInfo::FGameplayCueNotify_CameraLensEffectInfo()
```

[Разбор связанной реализации](symbols-0615.md#sym-614400)

<a id="sym-617213"></a>

## FGameplayCueNotify_CameraLensEffectInfo::PlayCameraLensEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 505 · prototype

```
bool FGameplayCueNotify_CameraLensEffectInfo::PlayCameraLensEffect(const FGameplayCueNotify_SpawnContext & SpawnContext,FGameplayCueNotify_SpawnResult & OutSpawnResult) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614401)

<a id="sym-617214"></a>

## FGameplayCueNotify_CameraLensEffectInfo::ValidateBurstAssets

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 508 · prototype

```
void FGameplayCueNotify_CameraLensEffectInfo::ValidateBurstAssets(const UObject * ContainingAsset,const FString & Context,class FDataValidationContext & ValidationContext) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614402)

<a id="sym-617215"></a>

## FGameplayCueNotify_ForceFeedbackInfo::FGameplayCueNotify_ForceFeedbackInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 554 · prototype

```
FGameplayCueNotify_ForceFeedbackInfo::FGameplayCueNotify_ForceFeedbackInfo()
```

[Разбор связанной реализации](symbols-0615.md#sym-614403)

<a id="sym-617216"></a>

## FGameplayCueNotify_ForceFeedbackInfo::PlayForceFeedback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 556 · prototype

```
bool FGameplayCueNotify_ForceFeedbackInfo::PlayForceFeedback(const FGameplayCueNotify_SpawnContext & SpawnContext,FGameplayCueNotify_SpawnResult & OutSpawnResult) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614404)

<a id="sym-617217"></a>

## FGameplayCueNotify_ForceFeedbackInfo::ValidateBurstAssets

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 559 · prototype

```
void FGameplayCueNotify_ForceFeedbackInfo::ValidateBurstAssets(const UObject * ContainingAsset,const FString & Context,class FDataValidationContext & ValidationContext) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614407)

<a id="sym-617218"></a>

## FGameplayCueNotify_InputDevicePropertyInfo::FGameplayCueNotify_InputDevicePropertyInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 614 · prototype

```
FGameplayCueNotify_InputDevicePropertyInfo::FGameplayCueNotify_InputDevicePropertyInfo()
```

Явное объявление · строки 614–614

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-617219"></a>

## FGameplayCueNotify_InputDevicePropertyInfo::SetDeviceProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 617 · prototype

```
bool FGameplayCueNotify_InputDevicePropertyInfo::SetDeviceProperties(const FGameplayCueNotify_SpawnContext & SpawnContext,FGameplayCueNotify_SpawnResult & OutSpawnResult) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614405)

Комментарий исходника

```
Set the device properties on specified on this struct on the Input Device Subsystem.
```

<a id="sym-617220"></a>

## FGameplayCueNotify_InputDevicePropertyInfo::ValidateBurstAssets

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 621 · prototype

```
void FGameplayCueNotify_InputDevicePropertyInfo::ValidateBurstAssets(const UObject * ContainingAsset,const FString & Context,class FDataValidationContext & ValidationContext) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614406)

Комментарий исходника

```
Validate that the device properties in this effect are usable
```

<a id="sym-617221"></a>

## FGameplayCueNotify_DecalInfo::FGameplayCueNotify_DecalInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 638 · prototype

```
FGameplayCueNotify_DecalInfo::FGameplayCueNotify_DecalInfo()
```

[Разбор связанной реализации](symbols-0615.md#sym-614408)

<a id="sym-617222"></a>

## FGameplayCueNotify_DecalInfo::SpawnDecal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 640 · prototype

```
bool FGameplayCueNotify_DecalInfo::SpawnDecal(const FGameplayCueNotify_SpawnContext & SpawnContext,FGameplayCueNotify_SpawnResult & OutSpawnResult) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614409)

<a id="sym-617223"></a>

## FGameplayCueNotify_BurstEffects::FGameplayCueNotify_BurstEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 691 · prototype

```
FGameplayCueNotify_BurstEffects::FGameplayCueNotify_BurstEffects()
```

[Разбор связанной реализации](symbols-0615.md#sym-614410)

<a id="sym-617224"></a>

## FGameplayCueNotify_BurstEffects::ExecuteEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 693 · prototype

```
void FGameplayCueNotify_BurstEffects::ExecuteEffects(const FGameplayCueNotify_SpawnContext & SpawnContext,FGameplayCueNotify_SpawnResult & OutSpawnResult) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614411)

<a id="sym-617225"></a>

## FGameplayCueNotify_BurstEffects::ValidateAssociatedAssets

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 695 · prototype

```
void FGameplayCueNotify_BurstEffects::ValidateAssociatedAssets(const UObject * ContainingAsset,const FString & Context,class FDataValidationContext & ValidationContext) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614412)

<a id="sym-617226"></a>

## FGameplayCueNotify_LoopingEffects::FGameplayCueNotify_LoopingEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 739 · prototype

```
FGameplayCueNotify_LoopingEffects::FGameplayCueNotify_LoopingEffects()
```

[Разбор связанной реализации](symbols-0615.md#sym-614413)

<a id="sym-617227"></a>

## FGameplayCueNotify_LoopingEffects::StartEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 741 · prototype

```
void FGameplayCueNotify_LoopingEffects::StartEffects(const FGameplayCueNotify_SpawnContext & SpawnContext,FGameplayCueNotify_SpawnResult & OutSpawnResult) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614414)

<a id="sym-617228"></a>

## FGameplayCueNotify_LoopingEffects::StopEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 743 · prototype

```
void FGameplayCueNotify_LoopingEffects::StopEffects(FGameplayCueNotify_SpawnResult & SpawnResult) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614415)

<a id="sym-617229"></a>

## FGameplayCueNotify_LoopingEffects::ValidateAssociatedAssets

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotifyTypes.h, строка 745 · prototype

```
void FGameplayCueNotify_LoopingEffects::ValidateAssociatedAssets(const UObject * ContainingAsset,const FString & Context,class FDataValidationContext & ValidationContext) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614416)

<a id="sym-617230"></a>

## AGameplayCueNotify_Actor::HandlesEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 25 · prototype

```
UE_API bool AGameplayCueNotify_Actor::HandlesEvent(EGameplayCueEvent::Type EventType) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614431)

Комментарий исходника

```
Does this GameplayCueNotify handle this type of GameplayCueEvent?
```

<a id="sym-617231"></a>

## AGameplayCueNotify_Actor::OnOwnerDestroyed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 28 · prototype

```
UE_API void AGameplayCueNotify_Actor::OnOwnerDestroyed(AActor * DestroyedActor)
```

[Разбор связанной реализации](symbols-0615.md#sym-614434)

<a id="sym-617232"></a>

## AGameplayCueNotify_Actor::EndPlay

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 30 · prototype

```
UE_API void AGameplayCueNotify_Actor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0615.md#sym-614418)

<a id="sym-617233"></a>

## AGameplayCueNotify_Actor::BeginPlay

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 33 · prototype

```
UE_API void AGameplayCueNotify_Actor::BeginPlay()
```

[Разбор связанной реализации](symbols-0615.md#sym-614426)

<a id="sym-617234"></a>

## AGameplayCueNotify_Actor::K2_DestroyActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 35 · prototype

```
UE_API void AGameplayCueNotify_Actor::K2_DestroyActor()
```

[Разбор связанной реализации](symbols-0615.md#sym-614419)

<a id="sym-617235"></a>

## AGameplayCueNotify_Actor::Destroyed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 36 · prototype

```
UE_API void AGameplayCueNotify_Actor::Destroyed()
```

[Разбор связанной реализации](symbols-0615.md#sym-614420)

<a id="sym-617236"></a>

## AGameplayCueNotify_Actor::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 39 · prototype

```
UE_API EDataValidationResult AGameplayCueNotify_Actor::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614421)

<a id="sym-617237"></a>

## AGameplayCueNotify_Actor::SetOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 43 · prototype

```
UE_API void AGameplayCueNotify_Actor::SetOwner(AActor * NewOwner)
```

[Разбор связанной реализации](symbols-0615.md#sym-614427)

<a id="sym-617238"></a>

## AGameplayCueNotify_Actor::PostInitProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 45 · prototype

```
UE_API void AGameplayCueNotify_Actor::PostInitProperties()
```

[Разбор связанной реализации](symbols-0615.md#sym-614430)

<a id="sym-617239"></a>

## AGameplayCueNotify_Actor::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 47 · prototype

```
UE_API void AGameplayCueNotify_Actor::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0615.md#sym-614425)

<a id="sym-617240"></a>

## AGameplayCueNotify_Actor::HandleGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 49 · prototype

```
UE_API void AGameplayCueNotify_Actor::HandleGameplayCue(AActor * MyTarget,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614433)

<a id="sym-617241"></a>

## AGameplayCueNotify_Actor::GameplayCueFinishedCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 52 · prototype

```
UE_API void AGameplayCueNotify_Actor::GameplayCueFinishedCallback()
```

[Разбор связанной реализации](symbols-0615.md#sym-614439)

Комментарий исходника

```
Called when the GC is finished. It may be about to go back to the recyle pool, or it may be about to be destroyed.
```

<a id="sym-617242"></a>

## AGameplayCueNotify_Actor::GameplayCuePendingRemove

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 54 · prototype

```
UE_API bool AGameplayCueNotify_Actor::GameplayCuePendingRemove()
```

[Разбор связанной реализации](symbols-0615.md#sym-614440)

<a id="sym-617243"></a>

## AGameplayCueNotify_Actor::Recycle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 57 · prototype

```
UE_API bool AGameplayCueNotify_Actor::Recycle()
```

[Разбор связанной реализации](symbols-0615.md#sym-614441)

Комментарий исходника

```
Called when returning to the recycled pool. Reset all state so that it can be reused. Return false if this class cannot be recycled.
```

<a id="sym-617244"></a>

## AGameplayCueNotify_Actor::ReuseAfterRecycle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 60 · prototype

```
UE_API void AGameplayCueNotify_Actor::ReuseAfterRecycle()
```

[Разбор связанной реализации](symbols-0615.md#sym-614442)

Комментарий исходника

```
Called when we are about to reuse the GC. Should undo anything done in Recycle like hiding the actor
```

<a id="sym-617245"></a>

## AGameplayCueNotify_Actor::K2_EndGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 64 · prototype

```
UE_API void AGameplayCueNotify_Actor::K2_EndGameplayCue()
```

[Разбор связанной реализации](symbols-0615.md#sym-614432)

Комментарий исходника

```
Ends the gameplay cue: either destroying it or recycling it. You must call this manually only if you do not use bAutoDestroyOnRemove/AutoDestroyDelay
```

<a id="sym-617246"></a>

## AGameplayCueNotify_Actor::PostEditChangeProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 67 · prototype

```
UE_API void AGameplayCueNotify_Actor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0615.md#sym-614423)

<a id="sym-617247"></a>

## AGameplayCueNotify_Actor::K2_HandleGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 88 · prototype

```
UE_API void AGameplayCueNotify_Actor::K2_HandleGameplayCue(AActor * MyTarget,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

Явное объявление · строки 88–88

```
88 Объявляет событие AGameplayCueNotify_Actor::K2_HandleGameplayCue для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-617248"></a>

## AGameplayCueNotify_Actor::OnExecute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 92 · prototype

```
UE_API bool AGameplayCueNotify_Actor::OnExecute(AActor * MyTarget,const FGameplayCueParameters & Parameters)
```

Явное объявление · строки 92–92

```
92 Событие AGameplayCueNotify_Actor::OnExecute допускает переопределение в Blueprint. Нативная точка реализации — OnExecute_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0615.md#sym-614435)

<a id="sym-617249"></a>

## AGameplayCueNotify_Actor::OnActive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 96 · prototype

```
UE_API bool AGameplayCueNotify_Actor::OnActive(AActor * MyTarget,const FGameplayCueParameters & Parameters)
```

Явное объявление · строки 96–96

```
96 Событие AGameplayCueNotify_Actor::OnActive допускает переопределение в Blueprint. Нативная точка реализации — OnActive_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0615.md#sym-614436)

<a id="sym-617250"></a>

## AGameplayCueNotify_Actor::WhileActive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 100 · prototype

```
UE_API bool AGameplayCueNotify_Actor::WhileActive(AActor * MyTarget,const FGameplayCueParameters & Parameters)
```

Явное объявление · строки 100–100

```
100 Событие AGameplayCueNotify_Actor::WhileActive допускает переопределение в Blueprint. Нативная точка реализации — WhileActive_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0615.md#sym-614437)

<a id="sym-617251"></a>

## AGameplayCueNotify_Actor::OnRemove

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 104 · prototype

```
UE_API bool AGameplayCueNotify_Actor::OnRemove(AActor * MyTarget,const FGameplayCueParameters & Parameters)
```

Явное объявление · строки 104–104

```
104 Событие AGameplayCueNotify_Actor::OnRemove допускает переопределение в Blueprint. Нативная точка реализации — OnRemove_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0615.md#sym-614438)

<a id="sym-617252"></a>

## AGameplayCueNotify_Actor::ClearOwnerDestroyedDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 166 · prototype

```
UE_API void AGameplayCueNotify_Actor::ClearOwnerDestroyedDelegate()
```

[Разбор связанной реализации](symbols-0615.md#sym-614429)

<a id="sym-617253"></a>

## AGameplayCueNotify_Actor::DeriveGameplayCueTagFromAssetName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 173 · prototype

```
UE_API void AGameplayCueNotify_Actor::DeriveGameplayCueTagFromAssetName()
```

[Разбор связанной реализации](symbols-0615.md#sym-614424)

<a id="sym-617254"></a>

## AGameplayCueNotify_Actor::AttachToOwnerIfNecessary

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Actor.h, строка 175 · prototype

```
void AGameplayCueNotify_Actor::AttachToOwnerIfNecessary()
```

[Разбор связанной реализации](symbols-0615.md#sym-614428)

<a id="sym-617255"></a>

## UGameplayCueNotify_Burst::UGameplayCueNotify_Burst

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Burst.h, строка 26 · prototype

```
UE_API UGameplayCueNotify_Burst::UGameplayCueNotify_Burst()
```

[Разбор связанной реализации](symbols-0615.md#sym-614443)

<a id="sym-617256"></a>

## UGameplayCueNotify_Burst::OnExecute_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Burst.h, строка 30 · prototype

```
UE_API bool UGameplayCueNotify_Burst::OnExecute_Implementation(AActor * Target,const FGameplayCueParameters & Parameters) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614444)

<a id="sym-617257"></a>

## UGameplayCueNotify_Burst::OnBurst

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Burst.h, строка 33 · prototype

```
UE_API void UGameplayCueNotify_Burst::OnBurst(AActor * Target,const FGameplayCueParameters & Parameters,const FGameplayCueNotify_SpawnResult & SpawnResults) const
```

Явное объявление · строки 33–33

```
33 Объявляет событие UGameplayCueNotify_Burst::OnBurst для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-617258"></a>

## UGameplayCueNotify_Burst::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Burst.h, строка 36 · prototype

```
UE_API EDataValidationResult UGameplayCueNotify_Burst::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614445)

<a id="sym-617259"></a>

## AGameplayCueNotify_BurstLatent::AGameplayCueNotify_BurstLatent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_BurstLatent.h, строка 26 · prototype

```
UE_API AGameplayCueNotify_BurstLatent::AGameplayCueNotify_BurstLatent()
```

[Разбор связанной реализации](symbols-0615.md#sym-614446)

<a id="sym-617260"></a>

## AGameplayCueNotify_BurstLatent::Recycle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_BurstLatent.h, строка 30 · prototype

```
UE_API bool AGameplayCueNotify_BurstLatent::Recycle()
```

[Разбор связанной реализации](symbols-0615.md#sym-614447)

<a id="sym-617261"></a>

## AGameplayCueNotify_BurstLatent::OnExecute_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_BurstLatent.h, строка 32 · prototype

```
UE_API bool AGameplayCueNotify_BurstLatent::OnExecute_Implementation(AActor * Target,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614448)

<a id="sym-617262"></a>

## AGameplayCueNotify_BurstLatent::OnBurst

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_BurstLatent.h, строка 35 · prototype

```
UE_API void AGameplayCueNotify_BurstLatent::OnBurst(AActor * Target,const FGameplayCueParameters & Parameters,const FGameplayCueNotify_SpawnResult & SpawnResults)
```

Явное объявление · строки 35–35

```
35 Объявляет событие AGameplayCueNotify_BurstLatent::OnBurst для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-617263"></a>

## AGameplayCueNotify_BurstLatent::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_BurstLatent.h, строка 38 · prototype

```
UE_API EDataValidationResult AGameplayCueNotify_BurstLatent::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614449)

<a id="sym-617264"></a>

## UGameplayCueNotify_HitImpact::HandlesEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_HitImpact.h, строка 26 · prototype

```
UE_API bool UGameplayCueNotify_HitImpact::HandlesEvent(EGameplayCueEvent::Type EventType) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614451)

Комментарий исходника

```
Does this GameplayCueNotify handle this type of GameplayCueEvent?
```

<a id="sym-617265"></a>

## UGameplayCueNotify_HitImpact::HandleGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_HitImpact.h, строка 28 · prototype

```
UE_API void UGameplayCueNotify_HitImpact::HandleGameplayCue(AActor * MyTarget,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614452)

<a id="sym-617266"></a>

## AGameplayCueNotify_Looping::AGameplayCueNotify_Looping

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Looping.h, строка 26 · prototype

```
UE_API AGameplayCueNotify_Looping::AGameplayCueNotify_Looping()
```

[Разбор связанной реализации](symbols-0615.md#sym-614453)

<a id="sym-617267"></a>

## AGameplayCueNotify_Looping::EndPlay

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Looping.h, строка 30 · prototype

```
UE_API void AGameplayCueNotify_Looping::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0615.md#sym-614454)

<a id="sym-617268"></a>

## AGameplayCueNotify_Looping::Recycle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Looping.h, строка 31 · prototype

```
UE_API bool AGameplayCueNotify_Looping::Recycle()
```

[Разбор связанной реализации](symbols-0615.md#sym-614455)

<a id="sym-617269"></a>

## AGameplayCueNotify_Looping::OnActive_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Looping.h, строка 33 · prototype

```
UE_API bool AGameplayCueNotify_Looping::OnActive_Implementation(AActor * Target,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614456)

<a id="sym-617270"></a>

## AGameplayCueNotify_Looping::WhileActive_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Looping.h, строка 34 · prototype

```
UE_API bool AGameplayCueNotify_Looping::WhileActive_Implementation(AActor * Target,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614457)

<a id="sym-617271"></a>

## AGameplayCueNotify_Looping::OnExecute_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Looping.h, строка 35 · prototype

```
UE_API bool AGameplayCueNotify_Looping::OnExecute_Implementation(AActor * Target,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614458)

<a id="sym-617272"></a>

## AGameplayCueNotify_Looping::OnRemove_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Looping.h, строка 36 · prototype

```
UE_API bool AGameplayCueNotify_Looping::OnRemove_Implementation(AActor * Target,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614459)

<a id="sym-617273"></a>

## AGameplayCueNotify_Looping::OnApplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Looping.h, строка 39 · prototype

```
UE_API void AGameplayCueNotify_Looping::OnApplication(AActor * Target,const FGameplayCueParameters & Parameters,const FGameplayCueNotify_SpawnResult & SpawnResults)
```

Явное объявление · строки 39–39

```
39 Объявляет событие AGameplayCueNotify_Looping::OnApplication для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-617274"></a>

## AGameplayCueNotify_Looping::OnLoopingStart

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Looping.h, строка 42 · prototype

```
UE_API void AGameplayCueNotify_Looping::OnLoopingStart(AActor * Target,const FGameplayCueParameters & Parameters,const FGameplayCueNotify_SpawnResult & SpawnResults)
```

Явное объявление · строки 42–42

```
42 Объявляет событие AGameplayCueNotify_Looping::OnLoopingStart для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-617275"></a>

## AGameplayCueNotify_Looping::OnRecurring

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Looping.h, строка 45 · prototype

```
UE_API void AGameplayCueNotify_Looping::OnRecurring(AActor * Target,const FGameplayCueParameters & Parameters,const FGameplayCueNotify_SpawnResult & SpawnResults)
```

Явное объявление · строки 45–45

```
45 Объявляет событие AGameplayCueNotify_Looping::OnRecurring для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-617276"></a>

## AGameplayCueNotify_Looping::OnRemoval

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Looping.h, строка 48 · prototype

```
UE_API void AGameplayCueNotify_Looping::OnRemoval(AActor * Target,const FGameplayCueParameters & Parameters,const FGameplayCueNotify_SpawnResult & SpawnResults)
```

Явное объявление · строки 48–48

```
48 Объявляет событие AGameplayCueNotify_Looping::OnRemoval для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-617277"></a>

## AGameplayCueNotify_Looping::RemoveLoopingEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Looping.h, строка 50 · prototype

```
UE_API void AGameplayCueNotify_Looping::RemoveLoopingEffects()
```

[Разбор связанной реализации](symbols-0615.md#sym-614460)

<a id="sym-617278"></a>

## AGameplayCueNotify_Looping::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Looping.h, строка 53 · prototype

```
UE_API EDataValidationResult AGameplayCueNotify_Looping::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614461)

<a id="sym-617279"></a>

## UGameplayCueNotify_Static::HandlesEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Static.h, строка 24 · prototype

```
UE_API bool UGameplayCueNotify_Static::HandlesEvent(EGameplayCueEvent::Type EventType) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614467)

Комментарий исходника

```
Does this GameplayCueNotify handle this type of GameplayCueEvent?
```

<a id="sym-617280"></a>

## UGameplayCueNotify_Static::OnOwnerDestroyed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Static.h, строка 26 · prototype

```
UE_API void UGameplayCueNotify_Static::OnOwnerDestroyed()
```

[Разбор связанной реализации](symbols-0615.md#sym-614469)

<a id="sym-617281"></a>

## UGameplayCueNotify_Static::PostInitProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Static.h, строка 28 · prototype

```
UE_API void UGameplayCueNotify_Static::PostInitProperties()
```

[Разбор связанной реализации](symbols-0615.md#sym-614466)

<a id="sym-617282"></a>

## UGameplayCueNotify_Static::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Static.h, строка 30 · prototype

```
UE_API void UGameplayCueNotify_Static::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0615.md#sym-614465)

<a id="sym-617283"></a>

## UGameplayCueNotify_Static::HandleGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Static.h, строка 32 · prototype

```
UE_API void UGameplayCueNotify_Static::HandleGameplayCue(AActor * MyTarget,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614468)

<a id="sym-617284"></a>

## UGameplayCueNotify_Static::GetWorld

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Static.h, строка 34 · prototype

```
UE_API UWorld * UGameplayCueNotify_Static::GetWorld() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614474)

<a id="sym-617285"></a>

## UGameplayCueNotify_Static::PostEditChangeProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Static.h, строка 37 · prototype

```
UE_API void UGameplayCueNotify_Static::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0615.md#sym-614463)

<a id="sym-617286"></a>

## UGameplayCueNotify_Static::K2_HandleGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Static.h, строка 42 · prototype

```
UE_API void UGameplayCueNotify_Static::K2_HandleGameplayCue(AActor * MyTarget,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters) const
```

Явное объявление · строки 42–42

```
42 Объявляет событие UGameplayCueNotify_Static::K2_HandleGameplayCue для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-617287"></a>

## UGameplayCueNotify_Static::OnExecute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Static.h, строка 46 · prototype

```
UE_API bool UGameplayCueNotify_Static::OnExecute(AActor * MyTarget,const FGameplayCueParameters & Parameters) const
```

Явное объявление · строки 46–46

```
46 Событие UGameplayCueNotify_Static::OnExecute допускает переопределение в Blueprint. Нативная точка реализации — OnExecute_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0615.md#sym-614470)

<a id="sym-617288"></a>

## UGameplayCueNotify_Static::OnActive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Static.h, строка 50 · prototype

```
UE_API bool UGameplayCueNotify_Static::OnActive(AActor * MyTarget,const FGameplayCueParameters & Parameters) const
```

Явное объявление · строки 50–50

```
50 Событие UGameplayCueNotify_Static::OnActive допускает переопределение в Blueprint. Нативная точка реализации — OnActive_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0615.md#sym-614471)

<a id="sym-617289"></a>

## UGameplayCueNotify_Static::WhileActive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Static.h, строка 54 · prototype

```
UE_API bool UGameplayCueNotify_Static::WhileActive(AActor * MyTarget,const FGameplayCueParameters & Parameters) const
```

Явное объявление · строки 54–54

```
54 Событие UGameplayCueNotify_Static::WhileActive допускает переопределение в Blueprint. Нативная точка реализации — WhileActive_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0615.md#sym-614472)

<a id="sym-617290"></a>

## UGameplayCueNotify_Static::OnRemove

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Static.h, строка 58 · prototype

```
UE_API bool UGameplayCueNotify_Static::OnRemove(AActor * MyTarget,const FGameplayCueParameters & Parameters) const
```

Явное объявление · строки 58–58

```
58 Событие UGameplayCueNotify_Static::OnRemove допускает переопределение в Blueprint. Нативная точка реализации — OnRemove_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0615.md#sym-614473)

<a id="sym-617291"></a>

## UGameplayCueNotify_Static::DeriveGameplayCueTagFromAssetName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueNotify_Static.h, строка 73 · prototype

```
UE_API void UGameplayCueNotify_Static::DeriveGameplayCueTagFromAssetName()
```

[Разбор связанной реализации](symbols-0615.md#sym-614464)

<a id="sym-617292"></a>

## FGameplayCueNotifyData::FGameplayCueNotifyData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueSet.h, строка 20 · function

```
GENERATED_USTRUCT_BODY () FGameplayCueNotifyData::FGameplayCueNotifyData()
```

AST · строки 20–24

```
21 Инициализирует — : LoadedGameplayCueClass(nullptr) , ParentDataIdx( INDEX_NONE )
23 Пустое тело функции.
```

<a id="sym-617293"></a>

## FGameplayCueReferencePair::FGameplayCueReferencePair

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueSet.h, строка 43 · function

```
FGameplayCueReferencePair::FGameplayCueReferencePair(const FGameplayTag & InGameplayCueTag,const FSoftObjectPath & InStringRef)
```

AST · строки 43–46

```
44 Инициализирует — : GameplayCueTag(InGameplayCueTag) , StringRef(InStringRef)
46 Пустое тело функции.
```

<a id="sym-617294"></a>

## UGameplayCueSet::HandleGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueSet.h, строка 58 · prototype

```
UE_API bool UGameplayCueSet::HandleGameplayCue(AActor * TargetActor,FGameplayTag GameplayCueTag,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614477)

Комментарий исходника

```
Handles the cue event by spawning the cue actor. Returns true if the event was handled.
```

<a id="sym-617295"></a>

## UGameplayCueSet::AddCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueSet.h, строка 61 · prototype

```
UE_API void UGameplayCueSet::AddCues(const TArray<FGameplayCueReferencePair> & CuesToAdd)
```

[Разбор связанной реализации](symbols-0615.md#sym-614478)

Комментарий исходника

```
Adds a list of cues to the set
```

<a id="sym-617296"></a>

## UGameplayCueSet::RemoveCuesByTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueSet.h, строка 64 · prototype

```
UE_API void UGameplayCueSet::RemoveCuesByTags(const FGameplayTagContainer & TagsToRemove)
```

[Разбор связанной реализации](symbols-0615.md#sym-614479)

Комментарий исходника

```
Removes all cues from the set matching any of the supplied tags
```

<a id="sym-617297"></a>

## UGameplayCueSet::RemoveCuesByStringRefs

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueSet.h, строка 67 · prototype

```
UE_API void UGameplayCueSet::RemoveCuesByStringRefs(const TArray<FSoftObjectPath> & CuesToRemove)
```

[Разбор связанной реализации](symbols-0615.md#sym-614480)

Комментарий исходника

```
Removes all cues from the set matching the supplied string refs
```

<a id="sym-617298"></a>

## UGameplayCueSet::RemoveLoadedClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueSet.h, строка 70 · prototype

```
UE_API void UGameplayCueSet::RemoveLoadedClass(UClass * Class)
```

[Разбор связанной реализации](symbols-0615.md#sym-614481)

Комментарий исходника

```
Nulls reference to the loaded class. Note this doesn't remove the entire cue from the internal data structure, just the hard ref to the loaded class
```

<a id="sym-617299"></a>

## UGameplayCueSet::GetFilenames

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueSet.h, строка 73 · prototype

```
UE_API void UGameplayCueSet::GetFilenames(TArray<FString> & Filenames) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614482)

Комментарий исходника

```
Returns filenames of everything we know about (loaded or not)
```

<a id="sym-617300"></a>

## UGameplayCueSet::GetSoftObjectPaths

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueSet.h, строка 76 · prototype

```
UE_API void UGameplayCueSet::GetSoftObjectPaths(TArray<FSoftObjectPath> & List) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614483)

Комментарий исходника

```
Extracts all soft object paths pointing to Cues
```

<a id="sym-617301"></a>

## UGameplayCueSet::CopyCueDataToSetForEditorPreview

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueSet.h, строка 80 · prototype

```
UE_API void UGameplayCueSet::CopyCueDataToSetForEditorPreview(FGameplayTag Tag,UGameplayCueSet * DestinationSet)
```

[Разбор связанной реализации](symbols-0615.md#sym-614485)

<a id="sym-617302"></a>

## UGameplayCueSet::UpdateCueByStringRefs

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueSet.h, строка 83 · prototype

```
UE_API void UGameplayCueSet::UpdateCueByStringRefs(const FSoftObjectPath & CueToRemove,FString NewPath)
```

[Разбор связанной реализации](symbols-0615.md#sym-614484)

Комментарий исходника

```
Updates an existing cue
```

<a id="sym-617303"></a>

## UGameplayCueSet::Empty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueSet.h, строка 88 · prototype

```
UE_API void UGameplayCueSet::Empty()
```

[Разбор связанной реализации](symbols-0615.md#sym-614488)

Комментарий исходника

```
Removes all cues from the set
```

<a id="sym-617304"></a>

## UGameplayCueSet::PrintCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueSet.h, строка 90 · prototype

```
UE_API void UGameplayCueSet::PrintCues() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614489)

<a id="sym-617305"></a>

## UGameplayCueSet::BaseGameplayCueTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueSet.h, строка 98 · prototype

```
UE_API FGameplayTag UGameplayCueSet::BaseGameplayCueTag()
```

[Разбор связанной реализации](symbols-0615.md#sym-614492)

<a id="sym-617306"></a>

## UGameplayCueSet::HandleGameplayCueNotify_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueSet.h, строка 101 · prototype

```
UE_API bool UGameplayCueSet::HandleGameplayCueNotify_Internal(AActor * TargetActor,int32 DataIdx,EGameplayCueEvent::Type EventType,FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614490)

<a id="sym-617307"></a>

## UGameplayCueSet::BuildAccelerationMap_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueSet.h, строка 102 · prototype

```
UE_API void UGameplayCueSet::BuildAccelerationMap_Internal()
```

[Разбор связанной реализации](symbols-0615.md#sym-614491)

<a id="sym-617308"></a>

## FGameplayCueTranslationEditorOnlyData::FGameplayCueTranslationEditorOnlyData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 62 · function

```
FGameplayCueTranslationEditorOnlyData::FGameplayCueTranslationEditorOnlyData()
```

AST · строки 62–65

```
63 Инициализирует — :UniqueID(0), Enabled(true)
64 Пустое тело функции.
```

<a id="sym-617309"></a>

## FGameplayCueTranslatorNodeIndex::FGameplayCueTranslatorNodeIndex

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 105 · function

```
GENERATED_USTRUCT_BODY () FGameplayCueTranslatorNodeIndex::FGameplayCueTranslatorNodeIndex()
```

AST · строки 105–105

```
105 Инициализирует — : Index(INDEX_NONE)
105 Пустое тело функции.
```

<a id="sym-617310"></a>

## FGameplayCueTranslatorNodeIndex::FGameplayCueTranslatorNodeIndex

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 107 · function

```
FGameplayCueTranslatorNodeIndex::FGameplayCueTranslatorNodeIndex(FGameplayTagNetIndex InIndex)
```

AST · строки 107–107

```
107 Инициализирует — : Index(InIndex)
107 Пустое тело функции.
```

<a id="sym-617311"></a>

## FGameplayCueTranslatorNodeIndex::IsValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 112 · function

```
bool FGameplayCueTranslatorNodeIndex::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 112–112

```
112 Возвращает Index != INDEX_NONE
```

<a id="sym-617312"></a>

## FGameplayCueTranslatorNodeIndex::operator int32

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 114 · function

```
FGameplayCueTranslatorNodeIndex::operator int32() const
```

Границы Ctags · строки 114–117

```
116 Возвращает Index
```

<a id="sym-617313"></a>

## FGameplayCueTranslatorNodeIndex::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 119 · function

```
bool FGameplayCueTranslatorNodeIndex::operator ==(const FGameplayCueTranslatorNodeIndex & Other) const
```

Результат определяет оператор == для левого операнда Other.Index и правого операнда Index.

AST · строки 119–122

```
121 Возвращает Other.Index == Index
```

<a id="sym-617314"></a>

## FGameplayCueTranslationLink::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 129 · prototype

```
FGameplayCueTranslationLink::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-617315"></a>

## FGameplayCueTranslatorNode::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 143 · prototype

```
FGameplayCueTranslatorNode::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-617316"></a>

## FGameplayCueTranslatorNode::FindOrCreateLink

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 165 · prototype

```
FGameplayCueTranslationLink & FGameplayCueTranslatorNode::FindOrCreateLink(const UGameplayCueTranslator * RuleClass,int32 LookupSize)
```

[Разбор связанной реализации](symbols-0615.md#sym-614498)

Комментарий исходника

```
Helper to create a new link for a given UGameplayCueTranslator
```

<a id="sym-617317"></a>

## FGameplayCueTranslationManager::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 184 · prototype

```
FGameplayCueTranslationManager::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-617318"></a>

## FGameplayCueTranslationManager::BuildTagTranslationTable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 190 · prototype

```
UE_API void FGameplayCueTranslationManager::BuildTagTranslationTable()
```

[Разбор связанной реализации](symbols-0615.md#sym-614502)

Комментарий исходника

```
Builds all our translation tables. This works backwards by looking at the tags in the dictionary and determining which could be derived from translation rules. This is pretty fast.
```

<a id="sym-617319"></a>

## FGameplayCueTranslationManager::BuildTagTranslationTable_r

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 191 · prototype

```
UE_API bool FGameplayCueTranslationManager::BuildTagTranslationTable_r(const FName & TagName,const TArray<FName> & SplitNames)
```

[Разбор связанной реализации](symbols-0615.md#sym-614503)

<a id="sym-617320"></a>

## FGameplayCueTranslationManager::BuildTagTranslationTable_Forward

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 197 · prototype

```
UE_API void FGameplayCueTranslationManager::BuildTagTranslationTable_Forward()
```

[Разбор связанной реализации](symbols-0615.md#sym-614504)

Комментарий исходника

```
Builds all *possible* translation tables. This works forwards by looking at existing tags and determining what translated tags could be dervied from them. 
This WILL populate the TranslationLUT with all possible tags, not just ones that exist in the dictionar. This is not as fast and is onyl called in the editor.
```

<a id="sym-617321"></a>

## FGameplayCueTranslationManager::BuildTagTranslationTable_Forward_r

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 198 · prototype

```
UE_API void FGameplayCueTranslationManager::BuildTagTranslationTable_Forward_r(const FName & TagName,const TArray<FName> & SplitNames)
```

[Разбор связанной реализации](symbols-0615.md#sym-614505)

<a id="sym-617322"></a>

## FGameplayCueTranslationManager::RefreshNameSwaps

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 201 · prototype

```
UE_API void FGameplayCueTranslationManager::RefreshNameSwaps()
```

[Разбор связанной реализации](symbols-0615.md#sym-614499)

Комментарий исходника

```
refresh our name swap rules. Called internally by the manager and externally by GC tool
```

<a id="sym-617323"></a>

## FGameplayCueTranslationManager::PrintTranslationTable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 203 · prototype

```
UE_API void FGameplayCueTranslationManager::PrintTranslationTable()
```

[Разбор связанной реализации](symbols-0615.md#sym-614508)

<a id="sym-617324"></a>

## FGameplayCueTranslationManager::PrintTranslationTable_r

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 204 · prototype

```
UE_API void FGameplayCueTranslationManager::PrintTranslationTable_r(FGameplayCueTranslatorNode & Node,FString IdentStr=FString ())
```

[Разбор связанной реализации](symbols-0615.md#sym-614509)

<a id="sym-617325"></a>

## FGameplayCueTranslationManager::GetTranslatedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 209 · prototype

```
UE_API bool FGameplayCueTranslationManager::GetTranslatedTags(const FName & ParentTag,TArray<FGameplayCueTranslationEditorInfo> & Children)
```

[Разбор связанной реализации](symbols-0615.md#sym-614510)

Комментарий исходника

```
Used by the GC editor to enumerate possible translation tags. Never called at runtime.
```

<a id="sym-617326"></a>

## FGameplayCueTranslationManager::GetNameSwapData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 210 · function

```
const TArray<FNameSwapData> & FGameplayCueTranslationManager::GetNameSwapData() const
```

Границы Ctags · строки 210–210

```
210 Возвращает AllNameSwaps
```

<a id="sym-617327"></a>

## FGameplayCueTranslationManager::SearchSlowForTranslationParent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 213 · prototype

```
UE_API FGameplayTag FGameplayCueTranslationManager::SearchSlowForTranslationParent(FGameplayTag Tag)
```

[Разбор связанной реализации](symbols-0615.md#sym-614511)

Комментарий исходника

```
Searches, slowly, to see if the passed in tag can be translated from something else. Don't call this at runtime.
```

<a id="sym-617328"></a>

## FGameplayCueTranslationManager::TranslateTag_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 233 · prototype

```
UE_API bool FGameplayCueTranslationManager::TranslateTag_Internal(FGameplayCueTranslatorNode & Node,FGameplayTag & OutTag,const FName & TagName,AActor * TargetActor,const FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614507)

<a id="sym-617329"></a>

## FGameplayCueTranslationManager::GetTranslationIndexForTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 235 · prototype

```
UE_API FGameplayCueTranslatorNodeIndex FGameplayCueTranslationManager::GetTranslationIndexForTag(const FGameplayTag & Tag,bool CreateIfInvalid=false)
```

[Разбор связанной реализации](symbols-0615.md#sym-614496)

<a id="sym-617330"></a>

## FGameplayCueTranslationManager::GetTranslationNodeForTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 237 · prototype

```
UE_API FGameplayCueTranslatorNode * FGameplayCueTranslationManager::GetTranslationNodeForTag(const FGameplayTag & Tag,bool CreateIfInvalid=false)
```

[Разбор связанной реализации](symbols-0615.md#sym-614497)

<a id="sym-617331"></a>

## FGameplayCueTranslationManager::GetTranslationNodeForName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 238 · prototype

```
UE_API FGameplayCueTranslatorNode * FGameplayCueTranslationManager::GetTranslationNodeForName(FName Name,bool CreateIfInvalid=false)
```

[Разбор связанной реализации](symbols-0615.md#sym-614495)

<a id="sym-617332"></a>

## FGameplayCueTranslationManager::GetTranslationIndexForName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 240 · prototype

```
UE_API FGameplayCueTranslatorNodeIndex FGameplayCueTranslationManager::GetTranslationIndexForName(FName Name,bool CreateIfInvalid=false)
```

[Разбор связанной реализации](symbols-0615.md#sym-614494)

<a id="sym-617333"></a>

## FGameplayCueTranslationManager::ResetTranslationLUT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 242 · prototype

```
UE_API void FGameplayCueTranslationManager::ResetTranslationLUT()
```

[Разбор связанной реализации](symbols-0615.md#sym-614501)

<a id="sym-617334"></a>

## UGameplayCueTranslator::GetTranslationNameSpawns

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 268 · function

```
void UGameplayCueTranslator::GetTranslationNameSpawns(TArray<FGameplayCueTranslationNameSwap> & SwapList) const
```

AST · строки 268–268

```
268 Пустое тело функции.
```

<a id="sym-617335"></a>

## UGameplayCueTranslator::GameplayCueToTranslationIndex

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 271 · function

```
int32 UGameplayCueTranslator::GameplayCueToTranslationIndex(const FName & TagName,AActor * TargetActor,const FGameplayCueParameters & Parameters) const
```

AST · строки 271–271

```
271 Возвращает INDEX_NONE
```

<a id="sym-617336"></a>

## UGameplayCueTranslator::GetPriority

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 274 · function

```
int32 UGameplayCueTranslator::GetPriority() const
```

AST · строки 274–274

```
274 Возвращает 0
```

<a id="sym-617337"></a>

## UGameplayCueTranslator::IsEnabled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 277 · function

```
bool UGameplayCueTranslator::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 277–277

```
277 Возвращает true
```

<a id="sym-617338"></a>

## UGameplayCueTranslator::ShouldShowInTopLevelFilterList

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 280 · function

```
bool UGameplayCueTranslator::ShouldShowInTopLevelFilterList() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 280–280

```
280 Возвращает true
```

<a id="sym-617339"></a>

## UGameplayCueTranslator_Test::GetTranslationNameSpawns

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 297 · function

```
void UGameplayCueTranslator_Test::GetTranslationNameSpawns(TArray<FGameplayCueTranslationNameSwap> & SwapList) const
```

AST · строки 297–317

```
300 Объявляет — FGameplayCueTranslationNameSwap Temp;
301 Записывает в Temp.FromName значение FName(TEXT("Hero"))
302 Вызывает Temp.ToNames.Add( FName(TEXT("Steel")) )
303 Вызывает SwapList.Add(Temp)
306 Объявляет — FGameplayCueTranslationNameSwap Temp;
307 Записывает в Temp.FromName значение FName(TEXT("Hero"))
308 Вызывает Temp.ToNames.Add( FName(TEXT("Rampage")) )
309 Вызывает SwapList.Add(Temp)
312 Объявляет — FGameplayCueTranslationNameSwap Temp;
313 Записывает в Temp.FromName значение FName(TEXT("Hero"))
314 Вызывает Temp.ToNames.Add( FName(TEXT("Kurohane")) )
315 Вызывает SwapList.Add(Temp)
```

<a id="sym-617340"></a>

## UGameplayCueTranslator_Test::GameplayCueToTranslationIndex

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 326 · function

```
int32 UGameplayCueTranslator_Test::GameplayCueToTranslationIndex(const FName & TagName,AActor * TargetActor,const FGameplayCueParameters & Parameters) const
```

AST · строки 326–344

```
330 Если (TargetActor == (AActor*)0xAAAA)
332   Возвращает 0
334 Если (TargetActor == (AActor*)0xBBBB)
336   Возвращает 1
338 Если (TargetActor == (AActor*)0xCCCC)
340   Возвращает 2
343 Возвращает INDEX_NONE
```

<a id="sym-617341"></a>

## UGameplayCueTranslator_Test::IsEnabled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCueTranslator.h, строка 347 · function

```
bool UGameplayCueTranslator_Test::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 347–347

```
347 Возвращает false
```

<a id="sym-617342"></a>

## FGameplayCuePendingExecute::FGameplayCuePendingExecute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCue_Types.h, строка 38 · function

```
GENERATED_USTRUCT_BODY () FGameplayCuePendingExecute::FGameplayCuePendingExecute()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-617343"></a>

## FPreallocationInfo::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCue_Types.h, строка 77 · prototype

```
FPreallocationInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-617344"></a>

## FScopedGameplayCueSendContext::FScopedGameplayCueSendContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCue_Types.h, строка 97 · prototype

```
UE_API FScopedGameplayCueSendContext::FScopedGameplayCueSendContext()
```

[Разбор связанной реализации](symbols-0615.md#sym-614351)

<a id="sym-617345"></a>

## FScopedGameplayCueSendContext::~FScopedGameplayCueSendContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCue_Types.h, строка 98 · prototype

```
UE_API FScopedGameplayCueSendContext::~FScopedGameplayCueSendContext()
```

[Разбор связанной реализации](symbols-0615.md#sym-614352)

<a id="sym-617346"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayCue_Types.h, строка 102 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnGameplayCueNotifyChange)
```

Явное объявление · строки 102–102

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGameplayCueNotifyChange). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-617347"></a>

## FGameplayDebuggerCategory_Abilities::FGameplayDebuggerCategory_Abilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayDebuggerCategory_Abilities.h, строка 20 · prototype

```
FGameplayDebuggerCategory_Abilities::FGameplayDebuggerCategory_Abilities()
```

[Разбор связанной реализации](symbols-0615.md#sym-614514)

<a id="sym-617348"></a>

## FGameplayDebuggerCategory_Abilities::CollectData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayDebuggerCategory_Abilities.h, строка 22 · prototype

```
void FGameplayDebuggerCategory_Abilities::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

[Разбор связанной реализации](symbols-0615.md#sym-614521)

<a id="sym-617349"></a>

## FGameplayDebuggerCategory_Abilities::DrawData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayDebuggerCategory_Abilities.h, строка 23 · prototype

```
void FGameplayDebuggerCategory_Abilities::DrawData(APlayerController * OwnerPC,FGameplayDebuggerCanvasContext & CanvasContext)
```

[Разбор связанной реализации](symbols-0615.md#sym-614526)

<a id="sym-617350"></a>

## FGameplayDebuggerCategory_Abilities::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayDebuggerCategory_Abilities.h, строка 25 · prototype

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_Abilities::MakeInstance()
```

[Разбор связанной реализации](symbols-0615.md#sym-614515)

<a id="sym-617351"></a>

## FGameplayDebuggerCategory_Abilities::OnShowGameplayTagsToggle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayDebuggerCategory_Abilities.h, строка 27 · prototype

```
void FGameplayDebuggerCategory_Abilities::OnShowGameplayTagsToggle()
```

[Разбор связанной реализации](symbols-0615.md#sym-614516)

<a id="sym-617352"></a>

## FGameplayDebuggerCategory_Abilities::OnShowGameplayAbilitiesToggle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayDebuggerCategory_Abilities.h, строка 28 · prototype

```
void FGameplayDebuggerCategory_Abilities::OnShowGameplayAbilitiesToggle()
```

[Разбор связанной реализации](symbols-0615.md#sym-614517)

<a id="sym-617353"></a>

## FGameplayDebuggerCategory_Abilities::OnShowGameplayEffectsToggle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayDebuggerCategory_Abilities.h, строка 29 · prototype

```
void FGameplayDebuggerCategory_Abilities::OnShowGameplayEffectsToggle()
```

[Разбор связанной реализации](symbols-0615.md#sym-614518)

<a id="sym-617354"></a>

## FGameplayDebuggerCategory_Abilities::OnShowGameplayAttributesToggle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayDebuggerCategory_Abilities.h, строка 30 · prototype

```
void FGameplayDebuggerCategory_Abilities::OnShowGameplayAttributesToggle()
```

[Разбор связанной реализации](symbols-0615.md#sym-614519)

<a id="sym-617355"></a>

## operator +

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayDebuggerCategory_Abilities.h, строка 41 · function

```
int32 operator +(const ENetworkStatus & value)
```

AST · строки 41–41

```
41 Возвращает static_cast<int32>(value)
```

<a id="sym-617356"></a>

## FGameplayDebuggerCategory_Abilities::DrawGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayDebuggerCategory_Abilities.h, строка 45 · prototype

```
void FGameplayDebuggerCategory_Abilities::DrawGameplayTags(FGameplayDebuggerCanvasContext & CanvasContext,const APlayerController * OwnerPC) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614527)

<a id="sym-617357"></a>

## FGameplayDebuggerCategory_Abilities::DrawGameplayAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayDebuggerCategory_Abilities.h, строка 46 · prototype

```
void FGameplayDebuggerCategory_Abilities::DrawGameplayAbilities(FGameplayDebuggerCanvasContext & CanvasContext,const APlayerController * OwnerPC) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614531)

<a id="sym-617358"></a>

## FGameplayDebuggerCategory_Abilities::DrawGameplayEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayDebuggerCategory_Abilities.h, строка 47 · prototype

```
void FGameplayDebuggerCategory_Abilities::DrawGameplayEffects(FGameplayDebuggerCanvasContext & CanvasContext,const APlayerController * OwnerPC) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614529)

<a id="sym-617359"></a>

## FGameplayDebuggerCategory_Abilities::DrawGameplayAttributes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayDebuggerCategory_Abilities.h, строка 48 · prototype

```
void FGameplayDebuggerCategory_Abilities::DrawGameplayAttributes(FGameplayDebuggerCanvasContext & CanvasContext,const APlayerController * OwnerPC) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614533)

<a id="sym-617360"></a>

## FGameplayDebuggerCategory_Abilities::FRepData::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayDebuggerCategory_Abilities.h, строка 88 · prototype

```
void FGameplayDebuggerCategory_Abilities::FRepData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0615.md#sym-614520)

<a id="sym-617361"></a>

## FGameplayDebuggerCategory_Abilities::WrapStringAccordingToViewport

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayDebuggerCategory_Abilities.h, строка 92 · prototype

```
bool FGameplayDebuggerCategory_Abilities::WrapStringAccordingToViewport(const FString & iStr,FString & oStr,FGameplayDebuggerCanvasContext & CanvasContext,float ViewportWitdh) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614525)

<a id="sym-617362"></a>

## FGameplayDebuggerCategory_Abilities::CollectAttributeData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayDebuggerCategory_Abilities.h, строка 95 · prototype

```
TArray<FRepData::FGameplayAttributeDebug> FGameplayDebuggerCategory_Abilities::CollectAttributeData(const APlayerController * OwnerPC,const UAbilitySystemComponent * AbilityComp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-617363"></a>

## FGameplayDebuggerCategory_Abilities::CollectEffectsData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayDebuggerCategory_Abilities.h, строка 96 · prototype

```
TArray<FRepData::FGameplayEffectDebug> FGameplayDebuggerCategory_Abilities::CollectEffectsData(const APlayerController * OwnerPC,const UAbilitySystemComponent * AbilityComp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-617364"></a>

## FAttributeBasedFloat::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 126 · function

```
FAttributeBasedFloat::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 126–138

```
138 Пустое тело функции.
```

<a id="sym-617365"></a>

## FAttributeBasedFloat::CalculateMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 150 · prototype

```
float FAttributeBasedFloat::CalculateMagnitude(const FGameplayEffectSpec & InRelevantSpec) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614577)

Комментарий исходника

```
Calculate and return the magnitude of the float given the specified gameplay effect spec.

@note:	This function assumes (and asserts on) the existence of the required captured attribute within the spec.
		It is the responsibility of the caller to verify that the spec is properly setup before calling this function.
		
@param InRelevantSpec	Gameplay effect spec providing the backing attribute capture

@return Evaluated magnitude based upon the spec & calculation policy
```

<a id="sym-617366"></a>

## FAttributeBasedFloat::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 189 · prototype

```
bool FAttributeBasedFloat::operator ==(const FAttributeBasedFloat & Other) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614578)

Комментарий исходника

```
Equality/Inequality operators
```

<a id="sym-617367"></a>

## FAttributeBasedFloat::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 190 · prototype

```
bool FAttributeBasedFloat::operator !=(const FAttributeBasedFloat & Other) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614579)

<a id="sym-617368"></a>

## FAttributeBasedFloat::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 193 · prototype

```
EDataValidationResult FAttributeBasedFloat::IsDataValid(class FDataValidationContext & Context,const FString & PathName) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614580)

<a id="sym-617369"></a>

## FCustomCalculationBasedFloat::FCustomCalculationBasedFloat

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 203 · function

```
GENERATED_USTRUCT_BODY () FCustomCalculationBasedFloat::FCustomCalculationBasedFloat()
```

AST · строки 203–208

```
204 Инициализирует — : CalculationClassMagnitude(nullptr) , Coefficient(1.f) , PreMultiplyAdditiveValue(0.f) , PostMultiplyAdditiveValue(0.f)
208 Пустое тело функции.
```

<a id="sym-617370"></a>

## FCustomCalculationBasedFloat::CalculateMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 222 · prototype

```
float FCustomCalculationBasedFloat::CalculateMagnitude(const FGameplayEffectSpec & InRelevantSpec) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614581)

Комментарий исходника

```
Calculate and return the magnitude of the float given the specified gameplay effect spec.

@note:	This function assumes (and asserts on) the existence of the required captured attribute within the spec.
		It is the responsibility of the caller to verify that the spec is properly setup before calling this function.
		
@param InRelevantSpec	Gameplay effect spec providing the backing attribute capture

@return Evaluated magnitude based upon the spec & calculation policy
```

<a id="sym-617371"></a>

## FCustomCalculationBasedFloat::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 244 · prototype

```
bool FCustomCalculationBasedFloat::operator ==(const FCustomCalculationBasedFloat & Other) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614582)

Комментарий исходника

```
Equality/Inequality operators
```

<a id="sym-617372"></a>

## FCustomCalculationBasedFloat::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 245 · prototype

```
bool FCustomCalculationBasedFloat::operator !=(const FCustomCalculationBasedFloat & Other) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614583)

<a id="sym-617373"></a>

## FCustomCalculationBasedFloat::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 248 · prototype

```
EDataValidationResult FCustomCalculationBasedFloat::IsDataValid(class FDataValidationContext & Context,const FString & PathName) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614584)

<a id="sym-617374"></a>

## FSetByCallerFloat::FSetByCallerFloat

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 258 · function

```
GENERATED_USTRUCT_BODY () FSetByCallerFloat::FSetByCallerFloat()
```

AST · строки 258–260

```
259 Инициализирует — : DataName(NAME_None)
260 Пустое тело функции.
```

<a id="sym-617375"></a>

## FSetByCallerFloat::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 270 · prototype

```
bool FSetByCallerFloat::operator ==(const FSetByCallerFloat & Other) const
```

Комментарий исходника

```
Equality/Inequality operators
```

<a id="sym-617376"></a>

## FSetByCallerFloat::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 271 · prototype

```
bool FSetByCallerFloat::operator !=(const FSetByCallerFloat & Other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-617377"></a>

## FGameplayEffectModifierMagnitude::FGameplayEffectModifierMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 283 · function

```
FGameplayEffectModifierMagnitude::FGameplayEffectModifierMagnitude()
```

AST · строки 283–286

```
284 Инициализирует — : MagnitudeCalculationType(EGameplayEffectMagnitudeCalculation::ScalableFloat)
285 Пустое тело функции.
```

<a id="sym-617378"></a>

## FGameplayEffectModifierMagnitude::FGameplayEffectModifierMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 289 · function

```
FGameplayEffectModifierMagnitude::FGameplayEffectModifierMagnitude(const FScalableFloat & Value)
```

AST · строки 289–293

```
290 Инициализирует — : MagnitudeCalculationType(EGameplayEffectMagnitudeCalculation::ScalableFloat) , ScalableFloatMagnitude(Value)
292 Пустое тело функции.
```

<a id="sym-617379"></a>

## FGameplayEffectModifierMagnitude::FGameplayEffectModifierMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 294 · function

```
FGameplayEffectModifierMagnitude::FGameplayEffectModifierMagnitude(const FAttributeBasedFloat & Value)
```

AST · строки 294–298

```
295 Инициализирует — : MagnitudeCalculationType(EGameplayEffectMagnitudeCalculation::AttributeBased) , AttributeBasedMagnitude(Value)
297 Пустое тело функции.
```

<a id="sym-617380"></a>

## FGameplayEffectModifierMagnitude::FGameplayEffectModifierMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 299 · function

```
FGameplayEffectModifierMagnitude::FGameplayEffectModifierMagnitude(const FCustomCalculationBasedFloat & Value)
```

AST · строки 299–303

```
300 Инициализирует — : MagnitudeCalculationType(EGameplayEffectMagnitudeCalculation::CustomCalculationClass) , CustomMagnitude(Value)
302 Пустое тело функции.
```

<a id="sym-617381"></a>

## FGameplayEffectModifierMagnitude::FGameplayEffectModifierMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 304 · function

```
FGameplayEffectModifierMagnitude::FGameplayEffectModifierMagnitude(const FSetByCallerFloat & Value)
```

AST · строки 304–308

```
305 Инициализирует — : MagnitudeCalculationType(EGameplayEffectMagnitudeCalculation::SetByCaller) , SetByCallerMagnitude(Value)
307 Пустое тело функции.
```

<a id="sym-617382"></a>

## FGameplayEffectModifierMagnitude::CanCalculateMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 317 · prototype

```
UE_API bool FGameplayEffectModifierMagnitude::CanCalculateMagnitude(const FGameplayEffectSpec & InRelevantSpec) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614585)

Комментарий исходника

```
Determines if the magnitude can be properly calculated with the specified gameplay effect spec (could fail if relying on an attribute not present, etc.)

@param InRelevantSpec	Gameplay effect spec to check for magnitude calculation

@return Whether or not the magnitude can be properly calculated
```

<a id="sym-617383"></a>

## FGameplayEffectModifierMagnitude::AttemptCalculateMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 328 · prototype

```
UE_API bool FGameplayEffectModifierMagnitude::AttemptCalculateMagnitude(const FGameplayEffectSpec & InRelevantSpec,OUT float & OutCalculatedMagnitude,bool WarnIfSetByCallerFail=true,float DefaultSetbyCaller=0.f) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614586)

Комментарий исходника

```
Attempts to calculate the magnitude given the provided spec. May fail if necessary information (such as captured attributes) is missing from
the spec.

@param InRelevantSpec			Gameplay effect spec to use to calculate the magnitude with
@param OutCalculatedMagnitude	[OUT] Calculated value of the magnitude, will be set to 0.f in the event of failure

@return True if the calculation was successful, false if it was not
```

<a id="sym-617384"></a>

## FGameplayEffectModifierMagnitude::AttemptRecalculateMagnitudeFromDependentAggregatorChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 331 · prototype

```
UE_API bool FGameplayEffectModifierMagnitude::AttemptRecalculateMagnitudeFromDependentAggregatorChange(const FGameplayEffectSpec & InRelevantSpec,OUT float & OutCalculatedMagnitude,const FAggregator * ChangedAggregator) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614587)

Комментарий исходника

```
Attempts to recalculate the magnitude given a changed aggregator. This will only recalculate if we are a modifier that is linked (non snapshot) to the given aggregator.
```

<a id="sym-617385"></a>

## FGameplayEffectModifierMagnitude::GetAttributeCaptureDefinitions

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 338 · prototype

```
UE_API void FGameplayEffectModifierMagnitude::GetAttributeCaptureDefinitions(OUT TArray<FGameplayEffectAttributeCaptureDefinition> & OutCaptureDefs) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614588)

Комментарий исходника

```
Gather all of the attribute capture definitions necessary to compute the magnitude and place them into the provided array

@param OutCaptureDefs	[OUT] Array populated with necessary attribute capture definitions
```

<a id="sym-617386"></a>

## FGameplayEffectModifierMagnitude::GetMagnitudeCalculationType

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 340 · function

```
EGameplayEffectMagnitudeCalculation FGameplayEffectModifierMagnitude::GetMagnitudeCalculationType() const
```

AST · строки 340–340

```
340 Возвращает MagnitudeCalculationType
```

<a id="sym-617387"></a>

## FGameplayEffectModifierMagnitude::GetStaticMagnitudeIfPossible

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 343 · prototype

```
UE_API bool FGameplayEffectModifierMagnitude::GetStaticMagnitudeIfPossible(float InLevel,float & OutMagnitude,const FString * ContextString=nullptr) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614589)

Комментарий исходника

```
Returns the magnitude as it was entered in data. Only applies to ScalableFloat or any other type that can return data without context
```

<a id="sym-617388"></a>

## FGameplayEffectModifierMagnitude::GetSetByCallerDataNameIfPossible

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 346 · prototype

```
UE_API bool FGameplayEffectModifierMagnitude::GetSetByCallerDataNameIfPossible(FName & OutDataName) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614590)

Комментарий исходника

```
Returns the DataName associated with this magnitude if it is set by caller
```

<a id="sym-617389"></a>

## FGameplayEffectModifierMagnitude::GetSetByCallerFloat

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 349 · function

```
const FSetByCallerFloat & FGameplayEffectModifierMagnitude::GetSetByCallerFloat() const
```

Границы Ctags · строки 349–349

```
349 Возвращает SetByCallerMagnitude
```

<a id="sym-617390"></a>

## FGameplayEffectModifierMagnitude::GetCustomMagnitudeCalculationClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 352 · prototype

```
UE_API TSubclassOf<UGameplayModMagnitudeCalculation> FGameplayEffectModifierMagnitude::GetCustomMagnitudeCalculationClass() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614591)

Комментарий исходника

```
Returns the custom magnitude calculation class, if any, for this magnitude. Only applies to CustomMagnitudes
```

<a id="sym-617391"></a>

## FGameplayEffectModifierMagnitude::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 355 · prototype

```
UE_API bool FGameplayEffectModifierMagnitude::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0615.md#sym-614592)

Комментарий исходника

```
Implementing Serialize to clear references to assets that are not needed
```

<a id="sym-617392"></a>

## FGameplayEffectModifierMagnitude::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 357 · prototype

```
UE_API bool FGameplayEffectModifierMagnitude::operator ==(const FGameplayEffectModifierMagnitude & Other) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614593)

<a id="sym-617393"></a>

## FGameplayEffectModifierMagnitude::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 358 · prototype

```
UE_API bool FGameplayEffectModifierMagnitude::operator !=(const FGameplayEffectModifierMagnitude & Other) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614594)

<a id="sym-617394"></a>

## FGameplayEffectModifierMagnitude::GetValueForEditorDisplay

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 361 · prototype

```
UE_API FText FGameplayEffectModifierMagnitude::GetValueForEditorDisplay() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614595)

<a id="sym-617395"></a>

## FGameplayEffectModifierMagnitude::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 362 · prototype

```
UE_API EDataValidationResult FGameplayEffectModifierMagnitude::IsDataValid(class FDataValidationContext & Context,const FString & PathName) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614597)

<a id="sym-617396"></a>

## FGameplayEffectModifierMagnitude::ReportErrors

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 365 · prototype

```
UE_API void FGameplayEffectModifierMagnitude::ReportErrors(const FString & PathName) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614596)

<a id="sym-617397"></a>

## FGameplayEffectExecutionScopedModifierInfo::FGameplayEffectExecutionScopedModifierInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 425 · function

```
GENERATED_USTRUCT_BODY () FGameplayEffectExecutionScopedModifierInfo::FGameplayEffectExecutionScopedModifierInfo()
```

AST · строки 425–428

```
426 Инициализирует — : AggregatorType(EGameplayEffectScopedModifierAggregatorType::CapturedAttributeBacked) , ModifierOp(EGameplayModOp::Additive)
428 Пустое тело функции.
```

<a id="sym-617398"></a>

## FGameplayEffectExecutionScopedModifierInfo::FGameplayEffectExecutionScopedModifierInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 430 · function

```
FGameplayEffectExecutionScopedModifierInfo::FGameplayEffectExecutionScopedModifierInfo(const FGameplayEffectAttributeCaptureDefinition & InCaptureDef)
```

AST · строки 430–435

```
431 Инициализирует — : CapturedAttribute(InCaptureDef) , AggregatorType(EGameplayEffectScopedModifierAggregatorType::CapturedAttributeBacked) , ModifierOp(EGameplayModOp::Additive)
434 Пустое тело функции.
```

<a id="sym-617399"></a>

## FGameplayEffectExecutionScopedModifierInfo::FGameplayEffectExecutionScopedModifierInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 437 · function

```
FGameplayEffectExecutionScopedModifierInfo::FGameplayEffectExecutionScopedModifierInfo(const FGameplayTag & InTransientAggregatorIdentifier)
```

AST · строки 437–442

```
438 Инициализирует — : TransientAggregatorIdentifier(InTransientAggregatorIdentifier) , AggregatorType(EGameplayEffectScopedModifierAggregatorType::Transient) , ModifierOp(EGameplayModOp::Additive)
441 Пустое тело функции.
```

<a id="sym-617400"></a>

## FConditionalGameplayEffect::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 496 · prototype

```
FConditionalGameplayEffect::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-617401"></a>

## FConditionalGameplayEffect::CreateSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 500 · prototype

```
UE_API FGameplayEffectSpecHandle FConditionalGameplayEffect::CreateSpec(FGameplayEffectContextHandle EffectContext,float SourceLevel) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614600)

<a id="sym-617402"></a>

## FConditionalGameplayEffect::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 520 · prototype

```
UE_API bool FConditionalGameplayEffect::operator ==(const FConditionalGameplayEffect & Other) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614601)

<a id="sym-617403"></a>

## FConditionalGameplayEffect::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 521 · prototype

```
UE_API bool FConditionalGameplayEffect::operator !=(const FConditionalGameplayEffect & Other) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614602)

<a id="sym-617404"></a>

## FGameplayEffectExecutionDefinition::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 531 · prototype

```
FGameplayEffectExecutionDefinition::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-617405"></a>

## FGameplayModifierInfo::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 567 · prototype

```
FGameplayModifierInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-617406"></a>

## FGameplayModifierInfo::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 596 · prototype

```
UE_API bool FGameplayModifierInfo::operator ==(const FGameplayModifierInfo & Other) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614795)

Комментарий исходника

```
Equality/Inequality operators
```

<a id="sym-617407"></a>

## FGameplayModifierInfo::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 597 · prototype

```
UE_API bool FGameplayModifierInfo::operator !=(const FGameplayModifierInfo & Other) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614796)

<a id="sym-617408"></a>

## FGameplayEffectCue::FGameplayEffectCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 610 · function

```
GENERATED_USTRUCT_BODY () FGameplayEffectCue::FGameplayEffectCue()
```

AST · строки 610–614

```
611 Инициализирует — : MinLevel(0.f) , MaxLevel(0.f)
613 Пустое тело функции.
```

<a id="sym-617409"></a>

## FGameplayEffectCue::FGameplayEffectCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 616 · function

```
FGameplayEffectCue::FGameplayEffectCue(const FGameplayTag & InTag,float InMinLevel,float InMaxLevel)
```

AST · строки 616–621

```
617 Инициализирует — : MinLevel(InMinLevel) , MaxLevel(InMaxLevel)
620 Вызывает GameplayCueTags.AddTag(InTag)
```

<a id="sym-617410"></a>

## FGameplayEffectCue::NormalizeLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 639 · function

```
float FGameplayEffectCue::NormalizeLevel(float InLevel)
```

AST · строки 639–648

```
641 Объявляет — float Range = MaxLevel - MinLevel;
642 Если (Range <= KINDA_SMALL_NUMBER)
644   Возвращает 1.f
647 Возвращает FMath::Clamp((InLevel - MinLevel) / Range, 0.f, 1.0f)
```

<a id="sym-617411"></a>

## FInheritedTagContainer::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 655 · prototype

```
FInheritedTagContainer::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-617412"></a>

## FInheritedTagContainer::UpdateInheritedTagProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 669 · prototype

```
UE_API void FInheritedTagContainer::UpdateInheritedTagProperties(const FInheritedTagContainer * Parent)
```

[Разбор связанной реализации](symbols-0615.md#sym-614797)

<a id="sym-617413"></a>

## FInheritedTagContainer::ApplyTo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 672 · prototype

```
UE_API void FInheritedTagContainer::ApplyTo(FGameplayTagContainer & ApplyToContainer) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614798)

Комментарий исходника

```
Apply the Added and Removed tags to the passed-in container (does not have to be the previously configured Parent!)
```

<a id="sym-617414"></a>

## FInheritedTagContainer::AddTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 675 · prototype

```
UE_API void FInheritedTagContainer::AddTag(const FGameplayTag & TagToAdd)
```

[Разбор связанной реализации](symbols-0615.md#sym-614799)

Комментарий исходника

```
Add a tag that will appear in addition to any inherited tags
```

<a id="sym-617415"></a>

## FInheritedTagContainer::RemoveTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 678 · prototype

```
UE_API void FInheritedTagContainer::RemoveTag(const FGameplayTag & TagToRemove)
```

[Разбор связанной реализации](symbols-0615.md#sym-614800)

Комментарий исходника

```
Remove a tag that will be omitted from any inherited tags
```

<a id="sym-617416"></a>

## FInheritedTagContainer::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 680 · prototype

```
UE_API bool FInheritedTagContainer::operator ==(const FInheritedTagContainer & Other) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614801)

<a id="sym-617417"></a>

## FInheritedTagContainer::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 681 · prototype

```
UE_API bool FInheritedTagContainer::operator !=(const FInheritedTagContainer & Other) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614802)

<a id="sym-617418"></a>

## FModifierSpec::FModifierSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 755 · function

```
GENERATED_USTRUCT_BODY () FModifierSpec::FModifierSpec()
```

AST · строки 755–755

```
755 Инициализирует — : EvaluatedMagnitude(0.f)
755 Пустое тело функции.
```

<a id="sym-617419"></a>

## FModifierSpec::GetEvaluatedMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 757 · function

```
float FModifierSpec::GetEvaluatedMagnitude() const
```

AST · строки 757–757

```
757 Возвращает EvaluatedMagnitude
```

<a id="sym-617420"></a>

## FGameplayEffectModifiedAttribute::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 774 · prototype

```
FGameplayEffectModifiedAttribute::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-617421"></a>

## FGameplayEffectModifiedAttribute::FGameplayEffectModifiedAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 784 · function

```
FGameplayEffectModifiedAttribute::FGameplayEffectModifiedAttribute()
```

AST · строки 784–784

```
784 Инициализирует — : TotalMagnitude(0.0f)
784 Пустое тело функции.
```

<a id="sym-617422"></a>

## FGameplayEffectAttributeCaptureSpec::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 795 · prototype

```
FGameplayEffectAttributeCaptureSpec::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-617423"></a>

## FGameplayEffectAttributeCaptureSpec::FGameplayEffectAttributeCaptureSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 799 · prototype

```
UE_API FGameplayEffectAttributeCaptureSpec::FGameplayEffectAttributeCaptureSpec(const FGameplayEffectAttributeCaptureDefinition & InDefinition)
```

[Разбор связанной реализации](symbols-0615.md#sym-614655)

<a id="sym-617424"></a>

## FGameplayEffectAttributeCaptureSpec::HasValidCapture

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 806 · prototype

```
UE_API bool FGameplayEffectAttributeCaptureSpec::HasValidCapture() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614656)

Комментарий исходника

```
Returns whether the spec actually has a valid capture yet or not

@return True if the spec has a valid attribute capture, false if it does not
```

<a id="sym-617425"></a>

## FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 817 · prototype

```
UE_API bool FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeMagnitude(const FAggregatorEvaluateParameters & InEvalParams,OUT float & OutMagnitude) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614657)

Комментарий исходника

```
Attempts to calculate the magnitude of the captured attribute given the specified parameters. Can fail if the spec doesn't have
a valid capture yet.

@param InEvalParams	Parameters to evaluate the attribute under
@param OutMagnitude	[OUT] Computed magnitude

@return True if the magnitude was successfully calculated, false if it was not
```

<a id="sym-617426"></a>

## FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeMagnitudeUpToChannel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 829 · prototype

```
UE_API bool FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeMagnitudeUpToChannel(const FAggregatorEvaluateParameters & InEvalParams,EGameplayModEvaluationChannel FinalChannel,OUT float & OutMagnitude) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614658)

Комментарий исходника

```
Attempts to calculate the magnitude of the captured attribute given the specified parameters, up to the specified evaluation channel (inclusive).
Can fail if the spec doesn't have a valid capture yet.

@param InEvalParams	Parameters to evaluate the attribute under
@param FinalChannel	Evaluation channel to terminate the calculation at
@param OutMagnitude	[OUT] Computed magnitude

@return True if the magnitude was successfully calculated, false if it was not
```

<a id="sym-617427"></a>

## FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeMagnitudeWithBase

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 841 · prototype

```
UE_API bool FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeMagnitudeWithBase(const FAggregatorEvaluateParameters & InEvalParams,float InBaseValue,OUT float & OutMagnitude) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614659)

Комментарий исходника

```
Attempts to calculate the magnitude of the captured attribute given the specified parameters, including a starting base value. 
Can fail if the spec doesn't have a valid capture yet.

@param InEvalParams	Parameters to evaluate the attribute under
@param InBaseValue	Base value to evaluate the attribute under
@param OutMagnitude	[OUT] Computed magnitude

@return True if the magnitude was successfully calculated, false if it was not
```

<a id="sym-617428"></a>

## FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeBaseValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 851 · prototype

```
UE_API bool FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeBaseValue(OUT float & OutBaseValue) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614660)

Комментарий исходника

```
Attempts to calculate the base value of the captured attribute given the specified parameters. Can fail if the spec doesn't have
a valid capture yet.

@param OutBaseValue	[OUT] Computed base value

@return True if the base value was successfully calculated, false if it was not
```

<a id="sym-617429"></a>

## FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeBonusMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 862 · prototype

```
UE_API bool FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeBonusMagnitude(const FAggregatorEvaluateParameters & InEvalParams,OUT float & OutBonusMagnitude) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614661)

Комментарий исходника

```
Attempts to calculate the "bonus" magnitude (final - base value) of the captured attribute given the specified parameters. Can fail if the spec doesn't have
a valid capture yet.

@param InEvalParams		Parameters to evaluate the attribute under
@param OutBonusMagnitude	[OUT] Computed bonus magnitude

@return True if the bonus magnitude was successfully calculated, false if it was not
```

<a id="sym-617430"></a>

## FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeContributionMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 874 · prototype

```
UE_API bool FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeContributionMagnitude(const FAggregatorEvaluateParameters & InEvalParams,FActiveGameplayEffectHandle ActiveHandle,OUT float & OutBonusMagnitude) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614662)

Комментарий исходника

```
Attempts to calculate the contribution of the specified GE to the captured attribute given the specified parameters. Can fail if the spec doesn't have
a valid capture yet.

@param InEvalParams		Parameters to evaluate the attribute under
@param ActiveHandle		Handle of the gameplay effect to query about
@param OutBonusMagnitude	[OUT] Computed bonus magnitude

@return True if the bonus magnitude was successfully calculated, false if it was not
```

<a id="sym-617431"></a>

## FGameplayEffectAttributeCaptureSpec::AttemptGetAttributeAggregatorSnapshot

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 884 · prototype

```
UE_API bool FGameplayEffectAttributeCaptureSpec::AttemptGetAttributeAggregatorSnapshot(OUT FAggregator & OutAggregatorSnapshot) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614663)

Комментарий исходника

```
Attempts to populate the specified aggregator with a snapshot of the backing captured aggregator. Can fail if the spec doesn't have
a valid capture yet.

@param OutAggregatorSnapshot	[OUT] Snapshotted aggregator, if possible

@return True if the aggregator was successfully snapshotted, false if it was not
```

<a id="sym-617432"></a>

## FGameplayEffectAttributeCaptureSpec::AttemptAddAggregatorModsToAggregator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 894 · prototype

```
UE_API bool FGameplayEffectAttributeCaptureSpec::AttemptAddAggregatorModsToAggregator(OUT FAggregator & OutAggregatorToAddTo) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614664)

Комментарий исходника

```
Attempts to populate the specified aggregator with all of the mods of the backing captured aggregator. Can fail if the spec doesn't have
a valid capture yet.

@param OutAggregatorToAddTo	[OUT] Aggregator with mods appended, if possible

@return True if the aggregator had mods successfully added to it, false if it did not
```

<a id="sym-617433"></a>

## FGameplayEffectAttributeCaptureSpec::AttemptGatherAttributeMods

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 897 · prototype

```
UE_API bool FGameplayEffectAttributeCaptureSpec::AttemptGatherAttributeMods(const FAggregatorEvaluateParameters & InEvalParams,OUT TMap<EGameplayModEvaluationChannel,const TArray<FAggregatorMod> * > & OutModMap) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614665)

Комментарий исходника

```
Gathers made for a given capture. Note all mods are returned but only some will be qualified (use Qualified() func to determine)
```

<a id="sym-617434"></a>

## FGameplayEffectAttributeCaptureSpec::GetBackingDefinition

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 900 · prototype

```
UE_API const FGameplayEffectAttributeCaptureDefinition & FGameplayEffectAttributeCaptureSpec::GetBackingDefinition() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614670)

Комментарий исходника

```
Simple accessor to backing capture definition
```

<a id="sym-617435"></a>

## FGameplayEffectAttributeCaptureSpec::RegisterLinkedAggregatorCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 903 · prototype

```
UE_API void FGameplayEffectAttributeCaptureSpec::RegisterLinkedAggregatorCallback(FActiveGameplayEffectHandle Handle) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614666)

Комментарий исходника

```
Register this handle with linked aggregators
```

<a id="sym-617436"></a>

## FGameplayEffectAttributeCaptureSpec::UnregisterLinkedAggregatorCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 906 · prototype

```
UE_API void FGameplayEffectAttributeCaptureSpec::UnregisterLinkedAggregatorCallback(FActiveGameplayEffectHandle Handle) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614667)

Комментарий исходника

```
Unregister this handle with linked aggregators
```

<a id="sym-617437"></a>

## FGameplayEffectAttributeCaptureSpec::ShouldRefreshLinkedAggregator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 909 · prototype

```
UE_API bool FGameplayEffectAttributeCaptureSpec::ShouldRefreshLinkedAggregator(const FAggregator * ChangedAggregator) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614668)

Комментарий исходника

```
Return true if this capture should be recalculated if the given aggregator has changed
```

<a id="sym-617438"></a>

## FGameplayEffectAttributeCaptureSpec::SwapAggregator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 912 · prototype

```
UE_API void FGameplayEffectAttributeCaptureSpec::SwapAggregator(FAggregatorRef From,FAggregatorRef To)
```

[Разбор связанной реализации](symbols-0615.md#sym-614669)

Комментарий исходника

```
Swaps any internal references From aggregator To aggregator. Used when cloning
```

<a id="sym-617439"></a>

## FGameplayEffectAttributeCaptureSpecContainer::FGameplayEffectAttributeCaptureSpecContainer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 932 · prototype

```
UE_API FGameplayEffectAttributeCaptureSpecContainer::FGameplayEffectAttributeCaptureSpecContainer()
```

[Разбор связанной реализации](symbols-0615.md#sym-614671)

<a id="sym-617440"></a>

## FGameplayEffectAttributeCaptureSpecContainer::FGameplayEffectAttributeCaptureSpecContainer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 934 · prototype

```
UE_API FGameplayEffectAttributeCaptureSpecContainer::FGameplayEffectAttributeCaptureSpecContainer(FGameplayEffectAttributeCaptureSpecContainer && Other)
```

[Разбор связанной реализации](symbols-0615.md#sym-614672)

<a id="sym-617441"></a>

## FGameplayEffectAttributeCaptureSpecContainer::FGameplayEffectAttributeCaptureSpecContainer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 936 · prototype

```
UE_API FGameplayEffectAttributeCaptureSpecContainer::FGameplayEffectAttributeCaptureSpecContainer(const FGameplayEffectAttributeCaptureSpecContainer & Other)
```

[Разбор связанной реализации](symbols-0615.md#sym-614673)

<a id="sym-617442"></a>

## FGameplayEffectAttributeCaptureSpecContainer::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 938 · prototype

```
UE_API FGameplayEffectAttributeCaptureSpecContainer & FGameplayEffectAttributeCaptureSpecContainer::operator =(FGameplayEffectAttributeCaptureSpecContainer && Other)
```

[Разбор связанной реализации](symbols-0615.md#sym-614674)

<a id="sym-617443"></a>

## FGameplayEffectAttributeCaptureSpecContainer::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 940 · prototype

```
UE_API FGameplayEffectAttributeCaptureSpecContainer & FGameplayEffectAttributeCaptureSpecContainer::operator =(const FGameplayEffectAttributeCaptureSpecContainer & Other)
```

[Разбор связанной реализации](symbols-0615.md#sym-614675)

<a id="sym-617444"></a>

## FGameplayEffectAttributeCaptureSpecContainer::AddCaptureDefinition

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 948 · prototype

```
UE_API void FGameplayEffectAttributeCaptureSpecContainer::AddCaptureDefinition(const FGameplayEffectAttributeCaptureDefinition & InCaptureDefinition)
```

[Разбор связанной реализации](symbols-0615.md#sym-614676)

Комментарий исходника

```
Add a definition to be captured by the owner of the container. Will not add the definition if its exact
match already exists within the container.

@param InCaptureDefinition	Definition to capture with
```

<a id="sym-617445"></a>

## FGameplayEffectAttributeCaptureSpecContainer::CaptureAttributes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 956 · prototype

```
UE_API void FGameplayEffectAttributeCaptureSpecContainer::CaptureAttributes(class UAbilitySystemComponent * InAbilitySystemComponent,EGameplayEffectAttributeCaptureSource InCaptureSource)
```

[Разбор связанной реализации](symbols-0615.md#sym-614678)

Комментарий исходника

```
Capture source or target attributes from the specified component. Should be called by the container's owner.

@param InAbilitySystemComponent	Component to capture attributes from
@param InCaptureSource			Whether to capture attributes as source or target
```

<a id="sym-617446"></a>

## FGameplayEffectAttributeCaptureSpecContainer::FindCaptureSpecByDefinition

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 966 · prototype

```
UE_API const FGameplayEffectAttributeCaptureSpec * FGameplayEffectAttributeCaptureSpecContainer::FindCaptureSpecByDefinition(const FGameplayEffectAttributeCaptureDefinition & InDefinition,bool bOnlyIncludeValidCapture) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614679)

Комментарий исходника

```
Find a capture spec within the container matching the specified capture definition, if possible.

@param InDefinition				Capture definition to use as the search basis
@param bOnlyIncludeValidCapture	If true, even if a spec is found, it won't be returned if it doesn't also have a valid capture already

@return The found attribute spec matching the specified search params, if any
```

<a id="sym-617447"></a>

## FGameplayEffectAttributeCaptureSpecContainer::HasValidCapturedAttributes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 975 · prototype

```
UE_API bool FGameplayEffectAttributeCaptureSpecContainer::HasValidCapturedAttributes(const TArray<FGameplayEffectAttributeCaptureDefinition> & InCaptureDefsToCheck) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614681)

Комментарий исходника

```
Determines if the container has specs with valid captures for all of the specified definitions.

@param InCaptureDefsToCheck	Capture definitions to check for

@return True if the container has valid capture attributes for all of the specified definitions, false if it does not
```

<a id="sym-617448"></a>

## FGameplayEffectAttributeCaptureSpecContainer::HasNonSnapshottedAttributes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 978 · prototype

```
UE_API bool FGameplayEffectAttributeCaptureSpecContainer::HasNonSnapshottedAttributes() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614682)

Комментарий исходника

```
Returns whether the container has at least one spec w/o snapshotted attributes
```

<a id="sym-617449"></a>

## FGameplayEffectAttributeCaptureSpecContainer::RegisterLinkedAggregatorCallbacks

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 981 · prototype

```
UE_API void FGameplayEffectAttributeCaptureSpecContainer::RegisterLinkedAggregatorCallbacks(FActiveGameplayEffectHandle Handle) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614683)

Комментарий исходника

```
Registers any linked aggregators to notify this active handle if they are dirtied
```

<a id="sym-617450"></a>

## FGameplayEffectAttributeCaptureSpecContainer::UnregisterLinkedAggregatorCallbacks

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 984 · prototype

```
UE_API void FGameplayEffectAttributeCaptureSpecContainer::UnregisterLinkedAggregatorCallbacks(FActiveGameplayEffectHandle Handle) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614684)

Комментарий исходника

```
Unregisters any linked aggregators from notifying this active handle if they are dirtied
```

<a id="sym-617451"></a>

## FGameplayEffectAttributeCaptureSpecContainer::SwapAggregator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 987 · prototype

```
UE_API void FGameplayEffectAttributeCaptureSpecContainer::SwapAggregator(FAggregatorRef From,FAggregatorRef To)
```

[Разбор связанной реализации](symbols-0615.md#sym-614685)

Комментарий исходника

```
Swaps any internal references From aggregator To aggregator. Used when cloning
```

<a id="sym-617452"></a>

## FGameplayEffectSpec::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1016 · prototype

```
FGameplayEffectSpec::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-617453"></a>

## FGameplayEffectSpec::FGameplayEffectSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1024 · prototype

```
UE_API FGameplayEffectSpec::FGameplayEffectSpec(const UGameplayEffect * InDef,const FGameplayEffectContextHandle & InEffectContext,float Level=FGameplayEffectConstants::INVALID_LEVEL)
```

[Разбор связанной реализации](symbols-0615.md#sym-614604)

<a id="sym-617454"></a>

## FGameplayEffectSpec::FGameplayEffectSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1026 · prototype

```
UE_API FGameplayEffectSpec::FGameplayEffectSpec(const FGameplayEffectSpec & Other)
```

[Разбор связанной реализации](symbols-0615.md#sym-614605)

<a id="sym-617455"></a>

## FGameplayEffectSpec::FGameplayEffectSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1028 · prototype

```
UE_API FGameplayEffectSpec::FGameplayEffectSpec(const FGameplayEffectSpec & Other,const FGameplayEffectContextHandle & InEffectContext)
```

[Разбор связанной реализации](symbols-0615.md#sym-614606)

<a id="sym-617456"></a>

## FGameplayEffectSpec::FGameplayEffectSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1030 · prototype

```
UE_API FGameplayEffectSpec::FGameplayEffectSpec(FGameplayEffectSpec && Other)
```

[Разбор связанной реализации](symbols-0615.md#sym-614607)

<a id="sym-617457"></a>

## FGameplayEffectSpec::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1032 · prototype

```
UE_API FGameplayEffectSpec & FGameplayEffectSpec::operator =(FGameplayEffectSpec && Other)
```

[Разбор связанной реализации](symbols-0615.md#sym-614608)

<a id="sym-617458"></a>

## FGameplayEffectSpec::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1034 · prototype

```
UE_API FGameplayEffectSpec & FGameplayEffectSpec::operator =(const FGameplayEffectSpec & Other)
```

[Разбор связанной реализации](symbols-0615.md#sym-614609)

<a id="sym-617459"></a>

## FGameplayEffectSpec::Initialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1037 · prototype

```
UE_API void FGameplayEffectSpec::Initialize(const UGameplayEffect * InDef,const FGameplayEffectContextHandle & InEffectContext,float Level=FGameplayEffectConstants::INVALID_LEVEL)
```

[Разбор связанной реализации](symbols-0615.md#sym-614612)

Комментарий исходника

```
Can be called manually but it is preferred to use the 3 parameter constructor
```

<a id="sym-617460"></a>

## FGameplayEffectSpec::InitializeFromLinkedSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1040 · prototype

```
UE_API void FGameplayEffectSpec::InitializeFromLinkedSpec(const UGameplayEffect * InDef,const FGameplayEffectSpec & OriginalSpec)
```

[Разбор связанной реализации](symbols-0615.md#sym-614613)

Комментарий исходника

```
Initialize the spec as a linked spec. The original spec's context is preserved except for the original GE asset tags, which are stripped out
```

<a id="sym-617461"></a>

## FGameplayEffectSpec::CopySetByCallerMagnitudes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1043 · prototype

```
UE_API void FGameplayEffectSpec::CopySetByCallerMagnitudes(const FGameplayEffectSpec & OriginalSpec)
```

[Разбор связанной реализации](symbols-0615.md#sym-614614)

Комментарий исходника

```
Copies SetbyCallerMagnitudes from OriginalSpec into this
```

<a id="sym-617462"></a>

## FGameplayEffectSpec::MergeSetByCallerMagnitudes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1046 · prototype

```
UE_API void FGameplayEffectSpec::MergeSetByCallerMagnitudes(const TMap<FGameplayTag,float> & Magnitudes)
```

[Разбор связанной реализации](symbols-0615.md#sym-614615)

Комментарий исходника

```
Copies SetbuCallerMagnitudes, but only if magnitudes don't exist in our map (slower but preserves data)
```

<a id="sym-617463"></a>

## FGameplayEffectSpec::HasValidCapturedAttributes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1055 · prototype

```
UE_API bool FGameplayEffectSpec::HasValidCapturedAttributes(const TArray<FGameplayEffectAttributeCaptureDefinition> & InCaptureDefsToCheck) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614637)

Комментарий исходника

```
Determines if the spec has capture specs with valid captures for all of the specified definitions.

@param InCaptureDefsToCheck	Capture definitions to check for

@return True if the container has valid capture attributes for all of the specified definitions, false if it does not
```

<a id="sym-617464"></a>

## FGameplayEffectSpec::GetModifiedAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1058 · prototype

```
UE_API const FGameplayEffectModifiedAttribute * FGameplayEffectSpec::GetModifiedAttribute(const FGameplayAttribute & Attribute) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614641)

Комментарий исходника

```
Looks for an existing modified attribute struct, may return NULL
```

<a id="sym-617465"></a>

## FGameplayEffectSpec::GetModifiedAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1059 · prototype

```
UE_API FGameplayEffectModifiedAttribute * FGameplayEffectSpec::GetModifiedAttribute(const FGameplayAttribute & Attribute)
```

[Разбор связанной реализации](symbols-0615.md#sym-614642)

<a id="sym-617466"></a>

## FGameplayEffectSpec::AddModifiedAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1062 · prototype

```
UE_API FGameplayEffectModifiedAttribute * FGameplayEffectSpec::AddModifiedAttribute(const FGameplayAttribute & Attribute)
```

[Разбор связанной реализации](symbols-0615.md#sym-614645)

Комментарий исходника

```
Adds a new modified attribute struct, will always add so check to see if it exists first
```

<a id="sym-617467"></a>

## FGameplayEffectSpec::AttemptCalculateDurationFromDef

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1071 · prototype

```
UE_API bool FGameplayEffectSpec::AttemptCalculateDurationFromDef(OUT float & OutDefDuration) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614621)

Комментарий исходника

```
Helper function to attempt to calculate the duration of the spec from its GE definition

@param OutDefDuration	Computed duration of the spec from its GE definition; Not the actual duration of the spec

@return True if the calculation was successful, false if it was not
```

<a id="sym-617468"></a>

## FGameplayEffectSpec::AttemptCalculateMaxDurationFromDef

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1080 · prototype

```
UE_API bool FGameplayEffectSpec::AttemptCalculateMaxDurationFromDef(OUT float & OutDefMaxDuration) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614622)

Комментарий исходника

```
Helper function to attempt to calculate the maximum duration of the spec from its GE definition

@param OutDefMaxDuration	Computed max duration of the spec from its GE definition

@return True if the calculation was successful, false if it was not
```

<a id="sym-617469"></a>

## FGameplayEffectSpec::SetDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1083 · prototype

```
UE_API void FGameplayEffectSpec::SetDuration(float NewDuration,bool bLockDuration)
```

[Разбор связанной реализации](symbols-0615.md#sym-614626)

Комментарий исходника

```
Sets duration. This should only be called as the GameplayEffect is being created and applied; Ignores calls after attribute capture
```

<a id="sym-617470"></a>

## FGameplayEffectSpec::GetDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1085 · prototype

```
UE_API float FGameplayEffectSpec::GetDuration() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614625)

<a id="sym-617471"></a>

## FGameplayEffectSpec::GetPeriod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1088 · prototype

```
UE_API float FGameplayEffectSpec::GetPeriod() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614631)

Комментарий исходника

```
Returns the Period for the effect. If DurationPolicy is Instant this will forcibly return NO_PERIOD
```

<a id="sym-617472"></a>

## FGameplayEffectSpec::SetStackCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1091 · prototype

```
UE_API void FGameplayEffectSpec::SetStackCount(int32 NewStackCount)
```

[Разбор связанной реализации](symbols-0615.md#sym-614632)

Комментарий исходника

```
Sets the stack count for this GE to NewStackCount if stacking is supported.
```

<a id="sym-617473"></a>

## FGameplayEffectSpec::GetStackCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1094 · prototype

```
UE_API int32 FGameplayEffectSpec::GetStackCount() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614633)

Комментарий исходника

```
Returns the stack count for this GE spec.
```

<a id="sym-617474"></a>

## FGameplayEffectSpec::SetContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1097 · prototype

```
UE_API void FGameplayEffectSpec::SetContext(FGameplayEffectContextHandle NewEffectContext,bool bSkipRecaptureSourceActorTags=false)
```

[Разбор связанной реализации](symbols-0615.md#sym-614646)

Комментарий исходника

```
Set the context info: who and where this spec came from.
```

<a id="sym-617475"></a>

## FGameplayEffectSpec::GetContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1099 · function

```
FGameplayEffectContextHandle FGameplayEffectSpec::GetContext() const
```

AST · строки 1099–1102

```
1101 Возвращает EffectContext
```

<a id="sym-617476"></a>

## FGameplayEffectSpec::GetAllGrantedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1105 · prototype

```
UE_API void FGameplayEffectSpec::GetAllGrantedTags(OUT FGameplayTagContainer & OutContainer) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614647)

Комментарий исходника

```
Appends all tags granted by this gameplay effect spec
```

<a id="sym-617477"></a>

## FGameplayEffectSpec::GetAllBlockedAbilityTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1108 · prototype

```
UE_API void FGameplayEffectSpec::GetAllBlockedAbilityTags(OUT FGameplayTagContainer & OutContainer) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614648)

Комментарий исходника

```
Appends all blocked ability tags granted by this gameplay effect spec
```

<a id="sym-617478"></a>

## FGameplayEffectSpec::GetAllAssetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1111 · prototype

```
UE_API void FGameplayEffectSpec::GetAllAssetTags(OUT FGameplayTagContainer & OutContainer) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614649)

Комментарий исходника

```
Appends all tags that apply to this gameplay effect spec
```

<a id="sym-617479"></a>

## FGameplayEffectSpec::SetSetByCallerMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1114 · prototype

```
UE_API void FGameplayEffectSpec::SetSetByCallerMagnitude(FName DataName,float Magnitude)
```

[Разбор связанной реализации](symbols-0615.md#sym-614650)

Комментарий исходника

```
Sets the magnitude of a SetByCaller modifier
```

<a id="sym-617480"></a>

## FGameplayEffectSpec::SetSetByCallerMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1117 · prototype

```
UE_API void FGameplayEffectSpec::SetSetByCallerMagnitude(FGameplayTag DataTag,float Magnitude)
```

[Разбор связанной реализации](symbols-0615.md#sym-614651)

Комментарий исходника

```
Sets the magnitude of a SetByCaller modifier
```

<a id="sym-617481"></a>

## FGameplayEffectSpec::GetSetByCallerMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1120 · prototype

```
UE_API float FGameplayEffectSpec::GetSetByCallerMagnitude(FName DataName,bool WarnIfNotFound=true,float DefaultIfNotFound=0.f) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614652)

Комментарий исходника

```
Returns the magnitude of a SetByCaller modifier. Will return 0.f and Warn if the magnitude has not been set.
```

<a id="sym-617482"></a>

## FGameplayEffectSpec::GetSetByCallerMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1123 · prototype

```
UE_API float FGameplayEffectSpec::GetSetByCallerMagnitude(FGameplayTag DataTag,bool WarnIfNotFound=true,float DefaultIfNotFound=0.f) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614653)

Комментарий исходника

```
Returns the magnitude of a SetByCaller modifier. Will return 0.f and Warn if the magnitude has not been set.
```

<a id="sym-617483"></a>

## FGameplayEffectSpec::SetLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1125 · prototype

```
UE_API void FGameplayEffectSpec::SetLevel(float InLevel)
```

[Разбор связанной реализации](symbols-0615.md#sym-614623)

<a id="sym-617484"></a>

## FGameplayEffectSpec::GetLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1127 · prototype

```
UE_API float FGameplayEffectSpec::GetLevel() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614624)

<a id="sym-617485"></a>

## FGameplayEffectSpec::PrintAll

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1129 · prototype

```
UE_API void FGameplayEffectSpec::PrintAll() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615032)

<a id="sym-617486"></a>

## FGameplayEffectSpec::ToSimpleString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1131 · prototype

```
UE_API FString FGameplayEffectSpec::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615033)

<a id="sym-617487"></a>

## FGameplayEffectSpec::GetEffectContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1133 · function

```
const FGameplayEffectContextHandle & FGameplayEffectSpec::GetEffectContext() const
```

Границы Ctags · строки 1133–1136

```
1135 Возвращает EffectContext
```

<a id="sym-617488"></a>

## FGameplayEffectSpec::DuplicateEffectContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1138 · function

```
void FGameplayEffectSpec::DuplicateEffectContext()
```

AST · строки 1138–1141

```
1140 Записывает в EffectContext значение EffectContext.Duplicate()
```

<a id="sym-617489"></a>

## FGameplayEffectSpec::CaptureAttributeDataFromTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1143 · prototype

```
UE_API void FGameplayEffectSpec::CaptureAttributeDataFromTarget(UAbilitySystemComponent * TargetAbilitySystemComponent)
```

[Разбор связанной реализации](symbols-0615.md#sym-614617)

<a id="sym-617490"></a>

## FGameplayEffectSpec::GetModifierMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1154 · prototype

```
UE_API float FGameplayEffectSpec::GetModifierMagnitude(int32 ModifierIdx,bool bFactorInStackCount) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614634)

Комментарий исходника

```
Get the computed magnitude of the modifier on the spec with the specified index

@param ModifierIdx			Modifier to get
@param bFactorInStackCount	If true, the calculation will include the stack count

@return Computed magnitude
```

<a id="sym-617491"></a>

## FGameplayEffectSpec::GetModifierMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1163 · prototype

```
UE_API float FGameplayEffectSpec::GetModifierMagnitude(int32 ModifierIdx) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614635)

Комментарий исходника

```
Get the computed magnitude of the modifier on the spec with the specified index

@param ModifierIdx			Modifier to get

@return Computed magnitude
```

<a id="sym-617492"></a>

## FGameplayEffectSpec::CalculateModifierMagnitudes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1166 · prototype

```
UE_API void FGameplayEffectSpec::CalculateModifierMagnitudes()
```

[Разбор связанной реализации](symbols-0615.md#sym-614636)

Комментарий исходника

```
Fills out the modifier magnitudes inside the Modifier Specs
```

<a id="sym-617493"></a>

## FGameplayEffectSpec::RecaptureAttributeDataForClone

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1169 · prototype

```
UE_API void FGameplayEffectSpec::RecaptureAttributeDataForClone(UAbilitySystemComponent * OriginalASC,UAbilitySystemComponent * NewASC)
```

[Разбор связанной реализации](symbols-0615.md#sym-614638)

Комментарий исходника

```
Recapture attributes from source and target for cloning
```

<a id="sym-617494"></a>

## FGameplayEffectSpec::RecaptureSourceActorTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1172 · prototype

```
UE_API void FGameplayEffectSpec::RecaptureSourceActorTags()
```

[Разбор связанной реализации](symbols-0615.md#sym-614619)

Комментарий исходника

```
Recaptures source actor tags of this spec without modifying anything else
```

<a id="sym-617495"></a>

## FGameplayEffectSpec::SetupAttributeCaptureDefinitions

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1175 · prototype

```
UE_API void FGameplayEffectSpec::SetupAttributeCaptureDefinitions()
```

[Разбор связанной реализации](symbols-0615.md#sym-614616)

Комментарий исходника

```
Helper function to initialize all of the capture definitions required by the spec
```

<a id="sym-617496"></a>

## FGameplayEffectSpec::CalculateModifiedDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1178 · prototype

```
UE_API float FGameplayEffectSpec::CalculateModifiedDuration() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614627)

Комментарий исходника

```
Helper function that returns the duration after applying relevant modifiers from the source and target ability system components
```

<a id="sym-617497"></a>

## FGameplayEffectSpec::AddDynamicAssetTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1181 · prototype

```
UE_API void FGameplayEffectSpec::AddDynamicAssetTag(const FGameplayTag & TagToAdd)
```

[Разбор связанной реализации](symbols-0615.md#sym-614628)

Комментарий исходника

```
Dynamically add an asset tag not originally from the source GE definition; Added to DynamicAssetTags as well as injected into the captured source spec tags
```

<a id="sym-617498"></a>

## FGameplayEffectSpec::AppendDynamicAssetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1184 · prototype

```
UE_API void FGameplayEffectSpec::AppendDynamicAssetTags(const FGameplayTagContainer & TagsToAppend)
```

[Разбор связанной реализации](symbols-0615.md#sym-614629)

Комментарий исходника

```
Dynamically append asset tags not originally from the source GE definition; Added to DynamicAssetTags as well as injected into the captured source spec tags
```

<a id="sym-617499"></a>

## FGameplayEffectSpec::GetDynamicAssetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1187 · prototype

```
UE_API const FGameplayTagContainer & FGameplayEffectSpec::GetDynamicAssetTags() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614630)

Комментарий исходника

```
Simple const accessor to the dynamic asset tags
```

<a id="sym-617500"></a>

## FGameplayEffectSpec::GrabVisLogStatus

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1190 · prototype

```
UE_API FVisualLogStatusCategory FGameplayEffectSpec::GrabVisLogStatus() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614639)

<a id="sym-617501"></a>

## FGameplayEffectSpec::CaptureDataFromSource

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1195 · prototype

```
UE_API void FGameplayEffectSpec::CaptureDataFromSource(bool bSkipRecaptureSourceActorTags=false)
```

[Разбор связанной реализации](symbols-0615.md#sym-614618)

<a id="sym-617502"></a>

## FGameplayEffectSpec::AttemptCalculateDurationRelatedMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1198 · prototype

```
UE_API bool FGameplayEffectSpec::AttemptCalculateDurationRelatedMagnitude(const FGameplayEffectModifierMagnitude & MagnitudeDef,OUT float & OutDurationValue) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614620)

Комментарий исходника

```
Attempts to calculate a duration-related magnitude. Helper function to allow reuse between Duration and MaxDuration.
```

<a id="sym-617503"></a>

## FGameplayEffectSpecForRPC::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1298 · prototype

```
FGameplayEffectSpecForRPC::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-617504"></a>

## FGameplayEffectSpecForRPC::FGameplayEffectSpecForRPC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1302 · prototype

```
UE_API FGameplayEffectSpecForRPC::FGameplayEffectSpecForRPC(const FGameplayEffectSpec & InSpec)
```

[Разбор связанной реализации](symbols-0615.md#sym-614611)

<a id="sym-617505"></a>

## FGameplayEffectSpecForRPC::GetContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1326 · function

```
FGameplayEffectContextHandle FGameplayEffectSpecForRPC::GetContext() const
```

AST · строки 1326–1329

```
1328 Возвращает EffectContext
```

<a id="sym-617506"></a>

## FGameplayEffectSpecForRPC::GetLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1331 · function

```
float FGameplayEffectSpecForRPC::GetLevel() const
```

AST · строки 1331–1334

```
1333 Возвращает Level
```

<a id="sym-617507"></a>

## FGameplayEffectSpecForRPC::GetAbilityLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1336 · function

```
float FGameplayEffectSpecForRPC::GetAbilityLevel() const
```

AST · строки 1336–1339

```
1338 Возвращает AbilityLevel
```

<a id="sym-617508"></a>

## FGameplayEffectSpecForRPC::ToSimpleString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1341 · prototype

```
UE_API FString FGameplayEffectSpecForRPC::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614644)

<a id="sym-617509"></a>

## FGameplayEffectSpecForRPC::GetModifiedAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1343 · prototype

```
UE_API const FGameplayEffectModifiedAttribute * FGameplayEffectSpecForRPC::GetModifiedAttribute(const FGameplayAttribute & Attribute) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614643)

<a id="sym-617510"></a>

## FActiveGameplayEffect::FActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1363 · prototype

```
GENERATED_USTRUCT_BODY () FActiveGameplayEffect::FActiveGameplayEffect()
```

Явное объявление · строки 1363–1363

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-617511"></a>

## FActiveGameplayEffect::FActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1364 · prototype

```
UE_API FActiveGameplayEffect::FActiveGameplayEffect(FActiveGameplayEffectHandle InHandle,const FGameplayEffectSpec & InSpec,float CurrentWorldTime,float InStartServerWorldTime,FPredictionKey InPredictionKey)
```

[Разбор связанной реализации](symbols-0615.md#sym-614688)

<a id="sym-617512"></a>

## FActiveGameplayEffect::FActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1367 · prototype

```
UE_API FActiveGameplayEffect::FActiveGameplayEffect(const FActiveGameplayEffect & Other)
```

[Разбор связанной реализации](symbols-0615.md#sym-614686)

Комментарий исходника

```
These need to be defined because we need to omit PendingNext from move operations and the base class isn't trivially copyable
```

<a id="sym-617513"></a>

## FActiveGameplayEffect::FActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1368 · prototype

```
UE_API FActiveGameplayEffect::FActiveGameplayEffect(FActiveGameplayEffect && Other)
```

[Разбор связанной реализации](symbols-0615.md#sym-614687)

<a id="sym-617514"></a>

## FActiveGameplayEffect::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1369 · prototype

```
UE_API FActiveGameplayEffect & FActiveGameplayEffect::operator =(FActiveGameplayEffect && other)
```

[Разбор связанной реализации](symbols-0615.md#sym-614689)

<a id="sym-617515"></a>

## FActiveGameplayEffect::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1370 · prototype

```
UE_API FActiveGameplayEffect & FActiveGameplayEffect::operator =(const FActiveGameplayEffect & other)
```

[Разбор связанной реализации](symbols-0615.md#sym-614690)

<a id="sym-617516"></a>

## FActiveGameplayEffect::GetTimeRemaining

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1372 · function

```
float FActiveGameplayEffect::GetTimeRemaining(float WorldTime) const
```

AST · строки 1372–1376

```
1374 Объявляет — float Duration = GetDuration();
1375 Возвращает (Duration == FGameplayEffectConstants::INFINITE_DURATION ? -1.f : Duration - (WorldTime - StartWorldTime))
```

<a id="sym-617517"></a>

## FActiveGameplayEffect::GetDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1378 · function

```
float FActiveGameplayEffect::GetDuration() const
```

Возвращает результат Spec.GetDuration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1378–1381

```
1380 Возвращает Spec.GetDuration()
```

<a id="sym-617518"></a>

## FActiveGameplayEffect::GetPeriod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1383 · function

```
float FActiveGameplayEffect::GetPeriod() const
```

Возвращает результат Spec.GetPeriod без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1383–1386

```
1385 Возвращает Spec.GetPeriod()
```

<a id="sym-617519"></a>

## FActiveGameplayEffect::GetEndTime

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1388 · function

```
float FActiveGameplayEffect::GetEndTime() const
```

AST · строки 1388–1392

```
1390 Объявляет — float Duration = GetDuration();
1391 Возвращает (Duration == FGameplayEffectConstants::INFINITE_DURATION ? -1.f : Duration + StartWorldTime)
```

<a id="sym-617520"></a>

## FActiveGameplayEffect::PrintAll

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1394 · prototype

```
UE_API void FActiveGameplayEffect::PrintAll() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615031)

<a id="sym-617521"></a>

## FActiveGameplayEffect::PreReplicatedRemove

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1396 · prototype

```
UE_API void FActiveGameplayEffect::PreReplicatedRemove(const struct FActiveGameplayEffectsContainer & InArray)
```

[Разбор связанной реализации](symbols-0615.md#sym-614691)

<a id="sym-617522"></a>

## FActiveGameplayEffect::PostReplicatedAdd

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1397 · prototype

```
UE_API void FActiveGameplayEffect::PostReplicatedAdd(const struct FActiveGameplayEffectsContainer & InArray)
```

[Разбор связанной реализации](symbols-0615.md#sym-614692)

<a id="sym-617523"></a>

## FActiveGameplayEffect::PostReplicatedChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1398 · prototype

```
UE_API void FActiveGameplayEffect::PostReplicatedChange(const struct FActiveGameplayEffectsContainer & InArray)
```

[Разбор связанной реализации](symbols-0615.md#sym-614693)

<a id="sym-617524"></a>

## FActiveGameplayEffect::GetDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1401 · prototype

```
UE_API FString FActiveGameplayEffect::GetDebugString()
```

[Разбор связанной реализации](symbols-0615.md#sym-614694)

Комментарий исходника

```
Debug string used by Fast Array serialization
```

<a id="sym-617525"></a>

## FActiveGameplayEffect::RecomputeStartWorldTime

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1404 · prototype

```
UE_API void FActiveGameplayEffect::RecomputeStartWorldTime(const FActiveGameplayEffectsContainer & InArray)
```

[Разбор связанной реализации](symbols-0615.md#sym-614695)

Комментарий исходника

```
Refreshes the cached StartWorldTime for this effect. To be used when the server/client world time delta changes significantly to keep the start time in sync.
```

<a id="sym-617526"></a>

## FActiveGameplayEffect::RecomputeStartWorldTime

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1407 · prototype

```
UE_API void FActiveGameplayEffect::RecomputeStartWorldTime(const float WorldTime,const float ServerWorldTime)
```

[Разбор связанной реализации](symbols-0615.md#sym-614696)

Комментарий исходника

```
Refreshes the cached StartWorldTime for this effect. To be used when the server/client world time delta changes significantly to keep the start time in sync.
```

<a id="sym-617527"></a>

## FActiveGameplayEffect::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1409 · function

```
bool FActiveGameplayEffect::operator ==(const FActiveGameplayEffect & Other)
```

Результат определяет оператор == для левого операнда Handle и правого операнда Other.Handle.

AST · строки 1409–1412

```
1411 Возвращает Handle == Other.Handle
```

<a id="sym-617528"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1466 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FActiveGameplayEffectQueryCustomMatch,const FActiveGameplayEffect &)
```

Явное объявление · строки 1466–1466

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FActiveGameplayEffectQueryCustomMatch,const FActiveGameplayEffect &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-617529"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1467 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FActiveGameplayEffectQueryCustomMatch_Dynamic,FActiveGameplayEffect,Effect,bool &,bMatches)
```

Явное объявление · строки 1467–1467

```
Объявляет одноадресный делегат. Аргументы объявления — (FActiveGameplayEffectQueryCustomMatch_Dynamic,FActiveGameplayEffect,Effect,bool &,bMatches). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-617530"></a>

## FGameplayEffectQuery::FGameplayEffectQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1477 · prototype

```
UE_API FGameplayEffectQuery::FGameplayEffectQuery()
```

[Разбор связанной реализации](symbols-0615.md#sym-614775)

Комментарий исходника

```
ctors and operators
```

<a id="sym-617531"></a>

## FGameplayEffectQuery::FGameplayEffectQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1478 · prototype

```
UE_API FGameplayEffectQuery::FGameplayEffectQuery(const FGameplayEffectQuery & Other)
```

[Разбор связанной реализации](symbols-0615.md#sym-614776)

<a id="sym-617532"></a>

## FGameplayEffectQuery::FGameplayEffectQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1479 · prototype

```
UE_API FGameplayEffectQuery::FGameplayEffectQuery(FActiveGameplayEffectQueryCustomMatch InCustomMatchDelegate)
```

[Разбор связанной реализации](symbols-0615.md#sym-614777)

<a id="sym-617533"></a>

## FGameplayEffectQuery::FGameplayEffectQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1480 · prototype

```
UE_API FGameplayEffectQuery::FGameplayEffectQuery(FGameplayEffectQuery && Other)
```

[Разбор связанной реализации](symbols-0615.md#sym-614778)

<a id="sym-617534"></a>

## FGameplayEffectQuery::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1481 · prototype

```
UE_API FGameplayEffectQuery & FGameplayEffectQuery::operator =(FGameplayEffectQuery && Other)
```

[Разбор связанной реализации](symbols-0615.md#sym-614779)

<a id="sym-617535"></a>

## FGameplayEffectQuery::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1482 · prototype

```
UE_API FGameplayEffectQuery & FGameplayEffectQuery::operator =(const FGameplayEffectQuery & Other)
```

[Разбор связанной реализации](symbols-0615.md#sym-614780)

<a id="sym-617536"></a>

## FGameplayEffectQuery::Matches

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1523 · prototype

```
UE_API bool FGameplayEffectQuery::Matches(const FActiveGameplayEffect & Effect) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614781)

Комментарий исходника

```
Returns true if Effect matches all specified criteria of this query, including CustomMatch delegates if bound. Returns false otherwise.
```

<a id="sym-617537"></a>

## FGameplayEffectQuery::Matches

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1528 · prototype

```
UE_API bool FGameplayEffectQuery::Matches(const FGameplayEffectSpec & Effect) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614782)

Комментарий исходника

```
Returns true if Effect matches all specified criteria of this query. This does NOT check FActiveGameplayEffectQueryCustomMatch since this is performed on the spec (possibly prior to applying).
Note: it would be reasonable to support a custom delegate that operated on the FGameplayEffectSpec itself.
```

<a id="sym-617538"></a>

## FGameplayEffectQuery::IsEmpty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1531 · prototype

```
UE_API bool FGameplayEffectQuery::IsEmpty() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614783)

Комментарий исходника

```
Returns true if the query is empty/default. E.g., it has no data set.
```

<a id="sym-617539"></a>

## FGameplayEffectQuery::MakeQuery_MatchAnyOwningTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1536 · prototype

```
UE_API FGameplayEffectQuery FGameplayEffectQuery::MakeQuery_MatchAnyOwningTags(const FGameplayTagContainer & InTags)
```

[Разбор связанной реализации](symbols-0615.md#sym-614784)

Комментарий исходника

```
Creates an effect query that will match if there are any common tags between the given tags and an ActiveGameplayEffect's owning tags
```

<a id="sym-617540"></a>

## FGameplayEffectQuery::MakeQuery_MatchAllOwningTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1538 · prototype

```
UE_API FGameplayEffectQuery FGameplayEffectQuery::MakeQuery_MatchAllOwningTags(const FGameplayTagContainer & InTags)
```

[Разбор связанной реализации](symbols-0615.md#sym-614785)

Комментарий исходника

```
Creates an effect query that will match if all of the given tags are in the ActiveGameplayEffect's owning tags
```

<a id="sym-617541"></a>

## FGameplayEffectQuery::MakeQuery_MatchNoOwningTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1540 · prototype

```
UE_API FGameplayEffectQuery FGameplayEffectQuery::MakeQuery_MatchNoOwningTags(const FGameplayTagContainer & InTags)
```

[Разбор связанной реализации](symbols-0615.md#sym-614786)

Комментарий исходника

```
Creates an effect query that will match if there are no common tags between the given tags and an ActiveGameplayEffect's owning tags
```

<a id="sym-617542"></a>

## FGameplayEffectQuery::MakeQuery_MatchAnyEffectTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1543 · prototype

```
UE_API FGameplayEffectQuery FGameplayEffectQuery::MakeQuery_MatchAnyEffectTags(const FGameplayTagContainer & InTags)
```

[Разбор связанной реализации](symbols-0615.md#sym-614787)

Комментарий исходника

```
Creates an effect query that will match if there are any common tags between the given tags and an ActiveGameplayEffect's tags
```

<a id="sym-617543"></a>

## FGameplayEffectQuery::MakeQuery_MatchAllEffectTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1545 · prototype

```
UE_API FGameplayEffectQuery FGameplayEffectQuery::MakeQuery_MatchAllEffectTags(const FGameplayTagContainer & InTags)
```

[Разбор связанной реализации](symbols-0615.md#sym-614788)

Комментарий исходника

```
Creates an effect query that will match if all of the given tags are in the ActiveGameplayEffect's tags
```

<a id="sym-617544"></a>

## FGameplayEffectQuery::MakeQuery_MatchNoEffectTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1547 · prototype

```
UE_API FGameplayEffectQuery FGameplayEffectQuery::MakeQuery_MatchNoEffectTags(const FGameplayTagContainer & InTags)
```

[Разбор связанной реализации](symbols-0615.md#sym-614789)

Комментарий исходника

```
Creates an effect query that will match if there are no common tags between the given tags and an ActiveGameplayEffect's tags
```

<a id="sym-617545"></a>

## FGameplayEffectQuery::MakeQuery_MatchAnySourceSpecTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1550 · prototype

```
UE_API FGameplayEffectQuery FGameplayEffectQuery::MakeQuery_MatchAnySourceSpecTags(const FGameplayTagContainer & InTags)
```

[Разбор связанной реализации](symbols-0615.md#sym-614790)

Комментарий исходника

```
Creates an effect query that will match if there are any common tags between the given tags and an ActiveGameplayEffect's source spec tags
```

<a id="sym-617546"></a>

## FGameplayEffectQuery::MakeQuery_MatchAllSourceSpecTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1552 · prototype

```
UE_API FGameplayEffectQuery FGameplayEffectQuery::MakeQuery_MatchAllSourceSpecTags(const FGameplayTagContainer & InTags)
```

[Разбор связанной реализации](symbols-0615.md#sym-614791)

Комментарий исходника

```
Creates an effect query that will match if all of the given tags are in the ActiveGameplayEffect's source spec tags
```

<a id="sym-617547"></a>

## FGameplayEffectQuery::MakeQuery_MatchNoSourceSpecTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1554 · prototype

```
UE_API FGameplayEffectQuery FGameplayEffectQuery::MakeQuery_MatchNoSourceSpecTags(const FGameplayTagContainer & InTags)
```

[Разбор связанной реализации](symbols-0615.md#sym-614792)

Комментарий исходника

```
Creates an effect query that will match if there are no common tags between the given tags and an ActiveGameplayEffect's source spec tags
```

<a id="sym-617548"></a>

## FGameplayEffectQuery::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1556 · prototype

```
UE_API bool FGameplayEffectQuery::operator ==(const FGameplayEffectQuery & Other) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614793)

<a id="sym-617549"></a>

## FGameplayEffectQuery::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1557 · prototype

```
UE_API bool FGameplayEffectQuery::operator !=(const FGameplayEffectQuery & Other) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614794)

<a id="sym-617550"></a>

## FActiveGameplayEffectQuery::FActiveGameplayEffectQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1572 · function

```
GENERATED_USTRUCT_BODY () FActiveGameplayEffectQuery::FActiveGameplayEffectQuery()
```

AST · строки 1572–1580

```
1573 Инициализирует — : OwningTagContainer(nullptr) , EffectTagContainer(nullptr) , OwningTagContainer_Rejection(nullptr) , EffectTagContainer_Rejection(nullptr) , EffectSource(nullptr) , EffectDef(nullptr)
1579 Пустое тело функции.
```

<a id="sym-617551"></a>

## FActiveGameplayEffectQuery::FActiveGameplayEffectQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1582 · function

```
FActiveGameplayEffectQuery::FActiveGameplayEffectQuery(const FGameplayTagContainer * InOwningTagContainer)
```

AST · строки 1582–1590

```
1583 Инициализирует — : OwningTagContainer(InOwningTagContainer) , EffectTagContainer(nullptr) , OwningTagContainer_Rejection(nullptr) , EffectTagContainer_Rejection(nullptr) , EffectSource(nullptr) , EffectDef(nullptr)
1589 Пустое тело функции.
```

<a id="sym-617552"></a>

## FActiveGameplayEffectQuery::Matches

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1596 · prototype

```
bool FActiveGameplayEffectQuery::Matches(const FActiveGameplayEffect & Effect) const
```

Комментарий исходника

```
Returns true if Effect matches the criteria of this query, which will be overridden by CustomMatch if it is bound. Returns false otherwise.
```

<a id="sym-617553"></a>

## FCustomModifierDependencyHandle::FCustomModifierDependencyHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1626 · function

```
FCustomModifierDependencyHandle::FCustomModifierDependencyHandle()
```

AST · строки 1626–1629

```
1627 Инициализирует — : ActiveEffectHandles() , ActiveDelegateHandle()
1629 Пустое тело функции.
```

<a id="sym-617554"></a>

## FActiveGameplayEffectsContainer::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1654 · prototype

```
FActiveGameplayEffectsContainer::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-617555"></a>

## FActiveGameplayEffectsContainer::FActiveGameplayEffectsContainer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1666 · prototype

```
UE_API FActiveGameplayEffectsContainer::FActiveGameplayEffectsContainer()
```

[Разбор связанной реализации](symbols-0615.md#sym-614697)

<a id="sym-617556"></a>

## FActiveGameplayEffectsContainer::~FActiveGameplayEffectsContainer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1667 · prototype

```
UE_API FActiveGameplayEffectsContainer::~FActiveGameplayEffectsContainer()
```

[Разбор связанной реализации](symbols-0615.md#sym-614698)

<a id="sym-617557"></a>

## FActiveGameplayEffectsContainer::DescribeSelfToVisLog

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1689 · prototype

```
UE_API void FActiveGameplayEffectsContainer::DescribeSelfToVisLog(FVisualLogEntry * Snapshot) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614772)

Комментарий исходника

```
Report our current state to the VisLog
```

<a id="sym-617558"></a>

## FActiveGameplayEffectsContainer::GetActiveGameplayEffectDataByAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1692 · prototype

```
UE_API void FActiveGameplayEffectsContainer::GetActiveGameplayEffectDataByAttribute(TMultiMap<FGameplayAttribute,FActiveGameplayEffectsContainer::DebugExecutedGameplayEffectData> & EffectMap) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614771)

<a id="sym-617559"></a>

## FActiveGameplayEffectsContainer::RegisterWithOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1694 · prototype

```
UE_API void FActiveGameplayEffectsContainer::RegisterWithOwner(UAbilitySystemComponent * Owner)
```

[Разбор связанной реализации](symbols-0615.md#sym-614700)

<a id="sym-617560"></a>

## FActiveGameplayEffectsContainer::ApplyGameplayEffectSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1696 · prototype

```
UE_API FActiveGameplayEffect * FActiveGameplayEffectsContainer::ApplyGameplayEffectSpec(const FGameplayEffectSpec & Spec,FPredictionKey & InPredictionKey,bool & bFoundExistingStackableGE)
```

[Разбор связанной реализации](symbols-0615.md#sym-614736)

<a id="sym-617561"></a>

## FActiveGameplayEffectsContainer::GetActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1698 · prototype

```
UE_API FActiveGameplayEffect * FActiveGameplayEffectsContainer::GetActiveGameplayEffect(const FActiveGameplayEffectHandle Handle)
```

[Разбор связанной реализации](symbols-0615.md#sym-614704)

<a id="sym-617562"></a>

## FActiveGameplayEffectsContainer::GetActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1700 · prototype

```
UE_API const FActiveGameplayEffect * FActiveGameplayEffectsContainer::GetActiveGameplayEffect(const FActiveGameplayEffectHandle Handle) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614705)

<a id="sym-617563"></a>

## FActiveGameplayEffectsContainer::PredictivelyExecuteEffectSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1707 · prototype

```
UE_API void FActiveGameplayEffectsContainer::PredictivelyExecuteEffectSpec(FGameplayEffectSpec & Spec,FPredictionKey PredictionKey,const bool bPredictGameplayCues=false)
```

[Разбор связанной реализации](symbols-0615.md#sym-614701)

Комментарий исходника

```
Predictively execute a given effect spec. Any attribute modifications and effect execution calculations in the effect will run and then if desired predict gameplay cues
@note: This method will not predictively run any conditional effects that may be set up in the effect that apply post execution and will only happen if/when this spec is
applied on the server. 

@note: WARNING: This will locally perform attribute changes on your client so beware.
```

<a id="sym-617564"></a>

## FActiveGameplayEffectsContainer::ExecuteActiveEffectsFrom

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1709 · prototype

```
UE_API void FActiveGameplayEffectsContainer::ExecuteActiveEffectsFrom(FGameplayEffectSpec & Spec,FPredictionKey PredictionKey=FPredictionKey ())
```

[Разбор связанной реализации](symbols-0615.md#sym-614702)

<a id="sym-617565"></a>

## FActiveGameplayEffectsContainer::ExecutePeriodicGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1711 · prototype

```
UE_API void FActiveGameplayEffectsContainer::ExecutePeriodicGameplayEffect(FActiveGameplayEffectHandle Handle)
```

[Разбор связанной реализации](symbols-0615.md#sym-614703)

<a id="sym-617566"></a>

## FActiveGameplayEffectsContainer::RemoveActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1713 · prototype

```
UE_API bool FActiveGameplayEffectsContainer::RemoveActiveGameplayEffect(FActiveGameplayEffectHandle Handle,int32 StacksToRemove,bool bPredictionRejected=false)
```

[Разбор связанной реализации](symbols-0615.md#sym-614739)

<a id="sym-617567"></a>

## FActiveGameplayEffectsContainer::GetGameplayEffectStartTimeAndDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1715 · prototype

```
UE_API void FActiveGameplayEffectsContainer::GetGameplayEffectStartTimeAndDuration(FActiveGameplayEffectHandle Handle,float & EffectStartTime,float & EffectDuration) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614721)

<a id="sym-617568"></a>

## FActiveGameplayEffectsContainer::GetGameplayEffectMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1717 · prototype

```
UE_API float FActiveGameplayEffectsContainer::GetGameplayEffectMagnitude(FActiveGameplayEffectHandle Handle,FGameplayAttribute Attribute) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614723)

<a id="sym-617569"></a>

## FActiveGameplayEffectsContainer::SetActiveGameplayEffectLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1719 · prototype

```
UE_API void FActiveGameplayEffectsContainer::SetActiveGameplayEffectLevel(FActiveGameplayEffectHandle ActiveHandle,int32 NewLevel)
```

[Разбор связанной реализации](symbols-0615.md#sym-614724)

<a id="sym-617570"></a>

## FActiveGameplayEffectsContainer::UpdateActiveGameplayEffectSetByCallerMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1728 · prototype

```
UE_API void FActiveGameplayEffectsContainer::UpdateActiveGameplayEffectSetByCallerMagnitude(FActiveGameplayEffectHandle ActiveHandle,const FGameplayTag & SetByCallerTag,float NewValue)
```

[Разбор связанной реализации](symbols-0615.md#sym-614725)

Комментарий исходника

```
Update a set-by-caller magnitude for the active effect to match the new value, if possible

@param ActiveHandle		Handle of the active effect to update
@param SetByCallerTag	Set-by-caller tag to update
@param NewValue			New value of the set-by-caller magnitude
```

<a id="sym-617571"></a>

## FActiveGameplayEffectsContainer::UpdateActiveGameplayEffectSetByCallerMagnitudes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1736 · prototype

```
UE_API void FActiveGameplayEffectsContainer::UpdateActiveGameplayEffectSetByCallerMagnitudes(FActiveGameplayEffectHandle ActiveHandle,const TMap<FGameplayTag,float> & NewSetByCallerValues)
```

[Разбор связанной реализации](symbols-0615.md#sym-614726)

Комментарий исходника

```
Update set-by-caller magnitudes for the active effect to match the new values, if possible; Replaces existing values

@param ActiveHandle			Handle of the active effect to update
@param NewSetByCallerValues	Map of set-by-caller tag to new magnitude
```

<a id="sym-617572"></a>

## FActiveGameplayEffectsContainer::SetAttributeBaseValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1738 · prototype

```
UE_API void FActiveGameplayEffectsContainer::SetAttributeBaseValue(FGameplayAttribute Attribute,float NewBaseValue)
```

[Разбор связанной реализации](symbols-0615.md#sym-614731)

<a id="sym-617573"></a>

## FActiveGameplayEffectsContainer::GetAttributeBaseValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1740 · prototype

```
UE_API float FActiveGameplayEffectsContainer::GetAttributeBaseValue(FGameplayAttribute Attribute) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614732)

<a id="sym-617574"></a>

## FActiveGameplayEffectsContainer::GetEffectContribution

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1742 · prototype

```
UE_API float FActiveGameplayEffectsContainer::GetEffectContribution(const FAggregatorEvaluateParameters & Parameters,FActiveGameplayEffectHandle ActiveHandle,FGameplayAttribute Attribute)
```

[Разбор связанной реализации](symbols-0615.md#sym-614733)

<a id="sym-617575"></a>

## FActiveGameplayEffectsContainer::ApplyModToAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1745 · prototype

```
UE_API void FActiveGameplayEffectsContainer::ApplyModToAttribute(const FGameplayAttribute & Attribute,TEnumAsByte<EGameplayModOp::Type> ModifierOp,float ModifierMagnitude,const FGameplayEffectModCallbackData * ModData=nullptr)
```

[Разбор связанной реализации](symbols-0615.md#sym-614735)

Комментарий исходника

```
Actually applies given mod to the attribute
```

<a id="sym-617576"></a>

## FActiveGameplayEffectsContainer::GetGameplayEffectSourceTagsFromHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1754 · prototype

```
UE_API const FGameplayTagContainer * FActiveGameplayEffectsContainer::GetGameplayEffectSourceTagsFromHandle(FActiveGameplayEffectHandle Handle) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614727)

Комментарий исходника

```
Get the source tags from the gameplay spec represented by the specified handle, if possible

@param Handle	Handle of the gameplay effect to retrieve source tags from

@return Source tags from the gameplay spec represented by the handle, if possible
```

<a id="sym-617577"></a>

## FActiveGameplayEffectsContainer::GetGameplayEffectTargetTagsFromHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1763 · prototype

```
UE_API const FGameplayTagContainer * FActiveGameplayEffectsContainer::GetGameplayEffectTargetTagsFromHandle(FActiveGameplayEffectHandle Handle) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614728)

Комментарий исходника

```
Get the target tags from the gameplay spec represented by the specified handle, if possible

@param Handle	Handle of the gameplay effect to retrieve target tags from

@return Target tags from the gameplay spec represented by the handle, if possible
```

<a id="sym-617578"></a>

## FActiveGameplayEffectsContainer::CaptureAttributeForGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1770 · prototype

```
UE_API void FActiveGameplayEffectsContainer::CaptureAttributeForGameplayEffect(OUT FGameplayEffectAttributeCaptureSpec & OutCaptureSpec)
```

[Разбор связанной реализации](symbols-0615.md#sym-614729)

Комментарий исходника

```
Populate the specified capture spec with the data necessary to capture an attribute from the container

@param OutCaptureSpec	[OUT] Capture spec to populate with captured data
```

<a id="sym-617579"></a>

## FActiveGameplayEffectsContainer::PrintAllGameplayEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1772 · prototype

```
UE_API void FActiveGameplayEffectsContainer::PrintAllGameplayEffects() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615030)

<a id="sym-617580"></a>

## FActiveGameplayEffectsContainer::GetNumGameplayEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1779 · function

```
int32 FActiveGameplayEffectsContainer::GetNumGameplayEffects() const
```

AST · строки 1779–1791

```
1781 Объявляет — int32 NumPending = 0;
1782 Объявляет — FActiveGameplayEffect* PendingGameplayEffect = PendingGameplayEffectHead;
1783 Объявляет — FActiveGameplayEffect* Stop = *PendingGameplayEffectNext;
1784 Цикл с условием — while (PendingGameplayEffect && PendingGameplayEffect != Stop)
1786   Операция — ++NumPending
1787   Записывает в PendingGameplayEffect значение PendingGameplayEffect->PendingNext
1790 Возвращает GameplayEffects_Internal.Num() + NumPending
```

<a id="sym-617581"></a>

## FActiveGameplayEffectsContainer::CheckDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1793 · prototype

```
UE_API void FActiveGameplayEffectsContainer::CheckDuration(FActiveGameplayEffectHandle Handle)
```

[Разбор связанной реализации](symbols-0615.md#sym-614755)

<a id="sym-617582"></a>

## FActiveGameplayEffectsContainer::GetReplicationCondition

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1796 · prototype

```
UE_API ELifetimeCondition FActiveGameplayEffectsContainer::GetReplicationCondition() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614748)

Комментарий исходника

```
Returns which ELifetimeCondition can be used for this instance to replicate to relevant connections. This can be used to change the condition if the property is set to use COND_Dynamic in an object's GetLifetimeReplicatedProps implementation.
```

<a id="sym-617583"></a>

## FActiveGameplayEffectsContainer::SetIsUsingReplicationCondition

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1799 · function

```
void FActiveGameplayEffectsContainer::SetIsUsingReplicationCondition(bool bInIsUsingReplicationCondition)
```

Выполняет присваивание bIsUsingReplicationCondition из bInIsUsingReplicationCondition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1799–1799

```
1799 Записывает в bIsUsingReplicationCondition значение bInIsUsingReplicationCondition
```

<a id="sym-617584"></a>

## FActiveGameplayEffectsContainer::IsUsingReplicationCondition

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1802 · function

```
bool FActiveGameplayEffectsContainer::IsUsingReplicationCondition() const
```

AST · строки 1802–1802

```
1802 Возвращает bIsUsingReplicationCondition
```

<a id="sym-617585"></a>

## FActiveGameplayEffectsContainer::NetDeltaSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1804 · prototype

```
UE_API bool FActiveGameplayEffectsContainer::NetDeltaSerialize(FNetDeltaSerializeInfo & DeltaParms)
```

[Разбор связанной реализации](symbols-0615.md#sym-614749)

<a id="sym-617586"></a>

## FActiveGameplayEffectsContainer::Uninitialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1806 · prototype

```
UE_API void FActiveGameplayEffectsContainer::Uninitialize()
```

[Разбор связанной реализации](symbols-0615.md#sym-614751)

<a id="sym-617587"></a>

## FActiveGameplayEffectsContainer::CanApplyAttributeModifiers

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1808 · prototype

```
UE_API bool FActiveGameplayEffectsContainer::CanApplyAttributeModifiers(const UGameplayEffect * GameplayEffect,float Level,const FGameplayEffectContextHandle & EffectContext)
```

[Разбор связанной реализации](symbols-0615.md#sym-614756)

<a id="sym-617588"></a>

## FActiveGameplayEffectsContainer::GetActiveEffectsTimeRemaining

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1810 · prototype

```
UE_API TArray<float> FActiveGameplayEffectsContainer::GetActiveEffectsTimeRemaining(const FGameplayEffectQuery & Query) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614757)

<a id="sym-617589"></a>

## FActiveGameplayEffectsContainer::GetActiveEffectsDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1812 · prototype

```
UE_API TArray<float> FActiveGameplayEffectsContainer::GetActiveEffectsDuration(const FGameplayEffectQuery & Query) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614758)

<a id="sym-617590"></a>

## FActiveGameplayEffectsContainer::GetActiveEffectsTimeRemainingAndDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1814 · prototype

```
UE_API TArray<TPair<float,float>> FActiveGameplayEffectsContainer::GetActiveEffectsTimeRemainingAndDuration(const FGameplayEffectQuery & Query) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614759)

<a id="sym-617591"></a>

## FActiveGameplayEffectsContainer::GetActiveEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1816 · prototype

```
UE_API TArray<FActiveGameplayEffectHandle> FActiveGameplayEffectsContainer::GetActiveEffects(const FGameplayEffectQuery & Query) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614760)

<a id="sym-617592"></a>

## FActiveGameplayEffectsContainer::GetActiveEffectsEndTime

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1818 · prototype

```
UE_API float FActiveGameplayEffectsContainer::GetActiveEffectsEndTime(const FGameplayEffectQuery & Query,TArray<AActor * > & Instigators) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614761)

<a id="sym-617593"></a>

## FActiveGameplayEffectsContainer::GetActiveEffectsEndTimeAndDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1819 · prototype

```
UE_API bool FActiveGameplayEffectsContainer::GetActiveEffectsEndTimeAndDuration(const FGameplayEffectQuery & Query,float & EndTime,float & Duration,TArray<AActor * > & Instigators) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614762)

<a id="sym-617594"></a>

## FActiveGameplayEffectsContainer::GetAllActiveEffectHandles

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1822 · prototype

```
UE_API TArray<FActiveGameplayEffectHandle> FActiveGameplayEffectsContainer::GetAllActiveEffectHandles() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614763)

Комментарий исходника

```
Returns an array of all of the active gameplay effect handles
```

<a id="sym-617595"></a>

## FActiveGameplayEffectsContainer::ModifyActiveEffectStartTime

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1824 · prototype

```
UE_API void FActiveGameplayEffectsContainer::ModifyActiveEffectStartTime(FActiveGameplayEffectHandle Handle,float StartTimeDiff)
```

[Разбор связанной реализации](symbols-0615.md#sym-614764)

<a id="sym-617596"></a>

## FActiveGameplayEffectsContainer::RemoveActiveEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1826 · prototype

```
UE_API int32 FActiveGameplayEffectsContainer::RemoveActiveEffects(const FGameplayEffectQuery & Query,int32 StacksToRemove)
```

[Разбор связанной реализации](symbols-0615.md#sym-614765)

<a id="sym-617597"></a>

## FActiveGameplayEffectsContainer::GetActiveEffectCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1833 · prototype

```
UE_API int32 FActiveGameplayEffectsContainer::GetActiveEffectCount(const FGameplayEffectQuery & Query,bool bEnforceOnGoingCheck=true) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614766)

Комментарий исходника

```
Get the count of the effects matching the specified query (including stack count)

@return Count of the effects matching the specified query
```

<a id="sym-617598"></a>

## FActiveGameplayEffectsContainer::IsServerWorldTimeAvailable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1835 · prototype

```
UE_API bool FActiveGameplayEffectsContainer::IsServerWorldTimeAvailable() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614752)

<a id="sym-617599"></a>

## FActiveGameplayEffectsContainer::GetServerWorldTime

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1837 · prototype

```
UE_API float FActiveGameplayEffectsContainer::GetServerWorldTime() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614753)

<a id="sym-617600"></a>

## FActiveGameplayEffectsContainer::GetWorldTime

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1839 · prototype

```
UE_API float FActiveGameplayEffectsContainer::GetWorldTime() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614754)

<a id="sym-617601"></a>

## FActiveGameplayEffectsContainer::HasReceivedEffectWithPredictedKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1841 · prototype

```
UE_API bool FActiveGameplayEffectsContainer::HasReceivedEffectWithPredictedKey(FPredictionKey PredictionKey) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614769)

<a id="sym-617602"></a>

## FActiveGameplayEffectsContainer::HasPredictedEffectWithPredictedKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1843 · prototype

```
UE_API bool FActiveGameplayEffectsContainer::HasPredictedEffectWithPredictedKey(FPredictionKey PredictionKey) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614770)

<a id="sym-617603"></a>

## FActiveGameplayEffectsContainer::SetBaseAttributeValueFromReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1846 · prototype

```
UE_API void FActiveGameplayEffectsContainer::SetBaseAttributeValueFromReplication(const FGameplayAttribute & Attribute,float NewBaseValue,float OldBaseValue)
```

[Разбор связанной реализации](symbols-0615.md#sym-614718)

<a id="sym-617604"></a>

## FActiveGameplayEffectsContainer::GetAllActiveGameplayEffectSpecs

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1848 · prototype

```
UE_API void FActiveGameplayEffectsContainer::GetAllActiveGameplayEffectSpecs(TArray<FGameplayEffectSpec> & OutSpecCopies) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614720)

<a id="sym-617605"></a>

## FActiveGameplayEffectsContainer::DebugCyclicAggregatorBroadcasts

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1850 · prototype

```
UE_API void FActiveGameplayEffectsContainer::DebugCyclicAggregatorBroadcasts(struct FAggregator * Aggregator)
```

[Разбор связанной реализации](symbols-0615.md#sym-614773)

<a id="sym-617606"></a>

## FActiveGameplayEffectsContainer::CloneFrom

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1853 · prototype

```
UE_API void FActiveGameplayEffectsContainer::CloneFrom(const FActiveGameplayEffectsContainer & Source)
```

[Разбор связанной реализации](symbols-0615.md#sym-614774)

Комментарий исходника

```
Performs a deep copy on the source container, duplicating all gameplay effects and reconstructing the attribute aggregator map to match the passed in source.
```

<a id="sym-617607"></a>

## FActiveGameplayEffectsContainer::RegisterGameplayAttributeEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1858 · prototype

```
UE_API FOnGameplayAttributeChange & FActiveGameplayEffectsContainer::RegisterGameplayAttributeEvent(FGameplayAttribute Attribute)
```

[Разбор связанной реализации](symbols-0615.md#sym-614767)

<a id="sym-617608"></a>

## FActiveGameplayEffectsContainer::GetGameplayAttributeValueChangeDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1860 · prototype

```
UE_API FOnGameplayAttributeValueChange & FActiveGameplayEffectsContainer::GetGameplayAttributeValueChangeDelegate(FGameplayAttribute Attribute)
```

[Разбор связанной реализации](symbols-0615.md#sym-614768)

<a id="sym-617609"></a>

## FActiveGameplayEffectsContainer::IncrementLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1862 · prototype

```
UE_API void FActiveGameplayEffectsContainer::IncrementLock()
```

[Разбор связанной реализации](symbols-0615.md#sym-614803)

<a id="sym-617610"></a>

## FActiveGameplayEffectsContainer::DecrementLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1863 · prototype

```
UE_API void FActiveGameplayEffectsContainer::DecrementLock()
```

[Разбор связанной реализации](symbols-0615.md#sym-614804)

<a id="sym-617611"></a>

## FActiveGameplayEffectsContainer::CreateConstIterator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1865 · function

```
ConstIterator FActiveGameplayEffectsContainer::CreateConstIterator() const
```

Возвращает результат ConstIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1865–1865

```
1865 Возвращает ConstIterator(*this)
```

<a id="sym-617612"></a>

## FActiveGameplayEffectsContainer::CreateIterator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1866 · function

```
Iterator FActiveGameplayEffectsContainer::CreateIterator()
```

Возвращает результат Iterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1866–1866

```
1866 Возвращает Iterator(*this)
```

<a id="sym-617613"></a>

## FActiveGameplayEffectsContainer::RecomputeStartWorldTimes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1869 · prototype

```
UE_API void FActiveGameplayEffectsContainer::RecomputeStartWorldTimes(const float WorldTime,const float ServerWorldTime)
```

[Разбор связанной реализации](symbols-0615.md#sym-614722)

Комментарий исходника

```
Recomputes the start time for all active abilities
```

<a id="sym-617614"></a>

## FActiveGameplayEffectsContainer::PostReplicatedReceive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1872 · prototype

```
UE_API void FActiveGameplayEffectsContainer::PostReplicatedReceive(const FFastArraySerializer::FPostReplicatedReceiveParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614750)

Комментарий исходника

```
Called every time data has been modified by the FastArraySerializer
```

<a id="sym-617615"></a>

## FActiveGameplayEffectsContainer::SetBaseAttributeValueFromReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1875 · prototype

```
UE_API void FActiveGameplayEffectsContainer::SetBaseAttributeValueFromReplication(const FGameplayAttribute & Attribute,const FGameplayAttributeData & NewValue,const FGameplayAttributeData & OldValue)
```

[Разбор связанной реализации](symbols-0615.md#sym-614719)

<a id="sym-617616"></a>

## FActiveGameplayEffectsContainer::GetActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1883 · function

```
const FActiveGameplayEffect * FActiveGameplayEffectsContainer::GetActiveGameplayEffect(int32 idx) const
```

AST · строки 1883–1886

```
1885 Возвращает const_cast<FActiveGameplayEffectsContainer*>(this)->GetActiveGameplayEffect(idx)
```

<a id="sym-617617"></a>

## FActiveGameplayEffectsContainer::GetActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1888 · function

```
FActiveGameplayEffect * FActiveGameplayEffectsContainer::GetActiveGameplayEffect(int32 idx)
```

AST · строки 1888–1907

```
1890 Если (idx < GameplayEffects_Internal.Num())
1892   Возвращает &GameplayEffects_Internal[idx]
1895 Обновляет idx операцией -= с GameplayEffects_Internal.Num()
1896 Объявляет — FActiveGameplayEffect* Ptr = PendingGameplayEffectHead;
1897 Объявляет — FActiveGameplayEffect* Stop = *PendingGameplayEffectNext;
1901 Цикл с условием — while (idx-- > 0 && Ptr && Ptr != Stop && Ptr->PendingNext != Stop)
1903   Записывает в Ptr значение Ptr->PendingNext
1906 Возвращает idx <= 0 ? Ptr : nullptr
```

<a id="sym-617618"></a>

## FActiveGameplayEffectsContainer::InternalUpdateNumericalAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1913 · prototype

```
UE_API void FActiveGameplayEffectsContainer::InternalUpdateNumericalAttribute(FGameplayAttribute Attribute,float NewValue,const FGameplayEffectModCallbackData * ModData,bool bFromRecursiveCall=false)
```

[Разбор связанной реализации](symbols-0615.md#sym-614730)

<a id="sym-617619"></a>

## FActiveGameplayEffectsContainer::InternalExecuteMod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1926 · prototype

```
UE_API bool FActiveGameplayEffectsContainer::InternalExecuteMod(FGameplayEffectSpec & Spec,FGameplayModifierEvaluatedData & ModEvalData)
```

[Разбор связанной реализации](symbols-0615.md#sym-614734)

Комментарий исходника

```
Helper function to execute a mod on owned attributes

@param Spec			Gameplay effect spec executing the mod
@param ModEvalData	Evaluated data for the mod

@return True if the mod successfully executed, false if it did not
```

<a id="sym-617620"></a>

## FActiveGameplayEffectsContainer::IsNetAuthority

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1928 · function

```
bool FActiveGameplayEffectsContainer::IsNetAuthority() const
```

AST · строки 1928–1931

```
1930 Возвращает OwnerIsNetAuthority
```

<a id="sym-617621"></a>

## FActiveGameplayEffectsContainer::InternalExecutePeriodicGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1933 · prototype

```
UE_API void FActiveGameplayEffectsContainer::InternalExecutePeriodicGameplayEffect(FActiveGameplayEffect & ActiveEffect)
```

[Разбор связанной реализации](symbols-0615.md#sym-614740)

<a id="sym-617622"></a>

## FActiveGameplayEffectsContainer::InternalRemoveActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1936 · prototype

```
UE_API bool FActiveGameplayEffectsContainer::InternalRemoveActiveGameplayEffect(int32 Idx,int32 StacksToRemove,bool bPrematureRemoval,bool bPredictionRejected=false)
```

[Разбор связанной реализации](symbols-0615.md#sym-614741)

Комментарий исходника

```
Called internally to actually remove a GameplayEffect or to reduce its StackCount. Returns true if we resized our internal GameplayEffect array.
```

<a id="sym-617623"></a>

## FActiveGameplayEffectsContainer::InternalOnActiveGameplayEffectAdded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1939 · prototype

```
UE_API void FActiveGameplayEffectsContainer::InternalOnActiveGameplayEffectAdded(FActiveGameplayEffect & Effect,bool bInvokePredictedEffects)
```

[Разбор связанной реализации](symbols-0615.md#sym-614737)

Комментарий исходника

```
Called both in server side creation and replication creation/deletion
```

<a id="sym-617624"></a>

## FActiveGameplayEffectsContainer::InternalOnActiveGameplayEffectRemoved

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1940 · prototype

```
UE_API void FActiveGameplayEffectsContainer::InternalOnActiveGameplayEffectRemoved(FActiveGameplayEffect & Effect,bool bInvokePredictedEffects,const FGameplayEffectRemovalInfo & GameplayEffectRemovalInfo)
```

[Разбор связанной реализации](symbols-0615.md#sym-614742)

<a id="sym-617625"></a>

## FActiveGameplayEffectsContainer::RemoveActiveGameplayEffectGrantedTagsAndModifiers

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1942 · prototype

```
UE_API void FActiveGameplayEffectsContainer::RemoveActiveGameplayEffectGrantedTagsAndModifiers(const FActiveGameplayEffect & Effect,bool bInvokePredictedEffects,bool bPredictionRejected=false)
```

[Разбор связанной реализации](symbols-0615.md#sym-614743)

<a id="sym-617626"></a>

## FActiveGameplayEffectsContainer::AddActiveGameplayEffectGrantedTagsAndModifiers

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1943 · prototype

```
UE_API void FActiveGameplayEffectsContainer::AddActiveGameplayEffectGrantedTagsAndModifiers(FActiveGameplayEffect & Effect,bool bInvokePredictedEffects)
```

[Разбор связанной реализации](symbols-0615.md#sym-614738)

<a id="sym-617627"></a>

## FActiveGameplayEffectsContainer::RemoveActiveEffectTagDependency

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1946 · prototype

```
UE_API void FActiveGameplayEffectsContainer::RemoveActiveEffectTagDependency(const FGameplayTagContainer & Tags,FActiveGameplayEffectHandle Handle)
```

Комментарий исходника

```
Updates tag dependency map when a GameplayEffect is removed
```

<a id="sym-617628"></a>

## FActiveGameplayEffectsContainer::AddCustomMagnitudeExternalDependencies

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1949 · prototype

```
UE_API void FActiveGameplayEffectsContainer::AddCustomMagnitudeExternalDependencies(FActiveGameplayEffect & Effect)
```

[Разбор связанной реализации](symbols-0615.md#sym-614744)

Комментарий исходника

```
Internal helper function to bind the active effect to all of the custom modifier magnitude external dependency delegates it contains, if any
```

<a id="sym-617629"></a>

## FActiveGameplayEffectsContainer::RemoveCustomMagnitudeExternalDependencies

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1952 · prototype

```
UE_API void FActiveGameplayEffectsContainer::RemoveCustomMagnitudeExternalDependencies(FActiveGameplayEffect & Effect)
```

[Разбор связанной реализации](symbols-0615.md#sym-614745)

Комментарий исходника

```
Internal helper function to unbind the active effect from all of the custom modifier magnitude external dependency delegates it may have bound to, if any
```

<a id="sym-617630"></a>

## FActiveGameplayEffectsContainer::OnCustomMagnitudeExternalDependencyFired

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1955 · prototype

```
UE_API void FActiveGameplayEffectsContainer::OnCustomMagnitudeExternalDependencyFired(TSubclassOf<UGameplayModMagnitudeCalculation> MagnitudeCalculationClass)
```

[Разбор связанной реализации](symbols-0615.md#sym-614746)

Комментарий исходника

```
Internal callback fired as a result of a custom modifier magnitude external dependency delegate firing; Updates affected active gameplay effects as necessary
```

<a id="sym-617631"></a>

## FActiveGameplayEffectsContainer::RestartActiveGameplayEffectDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1962 · prototype

```
UE_API void FActiveGameplayEffectsContainer::RestartActiveGameplayEffectDuration(FActiveGameplayEffect & ActiveGameplayEffect)
```

[Разбор связанной реализации](symbols-0615.md#sym-614747)

Комментарий исходника

```
Updates the active GE's start time to current world time. Despite what the function name suggests, duration is not refreshed or re-calculated here.
Only queries to the active effect's remaining time are affected. Call-sites should update duration on the GE spec if relevant, and should ensure that 
a new expiration timer is set in the world timer manager that fires at T = (new) start time + (new) duration.
```

<a id="sym-617632"></a>

## FActiveGameplayEffectsContainer::FindOrCreateAttributeAggregator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1979 · prototype

```
UE_API FAggregatorRef & FActiveGameplayEffectsContainer::FindOrCreateAttributeAggregator(const FGameplayAttribute & Attribute)
```

[Разбор связанной реализации](symbols-0615.md#sym-614706)

<a id="sym-617633"></a>

## FActiveGameplayEffectsContainer::CleanupAttributeAggregator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1981 · prototype

```
UE_API void FActiveGameplayEffectsContainer::CleanupAttributeAggregator(const FGameplayAttribute & Attribute)
```

[Разбор связанной реализации](symbols-0615.md#sym-614707)

<a id="sym-617634"></a>

## FActiveGameplayEffectsContainer::OnAttributeAggregatorDirty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1983 · prototype

```
UE_API void FActiveGameplayEffectsContainer::OnAttributeAggregatorDirty(FAggregator * Aggregator,FGameplayAttribute Attribute,bool FromRecursiveCall=false)
```

[Разбор связанной реализации](symbols-0615.md#sym-614708)

<a id="sym-617635"></a>

## FActiveGameplayEffectsContainer::OnMagnitudeDependencyChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1985 · prototype

```
UE_API void FActiveGameplayEffectsContainer::OnMagnitudeDependencyChange(FActiveGameplayEffectHandle Handle,const FAggregator * ChangedAgg)
```

[Разбор связанной реализации](symbols-0615.md#sym-614709)

<a id="sym-617636"></a>

## FActiveGameplayEffectsContainer::OnStackCountChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1987 · prototype

```
UE_API void FActiveGameplayEffectsContainer::OnStackCountChange(FActiveGameplayEffect & ActiveEffect,int32 OldStackCount,int32 NewStackCount)
```

[Разбор связанной реализации](symbols-0615.md#sym-614710)

<a id="sym-617637"></a>

## FActiveGameplayEffectsContainer::OnPredictiveGameplayEffectStackCaughtUp

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1989 · prototype

```
UE_API void FActiveGameplayEffectsContainer::OnPredictiveGameplayEffectStackCaughtUp(FActiveGameplayEffectHandle Handle)
```

[Разбор связанной реализации](symbols-0615.md#sym-614711)

<a id="sym-617638"></a>

## FActiveGameplayEffectsContainer::OnDurationChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1991 · prototype

```
UE_API void FActiveGameplayEffectsContainer::OnDurationChange(FActiveGameplayEffect & ActiveEffect)
```

[Разбор связанной реализации](symbols-0615.md#sym-614712)

<a id="sym-617639"></a>

## FActiveGameplayEffectsContainer::UpdateAllAggregatorModMagnitudes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1993 · prototype

```
UE_API void FActiveGameplayEffectsContainer::UpdateAllAggregatorModMagnitudes(FActiveGameplayEffect & ActiveEffect)
```

[Разбор связанной реализации](symbols-0615.md#sym-614713)

<a id="sym-617640"></a>

## FActiveGameplayEffectsContainer::UpdateAggregatorModMagnitudes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1995 · prototype

```
UE_API void FActiveGameplayEffectsContainer::UpdateAggregatorModMagnitudes(const TSet<FGameplayAttribute> & AttributesToUpdate,FActiveGameplayEffect & ActiveEffect)
```

[Разбор связанной реализации](symbols-0615.md#sym-614714)

<a id="sym-617641"></a>

## FActiveGameplayEffectsContainer::FindStackableActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 1998 · prototype

```
UE_API FActiveGameplayEffect * FActiveGameplayEffectsContainer::FindStackableActiveGameplayEffect(const FGameplayEffectSpec & Spec)
```

[Разбор связанной реализации](symbols-0615.md#sym-614715)

Комментарий исходника

```
Helper function to find the active GE that the specified spec can stack with, if any
```

<a id="sym-617642"></a>

## FActiveGameplayEffectsContainer::HandleActiveGameplayEffectStackOverflow

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2001 · prototype

```
UE_API bool FActiveGameplayEffectsContainer::HandleActiveGameplayEffectStackOverflow(const FActiveGameplayEffect & ActiveStackableGE,const FGameplayEffectSpec & OldSpec,const FGameplayEffectSpec & OverflowingSpec,FPredictionKey PredictionKey={})
```

[Разбор связанной реализации](symbols-0615.md#sym-614716)

Комментарий исходника

```
Helper function to handle the case of same-effect stacking overflow; Returns true if the overflow application should apply, false if it should not
```

<a id="sym-617643"></a>

## FActiveGameplayEffectsContainer::ShouldUseMinimalReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2003 · prototype

```
UE_API bool FActiveGameplayEffectsContainer::ShouldUseMinimalReplication()
```

[Разбор связанной реализации](symbols-0615.md#sym-614717)

<a id="sym-617644"></a>

## FActiveGameplayEffectsContainer::DeletePendingActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2005 · prototype

```
void FActiveGameplayEffectsContainer::DeletePendingActiveGameplayEffect()
```

[Разбор связанной реализации](symbols-0615.md#sym-614699)

<a id="sym-617645"></a>

## begin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2021 · function

```
Iterator begin(FActiveGameplayEffectsContainer * Container)
```

Возвращает результат Container->CreateIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2021–2021

```
2021 Возвращает Container->CreateIterator()
```

<a id="sym-617646"></a>

## end

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2022 · function

```
Iterator end(FActiveGameplayEffectsContainer * Container)
```

Возвращает результат Iterator с аргументами *Container, -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2022–2022

```
2022 Возвращает Iterator(*Container, -1)
```

<a id="sym-617647"></a>

## begin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2024 · function

```
ConstIterator begin(const FActiveGameplayEffectsContainer * Container)
```

Возвращает результат Container->CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2024–2024

```
2024 Возвращает Container->CreateConstIterator()
```

<a id="sym-617648"></a>

## end

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2025 · function

```
ConstIterator end(const FActiveGameplayEffectsContainer * Container)
```

Возвращает результат ConstIterator с аргументами *Container, -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2025–2025

```
2025 Возвращает ConstIterator(*Container, -1)
```

<a id="sym-617649"></a>

## FScopedActiveGameplayEffectLock::FScopedActiveGameplayEffectLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2049 · prototype

```
UE_API FScopedActiveGameplayEffectLock::FScopedActiveGameplayEffectLock(FActiveGameplayEffectsContainer & InContainer)
```

[Разбор связанной реализации](symbols-0615.md#sym-614805)

<a id="sym-617650"></a>

## FScopedActiveGameplayEffectLock::~FScopedActiveGameplayEffectLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2050 · prototype

```
UE_API FScopedActiveGameplayEffectLock::~FScopedActiveGameplayEffectLock()
```

[Разбор связанной реализации](symbols-0615.md#sym-614806)

<a id="sym-617651"></a>

## FGameplayEffectVersion::Identical

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2082 · function

```
bool FGameplayEffectVersion::Identical(const FGameplayEffectVersion * Other,uint32 PortFlags) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2082–2082

```
2082 Возвращает false
```

<a id="sym-617652"></a>

## FGameplayEffectVersion::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2085 · prototype

```
bool FGameplayEffectVersion::Serialize(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0615.md#sym-614540)

Комментарий исходника

```
We must use a custom serializer to make sure CurrentVersion serializes properly (without markup to avoid unwanted copying)
```

<a id="sym-617653"></a>

## UGameplayEffect::GetOwnedGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2117 · prototype

```
UE_API void UGameplayEffect::GetOwnedGameplayTags(FGameplayTagContainer & TagContainer) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614543)

<a id="sym-617654"></a>

## UGameplayEffect::HasMatchingGameplayTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2120 · prototype

```
UE_API bool UGameplayEffect::HasMatchingGameplayTag(FGameplayTag TagToCheck) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614544)

<a id="sym-617655"></a>

## UGameplayEffect::HasAllMatchingGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2123 · prototype

```
UE_API bool UGameplayEffect::HasAllMatchingGameplayTags(const FGameplayTagContainer & TagContainer) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614545)

<a id="sym-617656"></a>

## UGameplayEffect::HasAnyMatchingGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2126 · prototype

```
UE_API bool UGameplayEffect::HasAnyMatchingGameplayTags(const FGameplayTagContainer & TagContainer) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614546)

<a id="sym-617657"></a>

## UGameplayEffect::GetBlockedAbilityTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2128 · prototype

```
UE_API void UGameplayEffect::GetBlockedAbilityTags(FGameplayTagContainer & OutTagContainer) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614547)

<a id="sym-617658"></a>

## UGameplayEffect::PostInitProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2131 · prototype

```
UE_API void UGameplayEffect::PostInitProperties()
```

[Разбор связанной реализации](symbols-0615.md#sym-614542)

Комментарий исходника

```
Needed to properly disable inheriting the version value from its parent.
```

<a id="sym-617659"></a>

## UGameplayEffect::PostLoad

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2134 · prototype

```
UE_API void UGameplayEffect::PostLoad()
```

[Разбор связанной реализации](symbols-0615.md#sym-614549)

Комментарий исходника

```
PostLoad gets called once after the asset has been loaded.  It does not get called again on Blueprint recompile (@see PostCDOCompiled)
```

<a id="sym-617660"></a>

## UGameplayEffect::OnGameplayEffectChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2137 · prototype

```
UE_API void UGameplayEffect::OnGameplayEffectChanged()
```

[Разбор связанной реализации](symbols-0615.md#sym-614550)

Комментарий исходника

```
Called when the Gameplay Effect has finished loading.  This is used to catch both PostLoad (the initial load) and PostCDOCompiled (any subsequent changes)
```

<a id="sym-617661"></a>

## UGameplayEffect::PostCDOCompiled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2141 · prototype

```
UE_API void UGameplayEffect::PostCDOCompiled(const FPostCDOCompiledContext & Context)
```

[Разбор связанной реализации](symbols-0615.md#sym-614552)

Комментарий исходника

```
Do our upgrades in PostCDOCompiled
```

<a id="sym-617662"></a>

## UGameplayEffect::PostCDOCompiledFixupSubobjects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2144 · prototype

```
UE_API void UGameplayEffect::PostCDOCompiledFixupSubobjects()
```

[Разбор связанной реализации](symbols-0615.md#sym-614551)

Комментарий исходника

```
We need to fix-up all of the SubObjects manually since the Engine doesn't fully support this
```

<a id="sym-617663"></a>

## UGameplayEffect::PostEditChangeProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2146 · prototype

```
UE_API void UGameplayEffect::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0615.md#sym-614567)

<a id="sym-617664"></a>

## UGameplayEffect::CanApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2152 · prototype

```
UE_API bool UGameplayEffect::CanApply(const FActiveGameplayEffectsContainer & ActiveGEContainer,const FGameplayEffectSpec & GESpec) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614570)

Комментарий исходника

```
Can we Apply this Gameplay Effect?  Note: Apply is the generic term for adding to the active container or executing it.
```

<a id="sym-617665"></a>

## UGameplayEffect::OnAddedToActiveContainer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2158 · prototype

```
UE_API bool UGameplayEffect::OnAddedToActiveContainer(FActiveGameplayEffectsContainer & ActiveGEContainer,FActiveGameplayEffect & ActiveGE) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614571)

Комментарий исходника

```
Receive a notify that this GameplayEffect has been added to an Active Container.  ActiveGE will be the Active version of this GameplayEffect.
Returns true if this GameplayEffect should be active (or false to inhibit).
```

<a id="sym-617666"></a>

## UGameplayEffect::OnExecuted

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2164 · prototype

```
UE_API void UGameplayEffect::OnExecuted(FActiveGameplayEffectsContainer & ActiveGEContainer,FGameplayEffectSpec & GESpec,FPredictionKey & PredictionKey) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614572)

Комментарий исходника

```
Receive a notify that this GameplayEffect has been executed (it must be instant, as it is not added to the Container).
Since it is not added to the container, it will not have an associated FActiveGameplayEffect, just the FGameplayEffectSpec.
```

<a id="sym-617667"></a>

## UGameplayEffect::OnApplied

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2170 · prototype

```
UE_API void UGameplayEffect::OnApplied(FActiveGameplayEffectsContainer & ActiveGEContainer,FGameplayEffectSpec & GESpec,FPredictionKey & PredictionKey) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614573)

Комментарий исходника

```
Receive a notify that this GameplayEffect has been applied (this GE is either previously added to the container or executed in such cases).
However, this also encompasses cases where a GE was added to a container previously and then applied again to 'stack'.  It does not happen for periodic executions of a duration GE.
```

<a id="sym-617668"></a>

## UGameplayEffect::GetAssetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2173 · function

```
const FGameplayTagContainer & UGameplayEffect::GetAssetTags() const
```

Границы Ctags · строки 2173–2173

```
2173 Возвращает CachedAssetTags
```

<a id="sym-617669"></a>

## UGameplayEffect::GetGrantedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2176 · function

```
const FGameplayTagContainer & UGameplayEffect::GetGrantedTags() const
```

Границы Ctags · строки 2176–2176

```
2176 Возвращает CachedGrantedTags
```

<a id="sym-617670"></a>

## UGameplayEffect::GetBlockedAbilityTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2179 · function

```
const FGameplayTagContainer & UGameplayEffect::GetBlockedAbilityTags() const
```

Границы Ctags · строки 2179–2179

```
2179 Возвращает CachedBlockedAbilityTags
```

<a id="sym-617671"></a>

## UGameplayEffect::GetStackLimitCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2182 · prototype

```
UE_API int32 UGameplayEffect::GetStackLimitCount() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614574)

Комментарий исходника

```
Returns the maximum stack size for this gameplay effect
```

<a id="sym-617672"></a>

## UGameplayEffect::GetStackExpirationPolicy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2185 · prototype

```
UE_API EGameplayEffectStackingExpirationPolicy UGameplayEffect::GetStackExpirationPolicy() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614575)

Комментарий исходника

```
Returns the stack expiration policy for this gameplay effect
```

<a id="sym-617673"></a>

## UGameplayEffect::FindComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2196 · prototype

```
const GEComponentClass * UGameplayEffect::FindComponent() const
```

[Разбор связанной реализации](symbols-0618.md#sym-617694)

Комментарий исходника

```
Find and return the component of class GEComponentClass on this GE, if one exists.
Note: The const is a hint that these are assets that should not be modified at runtime. If you're building your own dynamic GameplayEffect: @see AddComponent, FindOrAddComponent.

@return	The component matching the query (if it exists).
```

<a id="sym-617674"></a>

## UGameplayEffect::FindComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2199 · prototype

```
UE_API const UGameplayEffectComponent * UGameplayEffect::FindComponent(TSubclassOf<UGameplayEffectComponent> ClassToFind) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614576)

Комментарий исходника

```
@return the first component that derives from the passed-in ClassToFind, if one exists.
```

<a id="sym-617675"></a>

## UGameplayEffect::AddComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2207 · prototype

```
GEComponentClass & UGameplayEffect::AddComponent()
```

[Разбор связанной реализации](symbols-0618.md#sym-617695)

Комментарий исходника

```
Add a GameplayEffectComponent to the GameplayEffect.  This does not check for duplicates and is guaranteed to return a new instance.

@return	The newly added instanced GameplayEffectComponent.
```

<a id="sym-617676"></a>

## UGameplayEffect::FindOrAddComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2215 · prototype

```
GEComponentClass & UGameplayEffect::FindOrAddComponent()
```

[Разбор связанной реализации](symbols-0618.md#sym-617696)

Комментарий исходника

```
Find an existing GameplayEffectComponent of the requested class, or add one if none are found.

@return	The existing instance of GEComponentClass, or a newly added one.
```

<a id="sym-617677"></a>

## UGameplayEffect::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2219 · prototype

```
UE_API EDataValidationResult UGameplayEffect::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614548)

Комментарий исходника

```
Allow each Gameplay Effect Component to validate its own data.  Call this version (Super::IsDataValid) _after_ your overridden version to update EditorStatusText.
```

<a id="sym-617678"></a>

## UGameplayEffect::GetVersion

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2227 · prototype

```
UE_API EGameplayEffectVersion UGameplayEffect::GetVersion() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614565)

Комментарий исходника

```
Let's keep track of the version so that we can upgrade the Components properly.  This will be set properly in PostLoad after upgrades.
```

<a id="sym-617679"></a>

## UGameplayEffect::SetVersion

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2230 · prototype

```
UE_API void UGameplayEffect::SetVersion(EGameplayEffectVersion Version)
```

[Разбор связанной реализации](symbols-0615.md#sym-614566)

Комментарий исходника

```
Sets the Version of the class to denote it's been upgraded
```

<a id="sym-617680"></a>

## UGameplayEffect::PreSave

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2233 · prototype

```
UE_API void UGameplayEffect::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0615.md#sym-614564)

Комментарий исходника

```
We should intercept the Save call and revalidate all of our deprecated values to avoid hanging onto stale data
```

<a id="sym-617681"></a>

## UGameplayEffect::ConvertAbilitiesComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2237 · prototype

```
UE_API void UGameplayEffect::ConvertAbilitiesComponent()
```

[Разбор связанной реализации](symbols-0615.md#sym-614553)

Комментарий исходника

```
Helper functions for converting data to use components
```

<a id="sym-617682"></a>

## UGameplayEffect::ConvertAdditionalEffectsComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2238 · prototype

```
UE_API void UGameplayEffect::ConvertAdditionalEffectsComponent()
```

[Разбор связанной реализации](symbols-0615.md#sym-614557)

<a id="sym-617683"></a>

## UGameplayEffect::ConvertAssetTagsComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2239 · prototype

```
UE_API void UGameplayEffect::ConvertAssetTagsComponent()
```

[Разбор связанной реализации](symbols-0615.md#sym-614556)

<a id="sym-617684"></a>

## UGameplayEffect::ConvertBlockByTagsComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2240 · prototype

```
UE_API void UGameplayEffect::ConvertBlockByTagsComponent()
```

[Разбор связанной реализации](symbols-0615.md#sym-614558)

<a id="sym-617685"></a>

## UGameplayEffect::ConvertChanceToApplyComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2241 · prototype

```
UE_API void UGameplayEffect::ConvertChanceToApplyComponent()
```

[Разбор связанной реализации](symbols-0615.md#sym-614555)

<a id="sym-617686"></a>

## UGameplayEffect::ConvertCustomCanApplyComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2242 · prototype

```
UE_API void UGameplayEffect::ConvertCustomCanApplyComponent()
```

[Разбор связанной реализации](symbols-0615.md#sym-614554)

<a id="sym-617687"></a>

## UGameplayEffect::ConvertImmunityComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2243 · prototype

```
UE_API void UGameplayEffect::ConvertImmunityComponent()
```

[Разбор связанной реализации](symbols-0615.md#sym-614560)

<a id="sym-617688"></a>

## UGameplayEffect::ConvertRemoveOtherComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2244 · prototype

```
UE_API void UGameplayEffect::ConvertRemoveOtherComponent()
```

[Разбор связанной реализации](symbols-0615.md#sym-614561)

<a id="sym-617689"></a>

## UGameplayEffect::ConvertTagRequirementsComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2245 · prototype

```
UE_API void UGameplayEffect::ConvertTagRequirementsComponent()
```

[Разбор связанной реализации](symbols-0615.md#sym-614562)

<a id="sym-617690"></a>

## UGameplayEffect::ConvertTargetTagsComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2246 · prototype

```
UE_API void UGameplayEffect::ConvertTargetTagsComponent()
```

[Разбор связанной реализации](symbols-0615.md#sym-614559)

<a id="sym-617691"></a>

## UGameplayEffect::ConvertUIComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2247 · prototype

```
UE_API void UGameplayEffect::ConvertUIComponent()
```

[Разбор связанной реализации](symbols-0615.md#sym-614563)

<a id="sym-617692"></a>

## UGameplayEffect::GetStackingType

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2432 · prototype

```
UE_API EGameplayEffectStackingType UGameplayEffect::GetStackingType() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614568)

Комментарий исходника

```
return the stacking type defined from the data asset
```

<a id="sym-617693"></a>

## UGameplayEffect::SetStackingType

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2436 · prototype

```
void UGameplayEffect::SetStackingType(EGameplayEffectStackingType InType)
```

[Разбор связанной реализации](symbols-0615.md#sym-614569)

Комментарий исходника

```
Set stacking type
```

<a id="sym-617694"></a>

## UGameplayEffect::FindComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2481 · function

```
const GEComponentClass * UGameplayEffect::FindComponent() const
```

AST · строки 2481–2494

```
2483 Операция — static_assert(TIsDerivedFrom<GEComponentClass, UGameplayEffectComponent>::IsDerived, "GEComponentClass must be derived from UGameplayEffectComponent");
2485 Перебор — for (const TObjectPtr<UGameplayEffectComponent>& GEComponent : GEComponents)
2487   Если (GEComponentClass* CastComponent = Cast<GEComponentClass>(GEComponent))
2489     Возвращает CastComponent
2493 Возвращает nullptr
```

<a id="sym-617695"></a>

## UGameplayEffect::AddComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2497 · function

```
GEComponentClass & UGameplayEffect::AddComponent()
```

Границы Ctags · строки 2497–2506

```
2499 Операция — static_assert( TIsDerivedFrom<GEComponentClass, UGameplayEffectComponent>::IsDerived, "GEComponentClass must be derived from UGameplayEffectComponent");
2501 Объявляет — TObjectPtr<GEComponentClass> Instance = NewObject<GEComponentClass>(this, NAME_None, GetMaskedFlags(RF_PropagateToSubObjects) | RF_Transactional);
2502 Вызывает GEComponents.Add(Instance)
2504 Вызывает check(Instance)
2505 Возвращает *Instance
```

<a id="sym-617696"></a>

## UGameplayEffect::FindOrAddComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffect.h, строка 2509 · function

```
GEComponentClass & UGameplayEffect::FindOrAddComponent()
```

Границы Ctags · строки 2509–2522

```
2511 Операция — static_assert(TIsDerivedFrom<GEComponentClass, UGameplayEffectComponent>::IsDerived, "GEComponentClass must be derived from UGameplayEffectComponent");
2513 Перебор — for (const TObjectPtr<UGameplayEffectComponent>& GEComponent : GEComponents)
2515   Если (GEComponentClass* CastComponent = Cast<GEComponentClass>(GEComponent))
2517     Возвращает *CastComponent
2521 Возвращает AddComponent<GEComponentClass>()
```

<a id="sym-617697"></a>

## FAggregatorEvaluateParameters::FAggregatorEvaluateParameters

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 17 · function

```
FAggregatorEvaluateParameters::FAggregatorEvaluateParameters()
```

AST · строки 17–21

```
18 Инициализирует — : SourceTags(nullptr) , TargetTags(nullptr) , IncludePredictiveMods(false)
21 Пустое тело функции.
```

<a id="sym-617698"></a>

## FAggregatorEvaluateMetaData::FAggregatorEvaluateMetaData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 45 · function

```
FAggregatorEvaluateMetaData::FAggregatorEvaluateMetaData(FCustomQualifiesFunc InQualifierFunc)
```

AST · строки 45–49

```
46 Инициализирует — : CustomQualifiesFunc(InQualifierFunc)
47 Пустое тело функции.
```

<a id="sym-617699"></a>

## FAggregatorMod::Qualifies

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 66 · function

```
bool FAggregatorMod::Qualifies() const
```

AST · строки 66–66

```
66 Возвращает IsQualified
```

<a id="sym-617700"></a>

## FAggregatorMod::UpdateQualifies

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 69 · prototype

```
UE_API void FAggregatorMod::UpdateQualifies(const FAggregatorEvaluateParameters & Parameters) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614808)

Комментарий исходника

```
Called to update the Qualifies bool
```

<a id="sym-617701"></a>

## FAggregatorMod::SetExplicitQualifies

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 72 · function

```
void FAggregatorMod::SetExplicitQualifies(bool NewQualifies) const
```

Выполняет присваивание IsQualified из NewQualifies. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–72

```
72 Записывает в IsQualified значение NewQualifies
```

<a id="sym-617702"></a>

## FAggregatorModChannel::EvaluateWithBase

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 98 · prototype

```
UE_API float FAggregatorModChannel::EvaluateWithBase(float InlineBaseValue,const FAggregatorEvaluateParameters & Parameters) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614809)

Комментарий исходника

```
Evaluates the channel's mods with the specified base value and evaluation parameters

@param InlineBaseValue	Base value to use for the evaluation
@param Parameters		Additional evaluation parameters to use

@return Evaluated value based upon the channel's mods
```

<a id="sym-617703"></a>

## FAggregatorModChannel::ReverseEvaluate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 113 · prototype

```
UE_API bool FAggregatorModChannel::ReverseEvaluate(float FinalValue,const FAggregatorEvaluateParameters & Parameters,OUT float & ComputedValue) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614810)

Комментарий исходника

```
Evaluates a final value in reverse, attempting to determine a base value from the modifiers within the channel.
Certain conditions (such as the use of override mods) can prevent this from computing correctly, at which point false
will be returned. This is predominantly used for filling in base values on clients from replication for float-based attributes.

@note This will be deprecated/removed soon with the transition to struct-based attributes.

@param FinalValue	Final value to reverse evaluate
@param Parameters	Evaluation parameters to use for the reverse evaluation
@param ComputedValue	[OUT] Reverse evaluated base value

@return True if the reverse evaluation was successful, false if it was not
```

<a id="sym-617704"></a>

## FAggregatorModChannel::AddMod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 125 · prototype

```
UE_API void FAggregatorModChannel::AddMod(float EvaluatedMagnitude,TEnumAsByte<EGameplayModOp::Type> ModOp,const FGameplayTagRequirements * SourceTagReqs,const FGameplayTagRequirements * TargetTagReqs,bool bIsPredicted,const FActiveGameplayEffectHandle & ActiveHandle)
```

[Разбор связанной реализации](symbols-0615.md#sym-614811)

Комментарий исходника

```
Add a modifier to the channel

@param EvaluatedMagnitude	Magnitude of the modifier
@param ModOp					Operation of the modifier
@param SourceTagReqs			Source tag requirements of the modifier
@param TargetTagReqs			Target tag requirements of the modifier
@param bIsPredicted			Whether the mod is predicted or not
@param ActiveHandle			Handle of the active gameplay effect that's applying the mod
```

<a id="sym-617705"></a>

## FAggregatorModChannel::RemoveModsWithActiveHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 132 · prototype

```
UE_API void FAggregatorModChannel::RemoveModsWithActiveHandle(const FActiveGameplayEffectHandle & Handle)
```

[Разбор связанной реализации](symbols-0615.md#sym-614812)

Комментарий исходника

```
Remove all mods from the channel that match the specified gameplay effect handle

@param Handle	Handle to use for removal
```

<a id="sym-617706"></a>

## FAggregatorModChannel::AddModsFrom

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 139 · prototype

```
UE_API void FAggregatorModChannel::AddModsFrom(const FAggregatorModChannel & Other)
```

[Разбор связанной реализации](symbols-0615.md#sym-614814)

Комментарий исходника

```
Add the specified channel's mods into this channel

@param Other	Other channel to add mods from
```

<a id="sym-617707"></a>

## FAggregatorModChannel::UpdateQualifiesOnAllMods

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 142 · prototype

```
UE_API void FAggregatorModChannel::UpdateQualifiesOnAllMods(const FAggregatorEvaluateParameters & Parameters) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614815)

Комментарий исходника

```
runs UpdateQualifies on all mods
```

<a id="sym-617708"></a>

## FAggregatorModChannel::ForEachMod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 145 · prototype

```
UE_API void FAggregatorModChannel::ForEachMod(FAggregatorModInfo & Info,TFunction<void (const FAggregatorModInfo &)> Func) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614816)

Комментарий исходника

```
Helper function for iterating through all mods within a channel
```

<a id="sym-617709"></a>

## FAggregatorModChannel::GetAllAggregatorMods

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 153 · prototype

```
UE_API void FAggregatorModChannel::GetAllAggregatorMods(EGameplayModEvaluationChannel Channel,OUT TMap<EGameplayModEvaluationChannel,const TArray<FAggregatorMod> * > & OutMods) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614817)

Комментарий исходника

```
Populate a mapping of channel to corresponding mods

@param Channel	Enum channel associated with this channel
@param OutMods	Mapping of channel enum to mods
```

<a id="sym-617710"></a>

## FAggregatorModChannel::OnActiveEffectDependenciesSwapped

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 161 · prototype

```
UE_API void FAggregatorModChannel::OnActiveEffectDependenciesSwapped(const TMap<FActiveGameplayEffectHandle,FActiveGameplayEffectHandle> & SwappedDependencies)
```

[Разбор связанной реализации](symbols-0615.md#sym-614818)

Комментарий исходника

```
Called when the mod channel's gameplay effect dependencies have potentially been swapped out for new ones, like when GE arrays are cloned.
Updates mod handles appropriately.

@param SwappedDependencies	Mapping of old gameplay effect handles to new replacements
```

<a id="sym-617711"></a>

## FAggregatorModChannel::SumMods

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 172 · prototype

```
UE_API float FAggregatorModChannel::SumMods(const TArray<FAggregatorMod> & InMods,float Bias,const FAggregatorEvaluateParameters & Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614819)

Комментарий исходника

```
Helper function to sum all of the mods in the specified array, using the specified modifier bias and evaluation parameters

@param InMods		Mods to sum
@param Bias			Bias to apply to modifier magnitudes
@param Parameters	Evaluation parameters

@return Summed value of mods
```

<a id="sym-617712"></a>

## FAggregatorModChannelContainer::FindOrAddModChannel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 190 · prototype

```
UE_API FAggregatorModChannel & FAggregatorModChannelContainer::FindOrAddModChannel(EGameplayModEvaluationChannel Channel)
```

[Разбор связанной реализации](symbols-0615.md#sym-614820)

Комментарий исходника

```
Find or add a modifier channel for the specified enum value

@param Channel	Channel to find or add a modifier channel for

@return Modifier channel for the specified enum value
```

<a id="sym-617713"></a>

## FAggregatorModChannelContainer::GetNumChannels

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 193 · prototype

```
UE_API int32 FAggregatorModChannelContainer::GetNumChannels() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614821)

Комментарий исходника

```
Simple accessor to the current number of modifier channels active
```

<a id="sym-617714"></a>

## FAggregatorModChannelContainer::EvaluateWithBase

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 207 · prototype

```
UE_API float FAggregatorModChannelContainer::EvaluateWithBase(float InlineBaseValue,const FAggregatorEvaluateParameters & Parameters) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614822)

Комментарий исходника

```
Evaluates the result of the specified base value run through each existing evaluation channel's modifiers in numeric order
with the specified evaluation parameters. The result of the evaluation of an individual channel acts as the new base value
to the channel that follows it until all channels have been evaluated.

EXAMPLE: Base Value: 2, Channel 0 has a +2 Additive Mod, Channel 1 is provided a base value of 4 to run through its modifiers

@param InlineBaseValue	Initial base value to use in the first evaluation channel
@param Parameters		Additional evaluation parameters

@return Result of the specified base value run through each modifier in each evaluation channel in numeric order
```

<a id="sym-617715"></a>

## FAggregatorModChannelContainer::EvaluateWithBaseToChannel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 219 · prototype

```
UE_API float FAggregatorModChannelContainer::EvaluateWithBaseToChannel(float InlineBaseValue,const FAggregatorEvaluateParameters & Parameters,EGameplayModEvaluationChannel FinalChannel) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614823)

Комментарий исходника

```
Similar to EvaluateWithBase (see comment there for details), but terminates early after evaluating the specified final channel instead of
continuing through every possible channel

@param InlineBaseValue	Initial base value to use in the first evaluation channel
@param Parameters		Additional evaluation parameters
@param FinalChannel		Channel to terminate evaluation with (inclusive)

@return Result of the specified base value run through each modifier in each evaluation channel in numeric order
```

<a id="sym-617716"></a>

## FAggregatorModChannelContainer::ReverseEvaluate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 235 · prototype

```
UE_API float FAggregatorModChannelContainer::ReverseEvaluate(float FinalValue,const FAggregatorEvaluateParameters & Parameters) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614824)

Комментарий исходника

```
Evaluates a final value in reverse, attempting to determine a base value from the modifiers within all of the channels.
The operation proceeds through all channels in reverse order, with the result of the evaluation of an individual channel used
as the new final value to the channel that precedes it numerically. If any channel has a condition that prevents it from
computing correctly (such as an override mod), this function just returns the original final value. This is predominantly used
for filling in base values on clients from replication for float-based attributes.

@note This will be deprecated/removed soon with the transition to struct-based attributes.

@param FinalValue	Final value to reverse evaluate
@param Parameters	Evaluation parameters to use for the reverse evaluation

@return If possible, the base value from the reverse evaluation. If not possible, the original final value is returned.
```

<a id="sym-617717"></a>

## FAggregatorModChannelContainer::EvaluateQualificationForAllMods

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 238 · prototype

```
UE_API void FAggregatorModChannelContainer::EvaluateQualificationForAllMods(const FAggregatorEvaluateParameters & Parameters) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614825)

Комментарий исходника

```
Calls ::UpdateQualifies on each mod
```

<a id="sym-617718"></a>

## FAggregatorModChannelContainer::RemoveAggregatorMod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 245 · prototype

```
UE_API void FAggregatorModChannelContainer::RemoveAggregatorMod(const FActiveGameplayEffectHandle & ActiveHandle)
```

[Разбор связанной реализации](symbols-0615.md#sym-614826)

Комментарий исходника

```
Removes any mods from every channel matching the specified handle

@param ActiveHandle	Handle to use for removal
```

<a id="sym-617719"></a>

## FAggregatorModChannelContainer::AddModsFrom

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 252 · prototype

```
UE_API void FAggregatorModChannelContainer::AddModsFrom(const FAggregatorModChannelContainer & Other)
```

[Разбор связанной реализации](symbols-0615.md#sym-614827)

Комментарий исходника

```
Adds the mods from specified container to this one

@param Other	Container to add mods from
```

<a id="sym-617720"></a>

## FAggregatorModChannelContainer::ForEachMod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 255 · prototype

```
UE_API void FAggregatorModChannelContainer::ForEachMod(TFunction<void (const FAggregatorModInfo &)>) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614830)

Комментарий исходника

```
Helper function for iterating through all mods within the channel container
```

<a id="sym-617721"></a>

## FAggregatorModChannelContainer::GetAllAggregatorMods

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 262 · prototype

```
UE_API void FAggregatorModChannelContainer::GetAllAggregatorMods(OUT TMap<EGameplayModEvaluationChannel,const TArray<FAggregatorMod> * > & OutMods) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614828)

Комментарий исходника

```
Populate a mapping of channel to corresponding mods for debugging purposes

@param OutMods	Mapping of channel enum to mods
```

<a id="sym-617722"></a>

## FAggregatorModChannelContainer::OnActiveEffectDependenciesSwapped

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 270 · prototype

```
UE_API void FAggregatorModChannelContainer::OnActiveEffectDependenciesSwapped(const TMap<FActiveGameplayEffectHandle,FActiveGameplayEffectHandle> & SwappedDependencies)
```

[Разбор связанной реализации](symbols-0615.md#sym-614829)

Комментарий исходника

```
Called when the container's gameplay effect dependencies have potentially been swapped out for new ones, like when GE arrays are cloned.
Updates each channel appropriately.

@param SwappedDependencies	Mapping of old gameplay effect handles to new replacements
```

<a id="sym-617723"></a>

## FAggregator::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 280 · prototype

```
FAggregator::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAggregatorDirty,FAggregator *)
```

Явное объявление · строки 280–280

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAggregatorDirty,FAggregator *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-617724"></a>

## FAggregator::FAggregator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 282 · function

```
FAggregator::FAggregator(float InBaseValue=0.f)
```

AST · строки 282–287

```
283 Инициализирует — : EvaluationMetaData(nullptr) , NetUpdateID(0) , BaseValue(InBaseValue) , BroadcastingDirtyCount(0)
287 Пустое тело функции.
```

<a id="sym-617725"></a>

## FAggregator::~FAggregator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 289 · prototype

```
UE_API FAggregator::~FAggregator()
```

[Разбор связанной реализации](symbols-0615.md#sym-614831)

<a id="sym-617726"></a>

## FAggregator::GetBaseValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 292 · prototype

```
UE_API float FAggregator::GetBaseValue() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614839)

Комментарий исходника

```
Simple accessor to base value
```

<a id="sym-617727"></a>

## FAggregator::SetBaseValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 293 · prototype

```
UE_API void FAggregator::SetBaseValue(float NewBaseValue,bool BroadcastDirtyEvent=true)
```

[Разбор связанной реализации](symbols-0615.md#sym-614840)

<a id="sym-617728"></a>

## FAggregator::ExecModOnBaseValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 295 · prototype

```
UE_API void FAggregator::ExecModOnBaseValue(TEnumAsByte<EGameplayModOp::Type> ModifierOp,float EvaluatedMagnitude)
```

[Разбор связанной реализации](symbols-0615.md#sym-614842)

<a id="sym-617729"></a>

## FAggregator::StaticExecModOnBaseValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 296 · prototype

```
UE_API float FAggregator::StaticExecModOnBaseValue(float BaseValue,TEnumAsByte<EGameplayModOp::Type> ModifierOp,float EvaluatedMagnitude)
```

[Разбор связанной реализации](symbols-0615.md#sym-614841)

<a id="sym-617730"></a>

## FAggregator::AddAggregatorMod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 298 · prototype

```
UE_API void FAggregator::AddAggregatorMod(float EvaluatedData,TEnumAsByte<EGameplayModOp::Type> ModifierOp,EGameplayModEvaluationChannel ModifierChannel,const FGameplayTagRequirements * SourceTagReqs,const FGameplayTagRequirements * TargetTagReqs,bool IsPredicted,FActiveGameplayEffectHandle ActiveHandle=FActiveGameplayEffectHandle ())
```

[Разбор связанной реализации](symbols-0615.md#sym-614843)

<a id="sym-617731"></a>

## FAggregator::RemoveAggregatorMod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 301 · prototype

```
UE_API void FAggregator::RemoveAggregatorMod(FActiveGameplayEffectHandle ActiveHandle)
```

[Разбор связанной реализации](symbols-0615.md#sym-614844)

Комментарий исходника

```
Removes all mods for the passed in handle and marks this as dirty to recalculate the aggregator
```

<a id="sym-617732"></a>

## FAggregator::UpdateAggregatorMod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 304 · prototype

```
UE_API void FAggregator::UpdateAggregatorMod(FActiveGameplayEffectHandle ActiveHandle,const FGameplayAttribute & Attribute,const FGameplayEffectSpec & Spec,bool bWasLocallyGenerated,FActiveGameplayEffectHandle InHandle)
```

[Разбор связанной реализации](symbols-0615.md#sym-614845)

Комментарий исходника

```
Updates the aggregators for the past in handle, this will handle it so the UAttributeSets stats only get one update for the delta change
```

<a id="sym-617733"></a>

## FAggregator::Evaluate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 307 · prototype

```
UE_API float FAggregator::Evaluate(const FAggregatorEvaluateParameters & Parameters) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614832)

Комментарий исходника

```
Evaluates the Aggregator with the internal base value and given parameters
```

<a id="sym-617734"></a>

## FAggregator::EvaluateToChannel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 310 · prototype

```
UE_API float FAggregator::EvaluateToChannel(const FAggregatorEvaluateParameters & Parameters,EGameplayModEvaluationChannel FinalChannel) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614833)

Комментарий исходника

```
Evaluates the aggregator with the internal base value and given parameters, up to the specified evaluation channel (inclusive)
```

<a id="sym-617735"></a>

## FAggregator::ReverseEvaluate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 313 · prototype

```
UE_API float FAggregator::ReverseEvaluate(float FinalValue,const FAggregatorEvaluateParameters & Parameters) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614835)

Комментарий исходника

```
Works backwards to calculate the base value. Used on clients for doing predictive modifiers
```

<a id="sym-617736"></a>

## FAggregator::EvaluateWithBase

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 316 · prototype

```
UE_API float FAggregator::EvaluateWithBase(float InlineBaseValue,const FAggregatorEvaluateParameters & Parameters) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614834)

Комментарий исходника

```
Evaluates the Aggregator with an arbitrary base value
```

<a id="sym-617737"></a>

## FAggregator::EvaluateBonus

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 319 · prototype

```
UE_API float FAggregator::EvaluateBonus(const FAggregatorEvaluateParameters & Parameters) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614836)

Комментарий исходника

```
Evaluates the Aggregator to compute its "bonus" (final - base) value
```

<a id="sym-617738"></a>

## FAggregator::EvaluateContribution

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 322 · prototype

```
UE_API float FAggregator::EvaluateContribution(const FAggregatorEvaluateParameters & Parameters,FActiveGameplayEffectHandle ActiveHandle) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614837)

Комментарий исходника

```
Evaluates the contribution from the GE associated with ActiveHandle
```

<a id="sym-617739"></a>

## FAggregator::EvaluateQualificationForAllMods

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 325 · prototype

```
UE_API void FAggregator::EvaluateQualificationForAllMods(const FAggregatorEvaluateParameters & Parameters) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614838)

Комментарий исходника

```
Calls ::UpdateQualifies on each mod. Useful for when you need to manually inspect aggregators
```

<a id="sym-617740"></a>

## FAggregator::TakeSnapshotOf

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 327 · prototype

```
UE_API void FAggregator::TakeSnapshotOf(const FAggregator & AggToSnapshot)
```

[Разбор связанной реализации](symbols-0615.md#sym-614852)

<a id="sym-617741"></a>

## FAggregator::AddModsFrom

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 332 · prototype

```
UE_API void FAggregator::AddModsFrom(const FAggregator & SourceAggregator)
```

[Разбор связанной реализации](symbols-0615.md#sym-614846)

<a id="sym-617742"></a>

## FAggregator::AddDependent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 334 · prototype

```
UE_API void FAggregator::AddDependent(FActiveGameplayEffectHandle Handle)
```

[Разбор связанной реализации](symbols-0615.md#sym-614847)

<a id="sym-617743"></a>

## FAggregator::RemoveDependent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 335 · prototype

```
UE_API void FAggregator::RemoveDependent(FActiveGameplayEffectHandle Handle)
```

[Разбор связанной реализации](symbols-0615.md#sym-614848)

<a id="sym-617744"></a>

## FAggregator::GetAllAggregatorMods

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 342 · prototype

```
UE_API void FAggregator::GetAllAggregatorMods(OUT TMap<EGameplayModEvaluationChannel,const TArray<FAggregatorMod> * > & OutMods) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614849)

Комментарий исходника

```
Populate a mapping of channel to corresponding mods

@param OutMods	Mapping of channel enum to mods
```

<a id="sym-617745"></a>

## FAggregator::OnActiveEffectDependenciesSwapped

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 350 · prototype

```
UE_API void FAggregator::OnActiveEffectDependenciesSwapped(const TMap<FActiveGameplayEffectHandle,FActiveGameplayEffectHandle> & SwappedDependencies)
```

[Разбор связанной реализации](symbols-0615.md#sym-614850)

Комментарий исходника

```
Called when the aggregator's gameplay effect dependencies have potentially been swapped out for new ones, like when GE arrays are cloned.
Updates the modifier channel container appropriately, as well as directly-specified dependents.

@param SwappedDependencies	Mapping of old gameplay effect handles to new replacements
```

<a id="sym-617746"></a>

## FAggregator::ForEachMod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 353 · prototype

```
UE_API void FAggregator::ForEachMod(TFunction<void (const FAggregatorModInfo &)>) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614851)

Комментарий исходника

```
Helper function for iterating through all mods within the aggregator
```

<a id="sym-617747"></a>

## FAggregator::BroadcastOnDirty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 363 · prototype

```
UE_API void FAggregator::BroadcastOnDirty()
```

[Разбор связанной реализации](symbols-0615.md#sym-614853)

<a id="sym-617748"></a>

## FAggregatorRef::FAggregatorRef

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 380 · function

```
FAggregatorRef::FAggregatorRef()
```

AST · строки 380–380

```
380 Пустое тело функции.
```

<a id="sym-617749"></a>

## FAggregatorRef::FAggregatorRef

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 381 · function

```
FAggregatorRef::FAggregatorRef(FAggregator * InData)
```

AST · строки 381–381

```
381 Инициализирует — : Data(InData)
381 Пустое тело функции.
```

<a id="sym-617750"></a>

## FAggregatorRef::Get

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 383 · function

```
FAggregator * FAggregatorRef::Get() const
```

Возвращает результат Data.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–383

```
383 Возвращает Data.Get()
```

<a id="sym-617751"></a>

## FAggregatorRef::TakeSnapshotOf

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 387 · prototype

```
UE_API void FAggregatorRef::TakeSnapshotOf(const FAggregatorRef & RefToSnapshot)
```

[Разбор связанной реализации](symbols-0615.md#sym-614854)

<a id="sym-617752"></a>

## FScopedAggregatorOnDirtyBatch::FScopedAggregatorOnDirtyBatch

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 399 · prototype

```
UE_API FScopedAggregatorOnDirtyBatch::FScopedAggregatorOnDirtyBatch()
```

[Разбор связанной реализации](symbols-0615.md#sym-614855)

<a id="sym-617753"></a>

## FScopedAggregatorOnDirtyBatch::~FScopedAggregatorOnDirtyBatch

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 400 · prototype

```
UE_API FScopedAggregatorOnDirtyBatch::~FScopedAggregatorOnDirtyBatch()
```

[Разбор связанной реализации](symbols-0615.md#sym-614856)

<a id="sym-617754"></a>

## FScopedAggregatorOnDirtyBatch::BeginLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 402 · prototype

```
UE_API void FScopedAggregatorOnDirtyBatch::BeginLock()
```

[Разбор связанной реализации](symbols-0615.md#sym-614857)

<a id="sym-617755"></a>

## FScopedAggregatorOnDirtyBatch::EndLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 403 · prototype

```
UE_API void FScopedAggregatorOnDirtyBatch::EndLock()
```

[Разбор связанной реализации](symbols-0615.md#sym-614858)

<a id="sym-617756"></a>

## FScopedAggregatorOnDirtyBatch::BeginNetReceiveLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 405 · prototype

```
UE_API void FScopedAggregatorOnDirtyBatch::BeginNetReceiveLock()
```

[Разбор связанной реализации](symbols-0615.md#sym-614859)

<a id="sym-617757"></a>

## FScopedAggregatorOnDirtyBatch::EndNetReceiveLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAggregator.h, строка 406 · prototype

```
UE_API void FScopedAggregatorOnDirtyBatch::EndNetReceiveLock()
```

[Разбор связанной реализации](symbols-0615.md#sym-614860)

<a id="sym-617758"></a>

## FGameplayEffectAttributeCaptureDefinition::FGameplayEffectAttributeCaptureDefinition

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAttributeCaptureDefinition.h, строка 27 · function

```
GENERATED_USTRUCT_BODY () FGameplayEffectAttributeCaptureDefinition::FGameplayEffectAttributeCaptureDefinition()
```

AST · строки 27–31

```
29 Записывает в AttributeSource значение EGameplayEffectAttributeCaptureSource::Source
30 Записывает в bSnapshot значение false
```

<a id="sym-617759"></a>

## FGameplayEffectAttributeCaptureDefinition::FGameplayEffectAttributeCaptureDefinition

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAttributeCaptureDefinition.h, строка 33 · function

```
FGameplayEffectAttributeCaptureDefinition::FGameplayEffectAttributeCaptureDefinition(FGameplayAttribute InAttribute,EGameplayEffectAttributeCaptureSource InSource,bool InSnapshot)
```

AST · строки 33–37

```
34 Инициализирует — : AttributeToCapture(MoveTemp(InAttribute)), AttributeSource(InSource), bSnapshot(InSnapshot)
35 Пустое тело функции.
```

<a id="sym-617760"></a>

## FGameplayEffectAttributeCaptureDefinition::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAttributeCaptureDefinition.h, строка 52 · prototype

```
UE_API bool FGameplayEffectAttributeCaptureDefinition::operator ==(const FGameplayEffectAttributeCaptureDefinition & Other) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614975)

Комментарий исходника

```
Equality/Inequality operators
```

<a id="sym-617761"></a>

## FGameplayEffectAttributeCaptureDefinition::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAttributeCaptureDefinition.h, строка 53 · prototype

```
UE_API bool FGameplayEffectAttributeCaptureDefinition::operator !=(const FGameplayEffectAttributeCaptureDefinition & Other) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614976)

<a id="sym-617762"></a>

## GetTypeHash

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAttributeCaptureDefinition.h, строка 60 · function

```
uint32 GetTypeHash(const FGameplayEffectAttributeCaptureDefinition & CaptureDef)
```

AST · строки 60–67

```
62 Объявляет — uint32 Hash = 0;
63 Записывает в Hash значение HashCombine(Hash, GetTypeHash(CaptureDef.AttributeToCapture))
64 Записывает в Hash значение HashCombine(Hash, GetTypeHash(static_cast<uint8>(CaptureDef.AttributeSource)))
65 Записывает в Hash значение HashCombine(Hash, GetTypeHash(CaptureDef.bSnapshot))
66 Возвращает Hash
```

<a id="sym-617763"></a>

## FGameplayEffectAttributeCaptureDefinition::ToSimpleString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectAttributeCaptureDefinition.h, строка 69 · prototype

```
UE_API FString FGameplayEffectAttributeCaptureDefinition::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614977)

<a id="sym-617764"></a>

## UGameplayEffectCalculation::GetAttributeCaptureDefinitions

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectCalculation.h, строка 22 · prototype

```
UE_API const TArray<FGameplayEffectAttributeCaptureDefinition> & UGameplayEffectCalculation::GetAttributeCaptureDefinitions() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614865)

Комментарий исходника

```
Simple accessor to capture definitions for attributes
```

<a id="sym-617765"></a>

## UGameplayEffectComponent::UGameplayEffectComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponent.h, строка 38 · prototype

```
UE_API UGameplayEffectComponent::UGameplayEffectComponent()
```

[Разбор связанной реализации](symbols-0615.md#sym-614866)

Комментарий исходника

```
Constructor
```

<a id="sym-617766"></a>

## UGameplayEffectComponent::GetOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponent.h, строка 41 · prototype

```
UE_API UGameplayEffect * UGameplayEffectComponent::GetOwner() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614867)

Комментарий исходника

```
Returns the GameplayEffect that owns this Component (the Outer)
```

<a id="sym-617767"></a>

## UGameplayEffectComponent::CanGameplayEffectApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponent.h, строка 47 · function

```
bool UGameplayEffectComponent::CanGameplayEffectApply(const FActiveGameplayEffectsContainer & ActiveGEContainer,const FGameplayEffectSpec & GESpec) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-617768"></a>

## UGameplayEffectComponent::OnActiveGameplayEffectAdded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponent.h, строка 54 · function

```
bool UGameplayEffectComponent::OnActiveGameplayEffectAdded(FActiveGameplayEffectsContainer & ActiveGEContainer,FActiveGameplayEffect & ActiveGE) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-617769"></a>

## UGameplayEffectComponent::OnGameplayEffectExecuted

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponent.h, строка 60 · function

```
void UGameplayEffectComponent::OnGameplayEffectExecuted(FActiveGameplayEffectsContainer & ActiveGEContainer,FGameplayEffectSpec & GESpec,FPredictionKey & PredictionKey) const
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-617770"></a>

## UGameplayEffectComponent::OnGameplayEffectApplied

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponent.h, строка 66 · function

```
void UGameplayEffectComponent::OnGameplayEffectApplied(FActiveGameplayEffectsContainer & ActiveGEContainer,FGameplayEffectSpec & GESpec,FPredictionKey & PredictionKey) const
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-617771"></a>

## UGameplayEffectComponent::OnGameplayEffectChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponent.h, строка 71 · function

```
void UGameplayEffectComponent::OnGameplayEffectChanged()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-617772"></a>

## UGameplayEffectComponent::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponent.h, строка 78 · prototype

```
UE_API EDataValidationResult UGameplayEffectComponent::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614868)

Комментарий исходника

```
Allow each Gameplay Effect Component to validate its own data.  Any warnings/errors will immediately show up in the Gameplay Effect when in Editor.
The default implementation ensures we only have a single type of any given class.  Override this function to change that functionality and use Super::Super::IsDataValid if needed.
```

<a id="sym-617773"></a>

## FindParentComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponent.h, строка 91 · function

```
const GEComponentClass * FindParentComponent(const GEComponentClass & ChildComponent)
```

AST · строки 91–96

```
93 Объявляет — const LateBindGameplayEffect* ChildGE = ChildComponent.GetOwner();
94 Объявляет — const LateBindGameplayEffect* ParentGE = ChildGE ? Cast<LateBindGameplayEffect>(ChildGE->GetClass()->GetArchetypeForCDO()) : nullptr;
95 Возвращает ParentGE ? ParentGE->template FindComponent<GEComponentClass>() : nullptr
```

<a id="sym-617774"></a>

## UAbilitiesGameplayEffectComponent::UAbilitiesGameplayEffectComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/AbilitiesGameplayEffectComponent.h, строка 46 · prototype

```
UE_API UAbilitiesGameplayEffectComponent::UAbilitiesGameplayEffectComponent()
```

[Разбор связанной реализации](symbols-0615.md#sym-614870)

Комментарий исходника

```
Constructor
```

<a id="sym-617775"></a>

## UAbilitiesGameplayEffectComponent::OnActiveGameplayEffectAdded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/AbilitiesGameplayEffectComponent.h, строка 49 · prototype

```
UE_API bool UAbilitiesGameplayEffectComponent::OnActiveGameplayEffectAdded(FActiveGameplayEffectsContainer & ActiveGEContainer,FActiveGameplayEffect & ActiveGE) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614877)

Комментарий исходника

```
Register for the appropriate events when we're applied
```

<a id="sym-617776"></a>

## UAbilitiesGameplayEffectComponent::AddGrantedAbilityConfig

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/AbilitiesGameplayEffectComponent.h, строка 52 · prototype

```
UE_API void UAbilitiesGameplayEffectComponent::AddGrantedAbilityConfig(const FGameplayAbilitySpecConfig & Config)
```

[Разбор связанной реализации](symbols-0615.md#sym-614871)

Комментарий исходника

```
Adds an entry for granting Gameplay Abilities
```

<a id="sym-617777"></a>

## UAbilitiesGameplayEffectComponent::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/AbilitiesGameplayEffectComponent.h, строка 56 · prototype

```
UE_API EDataValidationResult UAbilitiesGameplayEffectComponent::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614879)

Комментарий исходника

```
Warn on misconfigured Gameplay Effect
```

<a id="sym-617778"></a>

## UAbilitiesGameplayEffectComponent::OnInhibitionChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/AbilitiesGameplayEffectComponent.h, строка 61 · prototype

```
UE_API void UAbilitiesGameplayEffectComponent::OnInhibitionChanged(FActiveGameplayEffectHandle ActiveGEHandle,bool bIsInhibited) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614872)

Комментарий исходника

```
This allows us to be notified when the owning GameplayEffect has had its inhibition changed (which can happen on the initial application).
```

<a id="sym-617779"></a>

## UAbilitiesGameplayEffectComponent::GrantAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/AbilitiesGameplayEffectComponent.h, строка 64 · function

```
void UAbilitiesGameplayEffectComponent::GrantAbilities(FActiveGameplayEffectHandle ActiveGEHandle) const
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-617780"></a>

## UAbilitiesGameplayEffectComponent::RemoveAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/AbilitiesGameplayEffectComponent.h, строка 67 · function

```
void UAbilitiesGameplayEffectComponent::RemoveAbilities(FActiveGameplayEffectHandle ActiveGEHandle) const
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-617781"></a>

## UAbilitiesGameplayEffectComponent::GrantAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/AbilitiesGameplayEffectComponent.h, строка 70 · prototype

```
UE_API void UAbilitiesGameplayEffectComponent::GrantAbilities(UAbilitySystemComponent & OwningASC,const FActiveGameplayEffect & ActiveGE) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614873)

Комментарий исходника

```
We should grant the configured Gameplay Abilities
```

<a id="sym-617782"></a>

## UAbilitiesGameplayEffectComponent::RemoveAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/AbilitiesGameplayEffectComponent.h, строка 73 · prototype

```
UE_API void UAbilitiesGameplayEffectComponent::RemoveAbilities(UAbilitySystemComponent & OwningASC,const FActiveGameplayEffect & ActiveGE) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614875)

Комментарий исходника

```
We should remove the configured Gameplay Abilities
```

<a id="sym-617783"></a>

## UAbilitiesGameplayEffectComponent::OnActiveGameplayEffectRemoved

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/AbilitiesGameplayEffectComponent.h, строка 77 · prototype

```
UE_API void UAbilitiesGameplayEffectComponent::OnActiveGameplayEffectRemoved(const FGameplayEffectRemovalInfo & RemovalInfo) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614878)

Комментарий исходника

```
We must undo all effects when removed
```

<a id="sym-617784"></a>

## UAdditionalEffectsGameplayEffectComponent::OnActiveGameplayEffectAdded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/AdditionalEffectsGameplayEffectComponent.h, строка 21 · prototype

```
UE_API bool UAdditionalEffectsGameplayEffectComponent::OnActiveGameplayEffectAdded(FActiveGameplayEffectsContainer & GEContainer,FActiveGameplayEffect & ActiveGE) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614880)

Комментарий исходника

```
Called when a Gameplay Effect is Added to the ActiveGameplayEffectsContainer.  We register a callback to execute the OnComplete Gameplay Effects.
```

<a id="sym-617785"></a>

## UAdditionalEffectsGameplayEffectComponent::OnGameplayEffectApplied

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/AdditionalEffectsGameplayEffectComponent.h, строка 26 · prototype

```
UE_API void UAdditionalEffectsGameplayEffectComponent::OnGameplayEffectApplied(FActiveGameplayEffectsContainer & ActiveGEContainer,FGameplayEffectSpec & GESpec,FPredictionKey & PredictionKey) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614881)

Комментарий исходника

```
Called when a Gameplay Effect is applied.  This executes the OnApplication Gameplay Effects.
```

<a id="sym-617786"></a>

## UAdditionalEffectsGameplayEffectComponent::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/AdditionalEffectsGameplayEffectComponent.h, строка 32 · prototype

```
UE_API EDataValidationResult UAdditionalEffectsGameplayEffectComponent::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614883)

Комментарий исходника

```
There are some fields that are incompatible with one another, so let's catch them during configuration phase.
```

<a id="sym-617787"></a>

## UAdditionalEffectsGameplayEffectComponent::OnActiveGameplayEffectRemoved

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/AdditionalEffectsGameplayEffectComponent.h, строка 40 · prototype

```
UE_API void UAdditionalEffectsGameplayEffectComponent::OnActiveGameplayEffectRemoved(const FGameplayEffectRemovalInfo & RemovalInfo,FActiveGameplayEffectsContainer * ActiveGEContainer) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614882)

Комментарий исходника

```
Whenever the ActiveGE gets removed, we want to apply the configured OnComplete GameplayEffects
```

<a id="sym-617788"></a>

## UAssetTagsGameplayEffectComponent::PostInitProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/AssetTagsGameplayEffectComponent.h, строка 19 · prototype

```
UE_API void UAssetTagsGameplayEffectComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0615.md#sym-614884)

Комментарий исходника

```
Setup a better EditorFriendlyName and do some initialization
```

<a id="sym-617789"></a>

## UAssetTagsGameplayEffectComponent::OnGameplayEffectChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/AssetTagsGameplayEffectComponent.h, строка 22 · prototype

```
UE_API void UAssetTagsGameplayEffectComponent::OnGameplayEffectChanged()
```

[Разбор связанной реализации](symbols-0615.md#sym-614885)

Комментарий исходника

```
Needed to properly apply FInheritedTagContainer properties
```

<a id="sym-617790"></a>

## UAssetTagsGameplayEffectComponent::GetConfiguredAssetTagChanges

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/AssetTagsGameplayEffectComponent.h, строка 25 · function

```
const FInheritedTagContainer & UAssetTagsGameplayEffectComponent::GetConfiguredAssetTagChanges() const
```

Границы Ctags · строки 25–25

```
25 Возвращает InheritableAssetTags
```

<a id="sym-617791"></a>

## UAssetTagsGameplayEffectComponent::SetAndApplyAssetTagChanges

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/AssetTagsGameplayEffectComponent.h, строка 28 · prototype

```
UE_API void UAssetTagsGameplayEffectComponent::SetAndApplyAssetTagChanges(const FInheritedTagContainer & TagContainerMods)
```

[Разбор связанной реализации](symbols-0615.md#sym-614887)

Комментарий исходника

```
Applies the Asset Tags to the GameplayEffect (and saves those changes)
```

<a id="sym-617792"></a>

## UAssetTagsGameplayEffectComponent::PostEditChangeProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/AssetTagsGameplayEffectComponent.h, строка 32 · prototype

```
UE_API void UAssetTagsGameplayEffectComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0615.md#sym-614886)

Комментарий исходника

```
Needed to properly update FInheritedTagContainer properties
```

<a id="sym-617793"></a>

## UAssetTagsGameplayEffectComponent::GetInheritableAssetTagsName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/AssetTagsGameplayEffectComponent.h, строка 36 · function

```
const FName & UAssetTagsGameplayEffectComponent::GetInheritableAssetTagsName()
```

Границы Ctags · строки 36–40

```
38 Объявляет — static FName NAME_InheritableAssetTags = GET_MEMBER_NAME_CHECKED(UAssetTagsGameplayEffectComponent, InheritableAssetTags);
39 Возвращает NAME_InheritableAssetTags
```

<a id="sym-617794"></a>

## UAssetTagsGameplayEffectComponent::ApplyAssetTagChanges

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/AssetTagsGameplayEffectComponent.h, строка 45 · prototype

```
UE_API void UAssetTagsGameplayEffectComponent::ApplyAssetTagChanges() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614888)

Комментарий исходника

```
Applies the Asset Tags to the GameplayEffect
```

<a id="sym-617795"></a>

## UBlockAbilityTagsGameplayEffectComponent::PostInitProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/BlockAbilityTagsGameplayEffectComponent.h, строка 19 · prototype

```
UE_API void UBlockAbilityTagsGameplayEffectComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0615.md#sym-614889)

Комментарий исходника

```
Setup an EditorFriendlyName and do some initialization
```

<a id="sym-617796"></a>

## UBlockAbilityTagsGameplayEffectComponent::OnGameplayEffectChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/BlockAbilityTagsGameplayEffectComponent.h, строка 22 · prototype

```
UE_API void UBlockAbilityTagsGameplayEffectComponent::OnGameplayEffectChanged()
```

[Разбор связанной реализации](symbols-0615.md#sym-614890)

Комментарий исходника

```
Needed to properly apply FInheritedTagContainer properties
```

<a id="sym-617797"></a>

## UBlockAbilityTagsGameplayEffectComponent::GetConfiguredBlockedAbilityTagChanges

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/BlockAbilityTagsGameplayEffectComponent.h, строка 25 · function

```
const FInheritedTagContainer & UBlockAbilityTagsGameplayEffectComponent::GetConfiguredBlockedAbilityTagChanges() const
```

Границы Ctags · строки 25–25

```
25 Возвращает InheritableBlockedAbilityTagsContainer
```

<a id="sym-617798"></a>

## UBlockAbilityTagsGameplayEffectComponent::SetAndApplyBlockedAbilityTagChanges

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/BlockAbilityTagsGameplayEffectComponent.h, строка 28 · prototype

```
UE_API void UBlockAbilityTagsGameplayEffectComponent::SetAndApplyBlockedAbilityTagChanges(const FInheritedTagContainer & TagContainerMods)
```

[Разбор связанной реализации](symbols-0615.md#sym-614893)

Комментарий исходника

```
Applies the Blocked Ability Tags to the GameplayEffect (and saves those changes) so that when the Gameplay Effect is applied, these Blocking Tags are then applied to the Target Actor
```

<a id="sym-617799"></a>

## UBlockAbilityTagsGameplayEffectComponent::PostEditChangeProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/BlockAbilityTagsGameplayEffectComponent.h, строка 32 · prototype

```
UE_API void UBlockAbilityTagsGameplayEffectComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0615.md#sym-614891)

Комментарий исходника

```
Needed to properly update FInheritedTagContainer properties
```

<a id="sym-617800"></a>

## UBlockAbilityTagsGameplayEffectComponent::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/BlockAbilityTagsGameplayEffectComponent.h, строка 35 · prototype

```
UE_API EDataValidationResult UBlockAbilityTagsGameplayEffectComponent::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614892)

Комментарий исходника

```
Validate incompatible configurations
```

<a id="sym-617801"></a>

## UBlockAbilityTagsGameplayEffectComponent::GetInheritableBlockedAbilityTagsContainerPropertyName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/BlockAbilityTagsGameplayEffectComponent.h, строка 39 · function

```
const FName & UBlockAbilityTagsGameplayEffectComponent::GetInheritableBlockedAbilityTagsContainerPropertyName()
```

Границы Ctags · строки 39–43

```
41 Объявляет — static FName NAME_InheritableBlockedAbilityTagsContainer = GET_MEMBER_NAME_CHECKED(UBlockAbilityTagsGameplayEffectComponent, InheritableBlockedAbilityTagsContainer);
42 Возвращает NAME_InheritableBlockedAbilityTagsContainer
```

<a id="sym-617802"></a>

## UBlockAbilityTagsGameplayEffectComponent::ApplyBlockedAbilityTagChanges

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/BlockAbilityTagsGameplayEffectComponent.h, строка 48 · prototype

```
UE_API void UBlockAbilityTagsGameplayEffectComponent::ApplyBlockedAbilityTagChanges() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614894)

Комментарий исходника

```
Applies the Blocked Ability Tags to the owning GameplayEffect
```

<a id="sym-617803"></a>

## UCancelAbilityTagsGameplayEffectComponent::PostInitProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/CancelAbilityTagsGameplayEffectComponent.h, строка 31 · prototype

```
UE_API void UCancelAbilityTagsGameplayEffectComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0615.md#sym-614895)

Комментарий исходника

```
Set up an EditorFriendlyName and do some initialization
```

<a id="sym-617804"></a>

## UCancelAbilityTagsGameplayEffectComponent::OnGameplayEffectChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/CancelAbilityTagsGameplayEffectComponent.h, строка 34 · prototype

```
UE_API void UCancelAbilityTagsGameplayEffectComponent::OnGameplayEffectChanged()
```

[Разбор связанной реализации](symbols-0615.md#sym-614898)

Комментарий исходника

```
Needed to properly apply FInheritedTagContainer properties
```

<a id="sym-617805"></a>

## UCancelAbilityTagsGameplayEffectComponent::OnGameplayEffectExecuted

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/CancelAbilityTagsGameplayEffectComponent.h, строка 37 · prototype

```
UE_API void UCancelAbilityTagsGameplayEffectComponent::OnGameplayEffectExecuted(FActiveGameplayEffectsContainer & ActiveGEContainer,FGameplayEffectSpec & GESpec,FPredictionKey & PredictionKey) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614897)

Комментарий исходника

```
Needed to cancel abilities if we're canceling abilities on execution
```

<a id="sym-617806"></a>

## UCancelAbilityTagsGameplayEffectComponent::OnGameplayEffectApplied

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/CancelAbilityTagsGameplayEffectComponent.h, строка 40 · prototype

```
UE_API void UCancelAbilityTagsGameplayEffectComponent::OnGameplayEffectApplied(FActiveGameplayEffectsContainer & ActiveGEContainer,FGameplayEffectSpec & GESpec,FPredictionKey & PredictionKey) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614896)

Комментарий исходника

```
Needed to cancel abilities if we're canceling abilities on effect application
```

<a id="sym-617807"></a>

## UCancelAbilityTagsGameplayEffectComponent::SetAndApplyCanceledAbilityTagChanges

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/CancelAbilityTagsGameplayEffectComponent.h, строка 43 · prototype

```
UE_API void UCancelAbilityTagsGameplayEffectComponent::SetAndApplyCanceledAbilityTagChanges(const FInheritedTagContainer & CanceledAbilityWithTagsMods,const FInheritedTagContainer & CanceledAbilityWithoutTagsMods)
```

[Разбор связанной реализации](symbols-0615.md#sym-614899)

Комментарий исходника

```
Applies the Canceled Ability Tags to the GameplayEffect (and saves those changes) so that when the Gameplay Effect is applied, abilities with these tags are cancelled
```

<a id="sym-617808"></a>

## UCancelAbilityTagsGameplayEffectComponent::CancelOwnerAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/CancelAbilityTagsGameplayEffectComponent.h, строка 46 · prototype

```
void UCancelAbilityTagsGameplayEffectComponent::CancelOwnerAbilities(const FActiveGameplayEffectsContainer & ActiveGEContainer) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614900)

<a id="sym-617809"></a>

## UCancelAbilityTagsGameplayEffectComponent::PostEditChangeProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/CancelAbilityTagsGameplayEffectComponent.h, строка 50 · prototype

```
UE_API void UCancelAbilityTagsGameplayEffectComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0615.md#sym-614901)

Комментарий исходника

```
Needed to properly update FInheritedTagContainer properties
```

<a id="sym-617810"></a>

## UCancelAbilityTagsGameplayEffectComponent::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/CancelAbilityTagsGameplayEffectComponent.h, строка 53 · prototype

```
UE_API EDataValidationResult UCancelAbilityTagsGameplayEffectComponent::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614902)

Комментарий исходника

```
Validate incompatible configurations
```

<a id="sym-617811"></a>

## UCancelAbilityTagsGameplayEffectComponent::GetInheritableCancelAbilitiesWithTagsContainerPropertyName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/CancelAbilityTagsGameplayEffectComponent.h, строка 56 · function

```
const FName & UCancelAbilityTagsGameplayEffectComponent::GetInheritableCancelAbilitiesWithTagsContainerPropertyName()
```

Границы Ctags · строки 56–60

```
58 Объявляет — static FName NAME_InheritableCancelAbilitiesWithTagsContainer = GET_MEMBER_NAME_CHECKED(UCancelAbilityTagsGameplayEffectComponent, InheritableCancelAbilitiesWithTagsContainer);
59 Возвращает NAME_InheritableCancelAbilitiesWithTagsContainer
```

<a id="sym-617812"></a>

## UCancelAbilityTagsGameplayEffectComponent::GetInheritableCancelAbilitiesWithoutTagsContainerPropertyName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/CancelAbilityTagsGameplayEffectComponent.h, строка 62 · function

```
const FName & UCancelAbilityTagsGameplayEffectComponent::GetInheritableCancelAbilitiesWithoutTagsContainerPropertyName()
```

Границы Ctags · строки 62–66

```
64 Объявляет — static FName NAME_InheritableCancelAbilitiesWithoutTagsContainer = GET_MEMBER_NAME_CHECKED(UCancelAbilityTagsGameplayEffectComponent, InheritableCancelAbilitiesWithoutTagsContainer);
65 Возвращает NAME_InheritableCancelAbilitiesWithoutTagsContainer
```

<a id="sym-617813"></a>

## UChanceToApplyGameplayEffectComponent::PostLoad

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/ChanceToApplyGameplayEffectComponent.h, строка 20 · prototype

```
UE_API void UChanceToApplyGameplayEffectComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0615.md#sym-614903)

Комментарий исходника

```
Warn of errors in the Editor
```

<a id="sym-617814"></a>

## UChanceToApplyGameplayEffectComponent::CanGameplayEffectApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/ChanceToApplyGameplayEffectComponent.h, строка 23 · prototype

```
UE_API bool UChanceToApplyGameplayEffectComponent::CanGameplayEffectApply(const FActiveGameplayEffectsContainer & ActiveGEContainer,const FGameplayEffectSpec & GESpec) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614904)

Комментарий исходника

```
Determine if we can apply this GameplayEffect or not
```

<a id="sym-617815"></a>

## UChanceToApplyGameplayEffectComponent::GetChanceToApplyToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/ChanceToApplyGameplayEffectComponent.h, строка 26 · function

```
const FScalableFloat & UChanceToApplyGameplayEffectComponent::GetChanceToApplyToTarget() const
```

Границы Ctags · строки 26–26

```
26 Возвращает ChanceToApplyToTarget
```

<a id="sym-617816"></a>

## UChanceToApplyGameplayEffectComponent::SetChanceToApplyToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/ChanceToApplyGameplayEffectComponent.h, строка 29 · prototype

```
UE_API void UChanceToApplyGameplayEffectComponent::SetChanceToApplyToTarget(const FScalableFloat & ChanceToApplyToTarget)
```

[Разбор связанной реализации](symbols-0615.md#sym-614905)

Комментарий исходника

```
Set the chance to apply to target
```

<a id="sym-617817"></a>

## UCustomCanApplyGameplayEffectComponent::UCustomCanApplyGameplayEffectComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/CustomCanApplyGameplayEffectComponent.h, строка 19 · prototype

```
UE_API UCustomCanApplyGameplayEffectComponent::UCustomCanApplyGameplayEffectComponent()
```

[Разбор связанной реализации](symbols-0615.md#sym-614906)

<a id="sym-617818"></a>

## UCustomCanApplyGameplayEffectComponent::CanGameplayEffectApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/CustomCanApplyGameplayEffectComponent.h, строка 22 · prototype

```
UE_API bool UCustomCanApplyGameplayEffectComponent::CanGameplayEffectApply(const FActiveGameplayEffectsContainer & ActiveGEContainer,const FGameplayEffectSpec & GESpec) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614907)

Комментарий исходника

```
Determine if we can apply this GameplayEffect or not
```

<a id="sym-617819"></a>

## UImmunityGameplayEffectComponent::UImmunityGameplayEffectComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/ImmunityGameplayEffectComponent.h, строка 23 · prototype

```
UE_API UImmunityGameplayEffectComponent::UImmunityGameplayEffectComponent()
```

[Разбор связанной реализации](symbols-0615.md#sym-614908)

Комментарий исходника

```
Constructor to set EditorFriendlyName
```

<a id="sym-617820"></a>

## UImmunityGameplayEffectComponent::OnActiveGameplayEffectAdded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/ImmunityGameplayEffectComponent.h, строка 26 · prototype

```
UE_API bool UImmunityGameplayEffectComponent::OnActiveGameplayEffectAdded(FActiveGameplayEffectsContainer & ActiveGEContainer,FActiveGameplayEffect & ActiveGE) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614909)

Комментарий исходника

```
We need to register our callback to check for Immunity
```

<a id="sym-617821"></a>

## UImmunityGameplayEffectComponent::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/ImmunityGameplayEffectComponent.h, строка 32 · prototype

```
UE_API EDataValidationResult UImmunityGameplayEffectComponent::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614912)

Комментарий исходника

```
Warn about instant Gameplay Effects as they do not persist over time (and therefore cannot grant immunity)
```

<a id="sym-617822"></a>

## UImmunityGameplayEffectComponent::AllowGameplayEffectApplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/ImmunityGameplayEffectComponent.h, строка 37 · prototype

```
UE_API bool UImmunityGameplayEffectComponent::AllowGameplayEffectApplication(const FActiveGameplayEffectsContainer & ActiveGEContainer,const FGameplayEffectSpec & GESpecToConsider,FActiveGameplayEffectHandle ImmunityActiveGE) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614911)

Комментарий исходника

```
We register with the AbilitySystemComponent to try and block any GESpecs we think we should be immune to
```

<a id="sym-617823"></a>

## URemoveOtherGameplayEffectComponent::URemoveOtherGameplayEffectComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/RemoveOtherGameplayEffectComponent.h, строка 21 · prototype

```
UE_API URemoveOtherGameplayEffectComponent::URemoveOtherGameplayEffectComponent()
```

[Разбор связанной реализации](symbols-0615.md#sym-614913)

Комментарий исходника

```
Constructor to set EditorFriendlyName
```

<a id="sym-617824"></a>

## URemoveOtherGameplayEffectComponent::OnGameplayEffectApplied

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/RemoveOtherGameplayEffectComponent.h, строка 26 · prototype

```
UE_API void URemoveOtherGameplayEffectComponent::OnGameplayEffectApplied(FActiveGameplayEffectsContainer & ActiveGEContainer,FGameplayEffectSpec & GESpec,FPredictionKey & PredictionKey) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614914)

Комментарий исходника

```
We will re-run RemoveGameplayEffectQueries every time the owning Gameplay Effect is applied.
```

<a id="sym-617825"></a>

## URemoveOtherGameplayEffectComponent::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/RemoveOtherGameplayEffectComponent.h, строка 32 · prototype

```
UE_API EDataValidationResult URemoveOtherGameplayEffectComponent::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614915)

Комментарий исходника

```
Warn about periodic Gameplay Effects, that you probably instead want the OngoingTagRequirements in TagRequirementsGameplayEffectComponent
```

<a id="sym-617826"></a>

## UTargetTagRequirementsGameplayEffectComponent::UTargetTagRequirementsGameplayEffectComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/TargetTagRequirementsGameplayEffectComponent.h, строка 21 · prototype

```
UE_API UTargetTagRequirementsGameplayEffectComponent::UTargetTagRequirementsGameplayEffectComponent()
```

[Разбор связанной реализации](symbols-0615.md#sym-614916)

Комментарий исходника

```
Constructor to set EditorFriendlyName
```

<a id="sym-617827"></a>

## UTargetTagRequirementsGameplayEffectComponent::CanGameplayEffectApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/TargetTagRequirementsGameplayEffectComponent.h, строка 24 · prototype

```
UE_API bool UTargetTagRequirementsGameplayEffectComponent::CanGameplayEffectApply(const FActiveGameplayEffectsContainer & ActiveGEContainer,const FGameplayEffectSpec & GESpec) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614917)

Комментарий исходника

```
Can we apply to the ActiveGEContainer?
```

<a id="sym-617828"></a>

## UTargetTagRequirementsGameplayEffectComponent::OnActiveGameplayEffectAdded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/TargetTagRequirementsGameplayEffectComponent.h, строка 27 · prototype

```
UE_API bool UTargetTagRequirementsGameplayEffectComponent::OnActiveGameplayEffectAdded(FActiveGameplayEffectsContainer & GEContainer,FActiveGameplayEffect & ActiveGE) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614918)

Комментарий исходника

```
Once we've applied, we need to register for ongoing requirements
```

<a id="sym-617829"></a>

## UTargetTagRequirementsGameplayEffectComponent::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/TargetTagRequirementsGameplayEffectComponent.h, строка 33 · prototype

```
UE_API EDataValidationResult UTargetTagRequirementsGameplayEffectComponent::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614923)

Комментарий исходника

```
Validate incompatible configurations
```

<a id="sym-617830"></a>

## UTargetTagRequirementsGameplayEffectComponent::OnGameplayEffectRemoved

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/TargetTagRequirementsGameplayEffectComponent.h, строка 38 · prototype

```
void UTargetTagRequirementsGameplayEffectComponent::OnGameplayEffectRemoved(const FGameplayEffectRemovalInfo & GERemovalInfo,UAbilitySystemComponent * ASC,TArray<TTuple<FGameplayTag,FDelegateHandle>> AllBoundEvents) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614920)

Комментарий исходника

```
We need to be notified when we're removed to unregister some callbacks
```

<a id="sym-617831"></a>

## UTargetTagRequirementsGameplayEffectComponent::OnTagChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/TargetTagRequirementsGameplayEffectComponent.h, строка 41 · prototype

```
void UTargetTagRequirementsGameplayEffectComponent::OnTagChanged(const FGameplayTag GameplayTag,int32 NewCount,FActiveGameplayEffectHandle ActiveGEHandle) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614921)

Комментарий исходника

```
We need to register a callback for when the owner changes its tags.  When that happens, we need to figure out if our GE should continue to execute
```

<a id="sym-617832"></a>

## UTargetTagRequirementsGameplayEffectComponent::HaveRemovalRequirementsBeenMet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/TargetTagRequirementsGameplayEffectComponent.h, строка 44 · prototype

```
bool UTargetTagRequirementsGameplayEffectComponent::HaveRemovalRequirementsBeenMet(const FGameplayTagContainer & TargetOwnedTags,bool bNetAuthority) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614922)

Комментарий исходника

```
Have requirements to remove this Gameplay Effect been met?
```

<a id="sym-617833"></a>

## UTargetTagsGameplayEffectComponent::PostInitProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/TargetTagsGameplayEffectComponent.h, строка 19 · prototype

```
UE_API void UTargetTagsGameplayEffectComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0615.md#sym-614924)

Комментарий исходника

```
Setup an EditorFriendlyName and do some initialization
```

<a id="sym-617834"></a>

## UTargetTagsGameplayEffectComponent::OnGameplayEffectChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/TargetTagsGameplayEffectComponent.h, строка 22 · prototype

```
UE_API void UTargetTagsGameplayEffectComponent::OnGameplayEffectChanged()
```

[Разбор связанной реализации](symbols-0615.md#sym-614925)

Комментарий исходника

```
Needed to properly load FInheritedTagContainer properties
```

<a id="sym-617835"></a>

## UTargetTagsGameplayEffectComponent::GetConfiguredTargetTagChanges

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/TargetTagsGameplayEffectComponent.h, строка 25 · function

```
const FInheritedTagContainer & UTargetTagsGameplayEffectComponent::GetConfiguredTargetTagChanges() const
```

Границы Ctags · строки 25–25

```
25 Возвращает InheritableGrantedTagsContainer
```

<a id="sym-617836"></a>

## UTargetTagsGameplayEffectComponent::SetAndApplyTargetTagChanges

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/TargetTagsGameplayEffectComponent.h, строка 28 · prototype

```
UE_API void UTargetTagsGameplayEffectComponent::SetAndApplyTargetTagChanges(const FInheritedTagContainer & TagContainerMods)
```

[Разбор связанной реализации](symbols-0615.md#sym-614928)

Комментарий исходника

```
Applies the (Granted) Target Tags to the GameplayEffect (and saves those changes) so that it may grant these Tags the Target Actor when Applied
```

<a id="sym-617837"></a>

## UTargetTagsGameplayEffectComponent::PostEditChangeProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/TargetTagsGameplayEffectComponent.h, строка 32 · prototype

```
UE_API void UTargetTagsGameplayEffectComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0615.md#sym-614926)

Комментарий исходника

```
Needed to properly update FInheritedTagContainer properties
```

<a id="sym-617838"></a>

## UTargetTagsGameplayEffectComponent::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/TargetTagsGameplayEffectComponent.h, строка 35 · prototype

```
UE_API EDataValidationResult UTargetTagsGameplayEffectComponent::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614927)

Комментарий исходника

```
Validate incompatible configurations
```

<a id="sym-617839"></a>

## UTargetTagsGameplayEffectComponent::GetInheritableGrantedTagsContainerName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/TargetTagsGameplayEffectComponent.h, строка 39 · function

```
const FName & UTargetTagsGameplayEffectComponent::GetInheritableGrantedTagsContainerName()
```

Границы Ctags · строки 39–43

```
41 Объявляет — static FName NAME_InheritableGrantedTagsContainer = GET_MEMBER_NAME_CHECKED(UTargetTagsGameplayEffectComponent, InheritableGrantedTagsContainer);
42 Возвращает NAME_InheritableGrantedTagsContainer
```

<a id="sym-617840"></a>

## UTargetTagsGameplayEffectComponent::ApplyTargetTagChanges

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectComponents/TargetTagsGameplayEffectComponent.h, строка 48 · prototype

```
UE_API void UTargetTagsGameplayEffectComponent::ApplyTargetTagChanges() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614929)

Комментарий исходника

```
Applies the configured (Granted) Target Tags to the owning GameplayEffect.
```

<a id="sym-617841"></a>

## UGameplayEffectCustomApplicationRequirement::CanApplyGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectCustomApplicationRequirement.h, строка 23 · prototype

```
UE_API bool UGameplayEffectCustomApplicationRequirement::CanApplyGameplayEffect(const UGameplayEffect * GameplayEffect,const FGameplayEffectSpec & Spec,UAbilitySystemComponent * ASC) const
```

Явное объявление · строки 23–23

```
23 Событие UGameplayEffectCustomApplicationRequirement::CanApplyGameplayEffect допускает переопределение в Blueprint. Нативная точка реализации — CanApplyGameplayEffect_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0615.md#sym-614930)

<a id="sym-617842"></a>

## FGameplayEffectCustomExecutionParameters::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 23 · prototype

```
FGameplayEffectCustomExecutionParameters::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-617843"></a>

## FGameplayEffectCustomExecutionParameters::FGameplayEffectCustomExecutionParameters

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 29 · prototype

```
UE_API FGameplayEffectCustomExecutionParameters::FGameplayEffectCustomExecutionParameters(FGameplayEffectSpec & InOwningSpec,const TArray<FGameplayEffectExecutionScopedModifierInfo> & InScopedMods,UAbilitySystemComponent * InTargetAbilityComponent,const FGameplayTagContainer & InPassedIntags,const FPredictionKey & InPredictionKey)
```

[Разбор связанной реализации](symbols-0615.md#sym-614932)

<a id="sym-617844"></a>

## FGameplayEffectCustomExecutionParameters::FGameplayEffectCustomExecutionParameters

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 30 · prototype

```
UE_API FGameplayEffectCustomExecutionParameters::FGameplayEffectCustomExecutionParameters(FGameplayEffectSpec & InOwningSpec,const TArray<FGameplayEffectExecutionScopedModifierInfo> & InScopedMods,UAbilitySystemComponent * InTargetAbilityComponent,const FGameplayTagContainer & InPassedIntags,const FPredictionKey & InPredictionKey,const TArray<FActiveGameplayEffectHandle> & InIgnoreHandles)
```

[Разбор связанной реализации](symbols-0615.md#sym-614933)

<a id="sym-617845"></a>

## FGameplayEffectCustomExecutionParameters::GetOwningSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 33 · prototype

```
UE_API const FGameplayEffectSpec & FGameplayEffectCustomExecutionParameters::GetOwningSpec() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614934)

Комментарий исходника

```
Simple accessor to owning gameplay spec
```

<a id="sym-617846"></a>

## FGameplayEffectCustomExecutionParameters::GetOwningSpecForPreExecuteMod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 36 · prototype

```
UE_API FGameplayEffectSpec * FGameplayEffectCustomExecutionParameters::GetOwningSpecForPreExecuteMod() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614935)

Комментарий исходника

```
Non const access. Be careful with this, especially when modifying a spec after attribute capture.
```

<a id="sym-617847"></a>

## FGameplayEffectCustomExecutionParameters::GetTargetAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 39 · prototype

```
UE_API UAbilitySystemComponent * FGameplayEffectCustomExecutionParameters::GetTargetAbilitySystemComponent() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614936)

Комментарий исходника

```
Simple accessor to target ability system component
```

<a id="sym-617848"></a>

## FGameplayEffectCustomExecutionParameters::GetSourceAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 42 · prototype

```
UE_API UAbilitySystemComponent * FGameplayEffectCustomExecutionParameters::GetSourceAbilitySystemComponent() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614937)

Комментарий исходника

```
Simple accessor to source ability system component (could be null!)
```

<a id="sym-617849"></a>

## FGameplayEffectCustomExecutionParameters::GetPassedInTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 45 · prototype

```
UE_API const FGameplayTagContainer & FGameplayEffectCustomExecutionParameters::GetPassedInTags() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614938)

Комментарий исходника

```
Simple accessor to the Passed In Tags to this execution
```

<a id="sym-617850"></a>

## FGameplayEffectCustomExecutionParameters::GetIgnoreHandles

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 47 · prototype

```
UE_API TArray<FActiveGameplayEffectHandle> FGameplayEffectCustomExecutionParameters::GetIgnoreHandles() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614939)

<a id="sym-617851"></a>

## FGameplayEffectCustomExecutionParameters::GetPredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 49 · prototype

```
UE_API FPredictionKey FGameplayEffectCustomExecutionParameters::GetPredictionKey() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614940)

<a id="sym-617852"></a>

## FGameplayEffectCustomExecutionParameters::AttemptCalculateCapturedAttributeMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 61 · prototype

```
UE_API bool FGameplayEffectCustomExecutionParameters::AttemptCalculateCapturedAttributeMagnitude(const FGameplayEffectAttributeCaptureDefinition & InCaptureDef,const FAggregatorEvaluateParameters & InEvalParams,OUT float & OutMagnitude) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614941)

Комментарий исходника

```
Attempts to calculate the magnitude of a captured attribute given the specified parameters. Can fail if the gameplay spec doesn't have
a valid capture for the attribute.

@param InCaptureDef	Attribute definition to attempt to calculate the magnitude of
@param InEvalParams	Parameters to evaluate the attribute under
@param OutMagnitude	[OUT] Computed magnitude

@return True if the magnitude was successfully calculated, false if it was not
```

<a id="sym-617853"></a>

## FGameplayEffectCustomExecutionParameters::AttemptCalculateCapturedAttributeMagnitudeWithBase

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 74 · prototype

```
UE_API bool FGameplayEffectCustomExecutionParameters::AttemptCalculateCapturedAttributeMagnitudeWithBase(const FGameplayEffectAttributeCaptureDefinition & InCaptureDef,const FAggregatorEvaluateParameters & InEvalParams,float InBaseValue,OUT float & OutMagnitude) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614942)

Комментарий исходника

```
Attempts to calculate the magnitude of a captured attribute given the specified parameters, including a starting base value. 
Can fail if the gameplay spec doesn't have a valid capture for the attribute.

@param InCaptureDef	Attribute definition to attempt to calculate the magnitude of
@param InEvalParams	Parameters to evaluate the attribute under
@param InBaseValue	Base value to evaluate the attribute under
@param OutMagnitude	[OUT] Computed magnitude

@return True if the magnitude was successfully calculated, false if it was not
```

<a id="sym-617854"></a>

## FGameplayEffectCustomExecutionParameters::AttemptCalculateCapturedAttributeBaseValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 85 · prototype

```
UE_API bool FGameplayEffectCustomExecutionParameters::AttemptCalculateCapturedAttributeBaseValue(const FGameplayEffectAttributeCaptureDefinition & InCaptureDef,OUT float & OutBaseValue) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614943)

Комментарий исходника

```
Attempts to calculate the base value of a captured attribute given the specified parameters. Can fail if the gameplay spec doesn't have
a valid capture for the attribute.

@param InCaptureDef	Attribute definition to attempt to calculate the base value of
@param OutBaseValue	[OUT] Computed base value

@return True if the base value was successfully calculated, false if it was not
```

<a id="sym-617855"></a>

## FGameplayEffectCustomExecutionParameters::AttemptCalculateCapturedAttributeBonusMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 97 · prototype

```
UE_API bool FGameplayEffectCustomExecutionParameters::AttemptCalculateCapturedAttributeBonusMagnitude(const FGameplayEffectAttributeCaptureDefinition & InCaptureDef,const FAggregatorEvaluateParameters & InEvalParams,OUT float & OutBonusMagnitude) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614944)

Комментарий исходника

```
Attempts to calculate the bonus magnitude of a captured attribute given the specified parameters. Can fail if the gameplay spec doesn't have
a valid capture for the attribute.

@param InCaptureDef		Attribute definition to attempt to calculate the bonus magnitude of
@param InEvalParams		Parameters to evaluate the attribute under
@param OutBonusMagnitude	[OUT] Computed bonus magnitude

@return True if the bonus magnitude was successfully calculated, false if it was not
```

<a id="sym-617856"></a>

## FGameplayEffectCustomExecutionParameters::AttemptGetCapturedAttributeAggregatorSnapshot

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 108 · prototype

```
UE_API bool FGameplayEffectCustomExecutionParameters::AttemptGetCapturedAttributeAggregatorSnapshot(const FGameplayEffectAttributeCaptureDefinition & InCaptureDef,OUT FAggregator & OutSnapshottedAggregator) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614945)

Комментарий исходника

```
Attempts to populate the specified aggregator with a snapshot of a backing captured aggregator. Can fail if the gameplay spec doesn't have
a valid capture for the attribute.

@param InCaptureDef				Attribute definition to attempt to snapshot
@param OutSnapshottedAggregator	[OUT] Snapshotted aggregator, if possible

@return True if the aggregator was successfully snapshotted, false if it was not
```

<a id="sym-617857"></a>

## FGameplayEffectCustomExecutionParameters::AttemptGatherAttributeMods

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 117 · prototype

```
UE_API bool FGameplayEffectCustomExecutionParameters::AttemptGatherAttributeMods(const FGameplayEffectAttributeCaptureDefinition & InCaptureDef,const FAggregatorEvaluateParameters & InEvalParams,OUT TMap<EGameplayModEvaluationChannel,const TArray<FAggregatorMod> * > & OutModMap) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614946)

Комментарий исходника

```
Returns all modifiers for a given captured def. Note the returned list is a direct reference to the internal list stored in the attribute aggregators (possibly a snapshot copy or possibly the "real" ones).
Also note that all modifiers are returned, even ones that do not qualify for the given InEvalParams. You will still need to check ::Qualifies() on the mods themselves to see if they "count".
 (we are returning a direct reference to the internal mod list, so we do not want to remove them or force a copy).

Consider using ForEachQualifiedAttributeMod when you want to "do something for every qualifier mod".
```

<a id="sym-617858"></a>

## FGameplayEffectCustomExecutionParameters::ForEachQualifiedAttributeMod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 120 · prototype

```
UE_API bool FGameplayEffectCustomExecutionParameters::ForEachQualifiedAttributeMod(const FGameplayEffectAttributeCaptureDefinition & InCaptureDef,const FAggregatorEvaluateParameters & InEvalParams,TFunction<void (EGameplayModEvaluationChannel,EGameplayModOp::Type,const FAggregatorMod &)>) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614947)

Комментарий исходника

```
Runs given TFunction on every qualifier mod for a given AttributeCaptureDefinition
```

<a id="sym-617859"></a>

## FGameplayEffectCustomExecutionParameters::AttemptCalculateTransientAggregatorMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 131 · prototype

```
UE_API bool FGameplayEffectCustomExecutionParameters::AttemptCalculateTransientAggregatorMagnitude(const FGameplayTag & InAggregatorIdentifier,const FAggregatorEvaluateParameters & InEvalParams,OUT float & OutMagnitude) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614948)

Комментарий исходника

```
Attempts to calculate the magnitude of a transient aggregator given the specified parameters.

@param InAggregatorIdentifier	Tag identifying the transient aggregator to attempt to calculate the magnitude of
@param InEvalParams				Parameters to evaluate the aggregator under
@param OutMagnitude				[OUT] Computed magnitude

@return True if the magnitude was successfully calculated, false if it was not
```

<a id="sym-617860"></a>

## FGameplayEffectCustomExecutionParameters::AttemptCalculateTransientAggregatorMagnitudeWithBase

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 143 · prototype

```
UE_API bool FGameplayEffectCustomExecutionParameters::AttemptCalculateTransientAggregatorMagnitudeWithBase(const FGameplayTag & InAggregatorIdentifier,const FAggregatorEvaluateParameters & InEvalParams,float InBaseValue,OUT float & OutMagnitude) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614949)

Комментарий исходника

```
Attempts to calculate the magnitude of a transient aggregator given the specified parameters, including a starting base value.

@param InAggregatorIdentifier	Tag identifying the transient aggregator to attempt to calculate the magnitude of
@param InEvalParams				Parameters to evaluate the attribute under
@param InBaseValue				Base value to evaluate the attribute under
@param OutMagnitude				[OUT] Computed magnitude

@return True if the magnitude was successfully calculated, false if it was not
```

<a id="sym-617861"></a>

## FGameplayEffectCustomExecutionParameters::AttemptCalculateTransientAggregatorBaseValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 153 · prototype

```
UE_API bool FGameplayEffectCustomExecutionParameters::AttemptCalculateTransientAggregatorBaseValue(const FGameplayTag & InAggregatorIdentifier,OUT float & OutBaseValue) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614950)

Комментарий исходника

```
Attempts to calculate the base value of a transient aggregator given the specified parameters.

@param InAggregatorIdentifier	Tag identifying the transient aggregator to attempt to calculate the base value of
@param OutBaseValue				[OUT] Computed base value

@return True if the base value was successfully calculated, false if it was not
```

<a id="sym-617862"></a>

## FGameplayEffectCustomExecutionParameters::AttemptCalculateTransientAggregatorBonusMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 164 · prototype

```
UE_API bool FGameplayEffectCustomExecutionParameters::AttemptCalculateTransientAggregatorBonusMagnitude(const FGameplayTag & InAggregatorIdentifier,const FAggregatorEvaluateParameters & InEvalParams,OUT float & OutBonusMagnitude) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614951)

Комментарий исходника

```
Attempts to calculate the bonus magnitude of a transient aggregator given the specified parameters.

@param InAggregatorIdentifier		Tag identifying the transient aggregator to attempt to calculate the bonus magnitude of
@param InEvalParams					Parameters to evaluate the attribute under
@param OutBonusMagnitude				[OUT] Computed bonus magnitude

@return True if the bonus magnitude was successfully calculated, false if it was not
```

<a id="sym-617863"></a>

## FGameplayEffectCustomExecutionParameters::AttemptGetCapturedAttributeAggregatorSnapshot

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 175 · prototype

```
UE_API bool FGameplayEffectCustomExecutionParameters::AttemptGetCapturedAttributeAggregatorSnapshot(const FGameplayTag & InAggregatorIdentifier,OUT FAggregator & OutSnapshottedAggregator) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614952)

Комментарий исходника

```
Attempts to populate the specified aggregator with a snapshot of a backing transient aggregator. Can fail if the transient aggregator doesn't exist as a result
of no scoped mods targeting it.

@param InAggregatorIdentifier	Tag identifying the transient aggregator to attempt to snapshot
@param OutSnapshottedAggregator	[OUT] Snapshotted aggregator, if possible

@return True if the aggregator was successfully snapshotted, false if it was not
```

<a id="sym-617864"></a>

## FGameplayEffectCustomExecutionOutput::FGameplayEffectCustomExecutionOutput

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 208 · prototype

```
UE_API FGameplayEffectCustomExecutionOutput::FGameplayEffectCustomExecutionOutput()
```

[Разбор связанной реализации](symbols-0615.md#sym-614953)

Комментарий исходника

```
Constructor
```

<a id="sym-617865"></a>

## FGameplayEffectCustomExecutionOutput::MarkStackCountHandledManually

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 211 · prototype

```
UE_API void FGameplayEffectCustomExecutionOutput::MarkStackCountHandledManually()
```

[Разбор связанной реализации](symbols-0615.md#sym-614954)

Комментарий исходника

```
Mark that the execution has manually handled the stack count and the GE system should not attempt to automatically act upon it for emitted modifiers
```

<a id="sym-617866"></a>

## FGameplayEffectCustomExecutionOutput::IsStackCountHandledManually

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 214 · prototype

```
UE_API bool FGameplayEffectCustomExecutionOutput::IsStackCountHandledManually() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614955)

Комментарий исходника

```
Simple accessor for determining whether the execution has manually handled the stack count or not
```

<a id="sym-617867"></a>

## FGameplayEffectCustomExecutionOutput::AreGameplayCuesHandledManually

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 217 · prototype

```
UE_API bool FGameplayEffectCustomExecutionOutput::AreGameplayCuesHandledManually() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614956)

Комментарий исходника

```
Accessor for determining if GameplayCue events have already been handled
```

<a id="sym-617868"></a>

## FGameplayEffectCustomExecutionOutput::MarkConditionalGameplayEffectsToTrigger

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 220 · prototype

```
UE_API void FGameplayEffectCustomExecutionOutput::MarkConditionalGameplayEffectsToTrigger()
```

[Разбор связанной реализации](symbols-0615.md#sym-614957)

Комментарий исходника

```
Mark that the execution wants conditional gameplay effects to trigger
```

<a id="sym-617869"></a>

## FGameplayEffectCustomExecutionOutput::MarkGameplayCuesHandledManually

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 223 · prototype

```
UE_API void FGameplayEffectCustomExecutionOutput::MarkGameplayCuesHandledManually()
```

[Разбор связанной реализации](symbols-0615.md#sym-614958)

Комментарий исходника

```
Mark that the execution wants conditional gameplay effects to trigger
```

<a id="sym-617870"></a>

## FGameplayEffectCustomExecutionOutput::ShouldTriggerConditionalGameplayEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 226 · prototype

```
UE_API bool FGameplayEffectCustomExecutionOutput::ShouldTriggerConditionalGameplayEffects() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614959)

Комментарий исходника

```
Simple accessor for determining whether the execution wants conditional gameplay effects to trigger or not
```

<a id="sym-617871"></a>

## FGameplayEffectCustomExecutionOutput::AddOutputModifier

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 229 · prototype

```
UE_API void FGameplayEffectCustomExecutionOutput::AddOutputModifier(const FGameplayModifierEvaluatedData & InOutputMod)
```

[Разбор связанной реализации](symbols-0615.md#sym-614960)

Комментарий исходника

```
Add the specified evaluated data to the execution's output modifiers
```

<a id="sym-617872"></a>

## FGameplayEffectCustomExecutionOutput::GetOutputModifiers

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 232 · prototype

```
UE_API const TArray<FGameplayModifierEvaluatedData> & FGameplayEffectCustomExecutionOutput::GetOutputModifiers() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614961)

Комментарий исходника

```
Simple accessor to output modifiers of the execution
```

<a id="sym-617873"></a>

## FGameplayEffectCustomExecutionOutput::GetOutputModifiers

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 235 · prototype

```
UE_API void FGameplayEffectCustomExecutionOutput::GetOutputModifiers(OUT TArray<FGameplayModifierEvaluatedData> & OutOutputModifiers) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614962)

Комментарий исходника

```
Simple accessor to output modifiers of the execution
```

<a id="sym-617874"></a>

## FGameplayEffectCustomExecutionOutput::GetOutputModifiersRef

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 238 · function

```
TArray<FGameplayModifierEvaluatedData> & FGameplayEffectCustomExecutionOutput::GetOutputModifiersRef()
```

Границы Ctags · строки 238–238

```
238 Возвращает OutputModifiers
```

<a id="sym-617875"></a>

## UGameplayEffectExecutionCalculation::GetValidScopedModifierAttributeCaptureDefinitions

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 288 · prototype

```
UE_API void UGameplayEffectExecutionCalculation::GetValidScopedModifierAttributeCaptureDefinitions(OUT TArray<FGameplayEffectAttributeCaptureDefinition> & OutScopableModifiers) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614964)

Комментарий исходника

```
Gets the collection of capture attribute definitions that the calculation class will accept as valid scoped modifiers

@param OutScopableModifiers	[OUT] Array to populate with definitions valid as scoped modifiers
```

<a id="sym-617876"></a>

## UGameplayEffectExecutionCalculation::GetValidTransientAggregatorIdentifiers

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 295 · prototype

```
UE_API const FGameplayTagContainer & UGameplayEffectExecutionCalculation::GetValidTransientAggregatorIdentifiers() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614965)

Комментарий исходника

```
Gets the collection of identifiers of valid transient aggregators ("temporary variable aggregators")

@return Array of valid transient aggregator identifiers
```

<a id="sym-617877"></a>

## UGameplayEffectExecutionCalculation::DoesRequirePassedInTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 298 · prototype

```
UE_API bool UGameplayEffectExecutionCalculation::DoesRequirePassedInTags() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614966)

Комментарий исходника

```
Returns if this execution requires passed in tags
```

<a id="sym-617878"></a>

## UGameplayEffectExecutionCalculation::Execute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExecutionCalculation.h, строка 314 · prototype

```
UE_API void UGameplayEffectExecutionCalculation::Execute(const FGameplayEffectCustomExecutionParameters & ExecutionParams,FGameplayEffectCustomExecutionOutput & OutExecutionOutput) const
```

Явное объявление · строки 314–314

```
314 Событие UGameplayEffectExecutionCalculation::Execute допускает переопределение в Blueprint. Нативная точка реализации — Execute_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-617879"></a>

## FGameplayEffectModCallbackData::FGameplayEffectModCallbackData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectExtension.h, строка 19 · function

```
FGameplayEffectModCallbackData::FGameplayEffectModCallbackData(const FGameplayEffectSpec & InEffectSpec,FGameplayModifierEvaluatedData & InEvaluatedData,UAbilitySystemComponent & InTarget)
```

AST · строки 19–24

```
20 Инициализирует — : EffectSpec(InEffectSpec) , EvaluatedData(InEvaluatedData) , Target(InTarget)
23 Пустое тело функции.
```

<a id="sym-617880"></a>

## EGameplayModOpToString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 47 · prototype

```
FString EGameplayModOpToString(int32 Type)
```

[Разбор связанной реализации](symbols-0615.md#sym-614993)

Комментарий исходника

```
Wrappers to convert enum to string. These are fairly slow
```

<a id="sym-617881"></a>

## EGameplayModToString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 48 · prototype

```
FString EGameplayModToString(int32 Type)
```

[Разбор связанной реализации](symbols-0615.md#sym-614994)

<a id="sym-617882"></a>

## EGameplayModEffectToString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 49 · prototype

```
FString EGameplayModEffectToString(int32 Type)
```

[Разбор связанной реализации](symbols-0615.md#sym-614995)

<a id="sym-617883"></a>

## EGameplayCueEventToString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 50 · prototype

```
FString EGameplayCueEventToString(int32 Type)
```

[Разбор связанной реализации](symbols-0615.md#sym-614996)

<a id="sym-617884"></a>

## FGameplayModEvaluationChannelSettings::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 76 · prototype

```
FGameplayModEvaluationChannelSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-617885"></a>

## FGameplayModEvaluationChannelSettings::GetEvaluationChannel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 87 · prototype

```
UE_API EGameplayModEvaluationChannel FGameplayModEvaluationChannelSettings::GetEvaluationChannel() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614969)

Комментарий исходника

```
Get the modifier evaluation channel to use

@return	Either the channel directly specified within the settings, if valid, or Channel0 in the event of a game not using modifier
		channels or in the case of an invalid channel being specified within the settings
```

<a id="sym-617886"></a>

## FGameplayModEvaluationChannelSettings::SetEvaluationChannel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 95 · prototype

```
UE_API void FGameplayModEvaluationChannelSettings::SetEvaluationChannel(EGameplayModEvaluationChannel NewChannel)
```

[Разбор связанной реализации](symbols-0615.md#sym-614970)

<a id="sym-617887"></a>

## FGameplayModEvaluationChannelSettings::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 97 · prototype

```
UE_API bool FGameplayModEvaluationChannelSettings::operator ==(const FGameplayModEvaluationChannelSettings & Other) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614971)

<a id="sym-617888"></a>

## FGameplayModEvaluationChannelSettings::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 98 · prototype

```
UE_API bool FGameplayModEvaluationChannelSettings::operator !=(const FGameplayModEvaluationChannelSettings & Other) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614972)

<a id="sym-617889"></a>

## GameplayEffectUtilities::GetModifierBiasByModifierOp

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 161 · prototype

```
float GameplayEffectUtilities::GetModifierBiasByModifierOp(EGameplayModOp::Type ModOp)
```

[Разбор связанной реализации](symbols-0615.md#sym-614973)

Комментарий исходника

```
Helper function to retrieve the modifier bias based upon modifier operation

@param ModOp	Modifier operation to retrieve the modifier bias for

@return Modifier bias for the specified operation
```

<a id="sym-617890"></a>

## GameplayEffectUtilities::ComputeStackedModifierMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 172 · prototype

```
float GameplayEffectUtilities::ComputeStackedModifierMagnitude(float BaseComputedMagnitude,int32 StackCount,EGameplayModOp::Type ModOp)
```

[Разбор связанной реализации](symbols-0615.md#sym-614974)

Комментарий исходника

```
Helper function to compute the stacked modifier magnitude from a base magnitude, given a stack count and modifier operation

@param BaseComputedMagnitude	Base magnitude to compute from
@param StackCount			Stack count to use for the calculation
@param ModOp					Modifier operation to use

@return Computed modifier magnitude with stack count factored in
```

<a id="sym-617891"></a>

## FGameplayModifierEvaluatedData::FGameplayModifierEvaluatedData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 198 · function

```
GENERATED_USTRUCT_BODY () FGameplayModifierEvaluatedData::FGameplayModifierEvaluatedData()
```

AST · строки 198–204

```
199 Инициализирует — : Attribute() , ModifierOp(EGameplayModOp::Additive) , Magnitude(0.f) , IsValid(false)
203 Пустое тело функции.
```

<a id="sym-617892"></a>

## FGameplayModifierEvaluatedData::FGameplayModifierEvaluatedData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 206 · function

```
FGameplayModifierEvaluatedData::FGameplayModifierEvaluatedData(const FGameplayAttribute & InAttribute,TEnumAsByte<EGameplayModOp::Type> InModOp,float InMagnitude,FActiveGameplayEffectHandle InHandle=FActiveGameplayEffectHandle ())
```

AST · строки 206–213

```
207 Инициализирует — : Attribute(InAttribute) , ModifierOp(InModOp) , Magnitude(InMagnitude) , Handle(InHandle) , IsValid(true)
212 Пустое тело функции.
```

<a id="sym-617893"></a>

## FGameplayModifierEvaluatedData::ToSimpleString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 235 · function

```
FString FGameplayModifierEvaluatedData::ToSimpleString() const
```

AST · строки 235–238

```
237 Возвращает FString::Printf(TEXT("%s %s EvalMag: %f"), *Attribute.GetName(), *EGameplayModOpToString(ModifierOp), Magnitude)
```

<a id="sym-617894"></a>

## FGameplayEffectContext::FGameplayEffectContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 252 · function

```
GENERATED_USTRUCT_BODY () FGameplayEffectContext::FGameplayEffectContext()
```

AST · строки 252–260

```
253 Инициализирует — : AbilityLevel(1) , WorldOrigin(ForceInitToZero) , bHasWorldOrigin(false) , bReplicateSourceObject(false) , bReplicateInstigator(false) , bReplicateEffectCauser(false)
259 Пустое тело функции.
```

<a id="sym-617895"></a>

## FGameplayEffectContext::FGameplayEffectContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 262 · function

```
FGameplayEffectContext::FGameplayEffectContext(AActor * InInstigator,AActor * InEffectCauser)
```

AST · строки 262–271

```
263 Инициализирует — : AbilityLevel(1) , WorldOrigin(ForceInitToZero) , bHasWorldOrigin(false) , bReplicateSourceObject(false) , bReplicateInstigator(false) , bReplicateEffectCauser(false)
270 Вызывает FGameplayEffectContext::AddInstigator(InInstigator, InEffectCauser)
```

<a id="sym-617896"></a>

## FGameplayEffectContext::~FGameplayEffectContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 273 · prototype

```
FGameplayEffectContext::~FGameplayEffectContext()
```

Явное объявление · строки 273–273

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-617897"></a>

## FGameplayEffectContext::GetOwnedGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 276 · prototype

```
UE_API void FGameplayEffectContext::GetOwnedGameplayTags(OUT FGameplayTagContainer & ActorTagContainer,OUT FGameplayTagContainer & SpecTagContainer) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614990)

Комментарий исходника

```
Returns the list of gameplay tags applicable to this effect, defaults to the owner's tags. SpecTagContainer remains untouched by default.
```

<a id="sym-617898"></a>

## FGameplayEffectContext::AddInstigator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 279 · prototype

```
UE_API void FGameplayEffectContext::AddInstigator(class AActor * InInstigator,class AActor * InEffectCauser)
```

[Разбор связанной реализации](symbols-0615.md#sym-614979)

Комментарий исходника

```
Sets the instigator and effect causer. Instigator is who owns the ability that spawned this, EffectCauser is the actor that is the physical source of the effect, such as a weapon. They can be the same.
```

<a id="sym-617899"></a>

## FGameplayEffectContext::SetAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 282 · prototype

```
UE_API void FGameplayEffectContext::SetAbility(const UGameplayAbility * InGameplayAbility)
```

[Разбор связанной реализации](symbols-0615.md#sym-614980)

Комментарий исходника

```
Sets the ability that was used to spawn this
```

<a id="sym-617900"></a>

## FGameplayEffectContext::GetInstigator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 285 · function

```
AActor * FGameplayEffectContext::GetInstigator() const
```

Возвращает результат Instigator.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает Instigator.Get()
```

<a id="sym-617901"></a>

## FGameplayEffectContext::GetAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 291 · prototype

```
UE_API const UGameplayAbility * FGameplayEffectContext::GetAbility() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614981)

Комментарий исходника

```
Returns the CDO of the ability used to instigate this context
```

<a id="sym-617902"></a>

## FGameplayEffectContext::GetAbilityInstance_NotReplicated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 294 · prototype

```
UE_API const UGameplayAbility * FGameplayEffectContext::GetAbilityInstance_NotReplicated() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614982)

Комментарий исходника

```
Returns the specific instance that instigated this, may not always be set
```

<a id="sym-617903"></a>

## FGameplayEffectContext::GetAbilityLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 297 · function

```
int32 FGameplayEffectContext::GetAbilityLevel() const
```

AST · строки 297–300

```
299 Возвращает AbilityLevel
```

<a id="sym-617904"></a>

## FGameplayEffectContext::GetInstigatorAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 303 · function

```
UAbilitySystemComponent * FGameplayEffectContext::GetInstigatorAbilitySystemComponent() const
```

Возвращает результат InstigatorAbilitySystemComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает InstigatorAbilitySystemComponent.Get()
```

<a id="sym-617905"></a>

## FGameplayEffectContext::GetEffectCauser

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 309 · function

```
AActor * FGameplayEffectContext::GetEffectCauser() const
```

Возвращает результат EffectCauser.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает EffectCauser.Get()
```

<a id="sym-617906"></a>

## FGameplayEffectContext::SetEffectCauser

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 315 · function

```
void FGameplayEffectContext::SetEffectCauser(AActor * InEffectCauser)
```

AST · строки 315–319

```
317 Записывает в EffectCauser значение InEffectCauser
318 Записывает в bReplicateEffectCauser значение CanActorReferenceBeReplicated(InEffectCauser)
```

<a id="sym-617907"></a>

## FGameplayEffectContext::GetOriginalInstigator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 322 · function

```
AActor * FGameplayEffectContext::GetOriginalInstigator() const
```

Возвращает результат Instigator.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–325

```
324 Возвращает Instigator.Get()
```

<a id="sym-617908"></a>

## FGameplayEffectContext::GetOriginalInstigatorAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 328 · function

```
UAbilitySystemComponent * FGameplayEffectContext::GetOriginalInstigatorAbilitySystemComponent() const
```

Возвращает результат InstigatorAbilitySystemComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
330 Возвращает InstigatorAbilitySystemComponent.Get()
```

<a id="sym-617909"></a>

## FGameplayEffectContext::AddSourceObject

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 334 · function

```
void FGameplayEffectContext::AddSourceObject(const UObject * NewSourceObject)
```

AST · строки 334–338

```
336 Записывает в SourceObject значение MakeWeakObjectPtr(const_cast<UObject*>(NewSourceObject))
337 Записывает в bReplicateSourceObject значение NewSourceObject && NewSourceObject->IsSupportedForNetworking()
```

<a id="sym-617910"></a>

## FGameplayEffectContext::GetSourceObject

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 341 · function

```
UObject * FGameplayEffectContext::GetSourceObject() const
```

Возвращает результат SourceObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–344

```
343 Возвращает SourceObject.Get()
```

<a id="sym-617911"></a>

## FGameplayEffectContext::AddActors

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 347 · prototype

```
UE_API void FGameplayEffectContext::AddActors(const TArray<TWeakObjectPtr<AActor>> & IActor,bool bReset=false)
```

[Разбор связанной реализации](symbols-0615.md#sym-614983)

Комментарий исходника

```
Add actors to the stored actor list
```

<a id="sym-617912"></a>

## FGameplayEffectContext::AddHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 350 · prototype

```
UE_API void FGameplayEffectContext::AddHitResult(const FHitResult & InHitResult,bool bReset=false)
```

[Разбор связанной реализации](symbols-0615.md#sym-614984)

Комментарий исходника

```
Add a hit result for targeting
```

<a id="sym-617913"></a>

## FGameplayEffectContext::GetActors

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 353 · function

```
const TArray<TWeakObjectPtr<AActor>> & FGameplayEffectContext::GetActors() const
```

Границы Ctags · строки 353–356

```
355 Возвращает Actors
```

<a id="sym-617914"></a>

## FGameplayEffectContext::GetHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 359 · function

```
const FHitResult * FGameplayEffectContext::GetHitResult() const
```

AST · строки 359–362

```
361 Возвращает const_cast<FGameplayEffectContext*>(this)->GetHitResult()
```

<a id="sym-617915"></a>

## FGameplayEffectContext::GetHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 365 · function

```
FHitResult * FGameplayEffectContext::GetHitResult()
```

Возвращает результат HitResult.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–368

```
367 Возвращает HitResult.Get()
```

<a id="sym-617916"></a>

## FGameplayEffectContext::AddOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 371 · prototype

```
UE_API void FGameplayEffectContext::AddOrigin(FVector InOrigin)
```

[Разбор связанной реализации](symbols-0615.md#sym-614989)

Комментарий исходника

```
Adds an origin point
```

<a id="sym-617917"></a>

## FGameplayEffectContext::GetOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 374 · function

```
const FVector & FGameplayEffectContext::GetOrigin() const
```

Границы Ctags · строки 374–377

```
376 Возвращает WorldOrigin
```

<a id="sym-617918"></a>

## FGameplayEffectContext::HasOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 380 · function

```
bool FGameplayEffectContext::HasOrigin() const
```

AST · строки 380–383

```
382 Возвращает bHasWorldOrigin
```

<a id="sym-617919"></a>

## FGameplayEffectContext::ToString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 386 · prototype

```
UE_API FString FGameplayEffectContext::ToString() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614986)

Комментарий исходника

```
Returns debug string
```

<a id="sym-617920"></a>

## FGameplayEffectContext::GetScriptStruct

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 389 · function

```
UScriptStruct * FGameplayEffectContext::GetScriptStruct() const
```

Возвращает результат FGameplayEffectContext::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–392

```
391 Возвращает FGameplayEffectContext::StaticStruct()
```

<a id="sym-617921"></a>

## FGameplayEffectContext::Duplicate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 395 · function

```
FGameplayEffectContext * FGameplayEffectContext::Duplicate() const
```

AST · строки 395–405

```
397 Объявляет — FGameplayEffectContext* NewContext = new FGameplayEffectContext();
398 Записывает в *NewContext значение *this
399 Если (GetHitResult())
402   Вызывает NewContext->AddHitResult(*GetHitResult(), true)
404 Возвращает NewContext
```

<a id="sym-617922"></a>

## FGameplayEffectContext::IsLocallyControlled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 408 · prototype

```
UE_API bool FGameplayEffectContext::IsLocallyControlled() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614987)

Комментарий исходника

```
True if this was instigated by a locally controlled actor
```

<a id="sym-617923"></a>

## FGameplayEffectContext::IsLocallyControlledPlayer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 411 · prototype

```
UE_API bool FGameplayEffectContext::IsLocallyControlledPlayer() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614988)

Комментарий исходника

```
True if this was instigated by a locally controlled player
```

<a id="sym-617924"></a>

## FGameplayEffectContext::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 414 · prototype

```
UE_API bool FGameplayEffectContext::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0615.md#sym-614985)

Комментарий исходника

```
Custom serialization, subclasses must override this
```

<a id="sym-617925"></a>

## FGameplayEffectContext::CanActorReferenceBeReplicated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 417 · prototype

```
UE_API bool FGameplayEffectContext::CanActorReferenceBeReplicated(const AActor * Actor)
```

[Разбор связанной реализации](symbols-0615.md#sym-614978)

<a id="sym-617926"></a>

## FGameplayEffectContextHandle::FGameplayEffectContextHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 495 · function

```
GENERATED_USTRUCT_BODY () FGameplayEffectContextHandle::FGameplayEffectContextHandle()
```

AST · строки 495–497

```
496 Пустое тело функции.
```

<a id="sym-617927"></a>

## FGameplayEffectContextHandle::~FGameplayEffectContextHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 499 · prototype

```
FGameplayEffectContextHandle::~FGameplayEffectContextHandle()
```

Явное объявление · строки 499–499

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-617928"></a>

## FGameplayEffectContextHandle::FGameplayEffectContextHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 502 · function

```
FGameplayEffectContextHandle::FGameplayEffectContextHandle(FGameplayEffectContext * DataPtr)
```

AST · строки 502–505

```
504 Записывает в Data значение TSharedPtr<FGameplayEffectContext>(DataPtr)
```

<a id="sym-617929"></a>

## FGameplayEffectContextHandle::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 508 · function

```
void FGameplayEffectContextHandle::operator =(FGameplayEffectContext * DataPtr)
```

AST · строки 508–511

```
510 Записывает в Data значение TSharedPtr<FGameplayEffectContext>(DataPtr)
```

<a id="sym-617930"></a>

## FGameplayEffectContextHandle::Clear

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 513 · function

```
void FGameplayEffectContextHandle::Clear()
```

Передаёт управление Data.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 513–516

```
515 Вызывает Data.Reset()
```

<a id="sym-617931"></a>

## FGameplayEffectContextHandle::IsValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 518 · function

```
bool FGameplayEffectContextHandle::IsValid() const
```

Возвращает результат Data.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–521

```
520 Возвращает Data.IsValid()
```

<a id="sym-617932"></a>

## FGameplayEffectContextHandle::Get

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 524 · function

```
FGameplayEffectContext * FGameplayEffectContextHandle::Get()
```

AST · строки 524–527

```
526 Возвращает IsValid() ? Data.Get() : nullptr
```

<a id="sym-617933"></a>

## FGameplayEffectContextHandle::Get

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 528 · function

```
const FGameplayEffectContext * FGameplayEffectContextHandle::Get() const
```

AST · строки 528–531

```
530 Возвращает IsValid() ? Data.Get() : nullptr
```

<a id="sym-617934"></a>

## FGameplayEffectContextHandle::GetOwnedGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 534 · function

```
void FGameplayEffectContextHandle::GetOwnedGameplayTags(OUT FGameplayTagContainer & ActorTagContainer,OUT FGameplayTagContainer & SpecTagContainer) const
```

AST · строки 534–540

```
536 Если (IsValid())
538   Вызывает Data->GetOwnedGameplayTags(ActorTagContainer, SpecTagContainer)
```

<a id="sym-617935"></a>

## FGameplayEffectContextHandle::AddInstigator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 543 · function

```
void FGameplayEffectContextHandle::AddInstigator(class AActor * InInstigator,class AActor * InEffectCauser)
```

AST · строки 543–549

```
545 Если (IsValid())
547   Вызывает Data->AddInstigator(InInstigator, InEffectCauser)
```

<a id="sym-617936"></a>

## FGameplayEffectContextHandle::SetAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 552 · function

```
void FGameplayEffectContextHandle::SetAbility(const UGameplayAbility * InGameplayAbility)
```

AST · строки 552–558

```
554 Если (IsValid())
556   Вызывает Data->SetAbility(InGameplayAbility)
```

<a id="sym-617937"></a>

## FGameplayEffectContextHandle::GetInstigator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 561 · function

```
AActor * FGameplayEffectContextHandle::GetInstigator() const
```

AST · строки 561–568

```
563 Если (IsValid())
565   Возвращает Data->GetInstigator()
567 Возвращает nullptr
```

<a id="sym-617938"></a>

## FGameplayEffectContextHandle::GetAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 571 · function

```
const UGameplayAbility * FGameplayEffectContextHandle::GetAbility() const
```

AST · строки 571–578

```
573 Если (IsValid())
575   Возвращает Data->GetAbility()
577 Возвращает nullptr
```

<a id="sym-617939"></a>

## FGameplayEffectContextHandle::GetAbilityInstance_NotReplicated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 581 · function

```
const UGameplayAbility * FGameplayEffectContextHandle::GetAbilityInstance_NotReplicated() const
```

AST · строки 581–588

```
583 Если (IsValid())
585   Возвращает Data->GetAbilityInstance_NotReplicated()
587 Возвращает nullptr
```

<a id="sym-617940"></a>

## FGameplayEffectContextHandle::GetAbilityLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 591 · function

```
int32 FGameplayEffectContextHandle::GetAbilityLevel() const
```

AST · строки 591–598

```
593 Если (IsValid())
595   Возвращает Data->GetAbilityLevel()
597 Возвращает 1
```

<a id="sym-617941"></a>

## FGameplayEffectContextHandle::GetInstigatorAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 601 · function

```
UAbilitySystemComponent * FGameplayEffectContextHandle::GetInstigatorAbilitySystemComponent() const
```

AST · строки 601–608

```
603 Если (IsValid())
605   Возвращает Data->GetInstigatorAbilitySystemComponent()
607 Возвращает nullptr
```

<a id="sym-617942"></a>

## FGameplayEffectContextHandle::GetEffectCauser

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 611 · function

```
AActor * FGameplayEffectContextHandle::GetEffectCauser() const
```

AST · строки 611–618

```
613 Если (IsValid())
615   Возвращает Data->GetEffectCauser()
617 Возвращает nullptr
```

<a id="sym-617943"></a>

## FGameplayEffectContextHandle::GetOriginalInstigator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 621 · function

```
AActor * FGameplayEffectContextHandle::GetOriginalInstigator() const
```

AST · строки 621–628

```
623 Если (IsValid())
625   Возвращает Data->GetOriginalInstigator()
627 Возвращает nullptr
```

<a id="sym-617944"></a>

## FGameplayEffectContextHandle::GetOriginalInstigatorAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 631 · function

```
UAbilitySystemComponent * FGameplayEffectContextHandle::GetOriginalInstigatorAbilitySystemComponent() const
```

AST · строки 631–638

```
633 Если (IsValid())
635   Возвращает Data->GetOriginalInstigatorAbilitySystemComponent()
637 Возвращает nullptr
```

<a id="sym-617945"></a>

## FGameplayEffectContextHandle::AddSourceObject

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 641 · function

```
void FGameplayEffectContextHandle::AddSourceObject(const UObject * NewSourceObject)
```

AST · строки 641–647

```
643 Если (IsValid())
645   Вызывает Data->AddSourceObject(NewSourceObject)
```

<a id="sym-617946"></a>

## FGameplayEffectContextHandle::GetSourceObject

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 650 · function

```
UObject * FGameplayEffectContextHandle::GetSourceObject() const
```

AST · строки 650–657

```
652 Если (IsValid())
654   Возвращает Data->GetSourceObject()
656 Возвращает nullptr
```

<a id="sym-617947"></a>

## FGameplayEffectContextHandle::IsLocallyControlled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 660 · function

```
bool FGameplayEffectContextHandle::IsLocallyControlled() const
```

AST · строки 660–667

```
662 Если (IsValid())
664   Возвращает Data->IsLocallyControlled()
666 Возвращает false
```

<a id="sym-617948"></a>

## FGameplayEffectContextHandle::IsLocallyControlledPlayer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 670 · function

```
bool FGameplayEffectContextHandle::IsLocallyControlledPlayer() const
```

AST · строки 670–677

```
672 Если (IsValid())
674   Возвращает Data->IsLocallyControlledPlayer()
676 Возвращает false
```

<a id="sym-617949"></a>

## FGameplayEffectContextHandle::AddActors

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 680 · function

```
void FGameplayEffectContextHandle::AddActors(const TArray<TWeakObjectPtr<AActor>> & InActors,bool bReset=false)
```

AST · строки 680–686

```
682 Если (IsValid())
684   Вызывает Data->AddActors(InActors, bReset)
```

<a id="sym-617950"></a>

## FGameplayEffectContextHandle::AddHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 689 · function

```
void FGameplayEffectContextHandle::AddHitResult(const FHitResult & InHitResult,bool bReset=false)
```

AST · строки 689–695

```
691 Если (IsValid())
693   Вызывает Data->AddHitResult(InHitResult, bReset)
```

<a id="sym-617951"></a>

## FGameplayEffectContextHandle::GetActors

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 698 · function

```
const TArray<TWeakObjectPtr<AActor>> FGameplayEffectContextHandle::GetActors()
```

AST · строки 698–706

```
700 Если (IsValid())
702   Возвращает Data->GetActors()
705 Возвращает {}
```

<a id="sym-617952"></a>

## FGameplayEffectContextHandle::GetHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 709 · function

```
const FHitResult * FGameplayEffectContextHandle::GetHitResult() const
```

AST · строки 709–716

```
711 Если (IsValid())
713   Возвращает Data->GetHitResult()
715 Возвращает nullptr
```

<a id="sym-617953"></a>

## FGameplayEffectContextHandle::AddOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 719 · function

```
void FGameplayEffectContextHandle::AddOrigin(FVector InOrigin)
```

AST · строки 719–725

```
721 Если (IsValid())
723   Вызывает Data->AddOrigin(InOrigin)
```

<a id="sym-617954"></a>

## FGameplayEffectContextHandle::GetOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 728 · function

```
const FVector & FGameplayEffectContextHandle::GetOrigin() const
```

Границы Ctags · строки 728–735

```
730 Если (IsValid())
732   Возвращает Data->GetOrigin()
734 Возвращает FVector::ZeroVector
```

<a id="sym-617955"></a>

## FGameplayEffectContextHandle::HasOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 738 · function

```
bool FGameplayEffectContextHandle::HasOrigin() const
```

AST · строки 738–745

```
740 Если (IsValid())
742   Возвращает Data->HasOrigin()
744 Возвращает false
```

<a id="sym-617956"></a>

## FGameplayEffectContextHandle::ToString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 748 · function

```
FString FGameplayEffectContextHandle::ToString() const
```

AST · строки 748–751

```
750 Возвращает IsValid() ? Data->ToString() : FString(TEXT("NONE"))
```

<a id="sym-617957"></a>

## FGameplayEffectContextHandle::Duplicate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 754 · function

```
FGameplayEffectContextHandle FGameplayEffectContextHandle::Duplicate() const
```

AST · строки 754–765

```
756 Если (IsValid())
758   Объявляет — FGameplayEffectContext* NewContext = Data->Duplicate();
759   Возвращает FGameplayEffectContextHandle(NewContext)
761 Иначе
763   Возвращает FGameplayEffectContextHandle()
```

<a id="sym-617958"></a>

## FGameplayEffectContextHandle::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 768 · function

```
bool FGameplayEffectContextHandle::operator ==(FGameplayEffectContextHandle const & Other) const
```

AST · строки 768–779

```
770 Если (Data.IsValid() != Other.Data.IsValid())
772   Возвращает false
774 Если (Data.Get() != Other.Data.Get())
776   Возвращает false
778 Возвращает true
```

<a id="sym-617959"></a>

## FGameplayEffectContextHandle::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 782 · function

```
bool FGameplayEffectContextHandle::operator !=(FGameplayEffectContextHandle const & Other) const
```

AST · строки 782–785

```
784 Возвращает !(FGameplayEffectContextHandle::operator==(Other))
```

<a id="sym-617960"></a>

## FGameplayEffectContextHandle::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 788 · prototype

```
UE_API bool FGameplayEffectContextHandle::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0615.md#sym-614992)

Комментарий исходника

```
Custom serializer, handles polymorphism of context
```

<a id="sym-617961"></a>

## FGameplayEffectRemovalInfo::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 812 · prototype

```
FGameplayEffectRemovalInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-617962"></a>

## FGameplayCueParameters::FGameplayCueParameters

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 845 · function

```
GENERATED_USTRUCT_BODY () FGameplayCueParameters::FGameplayCueParameters()
```

AST · строки 845–852

```
846 Инициализирует — : NormalizedMagnitude(0.0f) , RawMagnitude(0.0f) , Location(ForceInitToZero) , Normal(ForceInitToZero) , GameplayEffectLevel(1) , AbilityLevel(1)
852 Пустое тело функции.
```

<a id="sym-617963"></a>

## FGameplayCueParameters::FGameplayCueParameters

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 855 · prototype

```
UE_API FGameplayCueParameters::FGameplayCueParameters(const struct FGameplayEffectSpecForRPC & Spec)
```

[Разбор связанной реализации](symbols-0616.md#sym-615042)

Комментарий исходника

```
Projects can override this via UAbilitySystemGlobals
```

<a id="sym-617964"></a>

## FGameplayCueParameters::FGameplayCueParameters

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 856 · prototype

```
UE_API FGameplayCueParameters::FGameplayCueParameters(const struct FGameplayEffectContextHandle & EffectContext)
```

[Разбор связанной реализации](symbols-0616.md#sym-615043)

<a id="sym-617965"></a>

## FGameplayCueParameters::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 858 · prototype

```
UE_API bool FGameplayCueParameters::operator ==(const FGameplayCueParameters & Other) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615044)

<a id="sym-617966"></a>

## FGameplayCueParameters::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 859 · function

```
bool FGameplayCueParameters::operator !=(const FGameplayCueParameters & Other) const
```

AST · строки 859–862

```
861 Возвращает !(*this == Other)
```

<a id="sym-617967"></a>

## FGameplayCueParameters::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 936 · prototype

```
UE_API bool FGameplayCueParameters::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0616.md#sym-615045)

Комментарий исходника

```
Optimized serializer
```

<a id="sym-617968"></a>

## FGameplayCueParameters::IsInstigatorLocallyControlled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 939 · prototype

```
UE_API bool FGameplayCueParameters::IsInstigatorLocallyControlled(AActor * FallbackActor=nullptr) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615046)

Комментарий исходника

```
Returns true if this is locally controlled, using fallback actor if nothing else available
```

<a id="sym-617969"></a>

## FGameplayCueParameters::IsInstigatorLocallyControlledPlayer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 942 · prototype

```
UE_API bool FGameplayCueParameters::IsInstigatorLocallyControlledPlayer(AActor * FallbackActor=nullptr) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615047)

Комментарий исходника

```
Fallback actor is used if the parameters have nullptr for instigator and effect causer
```

<a id="sym-617970"></a>

## FGameplayCueParameters::GetInstigator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 945 · prototype

```
UE_API AActor * FGameplayCueParameters::GetInstigator() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615048)

Комментарий исходника

```
Returns the actor that instigated this originally, generally attached to an ability system component
```

<a id="sym-617971"></a>

## FGameplayCueParameters::GetEffectCauser

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 948 · prototype

```
UE_API AActor * FGameplayCueParameters::GetEffectCauser() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615049)

Комментарий исходника

```
Returns the actor that physically caused the damage, could be a projectile or weapon
```

<a id="sym-617972"></a>

## FGameplayCueParameters::GetSourceObject

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 951 · prototype

```
UE_API const UObject * FGameplayCueParameters::GetSourceObject() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615050)

Комментарий исходника

```
Returns the object that originally caused this, game-specific but usually not an actor
```

<a id="sym-617973"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 984 · prototype

```
DECLARE_DELEGATE_OneParam(FOnGameplayAttributeEffectExecuted,struct FGameplayModifierEvaluatedData &)
```

Явное объявление · строки 984–984

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGameplayAttributeEffectExecuted,struct FGameplayModifierEvaluatedData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-617974"></a>

## DECLARE_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 985 · prototype

```
DECLARE_DELEGATE(FDeferredTagChangeDelegate)
```

Явное объявление · строки 985–985

```
Объявляет одноадресный делегат. Аргументы объявления — (FDeferredTagChangeDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-617975"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 987 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnGameplayEffectTagCountChanged,const FGameplayTag,int32)
```

Явное объявление · строки 987–987

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGameplayEffectTagCountChanged,const FGameplayTag,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-617976"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 988 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnGivenActiveGameplayEffectRemoved,const FActiveGameplayEffect &)
```

Явное объявление · строки 988–988

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGivenActiveGameplayEffectRemoved,const FActiveGameplayEffect &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-617977"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 990 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnActiveGameplayEffectRemoved_Info,const FGameplayEffectRemovalInfo &)
```

Явное объявление · строки 990–990

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActiveGameplayEffectRemoved_Info,const FGameplayEffectRemovalInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-617978"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 991 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnActiveGameplayEffectStackChange,FActiveGameplayEffectHandle,int32,int32)
```

Явное объявление · строки 991–991

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActiveGameplayEffectStackChange,FActiveGameplayEffectHandle,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-617979"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 992 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnActiveGameplayEffectTimeChange,FActiveGameplayEffectHandle,float,float)
```

Явное объявление · строки 992–992

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActiveGameplayEffectTimeChange,FActiveGameplayEffectHandle,float,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-617980"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 993 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnActiveGameplayEffectInhibitionChanged,FActiveGameplayEffectHandle,bool)
```

Явное объявление · строки 993–993

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActiveGameplayEffectInhibitionChanged,FActiveGameplayEffectHandle,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-617981"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1005 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnGameplayAttributeChange,float,const FGameplayEffectModCallbackData *)
```

Явное объявление · строки 1005–1005

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGameplayAttributeChange,float,const FGameplayEffectModCallbackData *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-617982"></a>

## FOnAttributeChangeData::FOnAttributeChangeData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1011 · function

```
FOnAttributeChangeData::FOnAttributeChangeData()
```

AST · строки 1011–1015

```
1012 Инициализирует — : NewValue(0.0f) , OldValue(0.0f) , GEModData(nullptr)
1015 Пустое тело функции.
```

<a id="sym-617983"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1024 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnGameplayAttributeValueChange,const FOnAttributeChangeData &)
```

Явное объявление · строки 1024–1024

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGameplayAttributeValueChange,const FOnAttributeChangeData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-617984"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1026 · prototype

```
DECLARE_DELEGATE_RetVal(FGameplayTagContainer,FGetGameplayTags)
```

Явное объявление · строки 1026–1026

```
Объявляет одноадресный делегат. Аргументы объявления — (FGameplayTagContainer,FGetGameplayTags). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-617985"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1028 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FOnGameplayEffectTagCountChanged &,FRegisterGameplayTagChangeDelegate,FGameplayTag)
```

Явное объявление · строки 1028–1028

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGameplayEffectTagCountChanged &,FRegisterGameplayTagChangeDelegate,FGameplayTag). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-617986"></a>

## FGameplayTagCountItem::FGameplayTagCountItem

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1064 · function

```
GENERATED_USTRUCT_BODY () FGameplayTagCountItem::FGameplayTagCountItem()
```

AST · строки 1064–1068

```
1065 Инициализирует — : Tag(FGameplayTag()) , Count(0) , ReplicationState(EGameplayTagReplicationState::None)
1068 Пустое тело функции.
```

<a id="sym-617987"></a>

## FGameplayTagCountItem::FGameplayTagCountItem

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1070 · function

```
FGameplayTagCountItem::FGameplayTagCountItem(const FGameplayTag & InTag,const int32 InCount=1,EGameplayTagReplicationState TagRepState=EGameplayTagReplicationState::None)
```

AST · строки 1070–1074

```
1071 Инициализирует — : Tag(InTag) , Count(InCount) , ReplicationState(TagRepState)
1074 Пустое тело функции.
```

<a id="sym-617988"></a>

## FGameplayTagCountItem::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1085 · function

```
bool FGameplayTagCountItem::operator ==(const FGameplayTagCountItem & Other) const
```

Возвращает результат Tag.MatchesTagExact с аргументами Other.Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1085–1088

```
1087 Возвращает Tag.MatchesTagExact(Other.Tag)
```

<a id="sym-617989"></a>

## FGameplayTagCountItem::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1090 · function

```
bool FGameplayTagCountItem::operator ==(const FGameplayTag & OtherTag) const
```

Возвращает результат Tag.MatchesTagExact с аргументами OtherTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1090–1093

```
1092 Возвращает Tag.MatchesTagExact(OtherTag)
```

<a id="sym-617990"></a>

## FGameplayTagCountContainer::HasMatchingGameplayTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1113 · function

```
bool FGameplayTagCountContainer::HasMatchingGameplayTag(FGameplayTag TagToCheck) const
```

AST · строки 1113–1116

```
1115 Возвращает GameplayTagCountMap.FindRef(TagToCheck) > 0
```

<a id="sym-617991"></a>

## FGameplayTagCountContainer::HasAllMatchingGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1125 · function

```
bool FGameplayTagCountContainer::HasAllMatchingGameplayTags(const FGameplayTagContainer & TagContainer) const
```

AST · строки 1125–1143

```
1128 Если (TagContainer.Num() == 0)
1130   Возвращает true
1133 Объявляет — bool AllMatch = true;
1134 Перебор — for (const FGameplayTag& Tag : TagContainer)
1136   Если (GameplayTagCountMap.FindRef(Tag) <= 0)
1138     Записывает в AllMatch значение false
1139     Выходит из ближайшего цикла или switch — break;
1142 Возвращает AllMatch
```

<a id="sym-617992"></a>

## FGameplayTagCountContainer::HasAnyMatchingGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1152 · function

```
bool FGameplayTagCountContainer::HasAnyMatchingGameplayTags(const FGameplayTagContainer & TagContainer) const
```

AST · строки 1152–1169

```
1154 Если (TagContainer.Num() == 0)
1156   Возвращает false
1159 Объявляет — bool AnyMatch = false;
1160 Перебор — for (const FGameplayTag& Tag : TagContainer)
1162   Если (GameplayTagCountMap.FindRef(Tag) > 0)
1164     Записывает в AnyMatch значение true
1165     Выходит из ближайшего цикла или switch — break;
1168 Возвращает AnyMatch
```

<a id="sym-617993"></a>

## FGameplayTagCountContainer::UpdateTagCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1177 · function

```
void FGameplayTagCountContainer::UpdateTagCount(const FGameplayTagContainer & Container,int32 CountDelta)
```

AST · строки 1177–1198

```
1179 Если (CountDelta != 0)
1181   Объявляет — bool bUpdatedAny = false;
1182   Объявляет — TArray<FDeferredTagChangeDelegate> DeferredTagChangeDelegates;
1183   Цикл — for (auto TagIt = Container.CreateConstIterator(); TagIt; ++TagIt)
1185     Обновляет bUpdatedAny операцией |= с UpdateTagMapDeferredParentRemoval_Internal(*TagIt, CountDelta, DeferredTagChangeDelegates, EGameplayTagReplicationState::None)
1188   Если (bUpdatedAny && CountDelta < 0)
1190     Вызывает ExplicitTags.FillParentTags()
1193   Перебор — for (FDeferredTagChangeDelegate& Delegate : DeferredTagChangeDelegates)
1195     Вызывает Delegate.Execute()
```

<a id="sym-617994"></a>

## FGameplayTagCountContainer::UpdateTagCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1208 · function

```
bool FGameplayTagCountContainer::UpdateTagCount(const FGameplayTag & Tag,int32 CountDelta,EGameplayTagReplicationState TagRepState)
```

AST · строки 1208–1216

```
1210 Если (Tag.IsValid() && CountDelta != 0)
1212   Возвращает UpdateTagMap_Internal(Tag, CountDelta, TagRepState)
1215 Возвращает false
```

<a id="sym-617995"></a>

## FGameplayTagCountContainer::UpdateTagCount_DeferredParentRemoval

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1228 · function

```
bool FGameplayTagCountContainer::UpdateTagCount_DeferredParentRemoval(const FGameplayTag & Tag,int32 CountDelta,TArray<FDeferredTagChangeDelegate> & DeferredTagChangeDelegates)
```

AST · строки 1228–1236

```
1230 Если (CountDelta != 0)
1232   Возвращает UpdateTagMapDeferredParentRemoval_Internal(Tag, CountDelta, DeferredTagChangeDelegates, EGameplayTagReplicationState::None)
1235 Возвращает false
```

<a id="sym-617996"></a>

## FGameplayTagCountContainer::SetTagCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1247 · function

```
bool FGameplayTagCountContainer::SetTagCount(const FGameplayTag & Tag,int32 NewCount,EGameplayTagReplicationState TagRepState=EGameplayTagReplicationState::None)
```

AST · строки 1247–1268

```
1249 Если (!Tag.IsValid())
1251   Возвращает false
1254 Объявляет — int32 ExistingCount = 0;
1255 Объявляет — const int32 Idx = Items.Find(Tag);
1256 Если (Idx != INDEX_NONE)
1258   Записывает в ExistingCount значение Items[Idx].Count
1261 Объявляет — int32 CountDelta = NewCount - ExistingCount;
1262 Если (CountDelta != 0)
1264   Возвращает UpdateTagMap_Internal(Tag, CountDelta, TagRepState)
1267 Возвращает false
```

<a id="sym-617997"></a>

## FGameplayTagCountContainer::GetTagCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1278 · function

```
int32 FGameplayTagCountContainer::GetTagCount(const FGameplayTag & Tag) const
```

AST · строки 1278–1286

```
1280 Если (const int32* Ptr = GameplayTagCountMap.Find(Tag))
1282   Возвращает *Ptr
1285 Возвращает 0
```

<a id="sym-617998"></a>

## FGameplayTagCountContainer::GetExplicitTagCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1296 · function

```
int32 FGameplayTagCountContainer::GetExplicitTagCount(const FGameplayTag & Tag) const
```

AST · строки 1296–1305

```
1298 Объявляет — const int32 Idx = Items.Find(Tag);
1299 Если (Idx != INDEX_NONE)
1301   Возвращает Items[Idx].Count
1304 Возвращает 0
```

<a id="sym-617999"></a>

## FGameplayTagCountContainer::FillParentTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1308 · function

```
void FGameplayTagCountContainer::FillParentTags()
```

Передаёт управление ExplicitTags.FillParentTags без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1308–1311

```
1310 Вызывает ExplicitTags.FillParentTags()
```

<a id="sym-618000"></a>

## FGameplayTagCountContainer::Notify_StackCountChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1317 · prototype

```
UE_API void FGameplayTagCountContainer::Notify_StackCountChange(const FGameplayTag & Tag)
```

[Разбор связанной реализации](symbols-0616.md#sym-615003)

Комментарий исходника

```
Broadcasts the AnyChange event for this tag. This is called when the stack count of the backing gameplay effect change.
It is up to the receiver of the broadcasted delegate to decide what to do with this.
```

