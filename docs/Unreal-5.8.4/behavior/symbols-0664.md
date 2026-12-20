# Записи 663001–664000

[По модулям](README.md) · [Предыдущий том](symbols-0663.md) · [Следующий том](symbols-0665.md)

<a id="sym-663001"></a>

## UE::InstancedActors::Utils::GetClientInstancedActorsSpawnerSubsystem

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 66 · prototype

```
UClientInstancedActorsSpawnerSubsystem * UE::InstancedActors::Utils::GetClientInstancedActorsSpawnerSubsystem(const UWorld & World)
```

[Разбор связанной реализации](symbols-0663.md#sym-662560)

<a id="sym-663002"></a>

## UE::InstancedActors::Utils::GetActorSpawnerSubsystem

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 71 · prototype

```
UMassActorSpawnerSubsystem * UE::InstancedActors::Utils::GetActorSpawnerSubsystem(const UWorld & World)
```

[Разбор связанной реализации](symbols-0663.md#sym-662561)

Комментарий исходника

```
Calls either GetServerInstancedActorsSpawnerSubsystem or GetClientInstancedActorsSpawnerSubsystem, depending on 
given UWorld's net mode.
```

<a id="sym-663003"></a>

## UE::InstancedActors::Utils::GetInstancedActorsSubsystem

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 72 · prototype

```
UInstancedActorsSubsystem * UE::InstancedActors::Utils::GetInstancedActorsSubsystem(const UWorld & World)
```

[Разбор связанной реализации](symbols-0663.md#sym-662562)

<a id="sym-663004"></a>

## FInstancedActorsTagSet::FInstancedActorsTagSet

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 82 · prototype

```
FInstancedActorsTagSet::FInstancedActorsTagSet()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-663005"></a>

## FInstancedActorsTagSet::FInstancedActorsTagSet

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 83 · prototype

```
UE_API FInstancedActorsTagSet::FInstancedActorsTagSet(const FGameplayTagContainer & InTags)
```

[Разбор связанной реализации](symbols-0663.md#sym-662563)

<a id="sym-663006"></a>

## FInstancedActorsTagSet::IsEmpty

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 85 · function

```
bool FInstancedActorsTagSet::IsEmpty() const
```

Возвращает результат Tags.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает Tags.IsEmpty()
```

<a id="sym-663007"></a>

## FInstancedActorsTagSet::GetTags

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 87 · function

```
const FGameplayTagContainer & FInstancedActorsTagSet::GetTags() const
```

Границы Ctags · строки 87–87

```
87 Возвращает Tags
```

<a id="sym-663008"></a>

## FInstancedActorsTagSet::CalcHash

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 89 · prototype

```
UE_API void FInstancedActorsTagSet::CalcHash()
```

[Разбор связанной реализации](symbols-0663.md#sym-662564)

<a id="sym-663009"></a>

## FInstancedActorsTagSet::operator ==

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 91 · function

```
bool FInstancedActorsTagSet::operator ==(const FInstancedActorsTagSet & OtherTagSet) const
```

AST · строки 91–113

```
93 Если (Hash.IsSet() && OtherTagSet.Hash.IsSet() && Hash.GetValue() != OtherTagSet.Hash.GetValue())
95   Возвращает false
98 Если (Tags.Num() != OtherTagSet.Tags.Num())
100   Возвращает false
104 Цикл — for (int32 i = 0; i < Tags.Num(); ++i)
106   Если (Tags.GetGameplayTagArray()[i] != OtherTagSet.Tags.GetGameplayTagArray()[i])
108     Возвращает false
112 Возвращает true
```

<a id="sym-663010"></a>

## FInstancedActorsVisualizationDesc::FInstancedActorsVisualizationDesc

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 134 · prototype

```
FInstancedActorsVisualizationDesc::FInstancedActorsVisualizationDesc()
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-663011"></a>

## FInstancedActorsVisualizationDesc::FInstancedActorsVisualizationDesc

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 135 · prototype

```
UE_API FInstancedActorsVisualizationDesc::FInstancedActorsVisualizationDesc(const FInstancedActorsSoftVisualizationDesc & SoftVisualizationDesc)
```

[Разбор связанной реализации](symbols-0663.md#sym-662565)

<a id="sym-663012"></a>

## FInstancedActorsVisualizationDesc::FromActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 152 · prototype

```
UE_API FInstancedActorsVisualizationDesc FInstancedActorsVisualizationDesc::FromActor(const AActor & ExemplarActor,const FAdditionalSetupStepsFunction & AdditionalSetupSteps)
```

[Разбор связанной реализации](symbols-0663.md#sym-662566)

<a id="sym-663013"></a>

## FInstancedActorsVisualizationDesc::__anon9096ecef0102

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 162 · function

```
FInstancedActorsVisualizationDesc::__anon9096ecef0102(const AActor& , FInstancedActorsVisualizationDesc& )
```

Лямбда AST · строки 162–162

```
162 Захват лямбды — []
162 Пустое тело функции.
```

<a id="sym-663014"></a>

## FInstancedActorsVisualizationDesc::FromActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 162 · prototype

```
UE_API FInstancedActorsVisualizationDesc FInstancedActorsVisualizationDesc::FromActor(const AActor & ExemplarActor,const FVisualizationDescSetupFunction & AdditionalSetupFunction=[](const AActor &,FInstancedActorsVisualizationDesc &){})
```

[Разбор связанной реализации](symbols-0663.md#sym-662568)

Комментарий исходника

```
Helper function to deduce appropriate instanced static mesh representation for an ActorClass exemplar actor.
@param ExemplarActor A fully constructed exemplar actor, including BP construction scripts up to (but not including) BeginPlay.
@param AdditionalSetupFunction function called once a new ISMComponentDescriptor is created, allowing custom code to 
perform additional set up steps. Note that this function will get called only if ExemplarActor has a 
StaticMeshComponent with a valid StaticMesh configured.
@see UInstancedActorsSubsystem::GetOrCreateExemplarActor
```

<a id="sym-663015"></a>

## FInstancedActorsVisualizationDesc::ToMassVisualizationDesc

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 164 · prototype

```
UE_API FStaticMeshInstanceVisualizationDesc FInstancedActorsVisualizationDesc::ToMassVisualizationDesc() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662570)

<a id="sym-663016"></a>

## GetTypeHash

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 166 · function

```
uint32 GetTypeHash(const FInstancedActorsVisualizationDesc & InDesc)
```

AST · строки 166–174

```
168 Объявляет — uint32 Hash = 0;
169 Перебор — for (const FISMComponentDescriptor& InstancedMesh : InDesc.ISMComponentDescriptors)
171   Записывает в Hash значение HashCombine(Hash, GetTypeHash(InstancedMesh))
173 Возвращает Hash
```

<a id="sym-663017"></a>

## FInstancedActorsSoftVisualizationDesc::FInstancedActorsSoftVisualizationDesc

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 186 · prototype

```
FInstancedActorsSoftVisualizationDesc::FInstancedActorsSoftVisualizationDesc()
```

Явное объявление · строки 186–186

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-663018"></a>

## FInstancedActorsSoftVisualizationDesc::FInstancedActorsSoftVisualizationDesc

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 187 · prototype

```
UE_API FInstancedActorsSoftVisualizationDesc::FInstancedActorsSoftVisualizationDesc(const FInstancedActorsVisualizationDesc & VisualizationDesc)
```

[Разбор связанной реализации](symbols-0663.md#sym-662571)

<a id="sym-663019"></a>

## FInstancedActorsSoftVisualizationDesc::GetAssetsToLoad

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 197 · prototype

```
UE_API void FInstancedActorsSoftVisualizationDesc::GetAssetsToLoad(TArray<FSoftObjectPath> & OutAssetsToLoad) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662572)

<a id="sym-663020"></a>

## FInstancedActorsVisualizationInfo::IsAsyncLoading

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 212 · function

```
bool FInstancedActorsVisualizationInfo::IsAsyncLoading() const
```

Возвращает результат AssetLoadHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–212

```
212 Возвращает AssetLoadHandle.IsValid()
```

<a id="sym-663021"></a>

## FInstancedActorsManagerHandle::FInstancedActorsManagerHandle

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 278 · prototype

```
FInstancedActorsManagerHandle::FInstancedActorsManagerHandle()
```

Явное объявление · строки 278–278

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-663022"></a>

## FInstancedActorsManagerHandle::FInstancedActorsManagerHandle

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 279 · function

```
FInstancedActorsManagerHandle::FInstancedActorsManagerHandle(const int32 InManagerID)
```

AST · строки 279–279

```
279 Инициализирует — : ManagerID(InManagerID)
279 Пустое тело функции.
```

<a id="sym-663023"></a>

## FInstancedActorsManagerHandle::IsValid

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 281 · function

```
bool FInstancedActorsManagerHandle::IsValid() const
```

Результат определяет оператор != для левого операнда ManagerID и правого операнда INDEX_NONE.

AST · строки 281–284

```
283 Возвращает ManagerID != INDEX_NONE
```

<a id="sym-663024"></a>

## FInstancedActorsManagerHandle::Reset

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 286 · function

```
void FInstancedActorsManagerHandle::Reset()
```

Выполняет присваивание ManagerID из INDEX_NONE. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 286–289

```
288 Записывает в ManagerID значение INDEX_NONE
```

<a id="sym-663025"></a>

## FInstancedActorsManagerHandle::GetManagerID

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 291 · function

```
int32 FInstancedActorsManagerHandle::GetManagerID() const
```

AST · строки 291–294

```
293 Возвращает ManagerID
```

<a id="sym-663026"></a>

## FInstancedActorsManagerHandle::operator ==

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 296 · prototype

```
bool FInstancedActorsManagerHandle::operator ==(const FInstancedActorsManagerHandle &) const
```

Явное объявление · строки 296–296

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-663027"></a>

## FInstancedActorsModifierVolumeHandle::FInstancedActorsModifierVolumeHandle

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 311 · prototype

```
FInstancedActorsModifierVolumeHandle::FInstancedActorsModifierVolumeHandle()
```

Явное объявление · строки 311–311

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-663028"></a>

## FInstancedActorsModifierVolumeHandle::FInstancedActorsModifierVolumeHandle

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 312 · function

```
FInstancedActorsModifierVolumeHandle::FInstancedActorsModifierVolumeHandle(const int32 InModifierVolumeID)
```

AST · строки 312–312

```
312 Инициализирует — : ModifierVolumeID(InModifierVolumeID)
312 Пустое тело функции.
```

<a id="sym-663029"></a>

## FInstancedActorsModifierVolumeHandle::GetModifierVolumeID

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 314 · function

```
int32 FInstancedActorsModifierVolumeHandle::GetModifierVolumeID() const
```

AST · строки 314–317

```
316 Возвращает ModifierVolumeID
```

<a id="sym-663030"></a>

## FInstancedActorsModifierVolumeHandle::operator ==

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 319 · prototype

```
bool FInstancedActorsModifierVolumeHandle::operator ==(const FInstancedActorsModifierVolumeHandle &) const
```

Явное объявление · строки 319–319

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-663031"></a>

## UInstancedActorsVisualizationProcessor::UInstancedActorsVisualizationProcessor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsVisualizationProcessor.h, строка 25 · prototype

```
UInstancedActorsVisualizationProcessor::UInstancedActorsVisualizationProcessor()
```

[Разбор связанной реализации](symbols-0663.md#sym-662573)

<a id="sym-663032"></a>

## UInstancedActorsVisualizationProcessor::ConfigureQueries

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsVisualizationProcessor.h, строка 26 · prototype

```
void UInstancedActorsVisualizationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0663.md#sym-662574)

<a id="sym-663033"></a>

## UInstancedActorsVisualizationSwitcherProcessor::UInstancedActorsVisualizationSwitcherProcessor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsVisualizationSwitcherProcessor.h, строка 24 · prototype

```
UInstancedActorsVisualizationSwitcherProcessor::UInstancedActorsVisualizationSwitcherProcessor()
```

[Разбор связанной реализации](symbols-0663.md#sym-662575)

<a id="sym-663034"></a>

## UInstancedActorsVisualizationSwitcherProcessor::SwitchEntityMeshDesc

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsVisualizationSwitcherProcessor.h, строка 29 · prototype

```
void UInstancedActorsVisualizationSwitcherProcessor::SwitchEntityMeshDesc(FMassInstancedStaticMeshInfoArrayView & ISMInfosView,FMassRepresentationFragment & RepresentationFragment,FMassEntityHandle EntityHandle,FStaticMeshInstanceVisualizationDescHandle NewStaticMeshDescHandle)
```

[Разбор связанной реализации](symbols-0663.md#sym-662579)

Комментарий исходника

```
Switch EntityHandle to NewStaticMeshDescHandle by removing any current / previous ISMC instances for the current StaticMeshDescIHandle
and setting RepresentationFragment.PrevRepresentation = EMassRepresentationType::None to let the subsequent
UMassStationaryISMSwitcherProcessor see that a new instance needs to be added for the now set NewStaticMeshDescHandle
```

<a id="sym-663035"></a>

## UInstancedActorsVisualizationSwitcherProcessor::SwitchEntitySkinnedMeshDesc

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsVisualizationSwitcherProcessor.h, строка 34 · prototype

```
void UInstancedActorsVisualizationSwitcherProcessor::SwitchEntitySkinnedMeshDesc(FMassInstancedSkinnedMeshInfoArrayView & MeshInfosView,FMassRepresentationFragment & RepresentationFragment,FMassEntityHandle EntityHandle,FSkinnedMeshInstanceVisualizationDescHandle NewMeshDescHandle)
```

[Разбор связанной реализации](symbols-0663.md#sym-662580)

Комментарий исходника

```
Switch EntityHandle to NewMeshDescHandle by removing any current / previous ISMC instances for the current MeshDescIHandle
and setting RepresentationFragment.PrevRepresentation = EMassRepresentationType::None to let the subsequent
UMassStationaryISMSwitcherProcessor see that a new instance needs to be added for the now set NewMeshDescHandle
```

<a id="sym-663036"></a>

## UInstancedActorsVisualizationSwitcherProcessor::ConfigureQueries

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsVisualizationSwitcherProcessor.h, строка 36 · prototype

```
void UInstancedActorsVisualizationSwitcherProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0663.md#sym-662576)

<a id="sym-663037"></a>

## UInstancedActorsVisualizationSwitcherProcessor::Execute

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsVisualizationSwitcherProcessor.h, строка 37 · prototype

```
void UInstancedActorsVisualizationSwitcherProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0663.md#sym-662577)

<a id="sym-663038"></a>

## UInstancedActorsVisualizationTrait::UInstancedActorsVisualizationTrait

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsVisualizationTrait.h, строка 26 · prototype

```
UInstancedActorsVisualizationTrait::UInstancedActorsVisualizationTrait(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0663.md#sym-662581)

<a id="sym-663039"></a>

## UInstancedActorsVisualizationTrait::InitializeFromInstanceData

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsVisualizationTrait.h, строка 28 · prototype

```
void UInstancedActorsVisualizationTrait::InitializeFromInstanceData(UInstancedActorsData & InInstanceData)
```

[Разбор связанной реализации](symbols-0663.md#sym-662582)

<a id="sym-663040"></a>

## UInstancedActorsVisualizationTrait::BuildTemplate

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsVisualizationTrait.h, строка 31 · prototype

```
void UInstancedActorsVisualizationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662583)

Комментарий исходника

```
~ Begin UInstancedActorsVisualizationTrait Overrides
```

<a id="sym-663041"></a>

## UServerInstancedActorsSpawnerSubsystem::OnInstancedActorComponentInitialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/ServerInstancedActorsSpawnerSubsystem.h, строка 33 · prototype

```
UE_API void UServerInstancedActorsSpawnerSubsystem::OnInstancedActorComponentInitialize(UInstancedActorsComponent & InstancedActorComponent) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662589)

Комментарий исходника

```
Called by UInstancedActorsComponent::InitializeComponent to provide an opportunity, before BeginPlay, to
catch Instanced Actors we're spawning, to set their FMassEntityHandle association.
```

<a id="sym-663042"></a>

## UServerInstancedActorsSpawnerSubsystem::Initialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/ServerInstancedActorsSpawnerSubsystem.h, строка 38 · prototype

```
UE_API void UServerInstancedActorsSpawnerSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0663.md#sym-662586)

Комментарий исходника

```
~ Begin USubsystem Overrides
```

<a id="sym-663043"></a>

## UServerInstancedActorsSpawnerSubsystem::Deinitialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/ServerInstancedActorsSpawnerSubsystem.h, строка 39 · prototype

```
UE_API void UServerInstancedActorsSpawnerSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0663.md#sym-662587)

<a id="sym-663044"></a>

## UServerInstancedActorsSpawnerSubsystem::ShouldCreateSubsystem

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/ServerInstancedActorsSpawnerSubsystem.h, строка 40 · prototype

```
UE_API bool UServerInstancedActorsSpawnerSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662584)

<a id="sym-663045"></a>

## UServerInstancedActorsSpawnerSubsystem::ReleaseActorToPool

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/ServerInstancedActorsSpawnerSubsystem.h, строка 41 · prototype

```
UE_API bool UServerInstancedActorsSpawnerSubsystem::ReleaseActorToPool(AActor * Actor)
```

[Разбор связанной реализации](symbols-0663.md#sym-662585)

<a id="sym-663046"></a>

## UServerInstancedActorsSpawnerSubsystem::SpawnActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/ServerInstancedActorsSpawnerSubsystem.h, строка 45 · prototype

```
UE_API ESpawnRequestStatus UServerInstancedActorsSpawnerSubsystem::SpawnActor(const FSpawnArgs & Args,FActorSpawnParameters & InOutSpawnParameters) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662588)

Комментарий исходника

```
~ Begin UMassActorSpawnerSubsystem Overrides
```

<a id="sym-663047"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Private/InstancedActorsEditorModule.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogInstancedActorsEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-663048"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Private/InstancedActorsEditorModule.cpp, строка 20 · function

```
IMPLEMENT_MODULE(FInstancedActorsEditorModule,InstancedActorsEditor)
```

Границы Ctags · строки 20–26

```
24 Вызывает ResetConversionDelegates()
25 Вызывает AddLevelViewportMenuExtender()
```

<a id="sym-663049"></a>

## FInstancedActorsEditorModule::ShutdownModule

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Private/InstancedActorsEditorModule.cpp, строка 28 · function

```
void FInstancedActorsEditorModule::ShutdownModule()
```

Передаёт управление RemoveLevelViewportMenuExtender без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–32

```
31 Вызывает RemoveLevelViewportMenuExtender()
```

<a id="sym-663050"></a>

## FInstancedActorsEditorModule::ResetConversionDelegates

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Private/InstancedActorsEditorModule.cpp, строка 34 · function

```
void FInstancedActorsEditorModule::ResetConversionDelegates()
```

AST · строки 34–41

```
36 Вызывает ActorToIADelegate.BindRaw(this, &FInstancedActorsEditorModule::ConvertActorsToIAsUIAction)
37 Вызывает IAToActorDelegate.BindRaw(this, &FInstancedActorsEditorModule::ConvertIAsToActorsUIAction)
39 Записывает в ActorToIAFormatLabel значение LOCTEXT("ConvertSelectedActorsToIAsText", "Convert {0} to Instanced Actors")
40 Записывает в IAToActorFormatLabel значение LOCTEXT("ConvertSelectedIAsToActorsText", "Convert {0}'s instances back to Actors")
```

<a id="sym-663051"></a>

## FInstancedActorsEditorModule::AddLevelViewportMenuExtender

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Private/InstancedActorsEditorModule.cpp, строка 43 · function

```
void FInstancedActorsEditorModule::AddLevelViewportMenuExtender()
```

AST · строки 43–53

```
45 Если (!IsRunningGame())
47   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor");
48   Объявляет — TArray<FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors>& MenuExtenders = LevelEditorModule.GetAllLevelViewportContextMenuExtenders();
50   Вызывает MenuExtenders.Add(FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors::CreateRaw(this, &FInstancedActorsEditorModule::CreateLevelViewportContextMenuExtender))
51   Записывает в LevelViewportExtenderHandle значение MenuExtenders.Last().GetHandle()
```

<a id="sym-663052"></a>

## FInstancedActorsEditorModule::RemoveLevelViewportMenuExtender

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Private/InstancedActorsEditorModule.cpp, строка 55 · function

```
void FInstancedActorsEditorModule::RemoveLevelViewportMenuExtender()
```

AST · строки 55–69

```
57 Если (LevelViewportExtenderHandle.IsValid())
59   Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::Get().GetModulePtr<FLevelEditorModule>("LevelEditor");
60   Если (LevelEditorModule)
62     Вызывает LevelEditorModule->GetAllLevelViewportContextMenuExtenders().RemoveAll([this](const FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors& In) { return In.GetHandle() == LevelViewportExtenderHandle; })
67   Вызывает LevelViewportExtenderHandle.Reset()
```

<a id="sym-663053"></a>

## FInstancedActorsEditorModule::RemoveLevelViewportMenuExtender::__anon81a9b3450102

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Private/InstancedActorsEditorModule.cpp, строка 63 · function

```
FInstancedActorsEditorModule::RemoveLevelViewportMenuExtender::__anon81a9b3450102(const FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors& In)
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — [this]
64 Возвращает In.GetHandle() == LevelViewportExtenderHandle
```

<a id="sym-663054"></a>

## FInstancedActorsEditorModule::CreateLevelViewportContextMenuExtender

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Private/InstancedActorsEditorModule.cpp, строка 71 · function

```
TSharedRef<FExtender> FInstancedActorsEditorModule::CreateLevelViewportContextMenuExtender(const TSharedRef<FUICommandList> CommandList,const TArray<AActor * > InActors)
```

AST · строки 71–125

```
73 Объявляет — TSharedRef<FExtender> Extender = MakeShareable(new FExtender);
74 Если (InActors.Num() > 0)
76   Объявляет — const FText ActorName = InActors.Num() == 1 ? FText::Format(LOCTEXT("ActorNameSingular", "\"{0}\""), FText::FromString(InActors[0]->GetActorLabel())) : LOCTEXT("ActorNamePlural", "Actors");
78   Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
79   Объявляет — TSharedRef<FUICommandList> LevelEditorCommandBindings = LevelEditor.GetGlobalLevelEditorActions();
82   Вызывает Extender->AddMenuExtension("ActorConvert", EExtensionHook::After, LevelEditorCommandBindings, FMenuExtensionDelegate::CreateLambda( [this, ActorName, InActors](FMenuBuilder& MenuBuilder) { bool bCanExecuteActorToIA = false; bool bCanExecuteIAtoActor = false; // we can stop checking as soon as we know we have both cases in Selected Actors (the InActors array). for (int32 Index = 0; Index < InActors.Num() && !(bCanExecuteActorToIA && bCanExecuteIAtoActor); ++Index) { const bool bIsIA = InActors[Index]->GetClass()->IsChildOf(AInstancedActorsManager::StaticClass()); // We can only convert and Actor to an IA if it's not an IA instance bCanExecuteActorToIA = bCanExecuteActorToIA || !bIsIA; // We can only convert instances to and Actors only if it _is_ an IA bCanExecuteIAtoActor = bCanExecuteIAtoActor || bIsIA; } MenuBuilder.AddMenuEntry( FText::Format(ActorToIAFormatLabel, ActorName), LOCTEXT("ConvertSelectedActorsToIAsTooltip", "Convert the selected actors to Instanced Actors instances."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Convert"), FUIAction( FExecuteAction::CreateLambda([this, InActors]() { ActorToIADelegate.ExecuteIfBound(InActors); }), FCanExecuteAction::CreateLambda([bCanExecuteActorToIA]() { return bCanExecuteActorToIA; })) ); MenuBuilder.AddMenuEntry( FText::Format(IAToActorFormatLabel, ActorName), LOCTEXT("ConvertSelectedIAsToActorsToolTip", "Convert all the Instanced Actors instances back to Actors."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Convert"), FUIAction( FExecuteAction::CreateLambda([this, InActors]() { IAToActorDelegate.ExecuteIfBound(InActors); }), FCanExecuteAction::CreateLambda([bCanExecuteIAtoActor]() { return bCanExecuteIAtoActor; })) ); }) )
124 Возвращает Extender
```

<a id="sym-663055"></a>

## FInstancedActorsEditorModule::CreateLevelViewportContextMenuExtender::__anon81a9b3450202

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Private/InstancedActorsEditorModule.cpp, строка 84 · function

```
FInstancedActorsEditorModule::CreateLevelViewportContextMenuExtender::__anon81a9b3450202(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 84–121

```
83 Захват лямбды — [this, ActorName, InActors]
85 Объявляет — bool bCanExecuteActorToIA = false;
86 Объявляет — bool bCanExecuteIAtoActor = false;
89 Цикл — for (int32 Index = 0; Index < InActors.Num() && !(bCanExecuteActorToIA && bCanExecuteIAtoActor); ++Index)
91   Объявляет — const bool bIsIA = InActors[Index]->GetClass()->IsChildOf(AInstancedActorsManager::StaticClass());
93   Записывает в bCanExecuteActorToIA значение bCanExecuteActorToIA || !bIsIA
95   Записывает в bCanExecuteIAtoActor значение bCanExecuteIAtoActor || bIsIA
98 Вызывает MenuBuilder.AddMenuEntry( FText::Format(ActorToIAFormatLabel, ActorName), LOCTEXT("ConvertSelectedActorsToIAsTooltip", "Convert the selected actors to Instanced Actors instances."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Convert"), FUIAction( FExecuteAction::CreateLambda([this, InActors]() { ActorToIADelegate.ExecuteIfBound(InActors); }), FCanExecuteAction::CreateLambda([bCanExecuteActorToIA]() { return bCanExecuteActorToIA; })) )
110 Вызывает MenuBuilder.AddMenuEntry( FText::Format(IAToActorFormatLabel, ActorName), LOCTEXT("ConvertSelectedIAsToActorsToolTip", "Convert all the Instanced Actors instances back to Actors."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Convert"), FUIAction( FExecuteAction::CreateLambda([this, InActors]() { IAToActorDelegate.ExecuteIfBound(InActors); }), FCanExecuteAction::CreateLambda([bCanExecuteIAtoActor]() { return bCanExecuteIAtoActor; })) )
```

<a id="sym-663056"></a>

## FInstancedActorsEditorModule::CreateLevelViewportContextMenuExtender::__anon81a9b3450202::__anon81a9b3450302

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Private/InstancedActorsEditorModule.cpp, строка 104 · function

```
FInstancedActorsEditorModule::CreateLevelViewportContextMenuExtender::__anon81a9b3450202::__anon81a9b3450302()
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [this, InActors]
105 Вызывает ActorToIADelegate.ExecuteIfBound(InActors)
```

<a id="sym-663057"></a>

## FInstancedActorsEditorModule::CreateLevelViewportContextMenuExtender::__anon81a9b3450202::__anon81a9b3450402

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Private/InstancedActorsEditorModule.cpp, строка 107 · function

```
FInstancedActorsEditorModule::CreateLevelViewportContextMenuExtender::__anon81a9b3450202::__anon81a9b3450402()
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — [bCanExecuteActorToIA]
107 Возвращает bCanExecuteActorToIA
```

<a id="sym-663058"></a>

## FInstancedActorsEditorModule::CreateLevelViewportContextMenuExtender::__anon81a9b3450202::__anon81a9b3450502

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Private/InstancedActorsEditorModule.cpp, строка 116 · function

```
FInstancedActorsEditorModule::CreateLevelViewportContextMenuExtender::__anon81a9b3450202::__anon81a9b3450502()
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [this, InActors]
117 Вызывает IAToActorDelegate.ExecuteIfBound(InActors)
```

<a id="sym-663059"></a>

## FInstancedActorsEditorModule::CreateLevelViewportContextMenuExtender::__anon81a9b3450202::__anon81a9b3450602

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Private/InstancedActorsEditorModule.cpp, строка 119 · function

```
FInstancedActorsEditorModule::CreateLevelViewportContextMenuExtender::__anon81a9b3450202::__anon81a9b3450602()
```

Лямбда AST · строки 119–119

```
119 Захват лямбды — [bCanExecuteIAtoActor]
119 Возвращает bCanExecuteIAtoActor
```

<a id="sym-663060"></a>

## FInstancedActorsEditorModule::ConvertActorsToIAsUIAction

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Private/InstancedActorsEditorModule.cpp, строка 127 · function

```
void FInstancedActorsEditorModule::ConvertActorsToIAsUIAction(TConstArrayView<AActor * > InActors) const
```

AST · строки 127–130

```
129 Вызывает CustomizedConvertActorsToIAsUIAction(InActors, GET_INSTANCEDACTORS_CONFIG_VALUE(GetInstancedActorsSubsystemClass()))
```

<a id="sym-663061"></a>

## FInstancedActorsEditorModule::CustomizedConvertActorsToIAsUIAction

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Private/InstancedActorsEditorModule.cpp, строка 132 · function

```
void FInstancedActorsEditorModule::CustomizedConvertActorsToIAsUIAction(TConstArrayView<AActor * > InActors,TSubclassOf<UInstancedActorsSubsystem> IASubsystemClass) const
```

AST · строки 132–168

```
135 Вызывает check(GEditor)
137 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
138 Если (!World)
140   Вызывает UE_LOGF(LogInstancedActorsEditor, Log, "Unable to get Editor world.")
141   Завершает вызов без значения
144 Объявляет — UInstancedActorsSubsystem* IASubsystem = Cast<UInstancedActorsSubsystem>(World->GetSubsystemBase(IASubsystemClass));
145 Вызывает check(IASubsystem)
147 Объявляет — FScopedTransaction Transaction(LOCTEXT("ConvertToIA_Transaction", "Convert Actors to IAs"));
148 Вызывает GEditor->SelectNone(/*bNoteSelectionChange=*/true, /*bDeselectBSPSurfs=*/true, /*WarnAboutManyActors=*/false)
150 Перебор — for (AActor* Actor : InActors)
155   Если (Actor == nullptr || Actor->GetClass()->IsChildOf(AInstancedActorsManager::StaticClass()))
157     Переходит к следующей итерации — continue;
160   Объявляет — FInstancedActorsInstanceHandle InstanceHandle = IASubsystem->InstanceActor(Actor->GetClass(), Actor->GetActorTransform(), World->GetCurrentLevel());
161   Если (InstanceHandle.IsValid())
163     Вызывает Actor->Destroy()
164     Вызывает InstanceHandle.GetManager()->Modify()
165     Вызывает GEditor->SelectActor(InstanceHandle.GetManager(), /*bInSelected*/ true, /*bNotify*/ true, /*bSelectEvenIfHidden*/ true)
```

<a id="sym-663062"></a>

## FInstancedActorsEditorModule::ConvertIAsToActorsUIAction

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Private/InstancedActorsEditorModule.cpp, строка 170 · function

```
void FInstancedActorsEditorModule::ConvertIAsToActorsUIAction(TConstArrayView<AActor * > InActors) const
```

AST · строки 170–234

```
172 Вызывает check(GEditor)
174 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
175 Если (!World)
177   Вызывает UE_LOGF(LogInstancedActorsEditor, Log, "Unable to get Editor world.")
178   Завершает вызов без значения
181 Объявляет — UInstancedActorsSubsystem* IASubsystem = World->GetSubsystem<UInstancedActorsSubsystem>();
182 Вызывает check(IASubsystem)
184 Объявляет — FScopedTransaction Transaction(LOCTEXT("ConvertToActorsFromIA_Transaction", "Convert IAs to Actors"));
185 Вызывает GEditor->SelectNone(/*bNoteSelectionChange=*/true, /*bDeselectBSPSurfs=*/true, /*WarnAboutManyActors=*/false)
187 Объявляет — FActorSpawnParameters SpawnParams;
188 Записывает в SpawnParams.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
189 Записывает в SpawnParams.OverrideLevel значение World->GetCurrentLevel()
191 Перебор — for (AActor* Actor : InActors)
193   Если (AInstancedActorsManager* Manager = Cast<AInstancedActorsManager>(Actor))
195     Вызывает Manager->Modify()
196     Объявляет — FInstancedActorsIterationContext IterationContext;
197     Вызывает Manager->ForEachInstance( [&SpawnParams](const FInstancedActorsInstanceHandle& InstanceHandle, const FTransform& InstanceTransform, FInstancedActorsIterationContext& IterationContext) { AActor* SpawnedActor = nullptr; const TSubclassOf<AActor>& ActorClass = InstanceHandle.GetInstanceActorDataChecked().ActorClass; // Start by trying to use the ActorFactory. if (UActorFactory* ActorFactory = GEditor->FindActorFactoryForActorClass(ActorClass)) { SpawnedActor = ActorFactory->CreateActor(ActorClass, SpawnParams.OverrideLevel, InstanceTransform, SpawnParams); } // No factory found, fallback. else { SpawnedActor = GEditor->AddActor(SpawnParams.OverrideLevel, ActorClass, InstanceTransform, /*bSilent*/true); } if (SpawnedActor) { const FVector Scale3D = InstanceTransform.GetScale3D(); if (FVector::DistSquared(Scale3D, FVector::One()) > KINDA_SMALL_NUMBER) { SpawnedActor->SetActorScale3D(Scale3D); } GEditor->SelectActor(SpawnedActor, /*bInSelected*/ true, /*bNotify*/ true, /*bSelectEvenIfHidden*/ true); InstanceHandle.GetManagerChecked().RemoveActorInstance(InstanceHandle); } // Continue return true; } , IterationContext)
231     Вызывает Manager->Destroy()
```

<a id="sym-663063"></a>

## FInstancedActorsEditorModule::ConvertIAsToActorsUIAction::__anon81a9b3450702

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Private/InstancedActorsEditorModule.cpp, строка 199 · function

```
FInstancedActorsEditorModule::ConvertIAsToActorsUIAction::__anon81a9b3450702(const FInstancedActorsInstanceHandle& InstanceHandle, const FTransform& InstanceTransform, FInstancedActorsIterationContext& IterationContext)
```

Лямбда AST · строки 199–227

```
198 Захват лямбды — [&SpawnParams]
200 Объявляет — AActor* SpawnedActor = nullptr;
202 Объявляет — const TSubclassOf<AActor>& ActorClass = InstanceHandle.GetInstanceActorDataChecked().ActorClass;
204 Если (UActorFactory* ActorFactory = GEditor->FindActorFactoryForActorClass(ActorClass))
206   Записывает в SpawnedActor значение ActorFactory->CreateActor(ActorClass, SpawnParams.OverrideLevel, InstanceTransform, SpawnParams)
209 Иначе
211   Записывает в SpawnedActor значение GEditor->AddActor(SpawnParams.OverrideLevel, ActorClass, InstanceTransform, /*bSilent*/true)
214 Если (SpawnedActor)
216   Объявляет — const FVector Scale3D = InstanceTransform.GetScale3D();
217   Если (FVector::DistSquared(Scale3D, FVector::One()) > KINDA_SMALL_NUMBER)
219     Вызывает SpawnedActor->SetActorScale3D(Scale3D)
221   Вызывает GEditor->SelectActor(SpawnedActor, /*bInSelected*/ true, /*bNotify*/ true, /*bSelectEvenIfHidden*/ true)
222   Вызывает InstanceHandle.GetManagerChecked().RemoveActorInstance(InstanceHandle)
226 Возвращает true
```

<a id="sym-663064"></a>

## FInstancedActorsEditorModule::SetIAToActorDelegate

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Private/InstancedActorsEditorModule.cpp, строка 236 · function

```
void FInstancedActorsEditorModule::SetIAToActorDelegate(const FOnConvert & InDelegate,const FTextFormat & ActionFormatLabelOverride)
```

AST · строки 236–240

```
238 Записывает в IAToActorDelegate значение InDelegate
239 Записывает в IAToActorFormatLabel значение ActionFormatLabelOverride
```

<a id="sym-663065"></a>

## FInstancedActorsEditorModule::SetActorToIADelegate

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Private/InstancedActorsEditorModule.cpp, строка 242 · function

```
void FInstancedActorsEditorModule::SetActorToIADelegate(const FOnConvert & InDelegate,const FTextFormat & ActionFormatLabelOverride)
```

AST · строки 242–246

```
244 Записывает в ActorToIADelegate значение InDelegate
245 Записывает в ActorToIAFormatLabel значение ActionFormatLabelOverride
```

<a id="sym-663066"></a>

## UInstancedActorsEditorSubsystem::GetInstanceHandle

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Private/InstancedActorsEditorSubsystem.cpp, строка 7 · function

```
FInstancedActorsInstanceHandle UInstancedActorsEditorSubsystem::GetInstanceHandle(UInstancedActorsData * InstanceData,int32 Index)
```

AST · строки 7–17

```
9 Если (!InstanceData || Index < 0 || Index >= InstanceData->InstanceTransforms.Num())
11   Вызывает UE_LOGF(LogInstancedActors, Error, "Invalid data, returning default handle.")
12   Возвращает FInstancedActorsInstanceHandle()
15 Объявляет — const FInstancedActorsInstanceHandle Handle(*InstanceData, FInstancedActorsInstanceIndex(Index));
16 Возвращает Handle
```

<a id="sym-663067"></a>

## FInstancedActorsEditorModule::DECLARE_DELEGATE_OneParam

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Public/InstancedActorsEditorModule.h, строка 28 · prototype

```
FInstancedActorsEditorModule::DECLARE_DELEGATE_OneParam(FOnConvert,TConstArrayView<AActor * >)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnConvert,TConstArrayView<AActor * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-663068"></a>

## FInstancedActorsEditorModule::CustomizedConvertActorsToIAsUIAction

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Public/InstancedActorsEditorModule.h, строка 31 · prototype

```
UE_API void FInstancedActorsEditorModule::CustomizedConvertActorsToIAsUIAction(TConstArrayView<AActor * > InActors,TSubclassOf<UInstancedActorsSubsystem> IASubsystemClass) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663061)

Комментарий исходника

```
Convert selected actors to Instance Actors (IAs) while using the IASubsystemClass
```

<a id="sym-663069"></a>

## FInstancedActorsEditorModule::SetIAToActorDelegate

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Public/InstancedActorsEditorModule.h, строка 38 · prototype

```
UE_API void FInstancedActorsEditorModule::SetIAToActorDelegate(const FOnConvert & InDelegate,const FTextFormat & ActionFormatLabelOverride=FTextFormat ())
```

[Разбор связанной реализации](symbols-0664.md#sym-663064)

Комментарий исходника

```
Sets InDelegate as the delegate that will be executed as "Convert Instanced Actors to regular Actors" action.
@param ActionFormatLabelOverride if supplied will be used to override the default action label. Note that 
this is a format string and needs to require one parameter, the Actor's name
```

<a id="sym-663070"></a>

## FInstancedActorsEditorModule::SetActorToIADelegate

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Public/InstancedActorsEditorModule.h, строка 45 · prototype

```
UE_API void FInstancedActorsEditorModule::SetActorToIADelegate(const FOnConvert & InDelegate,const FTextFormat & ActionFormatLabelOverride=FTextFormat ())
```

[Разбор связанной реализации](symbols-0664.md#sym-663065)

Комментарий исходника

```
Sets InDelegate as the delegate that will be executed as "Convert Actors to Instanced Actors" action.
@param ActionFormatLabelOverride if supplied will be used to override the default action label. Note that
this is a format string and needs to require one parameter, the Actor's name
```

<a id="sym-663071"></a>

## FInstancedActorsEditorModule::ResetConversionDelegates

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Public/InstancedActorsEditorModule.h, строка 48 · prototype

```
UE_API void FInstancedActorsEditorModule::ResetConversionDelegates()
```

[Разбор связанной реализации](symbols-0664.md#sym-663050)

Комментарий исходника

```
Resets FOnConvert delegates and action labels to their defaults
```

<a id="sym-663072"></a>

## FInstancedActorsEditorModule::StartupModule

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Public/InstancedActorsEditorModule.h, строка 52 · prototype

```
UE_API void FInstancedActorsEditorModule::StartupModule()
```

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-663073"></a>

## FInstancedActorsEditorModule::ShutdownModule

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Public/InstancedActorsEditorModule.h, строка 53 · prototype

```
UE_API void FInstancedActorsEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0664.md#sym-663049)

<a id="sym-663074"></a>

## FInstancedActorsEditorModule::ConvertActorsToIAsUIAction

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Public/InstancedActorsEditorModule.h, строка 56 · prototype

```
UE_API void FInstancedActorsEditorModule::ConvertActorsToIAsUIAction(TConstArrayView<AActor * > InActors) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663060)

Комментарий исходника

```
Convert selected actors to Instance Actors (IAs).
```

<a id="sym-663075"></a>

## FInstancedActorsEditorModule::ConvertIAsToActorsUIAction

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Public/InstancedActorsEditorModule.h, строка 59 · prototype

```
UE_API void FInstancedActorsEditorModule::ConvertIAsToActorsUIAction(TConstArrayView<AActor * > InActors) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663062)

Комментарий исходника

```
Convert selected Instance Actors to Actors.
```

<a id="sym-663076"></a>

## FInstancedActorsEditorModule::CreateLevelViewportContextMenuExtender

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Public/InstancedActorsEditorModule.h, строка 61 · prototype

```
UE_API TSharedRef<FExtender> FInstancedActorsEditorModule::CreateLevelViewportContextMenuExtender(const TSharedRef<FUICommandList> CommandList,const TArray<AActor * > InActors)
```

[Разбор связанной реализации](symbols-0664.md#sym-663054)

<a id="sym-663077"></a>

## FInstancedActorsEditorModule::AddLevelViewportMenuExtender

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Public/InstancedActorsEditorModule.h, строка 62 · prototype

```
UE_API void FInstancedActorsEditorModule::AddLevelViewportMenuExtender()
```

[Разбор связанной реализации](symbols-0664.md#sym-663051)

<a id="sym-663078"></a>

## FInstancedActorsEditorModule::RemoveLevelViewportMenuExtender

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Public/InstancedActorsEditorModule.h, строка 63 · prototype

```
UE_API void FInstancedActorsEditorModule::RemoveLevelViewportMenuExtender()
```

[Разбор связанной реализации](symbols-0664.md#sym-663052)

<a id="sym-663079"></a>

## UInstancedActorsEditorSubsystem::GetInstanceHandle

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/Public/InstancedActorsEditorSubsystem.h, строка 26 · prototype

```
UE_API FInstancedActorsInstanceHandle UInstancedActorsEditorSubsystem::GetInstanceHandle(UInstancedActorsData * InstanceData,int32 Index)
```

[Разбор связанной реализации](symbols-0664.md#sym-663066)

<a id="sym-663080"></a>

## IInstancedActorsTestSuiteModule::Get

Plugins/Runtime/InstancedActors/Source/InstancedActorsTestSuite/Public/IInstancedActorsTestSuiteModule.h, строка 21 · function

```
IInstancedActorsTestSuiteModule & IInstancedActorsTestSuiteModule::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает FModuleManager::LoadModuleChecked<IInstancedActorsTestSuiteModule>("InstancedActorsTestSuite")
```

<a id="sym-663081"></a>

## IInstancedActorsTestSuiteModule::IsAvailable

Plugins/Runtime/InstancedActors/Source/InstancedActorsTestSuite/Public/IInstancedActorsTestSuiteModule.h, строка 31 · function

```
bool IInstancedActorsTestSuiteModule::IsAvailable()
```

AST · строки 31–34

```
33 Возвращает FModuleManager::Get().IsModuleLoaded("InstancedActorsTestSuite")
```

<a id="sym-663082"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogLevelStreamingPersistence)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-663083"></a>

## FPersistentPropertiesArchive::FPersistentPropertiesArchive

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 75 · function

```
FPersistentPropertiesArchive::FPersistentPropertiesArchive(FArchive & InArchive,const TArray<const FProperty * > & InPersistentProperties)
```

AST · строки 75–97

```
76 Инициализирует — : FObjectAndNameAsStringProxyArchive(InArchive, /*bLoadIfFindFails*/false) , PersistentProperties(InPersistentProperties)
79 Вызывает check(InArchive.IsPersistent())
80 Вызывает check(InArchive.IsFilterEditorOnly())
81 Вызывает check(InArchive.ShouldSkipBulkData())
82 Вызывает SetIsLoading(InArchive.IsLoading())
83 Вызывает SetIsSaving(InArchive.IsSaving())
84 Вызывает SetIsTextFormat(InArchive.IsTextFormat())
85 Вызывает SetWantBinaryPropertySerialization(InArchive.WantBinaryPropertySerialization())
86 Вызывает SetIsPersistent(true)
87 Вызывает FArchiveProxy::SetFilterEditorOnly(true)
88 Записывает в ArShouldSkipBulkData значение true
90 Если (WantBinaryPropertySerialization())
93   Вызывает BuildSerializedPropertyList()
94   Записывает в ArUseCustomPropertyList значение !CustomPropertyList.IsEmpty()
95   Записывает в ArCustomPropertyList значение ArUseCustomPropertyList ? &CustomPropertyList[0] : nullptr
```

<a id="sym-663084"></a>

## FPersistentPropertiesArchive::ShouldSkipProperty

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 99 · function

```
bool FPersistentPropertiesArchive::ShouldSkipProperty(const FProperty * InProperty) const
```

AST · строки 99–112

```
101 Если (FObjectAndNameAsStringProxyArchive::ShouldSkipProperty(InProperty))
103   Возвращает true
106 Если (!ArUseCustomPropertyList)
108   Возвращает !PersistentProperties.Contains(InProperty)
111 Возвращает false
```

<a id="sym-663085"></a>

## FPersistentPropertiesArchive::operator <<

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 114 · function

```
FArchive & FPersistentPropertiesArchive::operator <<(FLazyObjectPtr & Value)
```

Возвращает результат FArchiveUObject::SerializeLazyObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 114–114

```
114 Возвращает FArchiveUObject::SerializeLazyObjectPtr(*this, Value)
```

<a id="sym-663086"></a>

## FPersistentPropertiesArchive::BuildSerializedPropertyList

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 118 · function

```
void FPersistentPropertiesArchive::BuildSerializedPropertyList()
```

AST · строки 118–133

```
120 Перебор — for (const FProperty* Property : PersistentProperties)
122   Вызывает CustomPropertyList.Emplace(const_cast<FProperty*>(Property))
126 Если (!CustomPropertyList.IsEmpty())
128   Цикл — for (int i = 0; i < CustomPropertyList.Num() - 1; ++i)
130     Записывает в CustomPropertyList[i].PropertyListNext значение &CustomPropertyList[i + 1]
```

<a id="sym-663087"></a>

## FPersistentPropertiesWriter::FPersistentPropertiesWriter

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 142 · function

```
FPersistentPropertiesWriter::FPersistentPropertiesWriter(bool bInUseTaggedPropertySerialization,TArray<uint8,TSizedDefaultAllocator<32>> & InBytes)
```

AST · строки 142–149

```
143 Инициализирует — : FMemoryWriter(InBytes, true)
145 Вызывает SetFilterEditorOnly(true)
146 Записывает в ArShouldSkipBulkData значение true
147 Вызывает SetIsTextFormat(false)
148 Вызывает SetWantBinaryPropertySerialization(!bInUseTaggedPropertySerialization)
```

<a id="sym-663088"></a>

## FPersistentPropertiesReader::FPersistentPropertiesReader

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 155 · function

```
FPersistentPropertiesReader::FPersistentPropertiesReader(bool bInUseTaggedPropertySerialization,const TArray<uint8> & InBytes)
```

AST · строки 155–162

```
156 Инициализирует — : FMemoryReader(InBytes, true)
158 Вызывает SetFilterEditorOnly(true)
159 Записывает в ArShouldSkipBulkData значение true
160 Вызывает SetIsTextFormat(false)
161 Вызывает SetWantBinaryPropertySerialization(!bInUseTaggedPropertySerialization)
```

<a id="sym-663089"></a>

## ULevelStreamingPersistenceManager::ULevelStreamingPersistenceManager

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 169 · function

```
ULevelStreamingPersistenceManager::ULevelStreamingPersistenceManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 169–173

```
170 Инициализирует — : PersistenceModule(&ILevelStreamingPersistenceModule::Get()) , bUseTaggedPropertySerialization(GUseTaggedPropertySerialization)
172 Пустое тело функции.
```

<a id="sym-663090"></a>

## ULevelStreamingPersistenceManager::DoesSupportWorldType

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 175 · function

```
bool ULevelStreamingPersistenceManager::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

AST · строки 175–178

```
177 Возвращает InWorldType == EWorldType::PIE || InWorldType == EWorldType::Game
```

<a id="sym-663091"></a>

## ULevelStreamingPersistenceManager::ShouldCreateSubsystem

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 180 · function

```
bool ULevelStreamingPersistenceManager::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 180–197

```
182 Если (!UWorldSubsystem::ShouldCreateSubsystem(Outer))
184   Возвращает false
190 Объявляет — UWorld* World = Cast<UWorld>(Outer);
191 Если (!World || !World->IsGameWorld() || (World->GetNetMode() == NM_Client))
193   Возвращает false
196 Возвращает true
```

<a id="sym-663092"></a>

## ULevelStreamingPersistenceManager::Initialize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 199 · function

```
void ULevelStreamingPersistenceManager::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 199–222

```
201 Вызывает Super::Initialize(Collection)
203 Вызывает FLevelStreamingDelegates::OnLevelBeginMakingInvisible.AddUObject(this, &ULevelStreamingPersistenceManager::OnLevelBeginMakingInvisible)
204 Вызывает FLevelStreamingDelegates::OnLevelBeginMakingVisible.AddUObject(this, &ULevelStreamingPersistenceManager::OnLevelBeginMakingVisible)
205 Вызывает FWorldDelegates::LevelAddedToWorld.AddUObject(this, &ULevelStreamingPersistenceManager::OnLevelAddedToWorld)
208 Объявляет — const ULevelStreamingPersistenceSettings* Settings = GetDefault<ULevelStreamingPersistenceSettings>();
209 Если (Settings->ShouldIncludePersistentLevel())
211   Вызывает GetWorld()->OnActorsInitialized.AddUObject(this, &ULevelStreamingPersistenceManager::OnWorldActorsInitialized)
215 Если (Settings->ShouldPersistAnyActorDestruction())
217   Записывает в ActorDestroyedHandle значение GetWorld()->AddOnActorDestroyedHandler(FOnActorDestroyed::FDelegate::CreateUObject(this, &ULevelStreamingPersistenceManager::OnActorDestroyed))
220 Записывает в PersistentPropertiesInfo значение NewObject<ULevelStreamingPersistentPropertiesInfo>(this)
221 Вызывает PersistentPropertiesInfo->Initialize()
```

<a id="sym-663093"></a>

## ULevelStreamingPersistenceManager::Deinitialize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 224 · function

```
void ULevelStreamingPersistenceManager::Deinitialize()
```

AST · строки 224–238

```
226 Вызывает FLevelStreamingDelegates::OnLevelBeginMakingInvisible.RemoveAll(this)
227 Вызывает FLevelStreamingDelegates::OnLevelBeginMakingVisible.RemoveAll(this)
228 Вызывает FWorldDelegates::LevelAddedToWorld.RemoveAll(this)
230 Если (UWorld* World = GetWorld())
232   Вызывает World->OnActorsInitialized.RemoveAll(this)
233   Если (ActorDestroyedHandle.IsValid())
235     Вызывает World->RemoveOnActorDestroyedHandler(ActorDestroyedHandle)
```

<a id="sym-663094"></a>

## ULevelStreamingPersistenceManager::TrySetPropertyValueFromString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 240 · function

```
bool ULevelStreamingPersistenceManager::TrySetPropertyValueFromString(const FString & InObjectPathName,const FName InPropertyName,const FString & InPropertyValue)
```

AST · строки 240–252

```
242 Объявляет — const FString ObjectPathName = GetResolvedObjectPathName(InObjectPathName);
243 Объявляет — FLevelStreamingPersistentObjectPropertyBag* PropertyBag = GetPropertyBag(ObjectPathName);
244 Если (PropertyBag && PropertyBag->SetPropertyValueFromString(InPropertyName, InPropertyValue))
247   Объявляет — auto ObjectPropertyPair = GetObjectPropertyPair(ObjectPathName, InPropertyName);
248   Вызывает CopyPropertyBagValueToObject(PropertyBag, ObjectPropertyPair.Key, ObjectPropertyPair.Value)
249   Возвращает true
251 Возвращает false
```

<a id="sym-663095"></a>

## ULevelStreamingPersistenceManager::GetPropertyValueAsString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 254 · function

```
bool ULevelStreamingPersistenceManager::GetPropertyValueAsString(const FString & InObjectPathName,const FName InPropertyName,FString & OutPropertyValue)
```

AST · строки 254–262

```
256 Объявляет — const FString ObjectPathName = GetResolvedObjectPathName(InObjectPathName);
257 Если (FLevelStreamingPersistentObjectPropertyBag* PropertyBag = GetPropertyBag(ObjectPathName))
259   Возвращает PropertyBag->GetPropertyValueAsString(InPropertyName, OutPropertyValue)
261 Возвращает false
```

<a id="sym-663096"></a>

## ULevelStreamingPersistenceManager::OnLevelBeginMakingInvisible

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 264 · function

```
void ULevelStreamingPersistenceManager::OnLevelBeginMakingInvisible(UWorld * World,const ULevelStreaming * InStreamingLevel,ULevel * InLoadedLevel)
```

AST · строки 264–273

```
266 Если (IsValid(InLoadedLevel) && (World == GetWorld()) && IsEnabled())
269   Вызывает LevelsPendingFinishRestore.Remove(InLoadedLevel->GetPathName())
271   Вызывает SaveLevelPersistentPropertyValues(InLoadedLevel)
```

<a id="sym-663097"></a>

## ULevelStreamingPersistenceManager::SaveLevelPersistentPropertyValues

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 275 · function

```
bool ULevelStreamingPersistenceManager::SaveLevelPersistentPropertyValues(const ULevel * InLevel)
```

AST с фрагментами · строки 275–416

```
277 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULevelStreamingPersistenceManager::SaveLevelPersistentPropertyValues)
279 Вызывает check(IsValid(InLevel) && IsEnabled())
280 Объявляет — const FString LevelPathName = InLevel->GetPathName();
281 Объявляет — FLevelStreamingPersistentPropertyValues& LevelProperties = LevelsPropertyValues.FindOrAdd(LevelPathName);
284 Вызывает PersistenceModule->PrePersistLevel.ExecuteIfBound(InLevel)
290 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SaveLevelPersistentPropertyValues: PrePersistObjects)
291 Объявляет — TSet<const UObject*> UniqueObjects;
292 Перебор — for (const auto& [ObjectPath, ObjectPrivatePropertyValues] : LevelProperties.ObjectsPrivatePropertyValues)
294   Объявляет — const UObject* Object = FindObject<UObject>(nullptr, *ObjectPath);
295   Если (IsValid(Object))
297     Вызывает UniqueObjects.Add(Object)
300 Перебор — for (const auto& [ObjectPath, ObjectPublicPropertyValues] : LevelProperties.ObjectsPublicPropertyValues)
302   Объявляет — const UObject* Object = FindObject<UObject>(nullptr, *ObjectPath);
303   Если (IsValid(Object))
305     Вызывает UniqueObjects.Add(Object)
308 Перебор — for (const UObject* Object : UniqueObjects)
310   Вызывает PersistenceModule->PrePersistObject(Object)
314 Объявляет — auto SavePrivateProperties = [this, &LevelProperties]() { TRACE_CPUPROFILER_EVENT_SCOPE(SaveLevelPersistentPropertyValues: SavePrivateProperties); int32 SavedCount = 0; for (auto& [ObjectPath, ObjectPrivatePropertyValues] : LevelProperties.ObjectsPrivatePropertyValues) { if (const UObject* Object = FindObject<UObject>(nullptr, *ObjectPath); IsValid(Object)) { ObjectPrivatePropertyValues.PayloadData.Reset(); ObjectPrivatePropertyValues.PersistentProperties.Reset(); if (DiffWithSnapshot(Object, ObjectPrivatePropertyValues.Snapshot, ObjectPrivatePropertyValues.PersistentProperties)) { FPersistentPropertiesWriter WriterAr(bUseTaggedPropertySerialization, ObjectPrivatePropertyValues.PayloadData); FPersistentPropertiesArchive Ar(WriterAr, ObjectPrivatePropertyValues.PersistentProperties); Object->SerializeScriptProperties(Ar); SavedCount += (ObjectPrivatePropertyValues.PersistentProperties.Num() > 0) ? 1 : 0; } } } return SavedCount; };
336 Объявляет — auto SavePublicProperties = [this, &LevelProperties]() { TRACE_CPUPROFILER_EVENT_SCOPE(SaveLevelPersistentPropertyValues: SavePublicProperties); int32 SavedCount = 0; for (auto& [ObjectPath, ObjectPublicPropertyValues] : LevelProperties.ObjectsPublicPropertyValues) { if (const UObject* Object = FindObject<UObject>(nullptr, *ObjectPath); IsValid(Object)) { if (ensure(ObjectPublicPropertyValues.PropertyBag.IsValid())) { ObjectPublicPropertyValues.PersistentProperties.Reset(); for (const FProperty* BagProperty : ObjectPublicPropertyValues.PropertiesToPersist) { if (FProperty* ObjectProperty = Object->GetClass()->FindPropertyByName(BagProperty->GetFName())) { if (ObjectPublicPropertyValues.PropertyBag.CopyPropertyValueFromObject(Object, ObjectProperty)) { ObjectPublicPropertyValues.PersistentProperties.Add(BagProperty); ++SavedCount; } } } } } } return SavedCount; };
364 Объявляет — auto SaveRuntimeSpawnedActors = [this, &InLevel, &LevelProperties]() { TRACE_CPUPROFILER_EVENT_SCOPE(SaveLevelPersistentPropertyValues: SaveRuntimeSpawnedActors); // Forget any cached respawn records LevelProperties.RuntimeSpawnedActors.Reset(); // Abort early if no runtime respawnable classes are configured const ULevelStreamingPersistenceSettings* Settings = GetDefault<ULevelStreamingPersistenceSettings>(); if (!Settings->ShouldRuntimeRespawnAnyActor()) { return 0; } // Iterate actors in the level to detect runtime respawnable actors int32 SavedCount = 0; for (AActor* Actor : InLevel->Actors) { // Skip invalid actors if (!IsValid(Actor)) { continue; } // Map actors aren't treated as respawnable: they will simply be reloaded with the level.
			// The only exception is if the actor is "ejected": the actor lives but game code has explicitly marked it for removal on reload.
			// Then, the actor is considered for runtime respawning. This allows a map placed actor to cross world partition boundaries.
			if (Actor->IsNetStartupActor() && !LevelProperties.RemovedMapActors.Contains(Actor->GetFName()))
			{
				continue;
			}

			// Skip actor classes that aren't marked as runtime respawnable if (!Settings->ShouldPersistRuntimeActorClass(Actor->GetClass())) { continue; } if (!PersistenceModule->ShouldPersistRuntimeActor(Actor)) { continue; } // Create a respawn record for this actor FRuntimeSpawnedActorRecord& Record = LevelProperties.RuntimeSpawnedActors.AddDefaulted_GetRef(); BuildRuntimeSpawnedActorRecord(Actor, Record); ++SavedCount; } return SavedCount; };
414 Объявляет — const int32 SavedCount = SavePrivateProperties() + SavePublicProperties() + SaveRuntimeSpawnedActors();
415 Возвращает SavedCount > 0
```

<a id="sym-663098"></a>

## ULevelStreamingPersistenceManager::SaveLevelPersistentPropertyValues::__anon690486d20102

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 315 · function

```
ULevelStreamingPersistenceManager::SaveLevelPersistentPropertyValues::__anon690486d20102()
```

Лямбда AST с фрагментами · строки 315–334

```
314 Захват лямбды — [this, &LevelProperties]
316 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SaveLevelPersistentPropertyValues: SavePrivateProperties)
317 Объявляет — int32 SavedCount = 0;
318 Перебор — for (auto& [ObjectPath, ObjectPrivatePropertyValues] : LevelProperties.ObjectsPrivatePropertyValues)
320   Если (const UObject* Object = FindObject<UObject>(nullptr, *ObjectPath); IsValid(Object))
322     Вызывает ObjectPrivatePropertyValues.PayloadData.Reset()
323     Вызывает ObjectPrivatePropertyValues.PersistentProperties.Reset()
324     Если (DiffWithSnapshot(Object, ObjectPrivatePropertyValues.Snapshot, ObjectPrivatePropertyValues.PersistentProperties))
326       Объявляет — FPersistentPropertiesWriter WriterAr(bUseTaggedPropertySerialization, ObjectPrivatePropertyValues.PayloadData);
327       Объявляет — FPersistentPropertiesArchive Ar(WriterAr, ObjectPrivatePropertyValues.PersistentProperties);
328       Вызывает Object->SerializeScriptProperties(Ar)
329       Обновляет SavedCount операцией += с (ObjectPrivatePropertyValues.PersistentProperties.Num() > 0) ? 1 : 0
333 Возвращает SavedCount
```

<a id="sym-663099"></a>

## ULevelStreamingPersistenceManager::SaveLevelPersistentPropertyValues::__anon690486d20202

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 337 · function

```
ULevelStreamingPersistenceManager::SaveLevelPersistentPropertyValues::__anon690486d20202()
```

Лямбда AST с фрагментами · строки 337–362

```
336 Захват лямбды — [this, &LevelProperties]
338 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SaveLevelPersistentPropertyValues: SavePublicProperties)
339 Объявляет — int32 SavedCount = 0;
340 Перебор — for (auto& [ObjectPath, ObjectPublicPropertyValues] : LevelProperties.ObjectsPublicPropertyValues)
342   Если (const UObject* Object = FindObject<UObject>(nullptr, *ObjectPath); IsValid(Object))
344     Если (ensure(ObjectPublicPropertyValues.PropertyBag.IsValid()))
346       Вызывает ObjectPublicPropertyValues.PersistentProperties.Reset()
347       Перебор — for (const FProperty* BagProperty : ObjectPublicPropertyValues.PropertiesToPersist)
349         Если (FProperty* ObjectProperty = Object->GetClass()->FindPropertyByName(BagProperty->GetFName()))
351           Если (ObjectPublicPropertyValues.PropertyBag.CopyPropertyValueFromObject(Object, ObjectProperty))
353             Вызывает ObjectPublicPropertyValues.PersistentProperties.Add(BagProperty)
354             Операция — ++SavedCount
361 Возвращает SavedCount
```

<a id="sym-663100"></a>

## ULevelStreamingPersistenceManager::SaveLevelPersistentPropertyValues::__anon690486d20302

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 365 · function

```
ULevelStreamingPersistenceManager::SaveLevelPersistentPropertyValues::__anon690486d20302()
```

Лямбда AST с фрагментами · строки 365–412

```
364 Захват лямбды — [this, &InLevel, &LevelProperties]
366 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SaveLevelPersistentPropertyValues: SaveRuntimeSpawnedActors)
368 Вызывает LevelProperties.RuntimeSpawnedActors.Reset()
371 Объявляет — const ULevelStreamingPersistenceSettings* Settings = GetDefault<ULevelStreamingPersistenceSettings>();
372 Если (!Settings->ShouldRuntimeRespawnAnyActor())
374   Возвращает 0
378 Объявляет — int32 SavedCount = 0;
379 Перебор — for (AActor* Actor : InLevel->Actors)
382   Если (!IsValid(Actor))
384     Переходит к следующей итерации — continue;
390   Если (Actor->IsNetStartupActor() && !LevelProperties.RemovedMapActors.Contains(Actor->GetFName()))
392     Переходит к следующей итерации — continue;
396   Если (!Settings->ShouldPersistRuntimeActorClass(Actor->GetClass()))
398     Переходит к следующей итерации — continue;
401   Если (!PersistenceModule->ShouldPersistRuntimeActor(Actor))
403     Переходит к следующей итерации — continue;
407   Объявляет — FRuntimeSpawnedActorRecord& Record = LevelProperties.RuntimeSpawnedActors.AddDefaulted_GetRef();
408   Вызывает BuildRuntimeSpawnedActorRecord(Actor, Record)
409   Операция — ++SavedCount
411 Возвращает SavedCount
```

<a id="sym-663101"></a>

## ULevelStreamingPersistenceManager::UpdateVisibleLevelsPersistentPropertyValues

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 418 · function

```
void ULevelStreamingPersistenceManager::UpdateVisibleLevelsPersistentPropertyValues()
```

AST · строки 418–451

```
420 Если (IsEnabled())
423   Объявляет — UWorld* World = GetWorld();
424   Объявляет — const bool bIncludePersistentLevel = GetDefault<ULevelStreamingPersistenceSettings>()->ShouldIncludePersistentLevel();
425   Перебор — for (ULevel* Level : World->GetLevels())
428     Если (Level->IsPersistentLevel() && !bIncludePersistentLevel)
430       Переходит к следующей итерации — continue;
435     Если (Level->bIsVisible)
439       Объявляет — const FString LevelPathName = Level->GetPathName();
440       Если (LevelsPropertyValues.Contains(LevelPathName))
442         Вызывает SaveLevelPersistentPropertyValues(Level)
447 Иначе
449   Вызывает UE_LOGF(LogLevelStreamingPersistence, Warning, "Call to UpdateVisibleLevelsPersistentPropertyValues ignored because persistence is disabled by cvar")
```

<a id="sym-663102"></a>

## ULevelStreamingPersistenceManager::RestoreVisibleLevelsPersistentPropertyValues

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 453 · function

```
void ULevelStreamingPersistenceManager::RestoreVisibleLevelsPersistentPropertyValues()
```

AST · строки 453–473

```
460 Если (IsEnabled())
462   Перебор — for (const TPair<FString, FLevelStreamingPersistentPropertyValues>& LevelPair : LevelsPropertyValues)
464     Если (ULevel* Level = FindObject<ULevel>(nullptr, *LevelPair.Key))
466       Если (IsValid(Level) && Level->bIsVisible)
468         Вызывает RestoreLevelPersistentPropertyValues(Level)
```

<a id="sym-663103"></a>

## ULevelStreamingPersistenceManager::OnWorldActorsInitialized

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 475 · function

```
void ULevelStreamingPersistenceManager::OnWorldActorsInitialized(const FActorsInitializedParams & Params)
```

AST · строки 475–492

```
477 Если (!IsEnabled())
479   Завершает вызов без значения
483 Вызывает ensure(GetDefault<ULevelStreamingPersistenceSettings>()->ShouldIncludePersistentLevel())
487 Объявляет — UWorld* World = GetWorld();
488 Если (IsValid(World) && IsValid(World->PersistentLevel))
490   Вызывает RestoreLevelPersistentPropertyValues(World->PersistentLevel)
```

<a id="sym-663104"></a>

## ULevelStreamingPersistenceManager::OnActorDestroyed

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 494 · function

```
void ULevelStreamingPersistenceManager::OnActorDestroyed(AActor * DestroyedActor)
```

AST · строки 494–522

```
497 Если (DestroyedActor && DestroyedActor->IsNetStartupActor() && IsEnabled())
500   Объявляет — ULevel* FromLevel = DestroyedActor->GetLevel();
501   Если (!FromLevel || !FromLevel->bIsVisible)
503     Завершает вызов без значения
508   Объявляет — const FName ActorName = DestroyedActor->GetFName();
509   Объявляет — const FString LevelPathName = FromLevel->GetPathName();
510   Объявляет — FLevelStreamingPersistentPropertyValues* LevelProperties = LevelsPropertyValues.Find(LevelPathName);
511   Если (LevelProperties && !LevelProperties->RemovedMapActors.Contains(ActorName))
514     Объявляет — const ULevelStreamingPersistenceSettings* Settings = GetDefault<ULevelStreamingPersistenceSettings>();
515     Если (Settings && Settings->ShouldPersistActorDestruction(DestroyedActor))
517       Вызывает LevelProperties->RemovedMapActors.Add(ActorName)
518       Вызывает UE_LOGF(LogLevelStreamingPersistence, Verbose, "Marking destroyed actor for removal on reload: %ls", *DestroyedActor->GetName())
```

<a id="sym-663105"></a>

## ULevelStreamingPersistenceManager::ReapplyRemovedActors

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 524 · function

```
int32 ULevelStreamingPersistenceManager::ReapplyRemovedActors(FLevelStreamingPersistentPropertyValues * LevelProperties,ULevel * Level,const bool bMarkAsGarbage)
```

AST · строки 524–555

```
526 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULevelStreamingPersistenceManager::ReapplyRemovedActors)
528 Объявляет — int32 Count = 0;
529 Объявляет — const ULevelStreamingPersistenceSettings* Settings = GetDefault<ULevelStreamingPersistenceSettings>();
535 Объявляет — TSet<FName> RemovedMapActorsCopy(LevelProperties->RemovedMapActors);
536 Перебор — for (const FName& ActorName : RemovedMapActorsCopy)
538   Объявляет — AActor* Actor = Cast<AActor>(StaticFindObjectFast(AActor::StaticClass(), Level, ActorName));
539   Если (IsValid(Actor) && Settings->ShouldPersistActorDestruction(Actor))
541     Если (bMarkAsGarbage)
543       Вызывает UE_LOGF(LogLevelStreamingPersistence, Verbose, "Marking actor as garbage from previous session: %ls", *Actor->GetName())
544       Вызывает Actor->MarkAsGarbage()
546     Иначе
548       Вызывает UE_LOGF(LogLevelStreamingPersistence, Verbose, "Re-destroying actor from previous session: %ls", *Actor->GetName())
549       Вызывает Actor->Destroy()
551     Операция — ++Count
554 Возвращает Count
```

<a id="sym-663106"></a>

## ULevelStreamingPersistenceManager::OnLevelAddedToWorld

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 557 · function

```
void ULevelStreamingPersistenceManager::OnLevelAddedToWorld(ULevel * Level,UWorld * World)
```

AST · строки 557–588

```
559 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULevelStreamingPersistenceManager::OnLevelAddedToWorld)
561 Если (!IsValid(Level) || World != GetWorld() || !IsEnabled())
563   Завершает вызов без значения
566 Объявляет — const FString LevelPathName = Level->GetPathName();
567 Объявляет — FLevelStreamingPersistentPropertyValues* LevelProperties = LevelsPropertyValues.Find(LevelPathName);
568 Если (LevelProperties && LevelsPendingFinishRestore.Remove(LevelPathName))
571   Вызывает ReapplyRemovedActors(LevelProperties, Level, /*bMarkAsGarbage=*/false)
575   Если (LevelProperties->LastKnownLevel != Level)
577     Вызывает RestoreRuntimeSpawnedActors(LevelProperties, Level)
581   Вызывает PersistenceModule->PostRestoreLevel.ExecuteIfBound(Level)
586   Записывает в LevelProperties->LastKnownLevel значение Level
```

<a id="sym-663107"></a>

## ULevelStreamingPersistenceManager::OnLevelBeginMakingVisible

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 590 · function

```
void ULevelStreamingPersistenceManager::OnLevelBeginMakingVisible(UWorld * World,const ULevelStreaming * InStreamingLevel,ULevel * InLoadedLevel)
```

AST · строки 590–596

```
592 Если (IsValid(InLoadedLevel) && (World == GetWorld()) && IsEnabled())
594   Вызывает RestoreLevelPersistentPropertyValues(InLoadedLevel)
```

<a id="sym-663108"></a>

## ULevelStreamingPersistenceManager::RestoreLevelPersistentPropertyValues

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 598 · function

```
bool ULevelStreamingPersistenceManager::RestoreLevelPersistentPropertyValues(ULevel * InLevel)
```

AST · строки 598–830

```
600 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULevelStreamingPersistenceManager::RestoreLevelPersistentPropertyValues)
602 Вызывает check(IsValid(InLevel) && IsEnabled())
604 Объявляет — auto CreatePrivatePropertiesSnapshot = [this](UObject* Object, FLevelStreamingPersistentPropertyValues& LevelProperties) { int CreatedCount = 0; const UClass* ObjectClass = Object->GetClass(); if (PersistentPropertiesInfo->HasProperties(ULevelStreamingPersistentPropertiesInfo::PropertyType_Private, ObjectClass)) { const FString ObjectPathName = Object->GetPathName(); FLevelStreamingPersistentObjectPrivateProperties* ObjectPrivatePropertyValues = LevelProperties.ObjectsPrivatePropertyValues.Find(ObjectPathName); if (!ObjectPrivatePropertyValues || !ObjectPrivatePropertyValues->Snapshot.IsValid()) { if (!ObjectPrivatePropertyValues) { ObjectPrivatePropertyValues = &LevelProperties.ObjectsPrivatePropertyValues.Add(ObjectPathName); ObjectPrivatePropertyValues->SourceClassPathName = ObjectClass->GetPathName(); } } if (!ObjectPrivatePropertyValues->Snapshot.IsValid() && BuildSnapshot(Object, ObjectPrivatePropertyValues->Snapshot)) { ++CreatedCount; } // Clean-up private entries if (!ObjectPrivatePropertyValues->Snapshot.IsValid()) { LevelProperties.ObjectsPrivatePropertyValues.Remove(ObjectPathName); } } return CreatedCount; };
635 Объявляет — auto CreatePublicPropertiesEntry = [this](const UObject* Object, FLevelStreamingPersistentPropertyValues& LevelProperties) { int32 CreatedCount = 0; check(IsValid(Object)); const UClass* ObjectClass = Object->GetClass(); if (PersistentPropertiesInfo->HasProperties(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ObjectClass)) { const FString ObjectPathName = Object->GetPathName(); FLevelStreamingPersistentObjectPublicProperties* ObjectPublicPropertyValues = LevelProperties.ObjectsPublicPropertyValues.Find(ObjectPathName); // Build PropertiesToPersist if necessary TArray<FProperty*, TInlineAllocator<32>> SerializedObjectProperties; if (!ObjectPublicPropertyValues || ObjectPublicPropertyValues->PropertiesToPersist.IsEmpty()) { PersistentPropertiesInfo->ForEachProperty(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ObjectClass, [this, Object, &SerializedObjectProperties](FProperty* ObjectProperty) { if (PersistenceModule->ShouldPersistProperty(Object, ObjectProperty) && PersistentPropertiesInfo->SatisfiesFilters(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ObjectProperty, Object)) { SerializedObjectProperties.Add(ObjectProperty); } }); if (!SerializedObjectProperties.IsEmpty()) { check(!ObjectPublicPropertyValues || ObjectPublicPropertyValues->PropertyBag.IsValid()); if (!ObjectPublicPropertyValues) { // Create entry if necessary and initialize PropertyBag ObjectPublicPropertyValues = &LevelProperties.ObjectsPublicPropertyValues.Add(ObjectPathName); ObjectPublicPropertyValues->SourceClassPathName = ObjectClass->GetPathName(); ObjectPublicPropertyValues->PropertyBag.Initialize([this, ObjectClass]() { return PersistentPropertiesInfo->GetPropertyBagFromClass(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ObjectClass); }); } if (ObjectPublicPropertyValues->PropertyBag.IsValid()) { check(ObjectPublicPropertyValues->PropertiesToPersist.IsEmpty()); for (FProperty* ObjectProperty : SerializedObjectProperties) { if (const FProperty* BagProperty = ObjectPublicPropertyValues->PropertyBag.GetCompatibleProperty(ObjectProperty)) { ObjectPublicPropertyValues->PropertiesToPersist.Add(BagProperty); ++CreatedCount; } } } } } // Clean-up public entries if (ObjectPublicPropertyValues && (!ObjectPublicPropertyValues->PropertyBag.IsValid() || ObjectPublicPropertyValues->PropertiesToPersist.IsEmpty())) { LevelProperties.ObjectsPublicPropertyValues.Remove(ObjectPathName); } } return CreatedCount; };
693 Объявляет — int32 CreatedCount = 0;
694 Объявляет — const FString LevelPathName = InLevel->GetPathName();
695 Объявляет — FLevelStreamingPersistentPropertyValues* LevelProperties = LevelsPropertyValues.Find(LevelPathName);
696 Объявляет — const bool bIsNewLevelEntry = (LevelProperties == nullptr);
701 Если (bIsNewLevelEntry || !LevelProperties->bIsMakingVisibleCacheValid)
703   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULevelStreamingPersistenceManager::CreateLevelPropertiesEntries)
705   Объявляет — FLevelStreamingPersistentPropertyValues& NewLevelProperties = LevelsPropertyValues.FindOrAdd(LevelPathName);
706   Записывает в LevelProperties значение &NewLevelProperties
708   Объявляет — TSet<FString> ValidObjects;
709   Вызывает ForEachObjectWithOuter(InLevel, [this, bIsNewLevelEntry, &NewLevelProperties, &ValidObjects, &CreatedCount, &CreatePrivatePropertiesSnapshot, &CreatePublicPropertiesEntry](UObject* Object) { int32 EntryCreatedCount = CreatePrivatePropertiesSnapshot(Object, NewLevelProperties); EntryCreatedCount += CreatePublicPropertiesEntry(Object, NewLevelProperties); if (!bIsNewLevelEntry && (EntryCreatedCount > 0)) { ValidObjects.Add(Object->GetPathName()); } CreatedCount += EntryCreatedCount; }, EGetObjectsFlags::IncludeNestedObjects, RF_NoFlags, EInternalObjectFlags::Garbage)
721   Если (ValidObjects.Num() > 0)
723     Цикл — for (auto It = LevelProperties->ObjectsPrivatePropertyValues.CreateIterator(); It; ++It)
725       Если (!ValidObjects.Contains(It.Key()))
727         Вызывает It.RemoveCurrent()
730     Цикл — for (auto It = LevelProperties->ObjectsPublicPropertyValues.CreateIterator(); It; ++It)
732       Если (!ValidObjects.Contains(It.Key()))
734         Вызывает It.RemoveCurrent()
740   Записывает в LevelProperties->bIsMakingVisibleCacheValid значение true
743 Объявляет — int32 RestoredCount = 0;
744 Объявляет — int32 DestroyedCount = 0;
745 Объявляет — int32 SpawnedCount = 0;
746 Если (!bIsNewLevelEntry)
749   Объявляет — TMap<UObject*, TArray<const FProperty*>> RestoredPropertiesMap;
750   Перебор — for (const auto& [ObjectPath, ObjectPrivatePropertyValues] : LevelProperties->ObjectsPrivatePropertyValues)
756     Объявляет — UObject* Object = FindObject<UObject>(nullptr, *ObjectPath);
757     Если (IsValid(Object))
759       Объявляет — TArray<const FProperty*>& RestoredProperties = RestoredPropertiesMap.FindOrAdd(Object);
760       Обновляет RestoredCount операцией += с RestorePrivateProperties(Object, ObjectPrivatePropertyValues, RestoredProperties)
763   Перебор — for (const auto& [ObjectPath, ObjectPublicPropertyValues] : LevelProperties->ObjectsPublicPropertyValues)
765     Объявляет — UObject* Object = FindObject<UObject>(nullptr, *ObjectPath);
766     Если (IsValid(Object))
768       Объявляет — TArray<const FProperty*>& RestoredProperties = RestoredPropertiesMap.FindOrAdd(Object);
769       Обновляет RestoredCount операцией += с RestorePublicProperties(Object, ObjectPublicPropertyValues, RestoredProperties)
774   Перебор — for (const auto& [Object, RestoredProperties] : RestoredPropertiesMap)
776     Вызывает PersistenceModule->PostRestoreObject(Object, RestoredProperties)
782   Если (!InLevel->bIsVisible)
787     Объявляет — const ULevelStreamingPersistenceSettings* Settings = GetDefault<ULevelStreamingPersistenceSettings>();
788     Если (!LevelProperties->RemovedMapActors.IsEmpty() && Settings->CanRemoveActorsBeforeBeginPlay() && GetWorld()->IsNetMode(NM_Standalone))
790       Вызывает ReapplyRemovedActors(LevelProperties, InLevel, /*bMarkAsGarbage=*/true)
793   Иначе
798     Обновляет DestroyedCount операцией += с ReapplyRemovedActors(LevelProperties, InLevel, /*bMarkAsGarbage=*/false)
804     Обновляет SpawnedCount операцией += с RestoreRuntimeSpawnedActors(LevelProperties, InLevel)
809 Если (!InLevel->bIsVisible)
813   Вызывает LevelsPendingFinishRestore.Add(InLevel->GetPathName())
815 Иначе
821   Вызывает PersistenceModule->PostRestoreLevel.ExecuteIfBound(InLevel)
826   Записывает в LevelProperties->LastKnownLevel значение InLevel
829 Возвращает ((RestoredCount + CreatedCount + DestroyedCount + SpawnedCount) > 0)
```

<a id="sym-663109"></a>

## ULevelStreamingPersistenceManager::RestoreLevelPersistentPropertyValues::__anon690486d20402

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 605 · function

```
ULevelStreamingPersistenceManager::RestoreLevelPersistentPropertyValues::__anon690486d20402(UObject* Object, FLevelStreamingPersistentPropertyValues& LevelProperties)
```

Лямбда AST · строки 605–633

```
604 Захват лямбды — [this]
606 Объявляет — int CreatedCount = 0;
607 Объявляет — const UClass* ObjectClass = Object->GetClass();
608 Если (PersistentPropertiesInfo->HasProperties(ULevelStreamingPersistentPropertiesInfo::PropertyType_Private, ObjectClass))
610   Объявляет — const FString ObjectPathName = Object->GetPathName();
611   Объявляет — FLevelStreamingPersistentObjectPrivateProperties* ObjectPrivatePropertyValues = LevelProperties.ObjectsPrivatePropertyValues.Find(ObjectPathName);
612   Если (!ObjectPrivatePropertyValues || !ObjectPrivatePropertyValues->Snapshot.IsValid())
614     Если (!ObjectPrivatePropertyValues)
616       Записывает в ObjectPrivatePropertyValues значение &LevelProperties.ObjectsPrivatePropertyValues.Add(ObjectPathName)
617       Записывает в ObjectPrivatePropertyValues->SourceClassPathName значение ObjectClass->GetPathName()
621   Если (!ObjectPrivatePropertyValues->Snapshot.IsValid() && BuildSnapshot(Object, ObjectPrivatePropertyValues->Snapshot))
623     Операция — ++CreatedCount
627   Если (!ObjectPrivatePropertyValues->Snapshot.IsValid())
629     Вызывает LevelProperties.ObjectsPrivatePropertyValues.Remove(ObjectPathName)
632 Возвращает CreatedCount
```

<a id="sym-663110"></a>

## ULevelStreamingPersistenceManager::RestoreLevelPersistentPropertyValues::__anon690486d20502

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 636 · function

```
ULevelStreamingPersistenceManager::RestoreLevelPersistentPropertyValues::__anon690486d20502(const UObject* Object, FLevelStreamingPersistentPropertyValues& LevelProperties)
```

Лямбда AST · строки 636–691

```
635 Захват лямбды — [this]
637 Объявляет — int32 CreatedCount = 0;
638 Вызывает check(IsValid(Object))
639 Объявляет — const UClass* ObjectClass = Object->GetClass();
641 Если (PersistentPropertiesInfo->HasProperties(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ObjectClass))
643   Объявляет — const FString ObjectPathName = Object->GetPathName();
644   Объявляет — FLevelStreamingPersistentObjectPublicProperties* ObjectPublicPropertyValues = LevelProperties.ObjectsPublicPropertyValues.Find(ObjectPathName);
647   Объявляет — TArray<FProperty*, TInlineAllocator<32>> SerializedObjectProperties;
648   Если (!ObjectPublicPropertyValues || ObjectPublicPropertyValues->PropertiesToPersist.IsEmpty())
650     Вызывает PersistentPropertiesInfo->ForEachProperty(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ObjectClass, [this, Object, &SerializedObjectProperties](FProperty* ObjectProperty) { if (PersistenceModule->ShouldPersistProperty(Object, ObjectProperty) && PersistentPropertiesInfo->SatisfiesFilters(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ObjectProperty, Object)) { SerializedObjectProperties.Add(ObjectProperty); } })
659     Если (!SerializedObjectProperties.IsEmpty())
661       Вызывает check(!ObjectPublicPropertyValues || ObjectPublicPropertyValues->PropertyBag.IsValid())
662       Если (!ObjectPublicPropertyValues)
665         Записывает в ObjectPublicPropertyValues значение &LevelProperties.ObjectsPublicPropertyValues.Add(ObjectPathName)
666         Записывает в ObjectPublicPropertyValues->SourceClassPathName значение ObjectClass->GetPathName()
667         Вызывает ObjectPublicPropertyValues->PropertyBag.Initialize([this, ObjectClass]() { return PersistentPropertiesInfo->GetPropertyBagFromClass(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ObjectClass); })
669       Если (ObjectPublicPropertyValues->PropertyBag.IsValid())
671         Вызывает check(ObjectPublicPropertyValues->PropertiesToPersist.IsEmpty())
672         Перебор — for (FProperty* ObjectProperty : SerializedObjectProperties)
674           Если (const FProperty* BagProperty = ObjectPublicPropertyValues->PropertyBag.GetCompatibleProperty(ObjectProperty))
676             Вызывает ObjectPublicPropertyValues->PropertiesToPersist.Add(BagProperty)
677             Операция — ++CreatedCount
685   Если (ObjectPublicPropertyValues && (!ObjectPublicPropertyValues->PropertyBag.IsValid() || ObjectPublicPropertyValues->PropertiesToPersist.IsEmpty()))
687     Вызывает LevelProperties.ObjectsPublicPropertyValues.Remove(ObjectPathName)
690 Возвращает CreatedCount
```

<a id="sym-663111"></a>

## ULevelStreamingPersistenceManager::RestoreLevelPersistentPropertyValues::__anon690486d20502::__anon690486d20602

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 651 · function

```
ULevelStreamingPersistenceManager::RestoreLevelPersistentPropertyValues::__anon690486d20502::__anon690486d20602(FProperty* ObjectProperty)
```

Лямбда AST · строки 651–657

```
650 Захват лямбды — [this, Object, &SerializedObjectProperties]
652 Если (PersistenceModule->ShouldPersistProperty(Object, ObjectProperty) && PersistentPropertiesInfo->SatisfiesFilters(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ObjectProperty, Object))
655   Вызывает SerializedObjectProperties.Add(ObjectProperty)
```

<a id="sym-663112"></a>

## ULevelStreamingPersistenceManager::RestoreLevelPersistentPropertyValues::__anon690486d20502::__anon690486d20702

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 667 · function

```
ULevelStreamingPersistenceManager::RestoreLevelPersistentPropertyValues::__anon690486d20502::__anon690486d20702()
```

Лямбда AST · строки 667–667

```
667 Захват лямбды — [this, ObjectClass]
667 Возвращает PersistentPropertiesInfo->GetPropertyBagFromClass(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ObjectClass)
```

<a id="sym-663113"></a>

## ULevelStreamingPersistenceManager::RestoreLevelPersistentPropertyValues::__anon690486d20802

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 710 · function

```
ULevelStreamingPersistenceManager::RestoreLevelPersistentPropertyValues::__anon690486d20802(UObject* Object)
```

Лямбда AST · строки 710–718

```
709 Захват лямбды — [this, bIsNewLevelEntry, &NewLevelProperties, &ValidObjects, &CreatedCount, &CreatePrivatePropertiesSnapshot, &CreatePublicPropertiesEntry]
711 Объявляет — int32 EntryCreatedCount = CreatePrivatePropertiesSnapshot(Object, NewLevelProperties);
712 Обновляет EntryCreatedCount операцией += с CreatePublicPropertiesEntry(Object, NewLevelProperties)
713 Если (!bIsNewLevelEntry && (EntryCreatedCount > 0))
715   Вызывает ValidObjects.Add(Object->GetPathName())
717 Обновляет CreatedCount операцией += с EntryCreatedCount
```

<a id="sym-663114"></a>

## ULevelStreamingPersistenceManager::RestorePrivateProperties

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 832 · function

```
int32 ULevelStreamingPersistenceManager::RestorePrivateProperties(UObject * Object,const FLevelStreamingPersistentObjectPrivateProperties & PersistentObjectProperties,TArray<const FProperty * > & OutRestored) const
```

AST · строки 832–863

```
834 Объявляет — int32 RestoredCount = 0;
835 Вызывает check(IsValid(Object))
838 Если (!PersistentObjectProperties.PayloadData.IsEmpty())
840   Объявляет — TArray<const FProperty*> FilteredProperties;
841   Вызывает PersistentObjectProperties.ForEachPersistentProperty([this, Object, &FilteredProperties](const FProperty* ObjectProperty) { if (PersistentPropertiesInfo->SatisfiesFilters(ULevelStreamingPersistentPropertiesInfo::PropertyType_Private, ObjectProperty, Object)) { FilteredProperties.Add(ObjectProperty); } })
849   Если (!FilteredProperties.IsEmpty())
851     Объявляет — FPersistentPropertiesReader ReaderAr(bUseTaggedPropertySerialization, PersistentObjectProperties.PayloadData);
852     Объявляет — FPersistentPropertiesArchive Ar(ReaderAr, FilteredProperties);
853     Вызывает Object->SerializeScriptProperties(Ar)
854     Перебор — for (const FProperty* ObjectProperty : FilteredProperties)
856       Вызывает PersistenceModule->PostRestorePersistedProperty(Object, ObjectProperty)
858     Вызывает OutRestored.Append(FilteredProperties)
859     Операция — ++RestoredCount
862 Возвращает RestoredCount
```

<a id="sym-663115"></a>

## ULevelStreamingPersistenceManager::RestorePrivateProperties::__anon690486d20902

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 842 · function

```
ULevelStreamingPersistenceManager::RestorePrivateProperties::__anon690486d20902(const FProperty* ObjectProperty)
```

Лямбда AST · строки 842–847

```
841 Захват лямбды — [this, Object, &FilteredProperties]
843 Если (PersistentPropertiesInfo->SatisfiesFilters(ULevelStreamingPersistentPropertiesInfo::PropertyType_Private, ObjectProperty, Object))
845   Вызывает FilteredProperties.Add(ObjectProperty)
```

<a id="sym-663116"></a>

## ULevelStreamingPersistenceManager::RestorePublicProperties

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 865 · function

```
int32 ULevelStreamingPersistenceManager::RestorePublicProperties(UObject * Object,const FLevelStreamingPersistentObjectPublicProperties & ObjectsPublicPropertyValues,TArray<const FProperty * > & OutRestored) const
```

AST · строки 865–888

```
867 Объявляет — int32 RestoredCount = 0;
868 Вызывает check(IsValid(Object))
869 Объявляет — const UClass* ObjectClass = Object->GetClass();
871 Если (ObjectsPublicPropertyValues.PropertyBag.IsValid())
873   Вызывает ObjectsPublicPropertyValues.ForEachPersistentProperty([this, Object, ObjectClass, &ObjectsPublicPropertyValues, &RestoredCount, &OutRestored](const FProperty* BagProperty) { FProperty* ObjectProperty = ObjectClass->FindPropertyByName(BagProperty->GetFName()); if (!ObjectProperty || !PersistentPropertiesInfo->SatisfiesFilters(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ObjectProperty, Object)) { return; } if (CopyPropertyBagValueToObject(&ObjectsPublicPropertyValues.PropertyBag, Object, ObjectProperty)) { OutRestored.Add(ObjectProperty); ++RestoredCount; } })
887 Возвращает RestoredCount
```

<a id="sym-663117"></a>

## ULevelStreamingPersistenceManager::RestorePublicProperties::__anon690486d20a02

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 874 · function

```
ULevelStreamingPersistenceManager::RestorePublicProperties::__anon690486d20a02(const FProperty* BagProperty)
```

Лямбда AST · строки 874–885

```
873 Захват лямбды — [this, Object, ObjectClass, &ObjectsPublicPropertyValues, &RestoredCount, &OutRestored]
875 Объявляет — FProperty* ObjectProperty = ObjectClass->FindPropertyByName(BagProperty->GetFName());
876 Если (!ObjectProperty || !PersistentPropertiesInfo->SatisfiesFilters(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ObjectProperty, Object))
878   Завершает вызов без значения
880 Если (CopyPropertyBagValueToObject(&ObjectsPublicPropertyValues.PropertyBag, Object, ObjectProperty))
882   Вызывает OutRestored.Add(ObjectProperty)
883   Операция — ++RestoredCount
```

<a id="sym-663118"></a>

## ULevelStreamingPersistenceManager::BuildRuntimeSpawnedActorRecord

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 890 · function

```
void ULevelStreamingPersistenceManager::BuildRuntimeSpawnedActorRecord(AActor * InActor,FRuntimeSpawnedActorRecord & OutRecord) const
```

AST · строки 890–1012

```
892 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULevelStreamingPersistenceManager::BuildRuntimeSpawnedActorRecord)
894 Записывает в OutRecord.ClassPathName значение InActor->GetClass()->GetPathName()
897 Вызывает PersistenceModule->PrePersistObject(InActor)
901 Объявляет — const ULevelStreaming* OwningStreamingLevel = FLevelUtils::FindStreamingLevel(InActor->GetLevel());
902 Объявляет — const FTransform LevelTransform = OwningStreamingLevel ? OwningStreamingLevel->LevelTransform : FTransform::Identity;
903 Записывает в OutRecord.Transform значение InActor->GetActorTransform().GetRelativeTransform(LevelTransform)
906 Записывает в OutRecord.PrivateProperties.SourceClassPathName значение OutRecord.ClassPathName
908 Объявляет — FLevelStreamingPersistentObjectPropertyBag CDOSnapshot;
909 Если (BuildSnapshot(InActor->GetClass()->GetDefaultObject(), CDOSnapshot))
911   Если (DiffWithSnapshot(InActor, CDOSnapshot, OutRecord.PrivateProperties.PersistentProperties))
913     Объявляет — FPersistentPropertiesWriter WriterAr(bUseTaggedPropertySerialization, OutRecord.PrivateProperties.PayloadData);
914     Объявляет — FPersistentPropertiesArchive Ar(WriterAr, OutRecord.PrivateProperties.PersistentProperties);
915     Вызывает InActor->SerializeScriptProperties(Ar)
922 Объявляет — const UClass* ActorClass = InActor->GetClass();
923 Если (PersistentPropertiesInfo->HasProperties(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ActorClass))
925   Записывает в OutRecord.PublicProperties.SourceClassPathName значение OutRecord.ClassPathName
926   Вызывает OutRecord.PublicProperties.PropertyBag.Initialize([this, ActorClass]() { return PersistentPropertiesInfo->GetPropertyBagFromClass(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ActorClass); })
930   Вызывает PersistentPropertiesInfo->ForEachProperty(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ActorClass, [this, InActor, &OutRecord](FProperty* ObjectProperty) { if (PersistenceModule->ShouldPersistProperty(InActor, ObjectProperty) && PersistentPropertiesInfo->SatisfiesFilters(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ObjectProperty, InActor)) { if (const FProperty* BagProp = OutRecord.PublicProperties.PropertyBag.CopyPropertyValueFromObject(InActor, ObjectProperty)) { OutRecord.PublicProperties.PersistentProperties.Add(BagProp); } } })
946 Вызывает ForEachObjectWithOuter(InActor, [this, InActor, &OutRecord](UObject* Subobject) { // Check whether subobject class has potential properties to persist. This is dictated by configured properties, // but before applying custom game code conditions (custom ShouldPersistProperty) and outer class filters. const UClass* SubobjectClass = Subobject->GetClass(); const bool bHasPrivate = PersistentPropertiesInfo->HasProperties(ULevelStreamingPersistentPropertiesInfo::PropertyType_Private, SubobjectClass); const bool bHasPublic = PersistentPropertiesInfo->HasProperties(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, SubobjectClass); if (!bHasPrivate && !bHasPublic) { return; } // Fire pre-persist hook for the subobject to allow it to prepare/update properties to save PersistenceModule->PrePersistObject(Subobject); FRuntimeSpawnedActorSubobjectRecord SubobjectRecord; const FString SubobjectClassPathName = SubobjectClass->GetPathName(); SubobjectRecord.RelativePathName = Subobject->GetPathName(InActor); SubobjectRecord.PrivateProperties.SourceClassPathName = SubobjectClassPathName; SubobjectRecord.PublicProperties.SourceClassPathName = SubobjectClassPathName; // Private properties: diff against the subobject's archetype (the CDO's default subobject) if (bHasPrivate) { if (UObject* Archetype = Subobject->GetArchetype()) { FLevelStreamingPersistentObjectPropertyBag ArchetypeSnapshot; if (BuildSnapshot(Archetype, ArchetypeSnapshot)) { if (DiffWithSnapshot(Subobject, ArchetypeSnapshot, SubobjectRecord.PrivateProperties.PersistentProperties)) { FPersistentPropertiesWriter WriterAr(bUseTaggedPropertySerialization, SubobjectRecord.PrivateProperties.PayloadData); FPersistentPropertiesArchive Ar(WriterAr, SubobjectRecord.PrivateProperties.PersistentProperties); Subobject->SerializeScriptProperties(Ar); } } } } // Public properties: copy current values into a property bag if (bHasPublic) { SubobjectRecord.PublicProperties.PropertyBag.Initialize([this, SubobjectClass]() { return PersistentPropertiesInfo->GetPropertyBagFromClass(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, SubobjectClass); }); PersistentPropertiesInfo->ForEachProperty(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, SubobjectClass, [this, Subobject, &SubobjectRecord](FProperty* ObjectProperty) { if (PersistenceModule->ShouldPersistProperty(Subobject, ObjectProperty) && PersistentPropertiesInfo->SatisfiesFilters(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ObjectProperty, Subobject)) { if (const FProperty* BagProp = SubobjectRecord.PublicProperties.PropertyBag.CopyPropertyValueFromObject(Subobject, ObjectProperty)) { SubobjectRecord.PublicProperties.PersistentProperties.Add(BagProp); } } }); } // Add the record only if something was actually persisted if (!SubobjectRecord.PrivateProperties.PersistentProperties.IsEmpty() || !SubobjectRecord.PublicProperties.PersistentProperties.IsEmpty()) { OutRecord.Subobjects.Add(MoveTemp(SubobjectRecord)); } }, EGetObjectsFlags::None, RF_NoFlags, EInternalObjectFlags::Garbage)
```

<a id="sym-663119"></a>

## ULevelStreamingPersistenceManager::BuildRuntimeSpawnedActorRecord::__anon690486d20b02

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 927 · function

```
ULevelStreamingPersistenceManager::BuildRuntimeSpawnedActorRecord::__anon690486d20b02()
```

Лямбда AST · строки 927–929

```
926 Захват лямбды — [this, ActorClass]
928 Возвращает PersistentPropertiesInfo->GetPropertyBagFromClass(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ActorClass)
```

<a id="sym-663120"></a>

## ULevelStreamingPersistenceManager::BuildRuntimeSpawnedActorRecord::__anon690486d20c02

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 932 · function

```
ULevelStreamingPersistenceManager::BuildRuntimeSpawnedActorRecord::__anon690486d20c02(FProperty* ObjectProperty)
```

Лямбда AST · строки 932–941

```
931 Захват лямбды — [this, InActor, &OutRecord]
933 Если (PersistenceModule->ShouldPersistProperty(InActor, ObjectProperty) && PersistentPropertiesInfo->SatisfiesFilters(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ObjectProperty, InActor))
936   Если (const FProperty* BagProp = OutRecord.PublicProperties.PropertyBag.CopyPropertyValueFromObject(InActor, ObjectProperty))
938     Вызывает OutRecord.PublicProperties.PersistentProperties.Add(BagProp)
```

<a id="sym-663121"></a>

## ULevelStreamingPersistenceManager::BuildRuntimeSpawnedActorRecord::__anon690486d20d02

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 947 · function

```
ULevelStreamingPersistenceManager::BuildRuntimeSpawnedActorRecord::__anon690486d20d02(UObject* Subobject)
```

Лямбда AST · строки 947–1011

```
946 Захват лямбды — [this, InActor, &OutRecord]
950 Объявляет — const UClass* SubobjectClass = Subobject->GetClass();
951 Объявляет — const bool bHasPrivate = PersistentPropertiesInfo->HasProperties(ULevelStreamingPersistentPropertiesInfo::PropertyType_Private, SubobjectClass);
952 Объявляет — const bool bHasPublic = PersistentPropertiesInfo->HasProperties(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, SubobjectClass);
953 Если (!bHasPrivate && !bHasPublic)
955   Завершает вызов без значения
959 Вызывает PersistenceModule->PrePersistObject(Subobject)
961 Объявляет — FRuntimeSpawnedActorSubobjectRecord SubobjectRecord;
962 Объявляет — const FString SubobjectClassPathName = SubobjectClass->GetPathName();
963 Записывает в SubobjectRecord.RelativePathName значение Subobject->GetPathName(InActor)
964 Записывает в SubobjectRecord.PrivateProperties.SourceClassPathName значение SubobjectClassPathName
965 Записывает в SubobjectRecord.PublicProperties.SourceClassPathName значение SubobjectClassPathName
968 Если (bHasPrivate)
970   Если (UObject* Archetype = Subobject->GetArchetype())
972     Объявляет — FLevelStreamingPersistentObjectPropertyBag ArchetypeSnapshot;
973     Если (BuildSnapshot(Archetype, ArchetypeSnapshot))
975       Если (DiffWithSnapshot(Subobject, ArchetypeSnapshot, SubobjectRecord.PrivateProperties.PersistentProperties))
977         Объявляет — FPersistentPropertiesWriter WriterAr(bUseTaggedPropertySerialization, SubobjectRecord.PrivateProperties.PayloadData);
978         Объявляет — FPersistentPropertiesArchive Ar(WriterAr, SubobjectRecord.PrivateProperties.PersistentProperties);
979         Вызывает Subobject->SerializeScriptProperties(Ar)
986 Если (bHasPublic)
988   Вызывает SubobjectRecord.PublicProperties.PropertyBag.Initialize([this, SubobjectClass]() { return PersistentPropertiesInfo->GetPropertyBagFromClass(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, SubobjectClass); })
992   Вызывает PersistentPropertiesInfo->ForEachProperty(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, SubobjectClass, [this, Subobject, &SubobjectRecord](FProperty* ObjectProperty) { if (PersistenceModule->ShouldPersistProperty(Subobject, ObjectProperty) && PersistentPropertiesInfo->SatisfiesFilters(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ObjectProperty, Subobject)) { if (const FProperty* BagProp = SubobjectRecord.PublicProperties.PropertyBag.CopyPropertyValueFromObject(Subobject, ObjectProperty)) { SubobjectRecord.PublicProperties.PersistentProperties.Add(BagProp); } } })
1007 Если (!SubobjectRecord.PrivateProperties.PersistentProperties.IsEmpty() || !SubobjectRecord.PublicProperties.PersistentProperties.IsEmpty())
1009   Вызывает OutRecord.Subobjects.Add(MoveTemp(SubobjectRecord))
```

<a id="sym-663122"></a>

## ULevelStreamingPersistenceManager::BuildRuntimeSpawnedActorRecord::__anon690486d20d02::__anon690486d20e02

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 989 · function

```
ULevelStreamingPersistenceManager::BuildRuntimeSpawnedActorRecord::__anon690486d20d02::__anon690486d20e02()
```

Лямбда AST · строки 989–991

```
988 Захват лямбды — [this, SubobjectClass]
990 Возвращает PersistentPropertiesInfo->GetPropertyBagFromClass(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, SubobjectClass)
```

<a id="sym-663123"></a>

## ULevelStreamingPersistenceManager::BuildRuntimeSpawnedActorRecord::__anon690486d20d02::__anon690486d20f02

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 994 · function

```
ULevelStreamingPersistenceManager::BuildRuntimeSpawnedActorRecord::__anon690486d20d02::__anon690486d20f02(FProperty* ObjectProperty)
```

Лямбда AST · строки 994–1003

```
993 Захват лямбды — [this, Subobject, &SubobjectRecord]
995 Если (PersistenceModule->ShouldPersistProperty(Subobject, ObjectProperty) && PersistentPropertiesInfo->SatisfiesFilters(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ObjectProperty, Subobject))
998   Если (const FProperty* BagProp = SubobjectRecord.PublicProperties.PropertyBag.CopyPropertyValueFromObject(Subobject, ObjectProperty))
1000     Вызывает SubobjectRecord.PublicProperties.PersistentProperties.Add(BagProp)
```

<a id="sym-663124"></a>

## ULevelStreamingPersistenceManager::SpawnActorFromRecord

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1014 · function

```
AActor * ULevelStreamingPersistenceManager::SpawnActorFromRecord(const FRuntimeSpawnedActorRecord & InRecord,ULevel * InLevel) const
```

AST · строки 1014–1096

```
1017 Объявляет — FSoftClassPath ClassPath(InRecord.ClassPathName);
1018 Объявляет — UClass* Class = ClassPath.ResolveClass();
1019 Если (!Class)
1021   Вызывает UE_LOGF(LogLevelStreamingPersistence, Warning, "SpawnActorFromRecord: Class '%ls' failed: the class wasn't resolvable.", *InRecord.ClassPathName)
1022   Возвращает nullptr
1027 Объявляет — const ULevelStreaming* StreamingLevel = FLevelUtils::FindStreamingLevel(InLevel);
1028 Объявляет — const FTransform LevelTransform = StreamingLevel ? StreamingLevel->LevelTransform : FTransform::Identity;
1029 Объявляет — const FTransform WorldTransform = InRecord.Transform * LevelTransform;
1034 Объявляет — FActorSpawnParameters SpawnParams;
1035 Записывает в SpawnParams.OverrideLevel значение InLevel
1036 Записывает в SpawnParams.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
1037 Записывает в SpawnParams.bDeferConstruction значение true
1038 Объявляет — AActor* NewActor = GetWorld()->SpawnActor(Class, &WorldTransform, SpawnParams);
1039 Если (!IsValid(NewActor))
1041   Возвращает nullptr
1045 Объявляет — TArray<const FProperty*> RestoredProperties;
1046 Вызывает RestorePrivateProperties(NewActor, InRecord.PrivateProperties, RestoredProperties)
1047 Вызывает RestorePublicProperties(NewActor, InRecord.PublicProperties, RestoredProperties)
1052 Объявляет — auto RestoreSubobjectRecord = [this, NewActor](const FRuntimeSpawnedActorSubobjectRecord& SubobjectRecord) -> bool { UObject* Subobject = FindObject<UObject>(NewActor, *SubobjectRecord.RelativePathName); if (!IsValid(Subobject)) { return false; } TArray<const FProperty*> SubobjectRestoredProps; RestorePrivateProperties(Subobject, SubobjectRecord.PrivateProperties, SubobjectRestoredProps); RestorePublicProperties(Subobject, SubobjectRecord.PublicProperties, SubobjectRestoredProps); if (!SubobjectRestoredProps.IsEmpty()) { PersistenceModule->PostRestoreObject(Subobject, SubobjectRestoredProps); } return true; };
1071 Объявляет — TArray<int32> DeferredSubobjectIndices;
1072 Цикл — for (int32 i = 0; i < InRecord.Subobjects.Num(); ++i)
1074   Если (!RestoreSubobjectRecord(InRecord.Subobjects[i]))
1076     Вызывает DeferredSubobjectIndices.Add(i)
1081 Вызывает NewActor->FinishSpawning(WorldTransform)
1084 Перебор — for (const int32 i : DeferredSubobjectIndices)
1086   Объявляет — const FRuntimeSpawnedActorSubobjectRecord& SubobjectRecord = InRecord.Subobjects[i];
1087   Если (!RestoreSubobjectRecord(SubobjectRecord))
1089     Вызывает UE_LOGF(LogLevelStreamingPersistence, Verbose, "SpawnActorFromRecord: Could not find subobject '%ls' on respawned actor '%ls'", *SubobjectRecord.RelativePathName, *NewActor->GetName())
1094 Вызывает PersistenceModule->PostRestoreObject(NewActor, RestoredProperties)
1095 Возвращает NewActor
```

<a id="sym-663125"></a>

## ULevelStreamingPersistenceManager::SpawnActorFromRecord::__anon690486d21002

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1053 · function

```
bool ULevelStreamingPersistenceManager::SpawnActorFromRecord::__anon690486d21002(const FRuntimeSpawnedActorSubobjectRecord& SubobjectRecord)
```

Лямбда AST · строки 1053–1068

```
1052 Захват лямбды — [this, NewActor]
1054 Объявляет — UObject* Subobject = FindObject<UObject>(NewActor, *SubobjectRecord.RelativePathName);
1055 Если (!IsValid(Subobject))
1057   Возвращает false
1060 Объявляет — TArray<const FProperty*> SubobjectRestoredProps;
1061 Вызывает RestorePrivateProperties(Subobject, SubobjectRecord.PrivateProperties, SubobjectRestoredProps)
1062 Вызывает RestorePublicProperties(Subobject, SubobjectRecord.PublicProperties, SubobjectRestoredProps)
1063 Если (!SubobjectRestoredProps.IsEmpty())
1065   Вызывает PersistenceModule->PostRestoreObject(Subobject, SubobjectRestoredProps)
1067 Возвращает true
```

<a id="sym-663126"></a>

## ULevelStreamingPersistenceManager::PreloadRuntimeSpawnedActorClasses

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1098 · function

```
void ULevelStreamingPersistenceManager::PreloadRuntimeSpawnedActorClasses()
```

AST · строки 1098–1117

```
1100 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULevelStreamingPersistenceManager::PreloadRuntimeSpawnedActorClasses)
1102 Перебор — for (FSoftClassPath RuntimeRespawnableClass : RuntimeSpawnedActorClassPaths)
1104   Если (RuntimeRespawnableClass.IsValid())
1106     Если (UClass* ActorClass = RuntimeRespawnableClass.TryLoadClass<AActor>())
1108       Вызывает PreloadedRuntimeSpawnedActorClasses.Add(ActorClass)
1109       Вызывает UE_LOGF(LogLevelStreamingPersistence, Verbose, "Preloaded runtime respawnable actor class '%ls' that was present in serialized data", *RuntimeRespawnableClass.ToString())
1111     Иначе
1113       Вызывает UE_LOGF(LogLevelStreamingPersistence, Warning, "Failed to preload runtime respawnable actor class '%ls' that was present in serialized data", *RuntimeRespawnableClass.ToString())
```

<a id="sym-663127"></a>

## ULevelStreamingPersistenceManager::RestoreRuntimeSpawnedActors

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1119 · function

```
int32 ULevelStreamingPersistenceManager::RestoreRuntimeSpawnedActors(FLevelStreamingPersistentPropertyValues * LevelProperties,ULevel * Level)
```

AST · строки 1119–1143

```
1121 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULevelStreamingPersistenceManager::RestoreRuntimeSpawnedActors)
1123 Объявляет — int32 Count = 0;
1124 Объявляет — const ULevelStreamingPersistenceSettings* Settings = GetDefault<ULevelStreamingPersistenceSettings>();
1125 Перебор — for (const FRuntimeSpawnedActorRecord& Record : LevelProperties->RuntimeSpawnedActors)
1127   Объявляет — TSubclassOf<AActor> Class = FSoftClassPath(Record.ClassPathName).ResolveClass();
1128   Если (!Class)
1130     Вызывает UE_LOGF(LogLevelStreamingPersistence, Warning, "RestoreRuntimeSpawnedActors: failed to resolve class '%ls' from spawn record; actor will not be respawned.", *Record.ClassPathName)
1131     Переходит к следующей итерации — continue;
1133   Если (!Settings->ShouldPersistRuntimeActorClass(Class))
1135     Переходит к следующей итерации — continue;
1137   Если (SpawnActorFromRecord(Record, Level))
1139     Операция — ++Count
1142 Возвращает Count
```

<a id="sym-663128"></a>

## ULevelStreamingPersistenceManager::GetPropertyBag

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1145 · function

```
FLevelStreamingPersistentObjectPropertyBag * ULevelStreamingPersistenceManager::GetPropertyBag(const FString & InObjectPathName)
```

AST · строки 1145–1156

```
1147 Объявляет — FString LevelPathName;
1148 Объявляет — FString ObjectShortPathName;
1149 Если (!SplitObjectPath(InObjectPathName, LevelPathName, ObjectShortPathName))
1151   Возвращает nullptr
1153 Объявляет — FLevelStreamingPersistentPropertyValues* LevelProperties = LevelsPropertyValues.Find(LevelPathName);
1154 Объявляет — FLevelStreamingPersistentObjectPublicProperties* ObjectPublicPropertyValues = LevelProperties ? LevelProperties->ObjectsPublicPropertyValues.Find(InObjectPathName) : nullptr;
1155 Возвращает ObjectPublicPropertyValues ? &ObjectPublicPropertyValues->PropertyBag : nullptr
```

<a id="sym-663129"></a>

## ULevelStreamingPersistenceManager::GetPropertyBag

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1158 · function

```
const FLevelStreamingPersistentObjectPropertyBag * ULevelStreamingPersistenceManager::GetPropertyBag(const FString & InObjectPathName) const
```

AST · строки 1158–1161

```
1160 Возвращает const_cast<ULevelStreamingPersistenceManager*>(this)->GetPropertyBag(InObjectPathName)
```

<a id="sym-663130"></a>

## ULevelStreamingPersistenceManager::CopyPropertyBagValueToObject

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1163 · function

```
bool ULevelStreamingPersistenceManager::CopyPropertyBagValueToObject(const FLevelStreamingPersistentObjectPropertyBag * InPropertyBag,UObject * InObject,FProperty * InObjectProperty) const
```

AST · строки 1163–1171

```
1165 Если (InPropertyBag->CopyPropertyValueToObject(InObject, InObjectProperty))
1167   Вызывает PersistenceModule->PostRestorePersistedProperty(InObject, InObjectProperty)
1168   Возвращает true
1170 Возвращает false
```

<a id="sym-663131"></a>

## ULevelStreamingPersistenceManager::GetObjectPropertyPair

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1173 · function

```
TPair<UObject *,FProperty * > ULevelStreamingPersistenceManager::GetObjectPropertyPair(const FString & InObjectPathName,const FName InPropertyName) const
```

AST · строки 1173–1178

```
1175 Объявляет — UObject* Object = FindObject<UObject>(nullptr, *InObjectPathName);
1176 Объявляет — FProperty* ObjectProperty = ::IsValid(Object) ? Object->GetClass()->FindPropertyByName(InPropertyName) : nullptr;
1177 Возвращает TPair<UObject*, FProperty*>(Object, ObjectProperty)
```

<a id="sym-663132"></a>

## ULevelStreamingPersistenceManager::GetResolvedObjectPathName

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1180 · function

```
const FString ULevelStreamingPersistenceManager::GetResolvedObjectPathName(const FString & InObjectPathName) const
```

AST · строки 1180–1197

```
1182 Если (UWorldPartition* WorldPartition = GetWorld()->GetWorldPartition())
1184   Объявляет — const FSoftObjectPath Path(InObjectPathName);
1185   Объявляет — const FSoftObjectPath WorldPath(Path.GetAssetPath(), FString());
1186   Объявляет — const UWorld* World = Cast<UWorld>(WorldPath.ResolveObject());
1187   Если (World && (World == GetWorld()))
1189     Объявляет — FSoftObjectPath ResolvedPath;
1190     Если (FWorldPartitionHelpers::ConvertEditorPathToRuntimePath(FSoftObjectPath(InObjectPathName), ResolvedPath))
1192       Возвращает ResolvedPath.ToString()
1196 Возвращает InObjectPathName
```

<a id="sym-663133"></a>

## ULevelStreamingPersistenceManager::SplitObjectPath

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1199 · function

```
bool ULevelStreamingPersistenceManager::SplitObjectPath(const FString & InObjectPathName,FString & OutLevelPathName,FString & OutShortObjectPathName) const
```

AST · строки 1199–1211

```
1201 Объявляет — FSoftObjectPath ObjectPath(InObjectPathName);
1202 Если (ObjectPath.GetSubPathString().StartsWith(TEXT("PersistentLevel.")))
1204   Объявляет — TStringBuilder<FName::StringBufferSize> Builder;
1205   Операция — Builder << ObjectPath.GetAssetPath() << SUBOBJECT_DELIMITER_CHAR << TEXT("PersistentLevel")
1206   Записывает в OutLevelPathName значение Builder.ToString()
1207   Записывает в OutShortObjectPathName значение ObjectPath.GetSubPathString().RightChop(16)
1208   Возвращает true
1210 Возвращает false
```

<a id="sym-663134"></a>

## ULevelStreamingPersistenceManager::BuildSnapshot

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1214 · function

```
bool ULevelStreamingPersistenceManager::BuildSnapshot(const UObject * InObject,FLevelStreamingPersistentObjectPropertyBag & OutSnapshot) const
```

AST · строки 1214–1233

```
1216 Объявляет — int SavedCount = 0;
1217 Объявляет — const UClass* ObjectClass = InObject->GetClass();
1218 Если (PersistentPropertiesInfo->HasProperties(ULevelStreamingPersistentPropertiesInfo::PropertyType_Private, ObjectClass))
1220   Если (OutSnapshot.Initialize([this, ObjectClass]() { return PersistentPropertiesInfo->GetPropertyBagFromClass(ULevelStreamingPersistentPropertiesInfo::PropertyType_Private, ObjectClass); }))
1222     Вызывает PersistentPropertiesInfo->ForEachProperty(ULevelStreamingPersistentPropertiesInfo::PropertyType_Private, ObjectClass, [this, InObject, &SavedCount, &OutSnapshot](FProperty* ObjectProperty) { if (OutSnapshot.CopyPropertyValueFromObject(InObject, ObjectProperty)) { ++SavedCount; } })
1230   Вызывает check(OutSnapshot.IsValid())
1232 Возвращает SavedCount > 0
```

<a id="sym-663135"></a>

## ULevelStreamingPersistenceManager::BuildSnapshot::__anon690486d21102

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1220 · function

```
ULevelStreamingPersistenceManager::BuildSnapshot::__anon690486d21102()
```

Лямбда AST · строки 1220–1220

```
1220 Захват лямбды — [this, ObjectClass]
1220 Возвращает PersistentPropertiesInfo->GetPropertyBagFromClass(ULevelStreamingPersistentPropertiesInfo::PropertyType_Private, ObjectClass)
```

<a id="sym-663136"></a>

## ULevelStreamingPersistenceManager::BuildSnapshot::__anon690486d21202

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1223 · function

```
ULevelStreamingPersistenceManager::BuildSnapshot::__anon690486d21202(FProperty* ObjectProperty)
```

Лямбда AST · строки 1223–1228

```
1222 Захват лямбды — [this, InObject, &SavedCount, &OutSnapshot]
1224 Если (OutSnapshot.CopyPropertyValueFromObject(InObject, ObjectProperty))
1226   Операция — ++SavedCount
```

<a id="sym-663137"></a>

## ULevelStreamingPersistenceManager::DiffWithSnapshot

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1235 · function

```
bool ULevelStreamingPersistenceManager::DiffWithSnapshot(const UObject * InObject,const FLevelStreamingPersistentObjectPropertyBag & InSnapshot,TArray<const FProperty * > & OutChangedProperties) const
```

AST · строки 1235–1259

```
1237 Если (ensure(InSnapshot.IsValid()))
1239   Объявляет — const UClass* ObjectClass = InObject->GetClass();
1242   Вызывает PersistentPropertiesInfo->ForEachProperty(ULevelStreamingPersistentPropertiesInfo::PropertyType_Private, ObjectClass, [this, InObject, &InSnapshot, &OutChangedProperties](FProperty* ObjectProperty) { if (PersistenceModule->ShouldPersistProperty(InObject, ObjectProperty) && PersistentPropertiesInfo->SatisfiesFilters(ULevelStreamingPersistentPropertiesInfo::PropertyType_Private, ObjectProperty, InObject)) { bool bIsIdentical = true; if (InSnapshot.ComparePropertyValueWithObject(InObject, ObjectProperty, bIsIdentical) && !bIsIdentical) { OutChangedProperties.Add(ObjectProperty); } } })
1255   Возвращает OutChangedProperties.Num() > 0
1258 Возвращает false
```

<a id="sym-663138"></a>

## ULevelStreamingPersistenceManager::DiffWithSnapshot::__anon690486d21302

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1243 · function

```
ULevelStreamingPersistenceManager::DiffWithSnapshot::__anon690486d21302(FProperty* ObjectProperty)
```

Лямбда AST · строки 1243–1253

```
1242 Захват лямбды — [this, InObject, &InSnapshot, &OutChangedProperties]
1244 Если (PersistenceModule->ShouldPersistProperty(InObject, ObjectProperty) && PersistentPropertiesInfo->SatisfiesFilters(ULevelStreamingPersistentPropertiesInfo::PropertyType_Private, ObjectProperty, InObject))
1247   Объявляет — bool bIsIdentical = true;
1248   Если (InSnapshot.ComparePropertyValueWithObject(InObject, ObjectProperty, bIsIdentical) && !bIsIdentical)
1250     Вызывает OutChangedProperties.Add(ObjectProperty)
```

<a id="sym-663139"></a>

## ULevelStreamingPersistenceManager::SerializeTo

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1261 · function

```
bool ULevelStreamingPersistenceManager::SerializeTo(TArray<uint8> & OutPayload,const bool bForceUpdate)
```

AST · строки 1261–1286

```
1264 Если (bForceUpdate)
1266   Вызывает UpdateVisibleLevelsPersistentPropertyValues()
1270 Объявляет — TArray<uint8> PayloadData;
1271 Объявляет — FMemoryWriter PayloadAr(PayloadData, true);
1272 Если (SerializeManager(PayloadAr))
1275   Объявляет — TArray<uint8> HeaderData;
1276   Объявляет — FMemoryWriter HeaderAr(HeaderData);
1277   Объявляет — FCustomVersionContainer CustomVersions = PayloadAr.GetCustomVersions();
1278   Вызывает CustomVersions.Serialize(HeaderAr)
1281   Записывает в OutPayload значение MoveTemp(HeaderData)
1282   Вызывает OutPayload.Append(PayloadData)
1283   Возвращает true
1285 Возвращает false
```

<a id="sym-663140"></a>

## ULevelStreamingPersistenceManager::InitializeFrom

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1288 · function

```
bool ULevelStreamingPersistenceManager::InitializeFrom(const TArray<uint8> & InPayload)
```

AST · строки 1288–1318

```
1290 Объявляет — FMemoryReader PayloadAr(InPayload, true);
1293 Объявляет — FCustomVersionContainer CustomVersions;
1294 Вызывает CustomVersions.Serialize(PayloadAr)
1295 Вызывает PayloadAr.SetCustomVersions(CustomVersions)
1298 Вызывает PreloadedRuntimeSpawnedActorClasses.Reset()
1299 Если (SerializeManager(PayloadAr))
1307   Вызывает PreloadRuntimeSpawnedActorClasses()
1310   Если (GetWorld() && GetWorld()->bActorsInitialized)
1312     Вызывает RestoreVisibleLevelsPersistentPropertyValues()
1314   Возвращает true
1317 Возвращает false
```

<a id="sym-663141"></a>

## ULevelStreamingPersistenceManager::SerializeManager

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1320 · function

```
bool ULevelStreamingPersistenceManager::SerializeManager(FArchive & InArchive)
```

AST · строки 1320–1442

```
1322 Если (!InArchive.IsPersistent())
1324   Вызывает UE_LOGF(LogLevelStreamingPersistence, Warning, "Archive must be persistent to serialize LevelStreamingPersistenceManager")
1325   Возвращает false
1328 Объявляет — FObjectAndNameAsStringProxyArchive Ar(InArchive, false);
1329 Вызывает Ar.SetIsLoading(InArchive.IsLoading())
1330 Вызывает Ar.SetIsSaving(InArchive.IsSaving())
1331 Вызывает Ar.SetIsPersistent(true)
1332 Вызывает Ar.SetFilterEditorOnly(true)
1333 Вызывает Ar.SetIsTextFormat(false)
1334 Вызывает Ar.SetWantBinaryPropertySerialization(!bUseTaggedPropertySerialization)
1335 Вызывает Ar.UsingCustomVersion(FLevelStreamingPersistenceCustomVersion::GUID)
1336 Записывает в Ar.ArShouldSkipBulkData значение true
1338 Объявляет — bool bLocalUseTaggedPropertySerialization = bUseTaggedPropertySerialization;
1339 Операция — Ar << bLocalUseTaggedPropertySerialization
1341 Если (bLocalUseTaggedPropertySerialization != bUseTaggedPropertySerialization)
1343   Вызывает UE_LOGF(LogLevelStreamingPersistence, Error, "Tagged property serialization mismatch : Can't serialize LevelStreamingPersistenceManager")
1344   Возвращает false
1347 Если (Ar.IsLoading())
1350   Объявляет — TMap<FString, FLevelStreamingPersistentPropertyValues> LocalLevelsPropertyValues;
1351   Операция — Ar << LocalLevelsPropertyValues
1353   Перебор — for (auto& [LocalLevelPathName, LocalLevelPropertyValues] : LocalLevelsPropertyValues)
1356     Объявляет — ULevel* Level = FindObject<ULevel>(nullptr, *LocalLevelPathName);
1357     Если (IsValid(Level) && Level == GetWorld()->PersistentLevel && !GetDefault<ULevelStreamingPersistenceSettings>()->ShouldIncludePersistentLevel())
1360       Переходит к следующей итерации — continue;
1363     Объявляет — FLevelStreamingPersistentPropertyValues& LevelProperties = LevelsPropertyValues.FindOrAdd(LocalLevelPathName);
1364     Перебор — for (auto& [ObjectPath, LocalPrivatePropertyValues] : LocalLevelPropertyValues.ObjectsPrivatePropertyValues)
1366       Если (LocalPrivatePropertyValues.Sanitize(*this))
1368         Вызывает check(!LocalPrivatePropertyValues.Snapshot.IsValid())
1370         Вызывает LevelProperties.ObjectsPrivatePropertyValues.Add(ObjectPath, MoveTemp(LocalPrivatePropertyValues))
1371         Записывает в LevelProperties.bIsMakingVisibleCacheValid значение false
1375     Перебор — for (auto& [ObjectPath, LocalPublicPropertyValues] : LocalLevelPropertyValues.ObjectsPublicPropertyValues)
1377       Если (LocalPublicPropertyValues.Sanitize(*this))
1379         Вызывает check(LocalPublicPropertyValues.PropertiesToPersist.IsEmpty())
1381         Вызывает LevelProperties.ObjectsPublicPropertyValues.Add(ObjectPath, MoveTemp(LocalPublicPropertyValues))
1382         Записывает в LevelProperties.bIsMakingVisibleCacheValid значение false
1387     Вызывает LevelProperties.RuntimeSpawnedActors.Reset()
1388     Перебор — for (FRuntimeSpawnedActorRecord& Record : LocalLevelPropertyValues.RuntimeSpawnedActors)
1393       Вызывает Record.PrivateProperties.Sanitize(*this)
1394       Вызывает Record.PublicProperties.Sanitize(*this)
1395       Перебор — for (FRuntimeSpawnedActorSubobjectRecord& SubobjectRecord : Record.Subobjects)
1397         Вызывает SubobjectRecord.PrivateProperties.Sanitize(*this)
1398         Вызывает SubobjectRecord.PublicProperties.Sanitize(*this)
1402       Вызывает LevelProperties.RuntimeSpawnedActors.Add(MoveTemp(Record))
1403       Записывает в LevelProperties.bIsMakingVisibleCacheValid значение false
1406     Перебор — for (FName& ActorName : LocalLevelPropertyValues.RemovedMapActors)
1408       Вызывает LevelProperties.RemovedMapActors.Add(MoveTemp(ActorName))
1414   Если (Ar.CustomVer(FLevelStreamingPersistenceCustomVersion::GUID) >= FLevelStreamingPersistenceCustomVersion::RuntimeActorPersistence)
1416     Операция — Ar << RuntimeSpawnedActorClassPaths
1419 Иначе
1419   Если (Ar.IsSaving())
1422     Вызывает RuntimeSpawnedActorClassPaths.Reset()
1423     Перебор — for (const auto& [LevelPathName, LevelPropertyValues] : LevelsPropertyValues)
1425       Перебор — for (const FRuntimeSpawnedActorRecord& Record : LevelPropertyValues.RuntimeSpawnedActors)
1427         Вызывает RuntimeSpawnedActorClassPaths.Add(FSoftClassPath(Record.ClassPathName))
1432     Операция — Ar << LevelsPropertyValues
1435     Если (Ar.CustomVer(FLevelStreamingPersistenceCustomVersion::GUID) >= FLevelStreamingPersistenceCustomVersion::RuntimeActorPersistence)
1437       Операция — Ar << RuntimeSpawnedActorClassPaths
1441 Возвращает true
```

<a id="sym-663142"></a>

## ULevelStreamingPersistenceManager::EjectPlacedActor

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1444 · function

```
bool ULevelStreamingPersistenceManager::EjectPlacedActor(AActor * InActor)
```

AST · строки 1444–1483

```
1446 Если (!IsEnabled())
1448   Вызывает UE_LOGF(LogLevelStreamingPersistence, Warning, "EjectPlacedActor: Persistence is disabled.")
1449   Возвращает false
1452 Если (!IsValid(InActor) || !InActor->IsNetStartupActor())
1454   Вызывает UE_LOGF(LogLevelStreamingPersistence, Warning, "EjectPlacedActor: Actor is invalid or not map-placed.")
1455   Возвращает false
1458 Объявляет — ULevel* Level = InActor->GetLevel();
1459 Если (!Level)
1461   Возвращает false
1465 Объявляет — const FString LevelPathName = Level->GetPathName();
1466 Объявляет — FLevelStreamingPersistentPropertyValues* LevelProperties = LevelsPropertyValues.Find(LevelPathName);
1467 Если (!LevelProperties)
1469   Вызывает UE_LOGF(LogLevelStreamingPersistence, Warning, "EjectPlacedActor: Level %ls is not tracked by the persistence manager.", *Level->GetName())
1470   Возвращает false
1474 Если (!GetDefault<ULevelStreamingPersistenceSettings>()->ShouldPersistActorDestruction(InActor))
1476   Вызывает UE_LOGF(LogLevelStreamingPersistence, Warning, "EjectPlacedActor: Actor %ls is not configured for destruction persistence. This is required for ejection.", *InActor->GetName())
1477   Возвращает false
1480 Вызывает LevelProperties->RemovedMapActors.Add(InActor->GetFName())
1481 Вызывает UE_LOGF(LogLevelStreamingPersistence, Verbose, "Ejecting map actor %ls: will be removed on reload and picked up by runtime persistence if its class is configured.", *InActor->GetName())
1482 Возвращает true
```

<a id="sym-663143"></a>

## ULevelStreamingPersistenceManager::RecreateActorInLevel

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1485 · function

```
AActor * ULevelStreamingPersistenceManager::RecreateActorInLevel(AActor * InActor,ULevel * NewOwningLevel)
```

AST · строки 1485–1550

```
1487 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULevelStreamingPersistenceManager::RecreateActorInLevel)
1489 Если (!IsValid(InActor))
1491   Вызывает UE_LOGF(LogLevelStreamingPersistence, Warning, "RecreateActorInLevel: Actor is null or invalid.")
1492   Возвращает nullptr
1494 Если (!IsValid(NewOwningLevel))
1496   Вызывает UE_LOGF(LogLevelStreamingPersistence, Warning, "RecreateActorInLevel: NewOwningLevel is null or invalid.")
1497   Возвращает nullptr
1499 Если (InActor->GetLevel() == NewOwningLevel)
1501   Вызывает UE_LOGF(LogLevelStreamingPersistence, Warning, "RecreateActorInLevel: %ls is already in the target level.", *InActor->GetName())
1504   Возвращает InActor
1507 Объявляет — const FString NewLevelPathName = NewOwningLevel->GetPathName();
1508 Если (!LevelsPropertyValues.Contains(NewLevelPathName))
1510   Вызывает UE_LOGF(LogLevelStreamingPersistence, Warning, "RecreateActorInLevel: Target level %ls is not indexed for persistence. The recreated actor's state will not be saved on level unload.", *NewOwningLevel->GetName())
1513 Объявляет — const ULevelStreamingPersistenceSettings* Settings = GetDefault<ULevelStreamingPersistenceSettings>();
1514 Если (InActor->IsNetStartupActor() && !Settings->ShouldPersistActorDestruction(InActor))
1516   Вызывает UE_LOGF(LogLevelStreamingPersistence, Warning, "RecreateActorInLevel: Actor %ls is map-placed but its destruction is not configured to be persistent. This would result in duplicates on streaming level reload. Aborting.", *InActor->GetName())
1517   Возвращает nullptr
1520 Если (!Settings->ShouldPersistRuntimeActorClass(InActor->GetClass()))
1522   Вызывает UE_LOGF(LogLevelStreamingPersistence, Warning, "RecreateActorInLevel: Actor %ls is not configured as runtime respawnable. Aborting.", *InActor->GetName())
1523   Возвращает nullptr
1526 Если (!PersistenceModule->ShouldPersistRuntimeActor(InActor))
1528   Вызывает UE_LOGF(LogLevelStreamingPersistence, Warning, "RecreateActorInLevel: Actor %ls was rejected by ShouldPersistRuntimeActor game logic. Aborting.", *InActor->GetName())
1529   Возвращает nullptr
1533 Объявляет — FRuntimeSpawnedActorRecord Record;
1534 Вызывает BuildRuntimeSpawnedActorRecord(InActor, Record)
1537 Объявляет — auto GetLevelTransform = [](const ULevel* InLevel) -> FTransform { const ULevelStreaming* StreamingLevel = FLevelUtils::FindStreamingLevel(InLevel); return StreamingLevel ? StreamingLevel->LevelTransform : FTransform::Identity; };
1542 Объявляет — const FTransform WorldTransform = Record.Transform * GetLevelTransform(InActor->GetLevel());
1543 Записывает в Record.Transform значение WorldTransform.GetRelativeTransform(GetLevelTransform(NewOwningLevel))
1546 Вызывает InActor->Destroy()
1549 Возвращает SpawnActorFromRecord(Record, NewOwningLevel)
```

<a id="sym-663144"></a>

## ULevelStreamingPersistenceManager::RecreateActorInLevel::__anon690486d21402

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1538 · function

```
FTransform ULevelStreamingPersistenceManager::RecreateActorInLevel::__anon690486d21402(const ULevel* InLevel)
```

Лямбда AST · строки 1538–1541

```
1537 Захват лямбды — []
1539 Объявляет — const ULevelStreaming* StreamingLevel = FLevelUtils::FindStreamingLevel(InLevel);
1540 Возвращает StreamingLevel ? StreamingLevel->LevelTransform : FTransform::Identity
```

<a id="sym-663145"></a>

## ULevelStreamingPersistenceManager::RecreateActorInPersistentLevel

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1552 · function

```
AActor * ULevelStreamingPersistenceManager::RecreateActorInPersistentLevel(AActor * InActor)
```

AST · строки 1552–1555

```
1554 Возвращает RecreateActorInLevel(InActor, GetWorld()->PersistentLevel)
```

<a id="sym-663146"></a>

## ULevelStreamingPersistenceManager::DumpContent

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1558 · function

```
void ULevelStreamingPersistenceManager::DumpContent() const
```

AST · строки 1558–1630

```
1560 Вызывает UE_LOGF(LogLevelStreamingPersistence, Log, "World Persistence Content for %ls", *GetWorld()->GetName())
1562 Объявляет — TMap<const UClass*, UObject*> TemporaryObjects;
1563 Объявляет — auto GetTemporaryObjectForClass = [&TemporaryObjects](const UClass* InClass) { UObject*& Object = TemporaryObjects.FindOrAdd(InClass); if (!Object) { Object = NewObject<UObject>(GetTransientPackage(), InClass); } return Object; };
1573 Перебор — for (auto& [LevelPathName, LevelPropertyValues] : LevelsPropertyValues)
1575   Если (LevelPropertyValues.ObjectsPrivatePropertyValues.Num())
1577     Вызывает UE_LOGF(LogLevelStreamingPersistence, Log, "[+] Level Private Properties of %ls", *LevelPathName)
1578     Перебор — for (const auto& [ObjectPathName, ObjectPropertyValues] : LevelPropertyValues.ObjectsPrivatePropertyValues)
1580       Если (!ObjectPropertyValues.PayloadData.IsEmpty())
1582         Если (const UClass* Class = ObjectPropertyValues.GetSourceClass())
1584           Если (UObject* TempObject = GetTemporaryObjectForClass(Class))
1586             Объявляет — FString ObjectLevelPathName;
1587             Объявляет — FString ObjectShortPathName;
1588             Объявляет — const bool bUseShortName = SplitObjectPath(ObjectPathName, ObjectLevelPathName, ObjectShortPathName);
1590             Вызывает UE_LOGF(LogLevelStreamingPersistence, Log, "  [+] Object Private Properties of %ls", bUseShortName ? *ObjectShortPathName : *ObjectPathName)
1592             Объявляет — TArray<const FProperty*> Dummy;
1593             Если (RestorePrivateProperties(TempObject, ObjectPropertyValues, Dummy))
1595               Перебор — for (const FProperty* Property : ObjectPropertyValues.PersistentProperties)
1597                 Объявляет — FString PropertyValue;
1598                 Если (PropertyPathHelpers::GetPropertyValueAsString(TempObject, Property->GetName(), PropertyValue))
1600                   Вызывает UE_LOGF(LogLevelStreamingPersistence, Log, "   - Property[%ls] = %ls", *Property->GetName(), *PropertyValue)
1610   Если (LevelPropertyValues.ObjectsPublicPropertyValues.Num())
1612     Вызывает UE_LOGF(LogLevelStreamingPersistence, Log, "[+] Level Public Properties of %ls", *LevelPathName)
1613     Перебор — for (auto& [ObjectPathName, ObjectPublicPropertyValues] : LevelPropertyValues.ObjectsPublicPropertyValues)
1615       Если (ObjectPublicPropertyValues.PropertyBag.IsValid())
1617         Объявляет — FString ObjectLevelPathName;
1618         Объявляет — FString ObjectShortPathName;
1619         Объявляет — const bool bUseShortName = SplitObjectPath(ObjectPathName, ObjectLevelPathName, ObjectShortPathName);
1621         Вызывает UE_LOGF(LogLevelStreamingPersistence, Log, "  [+] Object Public Properties of %ls", bUseShortName ? *ObjectShortPathName : *ObjectPathName)
1622         Вызывает ObjectPublicPropertyValues.PropertyBag.DumpContent([](const FProperty* Property, const FString& PropertyValue) { UE_LOGF(LogLevelStreamingPersistence, Log, "   - Property[%ls] = %ls", *Property->GetName(), *PropertyValue); }, &ObjectPublicPropertyValues.PersistentProperties)
```

<a id="sym-663147"></a>

## ULevelStreamingPersistenceManager::DumpContent::__anon690486d21502

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1564 · function

```
ULevelStreamingPersistenceManager::DumpContent::__anon690486d21502(const UClass* InClass)
```

Лямбда AST · строки 1564–1571

```
1563 Захват лямбды — [&TemporaryObjects]
1565 Объявляет — UObject*& Object = TemporaryObjects.FindOrAdd(InClass);
1566 Если (!Object)
1568   Записывает в Object значение NewObject<UObject>(GetTransientPackage(), InClass)
1570 Возвращает Object
```

<a id="sym-663148"></a>

## ULevelStreamingPersistenceManager::DumpContent::__anon690486d21602

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1623 · function

```
ULevelStreamingPersistenceManager::DumpContent::__anon690486d21602(const FProperty* Property, const FString& PropertyValue)
```

Лямбда AST · строки 1623–1625

```
1622 Захват лямбды — []
1624 Вызывает UE_LOGF(LogLevelStreamingPersistence, Log, "   - Property[%ls] = %ls", *Property->GetName(), *PropertyValue)
```

<a id="sym-663149"></a>

## FLevelStreamingPersistentObjectPrivateProperties::FLevelStreamingPersistentObjectPrivateProperties

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1637 · function

```
FLevelStreamingPersistentObjectPrivateProperties::FLevelStreamingPersistentObjectPrivateProperties(FLevelStreamingPersistentObjectPrivateProperties && InOther)
```

AST · строки 1637–1643

```
1638 Инициализирует — : Snapshot(MoveTemp(InOther.Snapshot)) , SourceClassPathName(MoveTemp(InOther.SourceClassPathName)) , PayloadData(MoveTemp(InOther.PayloadData)) , PersistentProperties(InOther.PersistentProperties)
1642 Пустое тело функции.
```

<a id="sym-663150"></a>

## FLevelStreamingPersistentObjectPrivateProperties::ForEachPersistentProperty

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1645 · function

```
void FLevelStreamingPersistentObjectPrivateProperties::ForEachPersistentProperty(TFunctionRef<void (const FProperty *)> Func) const
```

AST · строки 1645–1651

```
1647 Перебор — for (const FProperty* Property : PersistentProperties)
1649   Вызывает Func(Property)
```

<a id="sym-663151"></a>

## operator <<

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1653 · function

```
FArchive & operator <<(FArchive & Ar,FLevelStreamingPersistentObjectPrivateProperties & PrivateProperties)
```

Границы Ctags · строки 1653–1657

```
1655 Вызывает PrivateProperties.Serialize(Ar)
1656 Возвращает Ar
```

<a id="sym-663152"></a>

## FLevelStreamingPersistentObjectPrivateProperties::Serialize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1659 · function

```
void FLevelStreamingPersistentObjectPrivateProperties::Serialize(FArchive & Ar)
```

AST · строки 1659–1696

```
1661 Операция — Ar << SourceClassPathName
1662 Операция — Ar << PayloadData
1664 Объявляет — uint32 PersistentPropertiesCount = PersistentProperties.Num();
1665 Операция — Ar << PersistentPropertiesCount
1667 Объявляет — const UClass* Class = GetSourceClass();
1668 Вызывает UE_CLOGF(!Class, LogLevelStreamingPersistence, Verbose, "FLevelStreamingPersistentObjectPrivateProperties : Could not find class %ls", *SourceClassPathName)
1670 Если (Ar.IsLoading())
1672   Вызывает PersistentProperties.Reserve(PersistentPropertiesCount)
1673   Цикл — for (uint32 i = 0; i < PersistentPropertiesCount; ++i)
1675     Объявляет — FString PropertyName;
1676     Операция — Ar << PropertyName
1678     Если (const FProperty* ObjectProperty = Class ? Class->FindPropertyByName(FName(PropertyName)) : nullptr)
1680       Вызывает PersistentProperties.Add(ObjectProperty)
1682     Иначе
1684       Вызывает UE_CLOGF(Class, LogLevelStreamingPersistence, Verbose, "FLevelStreamingPersistentObjectPrivateProperties : Could not find private property %ls", *PropertyName)
1688 Иначе
1688   Если (Ar.IsSaving())
1690     Перебор — for (const FProperty* Property : PersistentProperties)
1692       Объявляет — FString PropertyName = Property->GetName();
1693       Операция — Ar << PropertyName
```

<a id="sym-663153"></a>

## FLevelStreamingPersistentObjectPrivateProperties::Sanitize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1698 · function

```
bool FLevelStreamingPersistentObjectPrivateProperties::Sanitize(const ULevelStreamingPersistenceManager & InManager)
```

AST · строки 1698–1721

```
1700 Вызывает check(PersistentProperties.IsEmpty() == PayloadData.IsEmpty())
1702 Если (!PersistentProperties.IsEmpty())
1704   Объявляет — TArray<const FProperty*> LocalPersistentProperties = MoveTemp(PersistentProperties);
1705   Вызывает PersistentProperties.Reserve(LocalPersistentProperties.Num())
1706   Перебор — for (const FProperty* PersistentProperty : LocalPersistentProperties)
1708     Если (InManager.PersistentPropertiesInfo->HasProperty(ULevelStreamingPersistentPropertiesInfo::PropertyType_Private, PersistentProperty))
1710       Вызывает PersistentProperties.Add(PersistentProperty)
1712     Иначе
1712       Если (!InManager.bUseTaggedPropertySerialization)
1714         Вызывает UE_LOGF(LogLevelStreamingPersistence, Verbose, "FLevelStreamingPersistentObjectPrivateProperties : ULevelStreamingPersistenceManager doesn't use tagged property serialization and found an invalid persistent property %ls. All private properties for this object will be ignored.", *PersistentProperty->GetName())
1715         Вызывает PersistentProperties.Reset()
1716         Возвращает false
1720 Возвращает !PersistentProperties.IsEmpty()
```

<a id="sym-663154"></a>

## FLevelStreamingPersistentObjectPublicProperties::FLevelStreamingPersistentObjectPublicProperties

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1727 · function

```
FLevelStreamingPersistentObjectPublicProperties::FLevelStreamingPersistentObjectPublicProperties(FLevelStreamingPersistentObjectPublicProperties && InOther)
```

AST · строки 1727–1734

```
1728 Инициализирует — : PropertiesToPersist(MoveTemp(InOther.PropertiesToPersist)) , SourceClassPathName(MoveTemp(InOther.SourceClassPathName)) , PropertyBag(MoveTemp(InOther.PropertyBag)) , PersistentProperties(InOther.PersistentProperties)
1733 Пустое тело функции.
```

<a id="sym-663155"></a>

## FLevelStreamingPersistentObjectPublicProperties::ForEachPersistentProperty

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1736 · function

```
void FLevelStreamingPersistentObjectPublicProperties::ForEachPersistentProperty(TFunctionRef<void (const FProperty *)> Func) const
```

AST · строки 1736–1742

```
1738 Перебор — for (const FProperty* Property : PersistentProperties)
1740   Вызывает Func(Property)
```

<a id="sym-663156"></a>

## operator <<

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1744 · function

```
FArchive & operator <<(FArchive & Ar,FLevelStreamingPersistentObjectPublicProperties & PublicProperties)
```

Границы Ctags · строки 1744–1748

```
1746 Вызывает PublicProperties.Serialize(Ar)
1747 Возвращает Ar
```

<a id="sym-663157"></a>

## FLevelStreamingPersistentObjectPublicProperties::Serialize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1750 · function

```
void FLevelStreamingPersistentObjectPublicProperties::Serialize(FArchive & Ar)
```

AST · строки 1750–1783

```
1752 Операция — Ar << SourceClassPathName
1753 Операция — Ar << PropertyBag
1755 Объявляет — uint32 PersistentPropertiesCount = PersistentProperties.Num();
1756 Операция — Ar << PersistentPropertiesCount
1758 Если (Ar.IsLoading())
1760   Вызывает PersistentProperties.Reserve(PersistentPropertiesCount)
1761   Цикл — for (uint32 i = 0; i < PersistentPropertiesCount; ++i)
1763     Объявляет — FString PropertyName;
1764     Операция — Ar << PropertyName
1765     Если (const FProperty* Property = PropertyBag.FindPropertyByName(FName(PropertyName)))
1767       Вызывает PersistentProperties.Add(Property)
1769     Иначе
1771       Вызывает UE_LOGF(LogLevelStreamingPersistence, Verbose, "FLevelStreamingPersistentObjectPublicProperties : Could not find public property %ls in property bag.", *PropertyName)
1775 Иначе
1775   Если (Ar.IsSaving())
1777     Перебор — for (const FProperty* Property : PersistentProperties)
1779       Объявляет — FString PropertyName = Property->GetName();
1780       Операция — Ar << PropertyName
```

<a id="sym-663158"></a>

## FLevelStreamingPersistentObjectPublicProperties::Sanitize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1785 · function

```
bool FLevelStreamingPersistentObjectPublicProperties::Sanitize(const ULevelStreamingPersistenceManager & InManager)
```

AST · строки 1785–1820

```
1787 Если (!PropertyBag.IsValid())
1789   Возвращает false
1792 Объявляет — const UClass* SourceClass = GetSourceClass();
1793 Объявляет — const UPropertyBag* DefaultClass = SourceClass ? InManager.PersistentPropertiesInfo->GetPropertyBagFromClass(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, SourceClass) : nullptr;
1794 Если (!DefaultClass)
1796   Возвращает false
1799 Объявляет — FLevelStreamingPersistentObjectPropertyBag LocalPropertyBag = MoveTemp(PropertyBag);
1800 Объявляет — TArray<const FProperty*> LocalPersistentProperties = MoveTemp(PersistentProperties);
1801 Вызывает PropertyBag.Initialize([&InManager, SourceClass]() { return InManager.PersistentPropertiesInfo->GetPropertyBagFromClass(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, SourceClass); })
1803 Перебор — for (const FProperty* LocalProperty : LocalPersistentProperties)
1805   Если (const FProperty* Property = PropertyBag.FindPropertyByName(LocalProperty->GetFName()))
1807     Если (PropertyBag.CopyPropertyValueFromPropertyBag(LocalPropertyBag, LocalProperty))
1809       Вызывает PersistentProperties.Add(Property)
1814 Если (PersistentProperties.IsEmpty())
1816   Возвращает false
1819 Возвращает true
```

<a id="sym-663159"></a>

## FLevelStreamingPersistentObjectPublicProperties::Sanitize::__anon690486d21702

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1801 · function

```
FLevelStreamingPersistentObjectPublicProperties::Sanitize::__anon690486d21702()
```

Лямбда AST · строки 1801–1801

```
1801 Захват лямбды — [&InManager, SourceClass]
1801 Возвращает InManager.PersistentPropertiesInfo->GetPropertyBagFromClass(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, SourceClass)
```

<a id="sym-663160"></a>

## FRuntimeSpawnedActorSubobjectRecord::Serialize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1826 · function

```
void FRuntimeSpawnedActorSubobjectRecord::Serialize(FArchive & Ar)
```

AST · строки 1826–1831

```
1828 Операция — Ar << RelativePathName
1829 Операция — Ar << PrivateProperties
1830 Операция — Ar << PublicProperties
```

<a id="sym-663161"></a>

## operator <<

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1833 · function

```
FArchive & operator <<(FArchive & Ar,FRuntimeSpawnedActorSubobjectRecord & Record)
```

Границы Ctags · строки 1833–1837

```
1835 Вызывает Record.Serialize(Ar)
1836 Возвращает Ar
```

<a id="sym-663162"></a>

## FRuntimeSpawnedActorRecord::Serialize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1843 · function

```
void FRuntimeSpawnedActorRecord::Serialize(FArchive & Ar)
```

AST · строки 1843–1850

```
1845 Операция — Ar << ClassPathName
1846 Операция — Ar << Transform
1847 Операция — Ar << PrivateProperties
1848 Операция — Ar << PublicProperties
1849 Операция — Ar << Subobjects
```

<a id="sym-663163"></a>

## operator <<

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1852 · function

```
FArchive & operator <<(FArchive & Ar,FRuntimeSpawnedActorRecord & Record)
```

Границы Ctags · строки 1852–1856

```
1854 Вызывает Record.Serialize(Ar)
1855 Возвращает Ar
```

<a id="sym-663164"></a>

## operator <<

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1862 · function

```
FArchive & operator <<(FArchive & Ar,FLevelStreamingPersistentPropertyValues & Properties)
```

Границы Ctags · строки 1862–1866

```
1864 Вызывает Properties.Serialize(Ar)
1865 Возвращает Ar
```

<a id="sym-663165"></a>

## FLevelStreamingPersistentPropertyValues::Serialize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1868 · function

```
void FLevelStreamingPersistentPropertyValues::Serialize(FArchive & Ar)
```

AST · строки 1868–1877

```
1870 Операция — Ar << ObjectsPrivatePropertyValues
1871 Операция — Ar << ObjectsPublicPropertyValues
1872 Если (Ar.CustomVer(FLevelStreamingPersistenceCustomVersion::GUID) >= FLevelStreamingPersistenceCustomVersion::RuntimeActorPersistence)
1874   Операция — Ar << RemovedMapActors
1875   Операция — Ar << RuntimeSpawnedActors
```

<a id="sym-663166"></a>

## ULevelStreamingPersistentPropertiesInfo::FPropertyFilters::PassesFilters

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1883 · function

```
bool ULevelStreamingPersistentPropertiesInfo::FPropertyFilters::PassesFilters(const UObject * Object) const
```

Границы Ctags · строки 1883–1916

```
1885 Объявляет — auto MatchesAnyInHierarchy = [](const UClass* Class, const TArray<FSoftClassPath>& FilterPaths) { for (; Class; Class = Class->GetSuperClass()) { const FSoftClassPath ClassPath(Class); for (const FSoftClassPath& FilterPath : FilterPaths) { if (ClassPath == FilterPath) { return true; } } } return false; };
1901 Если (!ObjectClassFilter.IsEmpty() && !MatchesAnyInHierarchy(Object->GetClass(), ObjectClassFilter))
1903   Возвращает false
1906 Если (!OuterClassFilter.IsEmpty())
1908   Объявляет — const UObject* Outer = Object->GetOuter();
1909   Объявляет — const UClass* OuterClass = Outer ? Outer->GetClass() : nullptr;
1910   Если (!OuterClass || !MatchesAnyInHierarchy(OuterClass, OuterClassFilter))
1912     Возвращает false
1915 Возвращает true
```

<a id="sym-663167"></a>

## ULevelStreamingPersistentPropertiesInfo::FPropertyFilters::PassesFilters::__anon690486d21802

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1886 · function

```
ULevelStreamingPersistentPropertiesInfo::FPropertyFilters::PassesFilters::__anon690486d21802(const UClass* Class, const TArray<FSoftClassPath>& FilterPaths)
```

Лямбда AST · строки 1886–1899

```
1885 Захват лямбды — []
1887 Цикл — for (; Class; Class = Class->GetSuperClass())
1889   Объявляет — const FSoftClassPath ClassPath(Class);
1890   Перебор — for (const FSoftClassPath& FilterPath : FilterPaths)
1892     Если (ClassPath == FilterPath)
1894       Возвращает true
1898 Возвращает false
```

<a id="sym-663168"></a>

## ULevelStreamingPersistentPropertiesInfo::SatisfiesFilters

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1918 · function

```
bool ULevelStreamingPersistentPropertiesInfo::SatisfiesFilters(EPropertyType InAccessSpecifier,const FProperty * InProperty,const UObject * InObject) const
```

AST · строки 1918–1928

```
1920 Если (ensure(InAccessSpecifier < PropertyType_Count))
1922   Если (const FPropertyFilters* Filters = PropertyFiltersMap[InAccessSpecifier].Find(InProperty))
1924     Возвращает Filters->PassesFilters(InObject)
1927 Возвращает true
```

<a id="sym-663169"></a>

## ULevelStreamingPersistentPropertiesInfo::AddReferencedObjects

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1930 · function

```
void ULevelStreamingPersistentPropertiesInfo::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 1930–1941

```
1932 Объявляет — ULevelStreamingPersistentPropertiesInfo* This = CastChecked<ULevelStreamingPersistentPropertiesInfo>(InThis);
1933 Цикл — for (int32 AccessSpecifierIndex = 0; AccessSpecifierIndex < PropertyType_Count; ++AccessSpecifierIndex)
1935   Перебор — for (auto& It : This->ClassesProperties[AccessSpecifierIndex])
1937     Вызывает Collector.AddReferencedObject(It.Key)
1940 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-663170"></a>

## ULevelStreamingPersistentPropertiesInfo::Initialize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1943 · function

```
void ULevelStreamingPersistentPropertiesInfo::Initialize()
```

AST · строки 1943–2029

```
1945 Объявляет — auto FillClassesProperties = [this](const FLevelStreamingPersistentProperty& InPersistentProperty) -> bool { const bool bIsPublic = InPersistentProperty.bIsPublic; auto& OutClassesProperties = ClassesProperties[bIsPublic ? PropertyType_Public : PropertyType_Private]; FSoftObjectPath(InPersistentProperty.Path).TryLoad(); if (FProperty* Property = TFieldPath<FProperty>(*InPersistentProperty.Path).Get()) { if (const UClass* Class = Property->GetOwnerClass()) { OutClassesProperties.FindOrAdd(Class).Add(Property); if (!InPersistentProperty.ObjectClassFilter.IsEmpty() || !InPersistentProperty.OuterClassFilter.IsEmpty()) { FPropertyFilters& Filters = PropertyFiltersMap[bIsPublic ? PropertyType_Public : PropertyType_Private].FindOrAdd(Property); Filters.ObjectClassFilter.Append(InPersistentProperty.ObjectClassFilter); Filters.OuterClassFilter.Append(InPersistentProperty.OuterClassFilter); } #if WITH_EDITOR // Blueprint variables must be marked as instance editable to support persistence, otherwise in PIE the persisted value // will be reset to default during RerunConstructionScripts. Only affects PIE which reruns construction scripts at runtime. if (Property->HasAnyPropertyFlags(EPropertyFlags::CPF_DisableEditOnInstance) && Cast<UBlueprintGeneratedClass>(Class) != nullptr) { FText WarningMessage = FText::Format(LOCTEXT("InstanceEditableFormat", "Make variable {0} in {1} Instance Editable to support persistence. "), FText::FromName(Property->GetFName()), FText::FromName(Class->GetFName())); FMessageLog MessageLog("LoadErrors"); MessageLog.Warning(WarningMessage)->AddToken(FUObjectToken::Create(Class->GetPackage())); MessageLog.Open(EMessageSeverity::Warning); } #endif return true; } } UE_LOGF(LogLevelStreamingPersistence, Log, "Could not resolve property path %ls.", *InPersistentProperty.Path); return false; };
1982 Объявляет — auto CreateClassDefaultPropertyBag = [this]() { for (int32 AccessSpecifierIndex = 0; AccessSpecifierIndex < PropertyType_Count; ++AccessSpecifierIndex) { EPropertyType AccessSpecifier = EPropertyType(AccessSpecifierIndex); TMap<const UClass*, FInstancedPropertyBag>& ClassesDefaults = ObjectClassToPropertyBag[AccessSpecifier]; for (auto& [Class, ClassProperties] : ClassesProperties[AccessSpecifier]) { check(Class); check(!ClassesDefaults.Contains(Class)); TArray<FPropertyBagPropertyDesc> Descs; ForEachProperty(AccessSpecifier, Class, [&Descs](FProperty* Property) { Descs.Emplace(Property->GetFName(), Property); #if WITH_EDITORONLY_DATA // Get rid of metadata to save memory Descs.Last().MetaData.Empty(); #endif }); FInstancedPropertyBag& PropertyBag = ClassesDefaults.FindOrAdd(Class); PropertyBag.AddProperties(Descs); check(PropertyBag.GetPropertyBagStruct()); } } };
2010 Объявляет — bool bAllPropertiesResolved = true;
2011 Перебор — for (const FLevelStreamingPersistentProperty& PersistentProperty : GetDefault<ULevelStreamingPersistenceSettings>()->Properties)
2013   Обновляет bAllPropertiesResolved операцией &= с FillClassesProperties(PersistentProperty)
2016 Ветка препроцессора — #if WITH_EDITOR
2017   Если (!bAllPropertiesResolved)
2020     Объявляет — FMessageLog MessageLog("LoadErrors");
2021     Объявляет — const FString DocsURL = "https://dev.epicgames.com/community/learning/knowledge-base/r6wl/unreal-engine-world-building-guide#wp-importantchangesin53";
2022     Вызывает MessageLog.Warning(LOCTEXT("InvalidPaths", "LevelStreamingPersistenceSettings in Engine.ini contained invalid property paths: see log.")) ->AddToken(FURLToken::Create(DocsURL, LOCTEXT("DocsLink", "Documentation: World Building Guide")))
2024     Вызывает MessageLog.Open(EMessageSeverity::Warning)
2028 Вызывает CreateClassDefaultPropertyBag()
```

<a id="sym-663171"></a>

## ULevelStreamingPersistentPropertiesInfo::Initialize::__anon690486d21902

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1946 · function

```
bool ULevelStreamingPersistentPropertiesInfo::Initialize::__anon690486d21902(const FLevelStreamingPersistentProperty& InPersistentProperty)
```

Лямбда AST · строки 1946–1980

```
1945 Захват лямбды — [this]
1947 Объявляет — const bool bIsPublic = InPersistentProperty.bIsPublic;
1948 Объявляет — auto& OutClassesProperties = ClassesProperties[bIsPublic ? PropertyType_Public : PropertyType_Private];
1949 Вызывает FSoftObjectPath(InPersistentProperty.Path).TryLoad()
1950 Если (FProperty* Property = TFieldPath<FProperty>(*InPersistentProperty.Path).Get())
1952   Если (const UClass* Class = Property->GetOwnerClass())
1954     Вызывает OutClassesProperties.FindOrAdd(Class).Add(Property)
1956     Если (!InPersistentProperty.ObjectClassFilter.IsEmpty() || !InPersistentProperty.OuterClassFilter.IsEmpty())
1958       Объявляет — FPropertyFilters& Filters = PropertyFiltersMap[bIsPublic ? PropertyType_Public : PropertyType_Private].FindOrAdd(Property);
1959       Вызывает Filters.ObjectClassFilter.Append(InPersistentProperty.ObjectClassFilter)
1960       Вызывает Filters.OuterClassFilter.Append(InPersistentProperty.OuterClassFilter)
1963     Ветка препроцессора — #if WITH_EDITOR
1966       Если (Property->HasAnyPropertyFlags(EPropertyFlags::CPF_DisableEditOnInstance) && Cast<UBlueprintGeneratedClass>(Class) != nullptr)
1968         Объявляет — FText WarningMessage = FText::Format(LOCTEXT("InstanceEditableFormat", "Make variable {0} in {1} Instance Editable to support persistence. "), FText::FromName(Property->GetFName()), FText::FromName(Class->GetFName()));
1969         Объявляет — FMessageLog MessageLog("LoadErrors");
1970         Вызывает MessageLog.Warning(WarningMessage)->AddToken(FUObjectToken::Create(Class->GetPackage()))
1971         Вызывает MessageLog.Open(EMessageSeverity::Warning)
1974     Возвращает true
1978 Вызывает UE_LOGF(LogLevelStreamingPersistence, Log, "Could not resolve property path %ls.", *InPersistentProperty.Path)
1979 Возвращает false
```

<a id="sym-663172"></a>

## ULevelStreamingPersistentPropertiesInfo::Initialize::__anon690486d21a02

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1983 · function

```
ULevelStreamingPersistentPropertiesInfo::Initialize::__anon690486d21a02()
```

Лямбда AST · строки 1983–2008

```
1982 Захват лямбды — [this]
1984 Цикл — for (int32 AccessSpecifierIndex = 0; AccessSpecifierIndex < PropertyType_Count; ++AccessSpecifierIndex)
1986   Объявляет — EPropertyType AccessSpecifier = EPropertyType(AccessSpecifierIndex);
1987   Объявляет — TMap<const UClass*, FInstancedPropertyBag>& ClassesDefaults = ObjectClassToPropertyBag[AccessSpecifier];
1988   Перебор — for (auto& [Class, ClassProperties] : ClassesProperties[AccessSpecifier])
1990     Вызывает check(Class)
1991     Вызывает check(!ClassesDefaults.Contains(Class))
1993     Объявляет — TArray<FPropertyBagPropertyDesc> Descs;
1994     Вызывает ForEachProperty(AccessSpecifier, Class, [&Descs](FProperty* Property) { Descs.Emplace(Property->GetFName(), Property); #if WITH_EDITORONLY_DATA // Get rid of metadata to save memory Descs.Last().MetaData.Empty(); #endif })
2003     Объявляет — FInstancedPropertyBag& PropertyBag = ClassesDefaults.FindOrAdd(Class);
2004     Вызывает PropertyBag.AddProperties(Descs)
2005     Вызывает check(PropertyBag.GetPropertyBagStruct())
```

<a id="sym-663173"></a>

## ULevelStreamingPersistentPropertiesInfo::Initialize::__anon690486d21a02::__anon690486d21b02

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 1995 · function

```
ULevelStreamingPersistentPropertiesInfo::Initialize::__anon690486d21a02::__anon690486d21b02(FProperty* Property)
```

Лямбда AST · строки 1995–2001

```
1994 Захват лямбды — [&Descs]
1996 Вызывает Descs.Emplace(Property->GetFName(), Property)
1997 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1999   Вызывает Descs.Last().MetaData.Empty()
```

<a id="sym-663174"></a>

## ULevelStreamingPersistentPropertiesInfo::GetPropertyBagFromClass

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2031 · function

```
const UPropertyBag * ULevelStreamingPersistentPropertiesInfo::GetPropertyBagFromClass(EPropertyType InAccessSpecifier,const UClass * InClass) const
```

AST · строки 2031–2046

```
2033 Если (ensure(InAccessSpecifier < PropertyType_Count))
2035   Объявляет — const UClass* Class = InClass;
2036   Цикл с условием — while (Class)
2038     Если (const FInstancedPropertyBag* InstancedPropertyBag = ObjectClassToPropertyBag[InAccessSpecifier].Find(Class))
2040       Возвращает InstancedPropertyBag->GetPropertyBagStruct()
2042     Записывает в Class значение Class->GetSuperClass()
2045 Возвращает nullptr
```

<a id="sym-663175"></a>

## ULevelStreamingPersistentPropertiesInfo::HasProperty

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2048 · function

```
bool ULevelStreamingPersistentPropertiesInfo::HasProperty(EPropertyType InAccessSpecifier,const FProperty * InProperty) const
```

AST · строки 2048–2061

```
2050 Если (ensure(InAccessSpecifier < PropertyType_Count))
2052   Если (const UClass* Class = InProperty->GetOwnerClass())
2054     Если (const TSet<FProperty*>* ClassProperties = ClassesProperties[InAccessSpecifier].Find(Class))
2056       Возвращает ClassProperties->Contains(InProperty)
2060 Возвращает false
```

<a id="sym-663176"></a>

## ULevelStreamingPersistentPropertiesInfo::ForEachProperty

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2063 · function

```
void ULevelStreamingPersistentPropertiesInfo::ForEachProperty(EPropertyType InAccessSpecifier,const UClass * InClass,TFunctionRef<void (FProperty *)> Func) const
```

AST · строки 2063–2080

```
2065 Если (ensure(InAccessSpecifier < PropertyType_Count))
2067   Объявляет — const UClass* Class = InClass;
2068   Цикл с условием — while (Class)
2070     Если (const TSet<FProperty*>* ClassProperties = ClassesProperties[InAccessSpecifier].Find(Class))
2072       Перебор — for (FProperty* Property : *ClassProperties)
2074         Вызывает Func(Property)
2077     Записывает в Class значение Class->GetSuperClass()
```

<a id="sym-663177"></a>

## ULevelStreamingPersistentPropertiesInfo::HasProperties

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2082 · function

```
bool ULevelStreamingPersistentPropertiesInfo::HasProperties(EPropertyType InAccessSpecifier,const UClass * InClass) const
```

AST · строки 2082–2097

```
2084 Если (ensure(InAccessSpecifier < PropertyType_Count))
2086   Объявляет — const UClass* Class = InClass;
2087   Цикл с условием — while (Class)
2089     Если (ClassesProperties[InAccessSpecifier].Contains(Class))
2091       Возвращает true
2093     Записывает в Class значение Class->GetSuperClass()
2096 Возвращает false
```

<a id="sym-663178"></a>

## LSPMConsoleCommandHelper::GetValueFromString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2107 · function

```
bool LSPMConsoleCommandHelper::GetValueFromString(const FString & InPropertyValue,PropertyType & OutResult)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2107–2107

```
2107 Возвращает false
```

<a id="sym-663179"></a>

## LSPMConsoleCommandHelper::GetValueToString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2110 · function

```
FString LSPMConsoleCommandHelper::GetValueToString(const PropertyType & InPropertyValue)
```

AST · строки 2110–2110

```
2110 Возвращает FString(TEXT("<unknown>"))
```

<a id="sym-663180"></a>

## LSPMConsoleCommandHelper::TrySetPropertyValueFromString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2113 · function

```
bool LSPMConsoleCommandHelper::TrySetPropertyValueFromString(ULevelStreamingPersistenceManager * InLevelStreamingPersistenceManager,const FString & InObjectPath,const FName InPropertyName,const FString & InPropertyValue)
```

AST · строки 2113–2130

```
2115 Объявляет — PropertyType ValueFromString;
2116 Если (GetValueFromString(InPropertyValue, ValueFromString))
2118   Если (InLevelStreamingPersistenceManager->TrySetPropertyValue(InObjectPath, InPropertyName, ValueFromString))
2120     Объявляет — PropertyType Result;
2121     Если (InLevelStreamingPersistenceManager->GetPropertyValue(InObjectPath, InPropertyName, Result))
2123       Объявляет — FString ResultToString = GetValueToString(Result);
2124       Вызывает UE_LOGF(LogLevelStreamingPersistence, Log, "SetPropertyValue succeded : Property[%ls] = %ls for object %ls", *InPropertyName.ToString(), *ResultToString, *InObjectPath)
2125       Возвращает true
2129 Возвращает false
```

<a id="sym-663181"></a>

## LSPMConsoleCommandHelper::GetPropertyValueAsString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2133 · function

```
bool LSPMConsoleCommandHelper::GetPropertyValueAsString(ULevelStreamingPersistenceManager * InLevelStreamingPersistenceManager,const FString & InObjectPath,const FName InPropertyName,FString & OutPropertyValue)
```

AST · строки 2133–2143

```
2135 Объявляет — PropertyType Result;
2136 Если (InLevelStreamingPersistenceManager->GetPropertyValue(InObjectPath, InPropertyName, Result))
2138   Записывает в OutPropertyValue значение GetValueToString(Result)
2139   Вызывает UE_LOGF(LogLevelStreamingPersistence, Log, "GetPropertyValue succeded : Property[%ls] = %ls for object %ls", *InPropertyName.ToString(), *OutPropertyValue, *InObjectPath)
2140   Возвращает true
2142 Возвращает false
```

<a id="sym-663182"></a>

## LSPMConsoleCommandHelper::GetValueFromString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2145 · function

```
bool LSPMConsoleCommandHelper::GetValueFromString(const FString & InPropertyValue,bool & OutResult)
```

AST · строки 2145–2145

```
2145 Записывает в OutResult значение InPropertyValue.ToBool()
2145 Возвращает true
```

<a id="sym-663183"></a>

## LSPMConsoleCommandHelper::GetValueFromString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2146 · function

```
bool LSPMConsoleCommandHelper::GetValueFromString(const FString & InPropertyValue,int32 & OutResult)
```

AST · строки 2146–2146

```
2146 Вызывает LexFromString(OutResult, *InPropertyValue)
2146 Возвращает true
```

<a id="sym-663184"></a>

## LSPMConsoleCommandHelper::GetValueFromString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2147 · function

```
bool LSPMConsoleCommandHelper::GetValueFromString(const FString & InPropertyValue,int64 & OutResult)
```

AST · строки 2147–2147

```
2147 Вызывает LexFromString(OutResult, *InPropertyValue)
2147 Возвращает true
```

<a id="sym-663185"></a>

## LSPMConsoleCommandHelper::GetValueFromString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2148 · function

```
bool LSPMConsoleCommandHelper::GetValueFromString(const FString & InPropertyValue,float & OutResult)
```

AST · строки 2148–2148

```
2148 Вызывает LexFromString(OutResult, *InPropertyValue)
2148 Возвращает true
```

<a id="sym-663186"></a>

## LSPMConsoleCommandHelper::GetValueFromString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2149 · function

```
bool LSPMConsoleCommandHelper::GetValueFromString(const FString & InPropertyValue,double & OutResult)
```

AST · строки 2149–2149

```
2149 Вызывает LexFromString(OutResult, *InPropertyValue)
2149 Возвращает true
```

<a id="sym-663187"></a>

## LSPMConsoleCommandHelper::GetValueFromString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2150 · function

```
bool LSPMConsoleCommandHelper::GetValueFromString(const FString & InPropertyValue,FName & OutResult)
```

AST · строки 2150–2150

```
2150 Записывает в OutResult значение FName(InPropertyValue)
2150 Возвращает true
```

<a id="sym-663188"></a>

## LSPMConsoleCommandHelper::GetValueFromString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2151 · function

```
bool LSPMConsoleCommandHelper::GetValueFromString(const FString & InPropertyValue,FString & OutResult)
```

AST · строки 2151–2151

```
2151 Записывает в OutResult значение InPropertyValue
2151 Возвращает true
```

<a id="sym-663189"></a>

## LSPMConsoleCommandHelper::GetValueFromString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2152 · function

```
bool LSPMConsoleCommandHelper::GetValueFromString(const FString & InPropertyValue,FText & OutResult)
```

AST · строки 2152–2152

```
2152 Записывает в OutResult значение FText::FromString(InPropertyValue)
2152 Возвращает true
```

<a id="sym-663190"></a>

## LSPMConsoleCommandHelper::GetValueFromString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2153 · function

```
bool LSPMConsoleCommandHelper::GetValueFromString(const FString & InPropertyValue,FVector & OutResult)
```

Возвращает результат OutResult.InitFromString с аргументами InPropertyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2153–2153

```
2153 Возвращает OutResult.InitFromString(InPropertyValue)
```

<a id="sym-663191"></a>

## LSPMConsoleCommandHelper::GetValueFromString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2154 · function

```
bool LSPMConsoleCommandHelper::GetValueFromString(const FString & InPropertyValue,FRotator & OutResult)
```

Возвращает результат OutResult.InitFromString с аргументами InPropertyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2154–2154

```
2154 Возвращает OutResult.InitFromString(InPropertyValue)
```

<a id="sym-663192"></a>

## LSPMConsoleCommandHelper::GetValueFromString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2155 · function

```
bool LSPMConsoleCommandHelper::GetValueFromString(const FString & InPropertyValue,FTransform & OutResult)
```

Возвращает результат OutResult.InitFromString с аргументами InPropertyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2155–2155

```
2155 Возвращает OutResult.InitFromString(InPropertyValue)
```

<a id="sym-663193"></a>

## LSPMConsoleCommandHelper::GetValueFromString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2156 · function

```
bool LSPMConsoleCommandHelper::GetValueFromString(const FString & InPropertyValue,FColor & OutResult)
```

Возвращает результат OutResult.InitFromString с аргументами InPropertyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2156–2156

```
2156 Возвращает OutResult.InitFromString(InPropertyValue)
```

<a id="sym-663194"></a>

## LSPMConsoleCommandHelper::GetValueFromString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2157 · function

```
bool LSPMConsoleCommandHelper::GetValueFromString(const FString & InPropertyValue,FLinearColor & OutResult)
```

Возвращает результат OutResult.InitFromString с аргументами InPropertyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2157–2157

```
2157 Возвращает OutResult.InitFromString(InPropertyValue)
```

<a id="sym-663195"></a>

## LSPMConsoleCommandHelper::GetValueToString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2159 · function

```
FString LSPMConsoleCommandHelper::GetValueToString(const bool & InPropertyValue)
```

Возвращает результат LexToString с аргументами InPropertyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2159–2159

```
2159 Возвращает LexToString(InPropertyValue)
```

<a id="sym-663196"></a>

## LSPMConsoleCommandHelper::GetValueToString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2160 · function

```
FString LSPMConsoleCommandHelper::GetValueToString(const int32 & InPropertyValue)
```

Возвращает результат LexToString с аргументами InPropertyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2160–2160

```
2160 Возвращает LexToString(InPropertyValue)
```

<a id="sym-663197"></a>

## LSPMConsoleCommandHelper::GetValueToString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2161 · function

```
FString LSPMConsoleCommandHelper::GetValueToString(const int64 & InPropertyValue)
```

Возвращает результат LexToString с аргументами InPropertyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2161–2161

```
2161 Возвращает LexToString(InPropertyValue)
```

<a id="sym-663198"></a>

## LSPMConsoleCommandHelper::GetValueToString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2162 · function

```
FString LSPMConsoleCommandHelper::GetValueToString(const float & InPropertyValue)
```

Возвращает результат LexToString с аргументами InPropertyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2162–2162

```
2162 Возвращает LexToString(InPropertyValue)
```

<a id="sym-663199"></a>

## LSPMConsoleCommandHelper::GetValueToString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2163 · function

```
FString LSPMConsoleCommandHelper::GetValueToString(const double & InPropertyValue)
```

Возвращает результат LexToString с аргументами InPropertyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2163–2163

```
2163 Возвращает LexToString(InPropertyValue)
```

<a id="sym-663200"></a>

## LSPMConsoleCommandHelper::GetValueToString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2164 · function

```
FString LSPMConsoleCommandHelper::GetValueToString(const FName & InPropertyValue)
```

Возвращает результат InPropertyValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2164–2164

```
2164 Возвращает InPropertyValue.ToString()
```

<a id="sym-663201"></a>

## LSPMConsoleCommandHelper::GetValueToString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2165 · function

```
FString LSPMConsoleCommandHelper::GetValueToString(const FString & InPropertyValue)
```

AST · строки 2165–2165

```
2165 Возвращает InPropertyValue
```

<a id="sym-663202"></a>

## LSPMConsoleCommandHelper::GetValueToString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2166 · function

```
FString LSPMConsoleCommandHelper::GetValueToString(const FText & InPropertyValue)
```

Возвращает результат InPropertyValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2166–2166

```
2166 Возвращает InPropertyValue.ToString()
```

<a id="sym-663203"></a>

## LSPMConsoleCommandHelper::GetValueToString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2167 · function

```
FString LSPMConsoleCommandHelper::GetValueToString(const FVector & InPropertyValue)
```

Возвращает результат InPropertyValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2167–2167

```
2167 Возвращает InPropertyValue.ToString()
```

<a id="sym-663204"></a>

## LSPMConsoleCommandHelper::GetValueToString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2168 · function

```
FString LSPMConsoleCommandHelper::GetValueToString(const FRotator & InPropertyValue)
```

Возвращает результат InPropertyValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2168–2168

```
2168 Возвращает InPropertyValue.ToString()
```

<a id="sym-663205"></a>

## LSPMConsoleCommandHelper::GetValueToString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2169 · function

```
FString LSPMConsoleCommandHelper::GetValueToString(const FTransform & InPropertyValue)
```

Возвращает результат InPropertyValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2169–2169

```
2169 Возвращает InPropertyValue.ToString()
```

<a id="sym-663206"></a>

## LSPMConsoleCommandHelper::GetValueToString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2170 · function

```
FString LSPMConsoleCommandHelper::GetValueToString(const FColor & InPropertyValue)
```

Возвращает результат InPropertyValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2170–2170

```
2170 Возвращает InPropertyValue.ToString()
```

<a id="sym-663207"></a>

## LSPMConsoleCommandHelper::GetValueToString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2171 · function

```
FString LSPMConsoleCommandHelper::GetValueToString(const FLinearColor & InPropertyValue)
```

Возвращает результат InPropertyValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2171–2171

```
2171 Возвращает InPropertyValue.ToString()
```

<a id="sym-663208"></a>

## LSPMConsoleCommandHelper::GetFilename

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2173 · function

```
FString LSPMConsoleCommandHelper::GetFilename(UWorld * InWorld)
```

AST · строки 2173–2177

```
2175 Объявляет — FString Filename = FPaths::ProjectSavedDir() / TEXT("LevelStreamingPersistence") / FString::Printf(TEXT("LevelStreamingPersistence-%s.bin"), *InWorld->GetName());
2176 Возвращает Filename
```

<a id="sym-663209"></a>

## LSPMConsoleCommandHelper::ForEachLevelStreamingPersistenceManager

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2179 · function

```
void LSPMConsoleCommandHelper::ForEachLevelStreamingPersistenceManager(TFunctionRef<bool (ULevelStreamingPersistenceManager *)> Func)
```

AST · строки 2179–2195

```
2181 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
2183   Объявляет — UWorld* World = Context.World();
2184   Если (World && World->IsGameWorld())
2186     Если (ULevelStreamingPersistenceManager* LevelStreamingPersistenceManager = World->GetSubsystem<ULevelStreamingPersistenceManager>())
2188       Если (!Func(LevelStreamingPersistenceManager))
2190         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-663210"></a>

## __anon690486d21c02

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2203 · function

```
__anon690486d21c02(const TArray<FString>& Args)
```

Лямбда AST · строки 2203–2209

```
2202 Захват лямбды — []
2204 Вызывает LSPMConsoleCommandHelper::ForEachLevelStreamingPersistenceManager([](ULevelStreamingPersistenceManager* Manager) { Manager->DumpContent(); return true; })
```

<a id="sym-663211"></a>

## __anon690486d21c02::__anon690486d21d02

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2205 · function

```
__anon690486d21c02::__anon690486d21d02(ULevelStreamingPersistenceManager* Manager)
```

Лямбда AST · строки 2205–2208

```
2204 Захват лямбды — []
2206 Вызывает Manager->DumpContent()
2207 Возвращает true
```

<a id="sym-663212"></a>

## __anon690486d21e02

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2216 · function

```
__anon690486d21e02(const TArray<FString>& InArgs)
```

Лямбда AST · строки 2216–2255

```
2215 Захват лямбды — []
2217 Если (InArgs.Num() < 3)
2219   Завершает вызов без значения
2222 Вызывает LSPMConsoleCommandHelper::ForEachLevelStreamingPersistenceManager([&InArgs](ULevelStreamingPersistenceManager* Manager) { const FString& ObjectPath = InArgs[0]; const FName PropertyName = FName(InArgs[1]); const FString& PropertyValue = InArgs[2]; if (LSPMConsoleCommandHelper::TrySetPropertyValueFromString<bool>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<int32>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<int64>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<float>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<double>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<FName>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<FString>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<FText>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<FVector>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<FRotator>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<FTransform>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<FColor>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<FLinearColor>(Manager, ObjectPath, PropertyName, PropertyValue)) { return false; } else if (Manager->TrySetPropertyValueFromString(ObjectPath, PropertyName, PropertyValue)) { FString Result; if (Manager->GetPropertyValueAsString(ObjectPath, PropertyName, Result)) { UE_LOGF(LogLevelStreamingPersistence, Log, "GetPropertyValueAsString succeded : Property[%ls] = %ls for object %ls", *PropertyName.ToString(), *Result, *ObjectPath); return false; } } return true; })
```

<a id="sym-663213"></a>

## __anon690486d21e02::__anon690486d21f02

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2223 · function

```
__anon690486d21e02::__anon690486d21f02(ULevelStreamingPersistenceManager* Manager)
```

Лямбда AST · строки 2223–2254

```
2222 Захват лямбды — [&InArgs]
2224 Объявляет — const FString& ObjectPath = InArgs[0];
2225 Объявляет — const FName PropertyName = FName(InArgs[1]);
2226 Объявляет — const FString& PropertyValue = InArgs[2];
2228 Если (LSPMConsoleCommandHelper::TrySetPropertyValueFromString<bool>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<int32>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<int64>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<float>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<double>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<FName>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<FString>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<FText>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<FVector>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<FRotator>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<FTransform>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<FColor>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::TrySetPropertyValueFromString<FLinearColor>(Manager, ObjectPath, PropertyName, PropertyValue))
2242   Возвращает false
2244 Иначе
2244   Если (Manager->TrySetPropertyValueFromString(ObjectPath, PropertyName, PropertyValue))
2246     Объявляет — FString Result;
2247     Если (Manager->GetPropertyValueAsString(ObjectPath, PropertyName, Result))
2249       Вызывает UE_LOGF(LogLevelStreamingPersistence, Log, "GetPropertyValueAsString succeded : Property[%ls] = %ls for object %ls", *PropertyName.ToString(), *Result, *ObjectPath)
2250       Возвращает false
2253 Возвращает true
```

<a id="sym-663214"></a>

## __anon690486d22002

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2262 · function

```
__anon690486d22002(const TArray<FString>& InArgs)
```

Лямбда AST · строки 2262–2301

```
2261 Захват лямбды — []
2263 Если (InArgs.Num() < 2)
2265   Завершает вызов без значения
2268 Вызывает LSPMConsoleCommandHelper::ForEachLevelStreamingPersistenceManager([&InArgs](ULevelStreamingPersistenceManager* Manager) { const FString& ObjectPath = InArgs[0]; const FName PropertyName = FName(InArgs[1]); FString PropertyValue; if (LSPMConsoleCommandHelper::GetPropertyValueAsString<bool>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<int32>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<int64>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<float>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<double>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<FName>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<FString>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<FText>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<FVector>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<FRotator>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<FTransform>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<FColor>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<FLinearColor>(Manager, ObjectPath, PropertyName, PropertyValue)) { return false; } else { FString Result; if (Manager->GetPropertyValueAsString(ObjectPath, PropertyName, Result)) { UE_LOGF(LogLevelStreamingPersistence, Log, "GetPropertyValueAsString succeded : Property[%ls] = %ls for object %ls", *PropertyName.ToString(), *Result, *ObjectPath); return false; } } return true; })
```

<a id="sym-663215"></a>

## __anon690486d22002::__anon690486d22102

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2269 · function

```
__anon690486d22002::__anon690486d22102(ULevelStreamingPersistenceManager* Manager)
```

Лямбда AST · строки 2269–2300

```
2268 Захват лямбды — [&InArgs]
2270 Объявляет — const FString& ObjectPath = InArgs[0];
2271 Объявляет — const FName PropertyName = FName(InArgs[1]);
2273 Объявляет — FString PropertyValue;
2274 Если (LSPMConsoleCommandHelper::GetPropertyValueAsString<bool>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<int32>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<int64>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<float>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<double>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<FName>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<FString>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<FText>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<FVector>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<FRotator>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<FTransform>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<FColor>(Manager, ObjectPath, PropertyName, PropertyValue) || LSPMConsoleCommandHelper::GetPropertyValueAsString<FLinearColor>(Manager, ObjectPath, PropertyName, PropertyValue))
2288   Возвращает false
2290 Иначе
2292   Объявляет — FString Result;
2293   Если (Manager->GetPropertyValueAsString(ObjectPath, PropertyName, Result))
2295     Вызывает UE_LOGF(LogLevelStreamingPersistence, Log, "GetPropertyValueAsString succeded : Property[%ls] = %ls for object %ls", *PropertyName.ToString(), *Result, *ObjectPath)
2296     Возвращает false
2299 Возвращает true
```

<a id="sym-663216"></a>

## __anon690486d22202

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2308 · function

```
__anon690486d22202(const TArray<FString>& Args)
```

Лямбда AST · строки 2308–2325

```
2307 Захват лямбды — []
2309 Вызывает LSPMConsoleCommandHelper::ForEachLevelStreamingPersistenceManager([](ULevelStreamingPersistenceManager* Manager) { FString Filename = LSPMConsoleCommandHelper::GetFilename(Manager->GetWorld()); TUniquePtr<FArchive> FileWriter = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*Filename)); if (FileWriter.IsValid()) { TArray<uint8> Payload; if (Manager->SerializeTo(Payload)) { UE_LOGF(LogLevelStreamingPersistence, Log, "SaveToFile %ls succeeded", *Filename); *FileWriter << Payload; return false; } } return true; })
```

<a id="sym-663217"></a>

## __anon690486d22202::__anon690486d22302

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2310 · function

```
__anon690486d22202::__anon690486d22302(ULevelStreamingPersistenceManager* Manager)
```

Лямбда AST · строки 2310–2324

```
2309 Захват лямбды — []
2311 Объявляет — FString Filename = LSPMConsoleCommandHelper::GetFilename(Manager->GetWorld());
2312 Объявляет — TUniquePtr<FArchive> FileWriter = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*Filename));
2313 Если (FileWriter.IsValid())
2315   Объявляет — TArray<uint8> Payload;
2316   Если (Manager->SerializeTo(Payload))
2318     Вызывает UE_LOGF(LogLevelStreamingPersistence, Log, "SaveToFile %ls succeeded", *Filename)
2319     Операция — *FileWriter << Payload
2320     Возвращает false
2323 Возвращает true
```

<a id="sym-663218"></a>

## __anon690486d22402

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2332 · function

```
__anon690486d22402(const TArray<FString>& Args)
```

Лямбда AST · строки 2332–2349

```
2331 Захват лямбды — []
2333 Вызывает LSPMConsoleCommandHelper::ForEachLevelStreamingPersistenceManager([](ULevelStreamingPersistenceManager* Manager) { FString Filename = LSPMConsoleCommandHelper::GetFilename(Manager->GetWorld()); TUniquePtr<FArchive> FileReader = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*Filename)); if (FileReader.IsValid()) { TArray<uint8> Payload; *FileReader << Payload; if (Manager->InitializeFrom(Payload)) { UE_LOGF(LogLevelStreamingPersistence, Log, "LoadFromFile %ls succeeded", *Filename); return false; } } return true; })
```

<a id="sym-663219"></a>

## __anon690486d22402::__anon690486d22502

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceManager.cpp, строка 2334 · function

```
__anon690486d22402::__anon690486d22502(ULevelStreamingPersistenceManager* Manager)
```

Лямбда AST · строки 2334–2348

```
2333 Захват лямбды — []
2335 Объявляет — FString Filename = LSPMConsoleCommandHelper::GetFilename(Manager->GetWorld());
2336 Объявляет — TUniquePtr<FArchive> FileReader = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*Filename));
2337 Если (FileReader.IsValid())
2339   Объявляет — TArray<uint8> Payload;
2340   Операция — *FileReader << Payload
2341   Если (Manager->InitializeFrom(Payload))
2343     Вызывает UE_LOGF(LogLevelStreamingPersistence, Log, "LoadFromFile %ls succeeded", *Filename)
2344     Возвращает false
2347 Возвращает true
```

<a id="sym-663220"></a>

## FLevelStreamingPersistenceModule::StartupModule

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceModule.cpp, строка 8 · function

```
void FLevelStreamingPersistenceModule::StartupModule()
```

Границы Ctags · строки 8–8

```
8 Пустое тело функции.
```

<a id="sym-663221"></a>

## FLevelStreamingPersistenceModule::ShutdownModule

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceModule.cpp, строка 9 · function

```
void FLevelStreamingPersistenceModule::ShutdownModule()
```

Границы Ctags · строки 9–9

```
9 Пустое тело функции.
```

<a id="sym-663222"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceModule.cpp, строка 12 · prototype

```
IMPLEMENT_MODULE(FLevelStreamingPersistenceModule,LevelStreamingPersistence)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-663223"></a>

## ULevelStreamingPersistenceSettings::ULevelStreamingPersistenceSettings

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceSettings.cpp, строка 7 · function

```
ULevelStreamingPersistenceSettings::ULevelStreamingPersistenceSettings()
```

AST · строки 7–13

```
9 Ветка препроцессора — #if WITH_EDITOR
10   Вызывает PropertyOwningClassFilter.Add(AActor::StaticClass()->GetPathName())
11   Вызывает PropertyOwningClassFilter.Add(UActorComponent::StaticClass()->GetPathName())
```

<a id="sym-663224"></a>

## ULevelStreamingPersistenceSettings::ShouldPersistRuntimeActorClass

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceSettings.cpp, строка 15 · function

```
bool ULevelStreamingPersistenceSettings::ShouldPersistRuntimeActorClass(TSubclassOf<AActor> Class) const
```

AST · строки 15–27

```
17 Объявляет — UClass* SuperClass = Class;
18 Цикл с условием — while (SuperClass && SuperClass != UObject::StaticClass())
20   Если (RuntimeRespawnedActorClasses.Contains(SuperClass))
22     Возвращает true
24   Записывает в SuperClass значение SuperClass->GetSuperClass()
26 Возвращает false
```

<a id="sym-663225"></a>

## ULevelStreamingPersistenceSettings::ShouldPersistActorDestruction

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceSettings.cpp, строка 29 · function

```
bool ULevelStreamingPersistenceSettings::ShouldPersistActorDestruction(const AActor * Actor) const
```

AST · строки 29–46

```
31 Если (bPersistAllActorDestruction)
33   Возвращает true
36 Объявляет — UClass* SuperClass = Actor ? Actor->GetClass() : nullptr;
37 Цикл с условием — while (SuperClass && SuperClass != UObject::StaticClass())
39   Если (PersistedActorDestructionAllowList.Contains(SuperClass))
41     Возвращает true
43   Записывает в SuperClass значение SuperClass->GetSuperClass()
45 Возвращает false
```

<a id="sym-663226"></a>

## ULevelStreamingPersistenceSettings::ListClassProperties

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistenceSettings.cpp, строка 49 · function

```
TArray<FString> ULevelStreamingPersistenceSettings::ListClassProperties()
```

AST · строки 49–72

```
51 Объявляет — TSet<FString> Options;
52 Перебор — for (const FSoftClassPath& ClassPath : PropertyOwningClassFilter)
54   Если (UClass* Class = ClassPath.TryLoadClass<UObject>())
56     Цикл — for (TFieldIterator<FProperty> PropertyIt(Class, EFieldIterationFlags::None); PropertyIt; ++PropertyIt)
61       Если (!PropertyIt->HasAnyPropertyFlags(CPF_DisableEditOnInstance))
63         Вызывает Options.Add(PropertyIt->GetPathName())
69 Объявляет — TArray<FString> OptionsSorted = Options.Array();
70 Вызывает OptionsSorted.Sort()
71 Возвращает OptionsSorted
```

<a id="sym-663227"></a>

## FLevelStreamingPersistentObjectPropertyBag::FLevelStreamingPersistentObjectPropertyBag

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 8 · function

```
FLevelStreamingPersistentObjectPropertyBag::FLevelStreamingPersistentObjectPropertyBag(FLevelStreamingPersistentObjectPropertyBag && InOther)
```

AST · строки 8–11

```
9 Инициализирует — : PropertyBag(MoveTemp(InOther.PropertyBag))
10 Пустое тело функции.
```

<a id="sym-663228"></a>

## FLevelStreamingPersistentObjectPropertyBag::Initialize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 13 · function

```
bool FLevelStreamingPersistentObjectPropertyBag::Initialize(TFunctionRef<const UPropertyBag * ()> InFunc)
```

AST · строки 13–29

```
15 Если (IsValid())
17   Возвращает true
19 Иначе
21   Объявляет — const UPropertyBag* DefaultClass = InFunc();
22   Если (ensure(DefaultClass))
24     Вызывает PropertyBag.InitializeFromBagStruct(DefaultClass)
25     Возвращает true
28 Возвращает false
```

<a id="sym-663229"></a>

## FLevelStreamingPersistentObjectPropertyBag::FindPropertyByName

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 31 · function

```
const FProperty * FLevelStreamingPersistentObjectPropertyBag::FindPropertyByName(const FName InPropertyName) const
```

AST · строки 31–35

```
33 Объявляет — const FPropertyBagPropertyDesc* Desc = PropertyBag.FindPropertyDescByName(InPropertyName);
34 Возвращает Desc ? Desc->CachedProperty : nullptr
```

<a id="sym-663230"></a>

## FLevelStreamingPersistentObjectPropertyBag::ComparePropertyValueWithObject

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 37 · function

```
bool FLevelStreamingPersistentObjectPropertyBag::ComparePropertyValueWithObject(const UObject * InObject,const FProperty * InObjectProperty,bool & bOutIsIdentical) const
```

AST · строки 37–50

```
39 Вызывает check(IsValid())
40 Записывает в bOutIsIdentical значение false
41 Объявляет — const FProperty* BagProperty = InObjectProperty ? FindPropertyByName(InObjectProperty->GetFName()) : nullptr;
42 Если (!BagProperty || !PropertyAccessUtil::ArePropertiesCompatible(BagProperty, InObjectProperty))
44   Возвращает false
46 Объявляет — const void* ObjectValue = InObjectProperty->ContainerPtrToValuePtr<void>(InObject);
47 Объявляет — const void* BagValue = BagProperty->ContainerPtrToValuePtr<void>(PropertyBag.GetValue().GetMemory());
48 Записывает в bOutIsIdentical значение PropertyAccessUtil::IsSinglePropertyIdentical(InObjectProperty, ObjectValue, BagProperty, BagValue)
49 Возвращает true
```

<a id="sym-663231"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetCompatibleProperty

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 52 · function

```
const FProperty * FLevelStreamingPersistentObjectPropertyBag::GetCompatibleProperty(const FProperty * InObjectProperty) const
```

AST · строки 52–66

```
54 Вызывает check(IsValid())
55 Объявляет — const FProperty* BagProperty = InObjectProperty ? FindPropertyByName(InObjectProperty->GetFName()) : nullptr;
56 Если (!BagProperty)
58   Возвращает nullptr
61 Если (PropertyAccessUtil::ArePropertiesCompatible(BagProperty, InObjectProperty))
63   Возвращает BagProperty
65 Возвращает nullptr
```

<a id="sym-663232"></a>

## FLevelStreamingPersistentObjectPropertyBag::CopyPropertyValueFromObject

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 68 · function

```
const FProperty * FLevelStreamingPersistentObjectPropertyBag::CopyPropertyValueFromObject(const UObject * InObject,const FProperty * InObjectProperty)
```

AST · строки 68–89

```
70 Вызывает check(IsValid())
71 Объявляет — const FProperty* BagProperty = InObjectProperty ? FindPropertyByName(InObjectProperty->GetFName()) : nullptr;
72 Если (!BagProperty)
74   Возвращает nullptr
77 Объявляет — const void* BagValue = BagProperty->ContainerPtrToValuePtr<void>(PropertyBag.GetValue().GetMemory());
78 Объявляет — EPropertyAccessResultFlags Result = PropertyAccessUtil::GetPropertyValue_Object(InObjectProperty, InObject, BagProperty, const_cast<void*>(BagValue), INDEX_NONE);
79 Если (Result == EPropertyAccessResultFlags::Success)
81   Возвращает BagProperty
83 Иначе
86   Вызывает UE_LOGF(LogLevelStreamingPersistence, Warning, "Failed to copy public property '%ls' from object '%ls'. Is the property Instance Editable?", *InObjectProperty->GetName(), *InObject->GetName())
87   Возвращает nullptr
```

<a id="sym-663233"></a>

## FLevelStreamingPersistentObjectPropertyBag::CopyPropertyValueFromPropertyBag

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 91 · function

```
const FProperty * FLevelStreamingPersistentObjectPropertyBag::CopyPropertyValueFromPropertyBag(const FLevelStreamingPersistentObjectPropertyBag & InSourcePropertyBag,const FProperty * InSourceProperty)
```

AST · строки 91–103

```
93 Вызывает check(IsValid())
94 Объявляет — const FProperty* TargetBagProperty = InSourceProperty ? FindPropertyByName(InSourceProperty->GetFName()) : nullptr;
95 Если (!TargetBagProperty)
97   Возвращает nullptr
100 Объявляет — const void* TargetBagValue = TargetBagProperty->ContainerPtrToValuePtr<void>(PropertyBag.GetValue().GetMemory());
101 Объявляет — EPropertyAccessResultFlags Result = PropertyAccessUtil::GetPropertyValue_InContainer(InSourceProperty, InSourcePropertyBag.PropertyBag.GetValue().GetMemory(), TargetBagProperty, const_cast<void*>(TargetBagValue), INDEX_NONE);
102 Возвращает (Result == EPropertyAccessResultFlags::Success) ? TargetBagProperty : nullptr
```

<a id="sym-663234"></a>

## FLevelStreamingPersistentObjectPropertyBag::CopyPropertyValueToObject

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 105 · function

```
const FProperty * FLevelStreamingPersistentObjectPropertyBag::CopyPropertyValueToObject(UObject * InObject,const FProperty * InObjectProperty) const
```

AST · строки 105–116

```
107 Вызывает check(IsValid())
108 Объявляет — const FProperty* BagProperty = ::IsValid(InObject) && InObjectProperty ? FindPropertyByName(InObjectProperty->GetFName()) : nullptr;
109 Если (!BagProperty)
111   Возвращает nullptr
113 Объявляет — const void* ObjectValue = InObjectProperty->ContainerPtrToValuePtr<void>(InObject);
114 Объявляет — EPropertyAccessResultFlags Result = PropertyAccessUtil::GetPropertyValue_InContainer(BagProperty, PropertyBag.GetValue().GetMemory(), InObjectProperty, const_cast<void*>(ObjectValue), INDEX_NONE);
115 Возвращает (Result == EPropertyAccessResultFlags::Success) ? BagProperty : nullptr
```

<a id="sym-663235"></a>

## FLevelStreamingPersistentObjectPropertyBag::ForEachProperty

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 118 · function

```
void FLevelStreamingPersistentObjectPropertyBag::ForEachProperty(TFunctionRef<void (const FProperty *)> Func) const
```

AST · строки 118–128

```
120 Вызывает check(IsValid())
121 Перебор — for (const FPropertyBagPropertyDesc& SourceDesc : PropertyBag.GetPropertyBagStruct()->GetPropertyDescs())
123   Если (const FProperty* Property = SourceDesc.CachedProperty)
125     Вызывает Func(Property)
```

<a id="sym-663236"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetPropertyValueAsString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 130 · function

```
bool FLevelStreamingPersistentObjectPropertyBag::GetPropertyValueAsString(const FName InPropertyName,FString & OutPropertyValueAsString) const
```

AST · строки 130–137

```
132 Если (const FProperty* Property = IsValid() ? FindPropertyByName(InPropertyName) : nullptr)
134   Возвращает PropertyPathHelpers::GetPropertyValueAsString(const_cast<uint8*>(PropertyBag.GetValue().GetMemory()), const_cast<UPropertyBag*>(GetPropertyBagStruct()), InPropertyName.ToString(), OutPropertyValueAsString)
136 Возвращает false
```

<a id="sym-663237"></a>

## FLevelStreamingPersistentObjectPropertyBag::SetPropertyValueFromString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 139 · function

```
bool FLevelStreamingPersistentObjectPropertyBag::SetPropertyValueFromString(const FName InPropertyName,const FString & InPropertyValue)
```

AST · строки 139–146

```
141 Если (const FProperty* Property = IsValid() ? FindPropertyByName(InPropertyName) : nullptr)
143   Возвращает PropertyPathHelpers::SetPropertyValueFromString(const_cast<uint8*>(PropertyBag.GetValue().GetMemory()), const_cast<UPropertyBag*>(GetPropertyBagStruct()), InPropertyName.ToString(), InPropertyValue)
145 Возвращает false
```

<a id="sym-663238"></a>

## FLevelStreamingPersistentObjectPropertyBag::DumpContent

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 148 · function

```
void FLevelStreamingPersistentObjectPropertyBag::DumpContent(TFunctionRef<void (const FProperty *,const FString &)> Func,const TArray<const FProperty * > * InDumpProperties)
```

AST · строки 148–173

```
150 Объявляет — auto DumpProperty = [this, &Func](const FProperty* Property) { FString PropertyValue; if (GetPropertyValueAsString(Property->GetFName(), PropertyValue)) { Func(Property, *PropertyValue); } };
159 Если (InDumpProperties)
161   Перебор — for (const FProperty* Property : *InDumpProperties)
163     Вызывает DumpProperty(Property)
166 Иначе
168   Вызывает ForEachProperty([this, &DumpProperty](const FProperty* Property) { DumpProperty(Property); })
```

<a id="sym-663239"></a>

## FLevelStreamingPersistentObjectPropertyBag::DumpContent::__anon6a63ce690102

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 151 · function

```
FLevelStreamingPersistentObjectPropertyBag::DumpContent::__anon6a63ce690102(const FProperty* Property)
```

Лямбда AST · строки 151–157

```
150 Захват лямбды — [this, &Func]
152 Объявляет — FString PropertyValue;
153 Если (GetPropertyValueAsString(Property->GetFName(), PropertyValue))
155   Вызывает Func(Property, *PropertyValue)
```

<a id="sym-663240"></a>

## FLevelStreamingPersistentObjectPropertyBag::DumpContent::__anon6a63ce690202

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 169 · function

```
FLevelStreamingPersistentObjectPropertyBag::DumpContent::__anon6a63ce690202(const FProperty* Property)
```

Лямбда AST · строки 169–171

```
168 Захват лямбды — [this, &DumpProperty]
170 Вызывает DumpProperty(Property)
```

<a id="sym-663241"></a>

## FLevelStreamingPersistentObjectPropertyBag::Serialize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 175 · function

```
void FLevelStreamingPersistentObjectPropertyBag::Serialize(FArchive & Ar)
```

Передаёт управление PropertyBag.Serialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает PropertyBag.Serialize(Ar)
```

<a id="sym-663242"></a>

## operator <<

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 180 · function

```
FArchive & operator <<(FArchive & Ar,FLevelStreamingPersistentObjectPropertyBag & PropertyBag)
```

Границы Ctags · строки 180–184

```
182 Вызывает PropertyBag.Serialize(Ar)
183 Возвращает Ar
```

<a id="sym-663243"></a>

## FLevelStreamingPersistentObjectPropertyBag::SetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 204 · function

```
EPropertyBagResult FLevelStreamingPersistentObjectPropertyBag::SetValue(const FName InPropertyName,const bool & InPropertyValue)
```

Возвращает результат PropertyBag.SetValueBool с аргументами InPropertyName, InPropertyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает PropertyBag.SetValueBool(InPropertyName, InPropertyValue)
```

<a id="sym-663244"></a>

## FLevelStreamingPersistentObjectPropertyBag::SetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 205 · function

```
EPropertyBagResult FLevelStreamingPersistentObjectPropertyBag::SetValue(const FName InPropertyName,const int32 & InPropertyValue)
```

Возвращает результат PropertyBag.SetValueInt32 с аргументами InPropertyName, InPropertyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает PropertyBag.SetValueInt32(InPropertyName, InPropertyValue)
```

<a id="sym-663245"></a>

## FLevelStreamingPersistentObjectPropertyBag::SetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 206 · function

```
EPropertyBagResult FLevelStreamingPersistentObjectPropertyBag::SetValue(const FName InPropertyName,const int64 & InPropertyValue)
```

Возвращает результат PropertyBag.SetValueInt64 с аргументами InPropertyName, InPropertyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает PropertyBag.SetValueInt64(InPropertyName, InPropertyValue)
```

<a id="sym-663246"></a>

## FLevelStreamingPersistentObjectPropertyBag::SetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 207 · function

```
EPropertyBagResult FLevelStreamingPersistentObjectPropertyBag::SetValue(const FName InPropertyName,const float & InPropertyValue)
```

Возвращает результат PropertyBag.SetValueFloat с аргументами InPropertyName, InPropertyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–207

```
207 Возвращает PropertyBag.SetValueFloat(InPropertyName, InPropertyValue)
```

<a id="sym-663247"></a>

## FLevelStreamingPersistentObjectPropertyBag::SetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 208 · function

```
EPropertyBagResult FLevelStreamingPersistentObjectPropertyBag::SetValue(const FName InPropertyName,const double & InPropertyValue)
```

Возвращает результат PropertyBag.SetValueDouble с аргументами InPropertyName, InPropertyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает PropertyBag.SetValueDouble(InPropertyName, InPropertyValue)
```

<a id="sym-663248"></a>

## FLevelStreamingPersistentObjectPropertyBag::SetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 209 · function

```
EPropertyBagResult FLevelStreamingPersistentObjectPropertyBag::SetValue(const FName InPropertyName,const FName & InPropertyValue)
```

Возвращает результат PropertyBag.SetValueName с аргументами InPropertyName, InPropertyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–209

```
209 Возвращает PropertyBag.SetValueName(InPropertyName, InPropertyValue)
```

<a id="sym-663249"></a>

## FLevelStreamingPersistentObjectPropertyBag::SetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 210 · function

```
EPropertyBagResult FLevelStreamingPersistentObjectPropertyBag::SetValue(const FName InPropertyName,const FString & InPropertyValue)
```

Возвращает результат PropertyBag.SetValueString с аргументами InPropertyName, InPropertyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–210

```
210 Возвращает PropertyBag.SetValueString(InPropertyName, InPropertyValue)
```

<a id="sym-663250"></a>

## FLevelStreamingPersistentObjectPropertyBag::SetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 211 · function

```
EPropertyBagResult FLevelStreamingPersistentObjectPropertyBag::SetValue(const FName InPropertyName,const FText & InPropertyValue)
```

Возвращает результат PropertyBag.SetValueText с аргументами InPropertyName, InPropertyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает PropertyBag.SetValueText(InPropertyName, InPropertyValue)
```

<a id="sym-663251"></a>

## FLevelStreamingPersistentObjectPropertyBag::SetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 212 · function

```
EPropertyBagResult FLevelStreamingPersistentObjectPropertyBag::SetValue(const FName InPropertyName,const FSoftObjectPtr & InPropertyValue)
```

AST · строки 212–212

```
212 Возвращает PropertyBag.SetValueObject(InPropertyName, InPropertyValue.Get())
```

<a id="sym-663252"></a>

## FLevelStreamingPersistentObjectPropertyBag::SetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 213 · function

```
EPropertyBagResult FLevelStreamingPersistentObjectPropertyBag::SetValue(const FName InPropertyName,const UObject & InPropertyValue)
```

Возвращает результат PropertyBag.SetValueObject с аргументами InPropertyName, &InPropertyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает PropertyBag.SetValueObject(InPropertyName, &InPropertyValue)
```

<a id="sym-663253"></a>

## FLevelStreamingPersistentObjectPropertyBag::SetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 214 · function

```
EPropertyBagResult FLevelStreamingPersistentObjectPropertyBag::SetValue(const FName InPropertyName,const FConstStructView & InPropertyValue)
```

Возвращает результат PropertyBag.SetValueStruct с аргументами InPropertyName, InPropertyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает PropertyBag.SetValueStruct(InPropertyName, InPropertyValue)
```

<a id="sym-663254"></a>

## FLevelStreamingPersistentObjectPropertyBag::SetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 215 · function

```
EPropertyBagResult FLevelStreamingPersistentObjectPropertyBag::SetValue(const FName InPropertyName,const FVector & InPropertyValue)
```

AST · строки 215–215

```
215 Возвращает SetValue(InPropertyName, FConstStructView::Make(InPropertyValue))
```

<a id="sym-663255"></a>

## FLevelStreamingPersistentObjectPropertyBag::SetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 216 · function

```
EPropertyBagResult FLevelStreamingPersistentObjectPropertyBag::SetValue(const FName InPropertyName,const FRotator & InPropertyValue)
```

AST · строки 216–216

```
216 Возвращает SetValue(InPropertyName, FConstStructView::Make(InPropertyValue))
```

<a id="sym-663256"></a>

## FLevelStreamingPersistentObjectPropertyBag::SetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 217 · function

```
EPropertyBagResult FLevelStreamingPersistentObjectPropertyBag::SetValue(const FName InPropertyName,const FTransform & InPropertyValue)
```

AST · строки 217–217

```
217 Возвращает SetValue(InPropertyName, FConstStructView::Make(InPropertyValue))
```

<a id="sym-663257"></a>

## FLevelStreamingPersistentObjectPropertyBag::SetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 218 · function

```
EPropertyBagResult FLevelStreamingPersistentObjectPropertyBag::SetValue(const FName InPropertyName,const FColor & InPropertyValue)
```

AST · строки 218–218

```
218 Возвращает SetValue(InPropertyName, FConstStructView::Make(InPropertyValue))
```

<a id="sym-663258"></a>

## FLevelStreamingPersistentObjectPropertyBag::SetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 219 · function

```
EPropertyBagResult FLevelStreamingPersistentObjectPropertyBag::SetValue(const FName InPropertyName,const FLinearColor & InPropertyValue)
```

AST · строки 219–219

```
219 Возвращает SetValue(InPropertyName, FConstStructView::Make(InPropertyValue))
```

<a id="sym-663259"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 221 · function

```
TValueOrError<bool,EPropertyBagResult> FLevelStreamingPersistentObjectPropertyBag::GetValue(const FName InPropertyName) const
```

Возвращает результат PropertyBag.GetValueBool с аргументами InPropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–221

```
221 Возвращает PropertyBag.GetValueBool(InPropertyName)
```

<a id="sym-663260"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 222 · function

```
TValueOrError<int32,EPropertyBagResult> FLevelStreamingPersistentObjectPropertyBag::GetValue(const FName InPropertyName) const
```

Возвращает результат PropertyBag.GetValueInt32 с аргументами InPropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–222

```
222 Возвращает PropertyBag.GetValueInt32(InPropertyName)
```

<a id="sym-663261"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 223 · function

```
TValueOrError<int64,EPropertyBagResult> FLevelStreamingPersistentObjectPropertyBag::GetValue(const FName InPropertyName) const
```

Возвращает результат PropertyBag.GetValueInt64 с аргументами InPropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает PropertyBag.GetValueInt64(InPropertyName)
```

<a id="sym-663262"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 224 · function

```
TValueOrError<float,EPropertyBagResult> FLevelStreamingPersistentObjectPropertyBag::GetValue(const FName InPropertyName) const
```

Возвращает результат PropertyBag.GetValueFloat с аргументами InPropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает PropertyBag.GetValueFloat(InPropertyName)
```

<a id="sym-663263"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 225 · function

```
TValueOrError<double,EPropertyBagResult> FLevelStreamingPersistentObjectPropertyBag::GetValue(const FName InPropertyName) const
```

Возвращает результат PropertyBag.GetValueDouble с аргументами InPropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–225

```
225 Возвращает PropertyBag.GetValueDouble(InPropertyName)
```

<a id="sym-663264"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 226 · function

```
TValueOrError<FName,EPropertyBagResult> FLevelStreamingPersistentObjectPropertyBag::GetValue(const FName InPropertyName) const
```

Возвращает результат PropertyBag.GetValueName с аргументами InPropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает PropertyBag.GetValueName(InPropertyName)
```

<a id="sym-663265"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 227 · function

```
TValueOrError<FString,EPropertyBagResult> FLevelStreamingPersistentObjectPropertyBag::GetValue(const FName InPropertyName) const
```

Возвращает результат PropertyBag.GetValueString с аргументами InPropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–227

```
227 Возвращает PropertyBag.GetValueString(InPropertyName)
```

<a id="sym-663266"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 228 · function

```
TValueOrError<FText,EPropertyBagResult> FLevelStreamingPersistentObjectPropertyBag::GetValue(const FName InPropertyName) const
```

Возвращает результат PropertyBag.GetValueText с аргументами InPropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает PropertyBag.GetValueText(InPropertyName)
```

<a id="sym-663267"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 229 · function

```
TValueOrError<UObject *,EPropertyBagResult> FLevelStreamingPersistentObjectPropertyBag::GetValue(const FName InPropertyName) const
```

Возвращает результат PropertyBag.GetValueObject с аргументами InPropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает PropertyBag.GetValueObject(InPropertyName)
```

<a id="sym-663268"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 230 · function

```
TValueOrError<FStructView,EPropertyBagResult> FLevelStreamingPersistentObjectPropertyBag::GetValue(const FName InPropertyName) const
```

Возвращает результат PropertyBag.GetValueStruct с аргументами InPropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает PropertyBag.GetValueStruct(InPropertyName)
```

<a id="sym-663269"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 231 · function

```
TValueOrError<FVector,EPropertyBagResult> FLevelStreamingPersistentObjectPropertyBag::GetValue(const FName InPropertyName) const
```

AST · строки 231–231

```
231 Возвращает GetValueStruct<FVector>(InPropertyName)
```

<a id="sym-663270"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 232 · function

```
TValueOrError<FRotator,EPropertyBagResult> FLevelStreamingPersistentObjectPropertyBag::GetValue(const FName InPropertyName) const
```

AST · строки 232–232

```
232 Возвращает GetValueStruct<FRotator>(InPropertyName)
```

<a id="sym-663271"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 233 · function

```
TValueOrError<FTransform,EPropertyBagResult> FLevelStreamingPersistentObjectPropertyBag::GetValue(const FName InPropertyName) const
```

AST · строки 233–233

```
233 Возвращает GetValueStruct<FTransform>(InPropertyName)
```

<a id="sym-663272"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 234 · function

```
TValueOrError<FColor,EPropertyBagResult> FLevelStreamingPersistentObjectPropertyBag::GetValue(const FName InPropertyName) const
```

AST · строки 234–234

```
234 Возвращает GetValueStruct<FColor>(InPropertyName)
```

<a id="sym-663273"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Private/LevelStreamingPersistentObjectPropertyBag.cpp, строка 235 · function

```
TValueOrError<FLinearColor,EPropertyBagResult> FLevelStreamingPersistentObjectPropertyBag::GetValue(const FName InPropertyName) const
```

AST · строки 235–235

```
235 Возвращает GetValueStruct<FLinearColor>(InPropertyName)
```

<a id="sym-663274"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLevelStreamingPersistence,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-663275"></a>

## FLevelStreamingPersistentObjectPrivateProperties::FLevelStreamingPersistentObjectPrivateProperties

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 23 · prototype

```
FLevelStreamingPersistentObjectPrivateProperties::FLevelStreamingPersistentObjectPrivateProperties()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-663276"></a>

## FLevelStreamingPersistentObjectPrivateProperties::FLevelStreamingPersistentObjectPrivateProperties

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 24 · prototype

```
FLevelStreamingPersistentObjectPrivateProperties::FLevelStreamingPersistentObjectPrivateProperties(FLevelStreamingPersistentObjectPrivateProperties && Other)
```

[Разбор связанной реализации](symbols-0664.md#sym-663149)

<a id="sym-663277"></a>

## FLevelStreamingPersistentObjectPrivateProperties::GetSourceClass

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 36 · function

```
const UClass * FLevelStreamingPersistentObjectPrivateProperties::GetSourceClass() const
```

AST · строки 36–36

```
36 Возвращает LoadObject<UClass>(nullptr, *SourceClassPathName)
```

<a id="sym-663278"></a>

## FLevelStreamingPersistentObjectPrivateProperties::ForEachPersistentProperty

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 37 · prototype

```
void FLevelStreamingPersistentObjectPrivateProperties::ForEachPersistentProperty(TFunctionRef<void (const FProperty *)> Func) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663150)

<a id="sym-663279"></a>

## FLevelStreamingPersistentObjectPrivateProperties::Sanitize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 38 · prototype

```
bool FLevelStreamingPersistentObjectPrivateProperties::Sanitize(const ULevelStreamingPersistenceManager & InManager)
```

[Разбор связанной реализации](symbols-0664.md#sym-663153)

<a id="sym-663280"></a>

## FLevelStreamingPersistentObjectPrivateProperties::Serialize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 39 · prototype

```
void FLevelStreamingPersistentObjectPrivateProperties::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0664.md#sym-663152)

<a id="sym-663281"></a>

## FLevelStreamingPersistentObjectPublicProperties::FLevelStreamingPersistentObjectPublicProperties

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 45 · prototype

```
FLevelStreamingPersistentObjectPublicProperties::FLevelStreamingPersistentObjectPublicProperties()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-663282"></a>

## FLevelStreamingPersistentObjectPublicProperties::FLevelStreamingPersistentObjectPublicProperties

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 46 · prototype

```
FLevelStreamingPersistentObjectPublicProperties::FLevelStreamingPersistentObjectPublicProperties(FLevelStreamingPersistentObjectPublicProperties && Other)
```

[Разбор связанной реализации](symbols-0664.md#sym-663154)

<a id="sym-663283"></a>

## FLevelStreamingPersistentObjectPublicProperties::GetSourceClass

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 58 · function

```
const UClass * FLevelStreamingPersistentObjectPublicProperties::GetSourceClass() const
```

AST · строки 58–58

```
58 Возвращает LoadObject<UClass>(nullptr, *SourceClassPathName)
```

<a id="sym-663284"></a>

## FLevelStreamingPersistentObjectPublicProperties::ForEachPersistentProperty

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 59 · prototype

```
void FLevelStreamingPersistentObjectPublicProperties::ForEachPersistentProperty(TFunctionRef<void (const FProperty *)> Func) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663155)

<a id="sym-663285"></a>

## FLevelStreamingPersistentObjectPublicProperties::Sanitize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 60 · prototype

```
bool FLevelStreamingPersistentObjectPublicProperties::Sanitize(const ULevelStreamingPersistenceManager & InManager)
```

[Разбор связанной реализации](symbols-0664.md#sym-663158)

<a id="sym-663286"></a>

## FLevelStreamingPersistentObjectPublicProperties::Serialize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 61 · prototype

```
void FLevelStreamingPersistentObjectPublicProperties::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0664.md#sym-663157)

<a id="sym-663287"></a>

## FRuntimeSpawnedActorSubobjectRecord::Serialize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 74 · prototype

```
void FRuntimeSpawnedActorSubobjectRecord::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0664.md#sym-663160)

<a id="sym-663288"></a>

## FRuntimeSpawnedActorRecord::Serialize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 91 · prototype

```
void FRuntimeSpawnedActorRecord::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0664.md#sym-663162)

<a id="sym-663289"></a>

## FLevelStreamingPersistentPropertyValues::Serialize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 113 · prototype

```
void FLevelStreamingPersistentPropertyValues::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0664.md#sym-663165)

<a id="sym-663290"></a>

## ULevelStreamingPersistentPropertiesInfo::Initialize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 124 · prototype

```
void ULevelStreamingPersistentPropertiesInfo::Initialize()
```

[Разбор связанной реализации](symbols-0664.md#sym-663170)

<a id="sym-663291"></a>

## ULevelStreamingPersistentPropertiesInfo::AddReferencedObjects

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 125 · prototype

```
void ULevelStreamingPersistentPropertiesInfo::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0664.md#sym-663169)

<a id="sym-663292"></a>

## ULevelStreamingPersistentPropertiesInfo::FPropertyFilters::IsEmpty

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 143 · function

```
bool ULevelStreamingPersistentPropertiesInfo::FPropertyFilters::IsEmpty() const
```

AST · строки 143–143

```
143 Возвращает ObjectClassFilter.IsEmpty() && OuterClassFilter.IsEmpty()
```

<a id="sym-663293"></a>

## ULevelStreamingPersistentPropertiesInfo::FPropertyFilters::PassesFilters

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 144 · prototype

```
bool ULevelStreamingPersistentPropertiesInfo::FPropertyFilters::PassesFilters(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663166)

<a id="sym-663294"></a>

## ULevelStreamingPersistentPropertiesInfo::GetPropertyBagFromClass

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 148 · prototype

```
const UPropertyBag * ULevelStreamingPersistentPropertiesInfo::GetPropertyBagFromClass(EPropertyType InAccessSpecifier,const UClass * InClass) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663174)

Комментарий исходника

```
Configurable persistent properties helper methods
```

<a id="sym-663295"></a>

## ULevelStreamingPersistentPropertiesInfo::ForEachProperty

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 149 · prototype

```
void ULevelStreamingPersistentPropertiesInfo::ForEachProperty(EPropertyType InAccessSpecifier,const UClass * InClass,TFunctionRef<void (FProperty *)> Func) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663176)

<a id="sym-663296"></a>

## ULevelStreamingPersistentPropertiesInfo::HasProperties

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 150 · prototype

```
bool ULevelStreamingPersistentPropertiesInfo::HasProperties(EPropertyType InAccessSpecifier,const UClass * InClass) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663177)

<a id="sym-663297"></a>

## ULevelStreamingPersistentPropertiesInfo::HasProperty

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 151 · prototype

```
bool ULevelStreamingPersistentPropertiesInfo::HasProperty(EPropertyType InAccessSpecifier,const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663175)

<a id="sym-663298"></a>

## ULevelStreamingPersistentPropertiesInfo::SatisfiesFilters

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 154 · prototype

```
bool ULevelStreamingPersistentPropertiesInfo::SatisfiesFilters(EPropertyType InAccessSpecifier,const FProperty * InProperty,const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663168)

Комментарий исходника

```
Returns whether InObject satisfies the configured ObjectClassFilter and OuterClassFilter for InProperty.
```

<a id="sym-663299"></a>

## ULevelStreamingPersistenceManager::ULevelStreamingPersistenceManager

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 171 · prototype

```
ULevelStreamingPersistenceManager::ULevelStreamingPersistenceManager(const FObjectInitializer &)
```

[Разбор связанной реализации](symbols-0664.md#sym-663089)

Комментарий исходника

```
~ Begin WorldSubsystem
```

<a id="sym-663300"></a>

## ULevelStreamingPersistenceManager::~ULevelStreamingPersistenceManager

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 172 · function

```
ULevelStreamingPersistenceManager::~ULevelStreamingPersistenceManager()
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-663301"></a>

## ULevelStreamingPersistenceManager::ShouldCreateSubsystem

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 173 · prototype

```
bool ULevelStreamingPersistenceManager::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663091)

<a id="sym-663302"></a>

## ULevelStreamingPersistenceManager::Initialize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 174 · prototype

```
void ULevelStreamingPersistenceManager::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0664.md#sym-663092)

<a id="sym-663303"></a>

## ULevelStreamingPersistenceManager::Deinitialize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 175 · prototype

```
void ULevelStreamingPersistenceManager::Deinitialize()
```

[Разбор связанной реализации](symbols-0664.md#sym-663093)

<a id="sym-663304"></a>

## ULevelStreamingPersistenceManager::SerializeTo

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 184 · prototype

```
bool ULevelStreamingPersistenceManager::SerializeTo(TArray<uint8> & OutPayload,const bool bForceUpdate=false)
```

[Разбор связанной реализации](symbols-0664.md#sym-663139)

Комментарий исходника

```
Serialize the persistent properties of all streaming levels of the current map to byte array. This can be put in a SaveGame's property to save to file.
@param OutPayload Byte array containing saved values for all streaming levels of the current map, and persistent level if enabled.
@param bForceUpdate If true, will iterate all visible streaming levels to update their persistence data. Recommended for saving latest world snapshot.
```

<a id="sym-663305"></a>

## ULevelStreamingPersistenceManager::InitializeFrom

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 198 · prototype

```
bool ULevelStreamingPersistenceManager::InitializeFrom(const TArray<uint8> & InPayload)
```

[Разбор связанной реализации](symbols-0664.md#sym-663140)

Комментарий исходника

```
Deserialize the persistent properties of all streaming levels of the current map from byte array. The payload should be from an earlier SerializeTo call,
from an earlier play session of the same map. Call this only once per map.

It's recommended to call this from a custom UWorldSubsystem::Initialize, early enough to restore properties on persistent level actors before they
BeginPlay, and before initial streaming levels are made visible. You can also call this post-begin play, which is useful for blueprint only projects.
Calling this post-begin play will overwrite properties on actors that have begun play.
Currently, only native callbacks are provided: PostRestoreObject and PostRestoreLevel.

@param InPayload Byte array containing saved values for all streaming levels of the current map, and persistent level if enabled.
Should be from an earlier SerializeTo call, from the same map but earlier play session.
@return Whether deserialization succeeded
```

<a id="sym-663306"></a>

## ULevelStreamingPersistenceManager::SetPropertyValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 202 · prototype

```
bool ULevelStreamingPersistenceManager::SetPropertyValue(const FString & InObjectPathName,const FName InPropertyName,const PropertyType & InPropertyValue)
```

[Разбор связанной реализации](symbols-0664.md#sym-663344)

Комментарий исходника

```
Sets property value and creates the entry if necessary, returns true on success.
```

<a id="sym-663307"></a>

## ULevelStreamingPersistenceManager::TrySetPropertyValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 206 · prototype

```
bool ULevelStreamingPersistenceManager::TrySetPropertyValue(const FString & InObjectPathName,const FName InPropertyName,const PropertyType & InPropertyValue)
```

[Разбор связанной реализации](symbols-0664.md#sym-663343)

Комментарий исходника

```
Sets the property value on existing entries, returns true on success.
```

<a id="sym-663308"></a>

## ULevelStreamingPersistenceManager::GetPropertyValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 210 · prototype

```
bool ULevelStreamingPersistenceManager::GetPropertyValue(const FString & InObjectPathName,const FName InPropertyName,PropertyType & OutPropertyValue) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663345)

Комментарий исходника

```
Gets the property value if found, returns true on success.
```

<a id="sym-663309"></a>

## ULevelStreamingPersistenceManager::TrySetPropertyValueFromString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 213 · prototype

```
bool ULevelStreamingPersistenceManager::TrySetPropertyValueFromString(const FString & InObjectPathName,const FName InPropertyName,const FString & InPropertyValue)
```

[Разбор связанной реализации](symbols-0664.md#sym-663094)

Комментарий исходника

```
Sets the property value converted from the provided string value on existing entries, returns true on success.
```

<a id="sym-663310"></a>

## ULevelStreamingPersistenceManager::GetPropertyValueAsString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 216 · prototype

```
bool ULevelStreamingPersistenceManager::GetPropertyValueAsString(const FString & InObjectPathName,const FName InPropertyName,FString & OutPropertyValue)
```

[Разбор связанной реализации](symbols-0664.md#sym-663095)

Комментарий исходника

```
Gets the property value and converts it to a string if found, returns true on success.
```

<a id="sym-663311"></a>

## ULevelStreamingPersistenceManager::EjectPlacedActor

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 226 · prototype

```
bool ULevelStreamingPersistenceManager::EjectPlacedActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0664.md#sym-663142)

Комментарий исходника

```
Ejects a map-placed actor: it will be absent on next level reload, but stay alive for the current session.
The actor class must be eligible for persistent destruction, see Level Streaming Persistence Settings.
Use cases: treat the actor as destroyed while it's alive for animation purposes.

The actor becomes eligible for runtime respawning if it passes your other checks, i.e. RuntimeRespawnedActorClasses
and OnShouldPersistRuntimeActor. For handing over an actor for runtime respawning, also see RecreateActorInLevel
and RecreateActorInPersistentLevel.
```

<a id="sym-663312"></a>

## ULevelStreamingPersistenceManager::RecreateActorInLevel

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 237 · prototype

```
AActor * ULevelStreamingPersistenceManager::RecreateActorInLevel(AActor * InActor,ULevel * NewOwningLevel)
```

[Разбор связанной реализации](symbols-0664.md#sym-663143)

Комментарий исходника

```
Captures persistent values for the actor, destroys it and respawns it into another level.
Converting a map-placed actor into a runtime respawned one lets it cross boundaries.
Deciding the correct method to mitigate visual pop, and restoring references, is left up to the callee.
If the actor is map-placed, its class must be configured for persistent destruction.
The actor class must be configured to be respawnable.

In specific cases such as world already in tear-down, the respawning of the actor may fail while the
original actor is still destroyed.
```

<a id="sym-663313"></a>

## ULevelStreamingPersistenceManager::RecreateActorInPersistentLevel

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 245 · prototype

```
AActor * ULevelStreamingPersistenceManager::RecreateActorInPersistentLevel(AActor * InActor)
```

[Разбор связанной реализации](symbols-0664.md#sym-663145)

Комментарий исходника

```
Calls RecreateActorInLevel passing the persistent level. Used for blueprint exposing the common route of moving an actor
to the persistent level. If the actor is map-placed, its class must be configured for persistent destruction.

In specific cases such as world already in tear-down, the respawning of the actor may fail while the
original actor is still destroyed.
```

<a id="sym-663314"></a>

## ULevelStreamingPersistenceManager::DoesSupportWorldType

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 248 · prototype

```
bool ULevelStreamingPersistenceManager::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663090)

<a id="sym-663315"></a>

## ULevelStreamingPersistenceManager::OnLevelBeginMakingInvisible

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 252 · prototype

```
void ULevelStreamingPersistenceManager::OnLevelBeginMakingInvisible(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LoadedLevel)
```

[Разбор связанной реализации](symbols-0664.md#sym-663096)

Комментарий исходника

```
Level streaming visibility callbacks
```

<a id="sym-663316"></a>

## ULevelStreamingPersistenceManager::OnLevelBeginMakingVisible

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 253 · prototype

```
void ULevelStreamingPersistenceManager::OnLevelBeginMakingVisible(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LoadedLevel)
```

[Разбор связанной реализации](symbols-0664.md#sym-663107)

<a id="sym-663317"></a>

## ULevelStreamingPersistenceManager::OnLevelAddedToWorld

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 256 · prototype

```
void ULevelStreamingPersistenceManager::OnLevelAddedToWorld(ULevel * Level,UWorld * World)
```

[Разбор связанной реализации](symbols-0664.md#sym-663106)

Комментарий исходника

```
World callback for when a level has been fully added and made visible (actors have had BeginPlay).
```

<a id="sym-663318"></a>

## ULevelStreamingPersistenceManager::OnWorldActorsInitialized

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 259 · prototype

```
void ULevelStreamingPersistenceManager::OnWorldActorsInitialized(const FActorsInitializedParams & Params)
```

[Разбор связанной реализации](symbols-0664.md#sym-663103)

Комментарий исходника

```
World callback for when the persistent levels actors are initialized, so persistent properties can be restored on them. Fires before the actors receive BeginPlay.
```

<a id="sym-663319"></a>

## ULevelStreamingPersistenceManager::OnActorDestroyed

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 261 · prototype

```
void ULevelStreamingPersistenceManager::OnActorDestroyed(AActor * DestroyedActor)
```

[Разбор связанной реализации](symbols-0664.md#sym-663104)

Комментарий исходника

```
World callback for when an actor is destroyed, to track runtime-destroyed actors for persistence.
```

<a id="sym-663320"></a>

## ULevelStreamingPersistenceManager::ReapplyRemovedActors

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 263 · prototype

```
int32 ULevelStreamingPersistenceManager::ReapplyRemovedActors(FLevelStreamingPersistentPropertyValues * LevelProperties,ULevel * InLevel,const bool bMarkAsGarbage)
```

[Разбор связанной реализации](symbols-0664.md#sym-663105)

Комментарий исходника

```
Redestroys actors in a level that were marked as removed when the level was previously visible. Will call Destroy on actors in play or MarkAsGarbage for actors outside play.
```

<a id="sym-663321"></a>

## ULevelStreamingPersistenceManager::BuildRuntimeSpawnedActorRecord

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 267 · prototype

```
void ULevelStreamingPersistenceManager::BuildRuntimeSpawnedActorRecord(AActor * InActor,FRuntimeSpawnedActorRecord & OutRecord) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663118)

Комментарий исходника

```
Runtime-respawned actor persistence
Makes a record of an actor that will be runtime respawned when the owning level gets reloaded. The record contains class, transform, and records for properties and subobjects.
```

<a id="sym-663322"></a>

## ULevelStreamingPersistenceManager::SpawnActorFromRecord

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 269 · prototype

```
AActor * ULevelStreamingPersistenceManager::SpawnActorFromRecord(const FRuntimeSpawnedActorRecord & InRecord,ULevel * InLevel) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663124)

Комментарий исходника

```
Respawns an actor from an actor record.
```

<a id="sym-663323"></a>

## ULevelStreamingPersistenceManager::PreloadRuntimeSpawnedActorClasses

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 271 · prototype

```
void ULevelStreamingPersistenceManager::PreloadRuntimeSpawnedActorClasses()
```

[Разбор связанной реализации](symbols-0664.md#sym-663126)

Комментарий исходника

```
Preloads a list of actor classes for which runtimed spawnable actor records have been deserialized.
```

<a id="sym-663324"></a>

## ULevelStreamingPersistenceManager::RestoreRuntimeSpawnedActors

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 273 · prototype

```
int32 ULevelStreamingPersistenceManager::RestoreRuntimeSpawnedActors(FLevelStreamingPersistentPropertyValues * LevelProperties,ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0664.md#sym-663127)

Комментарий исходника

```
Respawns all actors from actor records on a level properties entry.
```

<a id="sym-663325"></a>

## ULevelStreamingPersistenceManager::UpdateVisibleLevelsPersistentPropertyValues

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 278 · prototype

```
void ULevelStreamingPersistenceManager::UpdateVisibleLevelsPersistentPropertyValues()
```

[Разбор связанной реализации](symbols-0664.md#sym-663101)

Комментарий исходника

```
Iterate all currently visible streaming levels to record the persistent properties of objects. Normally, these values are only updated
for a level when it is made invisible. Call this to make sure that the latest gameplay state of all streaming levels, visible and invisible,
is stored in the manager. You can then serialize this data, for example for save game purposes, by calling SerializeTo.
```

<a id="sym-663326"></a>

## ULevelStreamingPersistenceManager::RestoreVisibleLevelsPersistentPropertyValues

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 279 · prototype

```
void ULevelStreamingPersistenceManager::RestoreVisibleLevelsPersistentPropertyValues()
```

[Разбор связанной реализации](symbols-0664.md#sym-663102)

<a id="sym-663327"></a>

## ULevelStreamingPersistenceManager::SaveLevelPersistentPropertyValues

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 282 · prototype

```
bool ULevelStreamingPersistenceManager::SaveLevelPersistentPropertyValues(const ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0664.md#sym-663097)

Комментарий исходника

```
Save persistent properties
```

<a id="sym-663328"></a>

## ULevelStreamingPersistenceManager::RestoreLevelPersistentPropertyValues

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 285 · prototype

```
bool ULevelStreamingPersistenceManager::RestoreLevelPersistentPropertyValues(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0664.md#sym-663108)

Комментарий исходника

```
Restore persistent properties
```

<a id="sym-663329"></a>

## ULevelStreamingPersistenceManager::RestorePrivateProperties

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 286 · prototype

```
int32 ULevelStreamingPersistenceManager::RestorePrivateProperties(UObject * InObject,const FLevelStreamingPersistentObjectPrivateProperties & InPersistentProperties,TArray<const FProperty * > & OutRestored) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663114)

<a id="sym-663330"></a>

## ULevelStreamingPersistenceManager::RestorePublicProperties

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 287 · prototype

```
int32 ULevelStreamingPersistenceManager::RestorePublicProperties(UObject * InObject,const FLevelStreamingPersistentObjectPublicProperties & InPersistentProperties,TArray<const FProperty * > & OutRestored) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663116)

<a id="sym-663331"></a>

## ULevelStreamingPersistenceManager::BuildSnapshot

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 290 · prototype

```
bool ULevelStreamingPersistenceManager::BuildSnapshot(const UObject * InObject,FLevelStreamingPersistentObjectPropertyBag & OutSnapshot) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663134)

Комментарий исходника

```
Snapshot of persistent properties
```

<a id="sym-663332"></a>

## ULevelStreamingPersistenceManager::DiffWithSnapshot

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 291 · prototype

```
bool ULevelStreamingPersistenceManager::DiffWithSnapshot(const UObject * InObject,const FLevelStreamingPersistentObjectPropertyBag & InSnapshot,TArray<const FProperty * > & OutChangedProperties) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663137)

<a id="sym-663333"></a>

## ULevelStreamingPersistenceManager::IsEnabled

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 293 · function

```
bool ULevelStreamingPersistenceManager::IsEnabled() const
```

AST · строки 293–293

```
293 Возвращает bIsEnabled
```

<a id="sym-663334"></a>

## ULevelStreamingPersistenceManager::SplitObjectPath

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 294 · prototype

```
bool ULevelStreamingPersistenceManager::SplitObjectPath(const FString & InObjectPathName,FString & OutLevelPathName,FString & OutShortObjectPathName) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663133)

<a id="sym-663335"></a>

## ULevelStreamingPersistenceManager::GetResolvedObjectPathName

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 295 · prototype

```
const FString ULevelStreamingPersistenceManager::GetResolvedObjectPathName(const FString & InObjectPathName) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663132)

<a id="sym-663336"></a>

## ULevelStreamingPersistenceManager::CopyPropertyBagValueToObject

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 296 · prototype

```
bool ULevelStreamingPersistenceManager::CopyPropertyBagValueToObject(const FLevelStreamingPersistentObjectPropertyBag * InPropertyBag,UObject * InObject,FProperty * InObjectProperty) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663130)

<a id="sym-663337"></a>

## ULevelStreamingPersistenceManager::GetObjectPropertyPair

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 297 · prototype

```
TPair<UObject *,FProperty * > ULevelStreamingPersistenceManager::GetObjectPropertyPair(const FString & InObjectPathName,const FName InPropertyName) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663131)

<a id="sym-663338"></a>

## ULevelStreamingPersistenceManager::DumpContent

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 299 · prototype

```
void ULevelStreamingPersistenceManager::DumpContent() const
```

[Разбор связанной реализации](symbols-0664.md#sym-663146)

<a id="sym-663339"></a>

## ULevelStreamingPersistenceManager::GetPropertyBag

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 301 · prototype

```
const FLevelStreamingPersistentObjectPropertyBag * ULevelStreamingPersistenceManager::GetPropertyBag(const FString & InObjectPathName) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663129)

<a id="sym-663340"></a>

## ULevelStreamingPersistenceManager::GetPropertyBag

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 302 · prototype

```
FLevelStreamingPersistentObjectPropertyBag * ULevelStreamingPersistenceManager::GetPropertyBag(const FString & InObjectPathName)
```

[Разбор связанной реализации](symbols-0664.md#sym-663128)

<a id="sym-663341"></a>

## ULevelStreamingPersistenceManager::SerializeManager

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 303 · prototype

```
bool ULevelStreamingPersistenceManager::SerializeManager(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0664.md#sym-663141)

<a id="sym-663342"></a>

## ULevelStreamingPersistenceManager::GetOrCreatePropertyBag

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 306 · prototype

```
FLevelStreamingPersistentObjectPropertyBag * ULevelStreamingPersistenceManager::GetOrCreatePropertyBag(const FString & InObjectPathName,const FName InPropertyName)
```

[Разбор связанной реализации](symbols-0664.md#sym-663346)

<a id="sym-663343"></a>

## ULevelStreamingPersistenceManager::TrySetPropertyValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 350 · function

```
bool ULevelStreamingPersistenceManager::TrySetPropertyValue(const FString & InObjectPathName,const FName InPropertyName,const PropertyType & InPropertyValue)
```

AST · строки 350–362

```
352 Объявляет — const FString ObjectPathName = GetResolvedObjectPathName(InObjectPathName);
353 Объявляет — FLevelStreamingPersistentObjectPropertyBag* PropertyBag = GetPropertyBag(ObjectPathName);
354 Если (PropertyBag && PropertyBag->SetPropertyValue(InPropertyName, InPropertyValue))
357   Объявляет — auto ObjectPropertyPair = GetObjectPropertyPair(ObjectPathName, InPropertyName);
358   Вызывает CopyPropertyBagValueToObject(PropertyBag, ObjectPropertyPair.Key, ObjectPropertyPair.Value)
359   Возвращает true
361 Возвращает false
```

<a id="sym-663344"></a>

## ULevelStreamingPersistenceManager::SetPropertyValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 365 · function

```
bool ULevelStreamingPersistenceManager::SetPropertyValue(const FString & InObjectPathName,const FName InPropertyName,const PropertyType & InPropertyValue)
```

AST · строки 365–377

```
367 Объявляет — const FString ObjectPathName = GetResolvedObjectPathName(InObjectPathName);
368 Объявляет — FLevelStreamingPersistentObjectPropertyBag* PropertyBag = GetOrCreatePropertyBag<ClassType>(ObjectPathName, InPropertyName);
369 Если (PropertyBag && PropertyBag->SetPropertyValue(InPropertyName, InPropertyValue))
372   Объявляет — auto ObjectPropertyPair = GetObjectPropertyPair(ObjectPathName, InPropertyName);
373   Вызывает CopyPropertyBagValueToObject(PropertyBag, ObjectPropertyPair.Key, ObjectPropertyPair.Value)
374   Возвращает true
376 Возвращает false
```

<a id="sym-663345"></a>

## ULevelStreamingPersistenceManager::GetPropertyValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 380 · function

```
bool ULevelStreamingPersistenceManager::GetPropertyValue(const FString & InObjectPathName,const FName InPropertyName,PropertyType & OutPropertyValue) const
```

AST · строки 380–385

```
382 Объявляет — const FString ObjectPathName = GetResolvedObjectPathName(InObjectPathName);
383 Объявляет — const FLevelStreamingPersistentObjectPropertyBag* PropertyBag = GetPropertyBag(ObjectPathName);
384 Возвращает PropertyBag ? PropertyBag->GetPropertyValue(InPropertyName, OutPropertyValue) : false
```

<a id="sym-663346"></a>

## ULevelStreamingPersistenceManager::GetOrCreatePropertyBag

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 388 · function

```
FLevelStreamingPersistentObjectPropertyBag * ULevelStreamingPersistenceManager::GetOrCreatePropertyBag(const FString & InObjectPathName,const FName InPropertyName)
```

AST · строки 388–414

```
390 Объявляет — const FString ObjectPathName = GetResolvedObjectPathName(InObjectPathName);
391 Объявляет — const UClass* ObjectClass = ClassType::StaticClass();
393 Объявляет — FString LevelPathName;
394 Объявляет — FString ObjectShortPathName;
395 Если (!SplitObjectPath(ObjectPathName, LevelPathName, ObjectShortPathName))
397   Возвращает nullptr
400 Если (FProperty* ObjectProperty = ObjectClass->FindPropertyByName(InPropertyName))
402   Если (PersistentPropertiesInfo->HasProperty(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ObjectProperty))
404     Объявляет — FLevelStreamingPersistentPropertyValues& LevelProperties = LevelsPropertyValues.FindOrAdd(LevelPathName);
406     Объявляет — FLevelStreamingPersistentObjectPublicProperties& ObjectPublicPropertyValues = LevelProperties.ObjectsPublicPropertyValues.FindOrAdd(ObjectPathName);
407     Если (ObjectPublicPropertyValues.PropertyBag.Initialize([this, ObjectClass]() { return PersistentPropertiesInfo->GetPropertyBagFromClass(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ObjectClass); }))
409       Возвращает &ObjectPublicPropertyValues.PropertyBag
413 Возвращает nullptr
```

<a id="sym-663347"></a>

## ULevelStreamingPersistenceManager::GetOrCreatePropertyBag::__anon99e5907b0102

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceManager.h, строка 407 · function

```
ULevelStreamingPersistenceManager::GetOrCreatePropertyBag::__anon99e5907b0102()
```

Лямбда AST · строки 407–407

```
407 Захват лямбды — [this, ObjectClass]
407 Возвращает PersistentPropertiesInfo->GetPropertyBagFromClass(ULevelStreamingPersistentPropertiesInfo::PropertyType_Public, ObjectClass)
```

<a id="sym-663348"></a>

## ILevelStreamingPersistenceModule::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 25 · prototype

```
ILevelStreamingPersistenceModule::DECLARE_DELEGATE_RetVal_TwoParams(bool,FShouldPersistProperty,const UObject *,const FProperty *)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FShouldPersistProperty,const UObject *,const FProperty *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-663349"></a>

## ILevelStreamingPersistenceModule::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 28 · prototype

```
ILevelStreamingPersistenceModule::DECLARE_DELEGATE_RetVal_TwoParams(void,FPostRestorePersistedProperty,const UObject *,const FProperty *)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (void,FPostRestorePersistedProperty,const UObject *,const FProperty *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-663350"></a>

## ILevelStreamingPersistenceModule::DECLARE_DELEGATE_OneParam

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 33 · prototype

```
ILevelStreamingPersistenceModule::DECLARE_DELEGATE_OneParam(FPrePersistObject,const UObject *)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FPrePersistObject,const UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-663351"></a>

## ILevelStreamingPersistenceModule::DECLARE_DELEGATE_TwoParams

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 38 · prototype

```
ILevelStreamingPersistenceModule::DECLARE_DELEGATE_TwoParams(FPostRestoreObject,const UObject *,const TArray<const FProperty * > &)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FPostRestoreObject,const UObject *,const TArray<const FProperty * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-663352"></a>

## ILevelStreamingPersistenceModule::DECLARE_DELEGATE_OneParam

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 44 · prototype

```
ILevelStreamingPersistenceModule::DECLARE_DELEGATE_OneParam(FPrePersistLevel,const ULevel *)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (FPrePersistLevel,const ULevel *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-663353"></a>

## ILevelStreamingPersistenceModule::DECLARE_DELEGATE_OneParam

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 50 · prototype

```
ILevelStreamingPersistenceModule::DECLARE_DELEGATE_OneParam(FPostRestoreLevel,const ULevel *)
```

Явное объявление · строки 50–50

```
Объявляет одноадресный делегат. Аргументы объявления — (FPostRestoreLevel,const ULevel *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-663354"></a>

## ILevelStreamingPersistenceModule::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 57 · prototype

```
ILevelStreamingPersistenceModule::DECLARE_DELEGATE_RetVal_OneParam(bool,FShouldPersistRuntimeActor,const AActor *)
```

Явное объявление · строки 57–57

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FShouldPersistRuntimeActor,const AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-663355"></a>

## ILevelStreamingPersistenceModule::OnShouldPersistProperty

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 61 · function

```
FShouldPersistProperty & ILevelStreamingPersistenceModule::OnShouldPersistProperty()
```

Границы Ctags · строки 61–64

```
63 Возвращает OnShouldPersistProperty(ClassType::StaticClass())
```

<a id="sym-663356"></a>

## ILevelStreamingPersistenceModule::OnShouldPersistProperty

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 67 · function

```
FShouldPersistProperty & ILevelStreamingPersistenceModule::OnShouldPersistProperty(const UClass * InClass)
```

Возвращает результат ClassShouldPersistProperty.FindOrAdd с аргументами InClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 67–70

```
69 Возвращает ClassShouldPersistProperty.FindOrAdd(InClass)
```

<a id="sym-663357"></a>

## ILevelStreamingPersistenceModule::OnShouldPersistRuntimeActor

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 74 · function

```
FShouldPersistRuntimeActor & ILevelStreamingPersistenceModule::OnShouldPersistRuntimeActor()
```

Границы Ctags · строки 74–77

```
76 Возвращает OnShouldPersistRuntimeActor(ClassType::StaticClass())
```

<a id="sym-663358"></a>

## ILevelStreamingPersistenceModule::OnShouldPersistRuntimeActor

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 80 · function

```
FShouldPersistRuntimeActor & ILevelStreamingPersistenceModule::OnShouldPersistRuntimeActor(const UClass * InClass)
```

Возвращает результат ClassShouldPersistRuntimeActor.FindOrAdd с аргументами InClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 80–83

```
82 Возвращает ClassShouldPersistRuntimeActor.FindOrAdd(InClass)
```

<a id="sym-663359"></a>

## ILevelStreamingPersistenceModule::OnPostRestorePersistedProperty

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 87 · function

```
FPostRestorePersistedProperty & ILevelStreamingPersistenceModule::OnPostRestorePersistedProperty()
```

Границы Ctags · строки 87–90

```
89 Возвращает OnPostRestorePersistedProperty(ClassType::StaticClass())
```

<a id="sym-663360"></a>

## ILevelStreamingPersistenceModule::OnPostRestorePersistedProperty

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 93 · function

```
FPostRestorePersistedProperty & ILevelStreamingPersistenceModule::OnPostRestorePersistedProperty(const UClass * InClass)
```

Возвращает результат ClassPostRestorePersistedProperty.FindOrAdd с аргументами InClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 93–96

```
95 Возвращает ClassPostRestorePersistedProperty.FindOrAdd(InClass)
```

<a id="sym-663361"></a>

## ILevelStreamingPersistenceModule::OnPrePersistObject

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 100 · function

```
FPrePersistObject & ILevelStreamingPersistenceModule::OnPrePersistObject()
```

Границы Ctags · строки 100–103

```
102 Возвращает OnPrePersistObject(ClassType::StaticClass())
```

<a id="sym-663362"></a>

## ILevelStreamingPersistenceModule::OnPrePersistObject

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 106 · function

```
FPrePersistObject & ILevelStreamingPersistenceModule::OnPrePersistObject(const UClass * InClass)
```

Возвращает результат ClassPrePersistObject.FindOrAdd с аргументами InClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 106–109

```
108 Возвращает ClassPrePersistObject.FindOrAdd(InClass)
```

<a id="sym-663363"></a>

## ILevelStreamingPersistenceModule::OnPostRestoreObject

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 115 · function

```
FPostRestoreObject & ILevelStreamingPersistenceModule::OnPostRestoreObject()
```

Границы Ctags · строки 115–118

```
117 Возвращает OnPostRestoreObject(ClassType::StaticClass())
```

<a id="sym-663364"></a>

## ILevelStreamingPersistenceModule::OnPostRestoreObject

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 123 · function

```
FPostRestoreObject & ILevelStreamingPersistenceModule::OnPostRestoreObject(const UClass * InClass)
```

Возвращает результат ClassPostRestoreObject.FindOrAdd с аргументами InClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 123–126

```
125 Возвращает ClassPostRestoreObject.FindOrAdd(InClass)
```

<a id="sym-663365"></a>

## ILevelStreamingPersistenceModule::Get

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 139 · function

```
ILevelStreamingPersistenceModule & ILevelStreamingPersistenceModule::Get()
```

Границы Ctags · строки 139–142

```
141 Возвращает FModuleManager::LoadModuleChecked<ILevelStreamingPersistenceModule>("LevelStreamingPersistence")
```

<a id="sym-663366"></a>

## ILevelStreamingPersistenceModule::IsAvailable

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 149 · function

```
bool ILevelStreamingPersistenceModule::IsAvailable()
```

AST · строки 149–152

```
151 Возвращает FModuleManager::Get().IsModuleLoaded("LevelStreamingPersistence")
```

<a id="sym-663367"></a>

## ILevelStreamingPersistenceModule::ShouldPersistProperty

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 156 · function

```
bool ILevelStreamingPersistenceModule::ShouldPersistProperty(const UObject * InObject,const FProperty * InProperty) const
```

AST · строки 156–169

```
158 Объявляет — const UClass* Class = InObject->GetClass();
159 Цикл с условием — while (Class)
161   Объявляет — const FShouldPersistProperty* Found = ClassShouldPersistProperty.Find(Class);
162   Если (Found && Found->IsBound() && !Found->Execute(InObject, InProperty))
164     Возвращает false
166   Записывает в Class значение Class->GetSuperClass()
168 Возвращает true
```

<a id="sym-663368"></a>

## ILevelStreamingPersistenceModule::ShouldPersistRuntimeActor

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 171 · function

```
bool ILevelStreamingPersistenceModule::ShouldPersistRuntimeActor(const AActor * InActor) const
```

AST · строки 171–184

```
173 Объявляет — const UClass* Class = InActor->GetClass();
174 Цикл с условием — while (Class)
176   Объявляет — const FShouldPersistRuntimeActor* Found = ClassShouldPersistRuntimeActor.Find(Class);
177   Если (Found && Found->IsBound() && !Found->Execute(InActor))
179     Возвращает false
181   Записывает в Class значение Class->GetSuperClass()
183 Возвращает true
```

<a id="sym-663369"></a>

## ILevelStreamingPersistenceModule::PostRestorePersistedProperty

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 186 · function

```
void ILevelStreamingPersistenceModule::PostRestorePersistedProperty(const UObject * InObject,const FProperty * InProperty) const
```

AST · строки 186–197

```
188 Объявляет — const UClass* Class = InObject->GetClass();
189 Цикл с условием — while (Class)
191   Если (const FPostRestorePersistedProperty* Found = ClassPostRestorePersistedProperty.Find(Class))
193     Вызывает Found->ExecuteIfBound(InObject, InProperty)
195   Записывает в Class значение Class->GetSuperClass()
```

<a id="sym-663370"></a>

## ILevelStreamingPersistenceModule::PrePersistObject

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 203 · function

```
void ILevelStreamingPersistenceModule::PrePersistObject(const UObject * InObject) const
```

AST · строки 203–214

```
205 Объявляет — const UClass* Class = InObject->GetClass();
206 Цикл с условием — while (Class)
208   Если (const FPrePersistObject* Found = ClassPrePersistObject.Find(Class))
210     Вызывает Found->ExecuteIfBound(InObject)
212   Записывает в Class значение Class->GetSuperClass()
```

<a id="sym-663371"></a>

## ILevelStreamingPersistenceModule::PostRestoreObject

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceModule.h, строка 216 · function

```
void ILevelStreamingPersistenceModule::PostRestoreObject(const UObject * InObject,const TArray<const FProperty * > & RestoredProperties) const
```

AST · строки 216–227

```
218 Объявляет — const UClass* Class = InObject->GetClass();
219 Цикл с условием — while (Class)
221   Если (const FPostRestoreObject* Found = ClassPostRestoreObject.Find(Class))
223     Вызывает Found->ExecuteIfBound(InObject, RestoredProperties)
225   Записывает в Class значение Class->GetSuperClass()
```

<a id="sym-663372"></a>

## ULevelStreamingPersistenceSettings::ULevelStreamingPersistenceSettings

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceSettings.h, строка 45 · prototype

```
ULevelStreamingPersistenceSettings::ULevelStreamingPersistenceSettings()
```

[Разбор связанной реализации](symbols-0664.md#sym-663223)

<a id="sym-663373"></a>

## ULevelStreamingPersistenceSettings::ShouldRuntimeRespawnAnyActor

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceSettings.h, строка 47 · function

```
bool ULevelStreamingPersistenceSettings::ShouldRuntimeRespawnAnyActor() const
```

AST · строки 47–50

```
49 Возвращает !RuntimeRespawnedActorClasses.IsEmpty()
```

<a id="sym-663374"></a>

## ULevelStreamingPersistenceSettings::ShouldPersistRuntimeActorClass

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceSettings.h, строка 52 · prototype

```
bool ULevelStreamingPersistenceSettings::ShouldPersistRuntimeActorClass(TSubclassOf<AActor> Class) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663224)

<a id="sym-663375"></a>

## ULevelStreamingPersistenceSettings::ShouldPersistAnyActorDestruction

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceSettings.h, строка 54 · function

```
bool ULevelStreamingPersistenceSettings::ShouldPersistAnyActorDestruction() const
```

AST · строки 54–57

```
56 Возвращает bPersistAllActorDestruction || !PersistedActorDestructionAllowList.IsEmpty()
```

<a id="sym-663376"></a>

## ULevelStreamingPersistenceSettings::ShouldIncludePersistentLevel

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceSettings.h, строка 59 · function

```
bool ULevelStreamingPersistenceSettings::ShouldIncludePersistentLevel() const
```

AST · строки 59–59

```
59 Возвращает bIncludePersistentLevel
```

<a id="sym-663377"></a>

## ULevelStreamingPersistenceSettings::CanRemoveActorsBeforeBeginPlay

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceSettings.h, строка 60 · function

```
bool ULevelStreamingPersistenceSettings::CanRemoveActorsBeforeBeginPlay() const
```

AST · строки 60–60

```
60 Возвращает bCanRemoveActorsBeforeBeginPlay
```

<a id="sym-663378"></a>

## ULevelStreamingPersistenceSettings::ShouldPersistActorDestruction

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceSettings.h, строка 62 · prototype

```
bool ULevelStreamingPersistenceSettings::ShouldPersistActorDestruction(const AActor * Actor) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663225)

<a id="sym-663379"></a>

## ULevelStreamingPersistenceSettings::ListClassProperties

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistenceSettings.h, строка 88 · prototype

```
TArray<FString> ULevelStreamingPersistenceSettings::ListClassProperties()
```

[Разбор связанной реализации](symbols-0664.md#sym-663226)

Комментарий исходника

```
Populate property dropdown for entries in 'Properties'
```

<a id="sym-663380"></a>

## FLevelStreamingPersistentObjectPropertyBag::FLevelStreamingPersistentObjectPropertyBag

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 11 · prototype

```
FLevelStreamingPersistentObjectPropertyBag::FLevelStreamingPersistentObjectPropertyBag()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-663381"></a>

## FLevelStreamingPersistentObjectPropertyBag::FLevelStreamingPersistentObjectPropertyBag

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 12 · prototype

```
FLevelStreamingPersistentObjectPropertyBag::FLevelStreamingPersistentObjectPropertyBag(FLevelStreamingPersistentObjectPropertyBag && InOther)
```

[Разбор связанной реализации](symbols-0664.md#sym-663227)

<a id="sym-663382"></a>

## FLevelStreamingPersistentObjectPropertyBag::Initialize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 13 · prototype

```
bool FLevelStreamingPersistentObjectPropertyBag::Initialize(TFunctionRef<const UPropertyBag * ()> InFunc)
```

[Разбор связанной реализации](symbols-0664.md#sym-663228)

<a id="sym-663383"></a>

## FLevelStreamingPersistentObjectPropertyBag::IsValid

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 14 · function

```
bool FLevelStreamingPersistentObjectPropertyBag::IsValid() const
```

Возвращает результат PropertyBag.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает PropertyBag.IsValid()
```

<a id="sym-663384"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetPropertyBagStruct

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 15 · function

```
const UPropertyBag * FLevelStreamingPersistentObjectPropertyBag::GetPropertyBagStruct() const
```

Возвращает результат PropertyBag.GetPropertyBagStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает PropertyBag.GetPropertyBagStruct()
```

<a id="sym-663385"></a>

## FLevelStreamingPersistentObjectPropertyBag::FindPropertyByName

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 16 · prototype

```
const FProperty * FLevelStreamingPersistentObjectPropertyBag::FindPropertyByName(const FName InPropertyName) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663229)

<a id="sym-663386"></a>

## FLevelStreamingPersistentObjectPropertyBag::CopyPropertyValueFromObject

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 17 · prototype

```
const FProperty * FLevelStreamingPersistentObjectPropertyBag::CopyPropertyValueFromObject(const UObject * InObject,const FProperty * InObjectProperty)
```

[Разбор связанной реализации](symbols-0664.md#sym-663232)

<a id="sym-663387"></a>

## FLevelStreamingPersistentObjectPropertyBag::CopyPropertyValueFromPropertyBag

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 18 · prototype

```
const FProperty * FLevelStreamingPersistentObjectPropertyBag::CopyPropertyValueFromPropertyBag(const FLevelStreamingPersistentObjectPropertyBag & InPropertyBag,const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0664.md#sym-663233)

<a id="sym-663388"></a>

## FLevelStreamingPersistentObjectPropertyBag::CopyPropertyValueToObject

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 19 · prototype

```
const FProperty * FLevelStreamingPersistentObjectPropertyBag::CopyPropertyValueToObject(UObject * InObject,const FProperty * InObjectProperty) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663234)

<a id="sym-663389"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetCompatibleProperty

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 20 · prototype

```
const FProperty * FLevelStreamingPersistentObjectPropertyBag::GetCompatibleProperty(const FProperty * InObjectProperty) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663231)

<a id="sym-663390"></a>

## FLevelStreamingPersistentObjectPropertyBag::ComparePropertyValueWithObject

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 21 · prototype

```
bool FLevelStreamingPersistentObjectPropertyBag::ComparePropertyValueWithObject(const UObject * InObject,const FProperty * InObjectProperty,bool & bOutIsIdentical) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663230)

<a id="sym-663391"></a>

## FLevelStreamingPersistentObjectPropertyBag::ForEachProperty

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 22 · prototype

```
void FLevelStreamingPersistentObjectPropertyBag::ForEachProperty(TFunctionRef<void (const FProperty *)> Func) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663235)

<a id="sym-663392"></a>

## FLevelStreamingPersistentObjectPropertyBag::DumpContent

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 23 · prototype

```
void FLevelStreamingPersistentObjectPropertyBag::DumpContent(TFunctionRef<void (const FProperty *,const FString &)> Func,const TArray<const FProperty * > * InDumpProperties=nullptr)
```

[Разбор связанной реализации](symbols-0664.md#sym-663238)

<a id="sym-663393"></a>

## FLevelStreamingPersistentObjectPropertyBag::Serialize

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 24 · prototype

```
void FLevelStreamingPersistentObjectPropertyBag::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0664.md#sym-663241)

<a id="sym-663394"></a>

## FLevelStreamingPersistentObjectPropertyBag::SetPropertyValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 28 · prototype

```
bool FLevelStreamingPersistentObjectPropertyBag::SetPropertyValue(const FName InPropertyName,const PropertyType & InPropertyValue)
```

[Разбор связанной реализации](symbols-0664.md#sym-663402)

<a id="sym-663395"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetPropertyValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 31 · prototype

```
bool FLevelStreamingPersistentObjectPropertyBag::GetPropertyValue(const FName InPropertyName,PropertyType & OutPropertyValue) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663403)

<a id="sym-663396"></a>

## FLevelStreamingPersistentObjectPropertyBag::SetPropertyValueFromString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 33 · prototype

```
bool FLevelStreamingPersistentObjectPropertyBag::SetPropertyValueFromString(const FName InPropertyName,const FString & InPropertyValue)
```

[Разбор связанной реализации](symbols-0664.md#sym-663237)

<a id="sym-663397"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetPropertyValueAsString

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 34 · prototype

```
bool FLevelStreamingPersistentObjectPropertyBag::GetPropertyValueAsString(const FName InPropertyName,FString & OutPropertyValueAsString) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663236)

<a id="sym-663398"></a>

## FLevelStreamingPersistentObjectPropertyBag::SetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 38 · prototype

```
EPropertyBagResult FLevelStreamingPersistentObjectPropertyBag::SetValue(const FName InPropertyName,const PropertyType & InPropertyValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-663399"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 41 · prototype

```
TValueOrError<PropertyType,EPropertyBagResult> FLevelStreamingPersistentObjectPropertyBag::GetValue(const FName InPropertyName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-663400"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetValueStruct

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 44 · prototype

```
TValueOrError<PropertyType,EPropertyBagResult> FLevelStreamingPersistentObjectPropertyBag::GetValueStruct(const FName InPropertyName) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663401)

<a id="sym-663401"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetValueStruct

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 53 · function

```
TValueOrError<PropertyType,EPropertyBagResult> FLevelStreamingPersistentObjectPropertyBag::GetValueStruct(const FName InPropertyName) const
```

AST · строки 53–61

```
55 Объявляет — TValueOrError<FStructView, EPropertyBagResult> Result = PropertyBag.GetValueStruct(InPropertyName);
56 Если (Result.HasValue() && Result.GetValue().GetPtr<PropertyType>())
58   Возвращает MakeValue(Result.GetValue().Get<PropertyType>())
60 Возвращает MakeError(Result.HasError() ? Result.GetError() : EPropertyBagResult::PropertyNotFound)
```

<a id="sym-663402"></a>

## FLevelStreamingPersistentObjectPropertyBag::SetPropertyValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 64 · function

```
bool FLevelStreamingPersistentObjectPropertyBag::SetPropertyValue(const FName InPropertyName,const PropertyType & InPropertyValue)
```

AST · строки 64–76

```
66 Если (IsValid())
68   Объявляет — const FPropertyBagPropertyDesc* Desc = PropertyBag.FindPropertyDescByName(InPropertyName);
69   Если (Desc && (Desc->ValueType == TPropertyBagPropertyType<PropertyType>::Value))
71     Объявляет — EPropertyBagResult Result = SetValue(InPropertyName, InPropertyValue);
72     Возвращает Result == EPropertyBagResult::Success
75 Возвращает false
```

<a id="sym-663403"></a>

## FLevelStreamingPersistentObjectPropertyBag::GetPropertyValue

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/Public/LevelStreamingPersistentObjectPropertyBag.h, строка 79 · function

```
bool FLevelStreamingPersistentObjectPropertyBag::GetPropertyValue(const FName InPropertyName,PropertyType & OutPropertyValue) const
```

AST · строки 79–95

```
81 Если (IsValid())
83   Объявляет — const FPropertyBagPropertyDesc* Desc = PropertyBag.FindPropertyDescByName(InPropertyName);
84   Если (Desc && (Desc->ValueType == TPropertyBagPropertyType<PropertyType>::Value))
86     Объявляет — TValueOrError<PropertyType, EPropertyBagResult> Result = GetValue<PropertyType>(InPropertyName);
87     Если (Result.HasValue())
89       Записывает в OutPropertyValue значение Result.GetValue()
90       Возвращает true
94 Возвращает false
```

<a id="sym-663404"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/LinuxDeviceProfileSelector/Source/LinuxDeviceProfileSelector/Private/LinuxDeviceProfileSelectorModule.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FLinuxDeviceProfileSelectorModule,LinuxDeviceProfileSelector)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-663405"></a>

## FLinuxDeviceProfileSelectorModule::StartupModule

Plugins/Runtime/LinuxDeviceProfileSelector/Source/LinuxDeviceProfileSelector/Private/LinuxDeviceProfileSelectorModule.cpp, строка 11 · function

```
void FLinuxDeviceProfileSelectorModule::StartupModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-663406"></a>

## FLinuxDeviceProfileSelectorModule::ShutdownModule

Plugins/Runtime/LinuxDeviceProfileSelector/Source/LinuxDeviceProfileSelector/Private/LinuxDeviceProfileSelectorModule.cpp, строка 16 · function

```
void FLinuxDeviceProfileSelectorModule::ShutdownModule()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-663407"></a>

## FLinuxDeviceProfileSelectorModule::GetRuntimeDeviceProfileName

Plugins/Runtime/LinuxDeviceProfileSelector/Source/LinuxDeviceProfileSelector/Private/LinuxDeviceProfileSelectorModule.cpp, строка 21 · function

```
FString const FLinuxDeviceProfileSelectorModule::GetRuntimeDeviceProfileName()
```

AST · строки 21–68

```
23 Объявляет — static FString ProfileName;
25 Если (ProfileName.IsEmpty())
27   Ветка препроцессора — #if UE_IS_COOKED_EDITOR
29     Записывает в ProfileName значение TEXT("LinuxCookedEditor")
30     Ветка препроцессора — #else
32       Записывает в ProfileName значение FPlatformProperties::PlatformName()
34       Если (!IsRunningDedicatedServer() && !GIsEditor && IHeadMountedDisplayModule::IsAvailable())
36         Объявляет — IHeadMountedDisplayModule& HMDModule = IHeadMountedDisplayModule::Get();
37         Если (HMDModule.IsStandaloneStereoOnlyDevice())
40           Объявляет — FString HMDRequestedProfileName = HMDModule.GetDeviceSystemName();
42           Если (!HMDRequestedProfileName.IsEmpty())
44             Объявляет — FString RuntimeName, DeviceDriverName;
47             Если (HMDRequestedProfileName.Split(TEXT(":"), &RuntimeName, &DeviceDriverName))
49               Вызывает DeviceDriverName.TrimStartAndEndInline()
51               Если (!DeviceDriverName.IsEmpty())
53                 Записывает в ProfileName значение DeviceDriverName
56             Иначе
58               Записывает в ProfileName значение HMDRequestedProfileName
66 Вызывает UE_LOGF(LogLinux, Log, "Selected Device Profile: [%ls]", *ProfileName)
67 Возвращает ProfileName
```

<a id="sym-663408"></a>

## FLinuxDeviceProfileSelectorModule::GetRuntimeDeviceProfileName

Plugins/Runtime/LinuxDeviceProfileSelector/Source/LinuxDeviceProfileSelector/Private/LinuxDeviceProfileSelectorModule.h, строка 16 · prototype

```
const FString FLinuxDeviceProfileSelectorModule::GetRuntimeDeviceProfileName()
```

Комментарий исходника

```
Begin IDeviceProfileSelectorModule interface
```

<a id="sym-663409"></a>

## FLinuxDeviceProfileSelectorModule::StartupModule

Plugins/Runtime/LinuxDeviceProfileSelector/Source/LinuxDeviceProfileSelector/Private/LinuxDeviceProfileSelectorModule.h, строка 21 · prototype

```
void FLinuxDeviceProfileSelectorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0664.md#sym-663405)

Комментарий исходника

```
Begin IModuleInterface interface
```

<a id="sym-663410"></a>

## FLinuxDeviceProfileSelectorModule::ShutdownModule

Plugins/Runtime/LinuxDeviceProfileSelector/Source/LinuxDeviceProfileSelector/Private/LinuxDeviceProfileSelectorModule.h, строка 22 · prototype

```
void FLinuxDeviceProfileSelectorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0664.md#sym-663406)

<a id="sym-663411"></a>

## FLinuxDeviceProfileSelectorModule::~FLinuxDeviceProfileSelectorModule

Plugins/Runtime/LinuxDeviceProfileSelector/Source/LinuxDeviceProfileSelector/Private/LinuxDeviceProfileSelectorModule.h, строка 29 · function

```
FLinuxDeviceProfileSelectorModule::~FLinuxDeviceProfileSelectorModule()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-663412"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/LiveLinkOverNDisplayModule.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkOverNDisplay)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-663413"></a>

## FLiveLinkOverNDisplayModule::FLiveLinkOverNDisplayModule

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/LiveLinkOverNDisplayModule.cpp, строка 23 · function

```
FLiveLinkOverNDisplayModule::FLiveLinkOverNDisplayModule()
```

AST · строки 23–27

```
24 Инициализирует — : LiveLinkReplicator(MakeUnique<FNDisplayLiveLinkSubjectReplicator>())
25 Пустое тело функции.
```

<a id="sym-663414"></a>

## FLiveLinkOverNDisplayModule::StartupModule

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/LiveLinkOverNDisplayModule.cpp, строка 29 · function

```
void FLiveLinkOverNDisplayModule::StartupModule()
```

AST · строки 29–45

```
32 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddRaw(this, &FLiveLinkOverNDisplayModule::OnEngineLoopInitComplete)
34 Ветка препроцессора — #if WITH_EDITOR
35   Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
37     Вызывает SettingsModule->RegisterSettings( "Project", "Plugins", "LiveLink over nDisplay", LOCTEXT("LiveLinkOverNDisplaySettingsName", "LiveLink over nDisplay"), LOCTEXT("LiveLinkOverNDisplaySettingsDescription", "Configure LiveLink over nDisplay."), GetMutableDefault<ULiveLinkOverNDisplaySettings>() )
```

<a id="sym-663415"></a>

## FLiveLinkOverNDisplayModule::ShutdownModule

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/LiveLinkOverNDisplayModule.cpp, строка 47 · function

```
void FLiveLinkOverNDisplayModule::ShutdownModule()
```

AST · строки 47–57

```
49 Ветка препроцессора — #if WITH_EDITOR
50   Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
52     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "LiveLink over nDisplay")
56 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.RemoveAll(this)
```

<a id="sym-663416"></a>

## FLiveLinkOverNDisplayModule::GetSubjectReplicator

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/LiveLinkOverNDisplayModule.cpp, строка 59 · function

```
FNDisplayLiveLinkSubjectReplicator & FLiveLinkOverNDisplayModule::GetSubjectReplicator()
```

Границы Ctags · строки 59–62

```
61 Возвращает *LiveLinkReplicator
```

<a id="sym-663417"></a>

## FLiveLinkOverNDisplayModule::OnEngineLoopInitComplete

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/LiveLinkOverNDisplayModule.cpp, строка 64 · function

```
void FLiveLinkOverNDisplayModule::OnEngineLoopInitComplete()
```

AST · строки 64–76

```
68 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterStartScene().AddRaw(this, &FLiveLinkOverNDisplayModule::OnDisplayClusterStartSceneCallback)
69 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterEndScene().AddRaw(this, &FLiveLinkOverNDisplayModule::OnDisplayClusterEndSceneCallback)
72 Вызывает LiveLinkReplicator->Initialize()
75 Вызывает OnDisplayClusterStartSceneCallback()
```

<a id="sym-663418"></a>

## FLiveLinkOverNDisplayModule::OnDisplayClusterStartSceneCallback

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/LiveLinkOverNDisplayModule.cpp, строка 78 · function

```
void FLiveLinkOverNDisplayModule::OnDisplayClusterStartSceneCallback() const
```

AST · строки 78–88

```
80 Если (IDisplayCluster::IsAvailable() && IDisplayCluster::Get().GetOperationMode() == EDisplayClusterOperationMode::Cluster)
82   Если (GetDefault<ULiveLinkOverNDisplaySettings>()->IsLiveLinkOverNDisplayEnabled())
85     Вызывает LiveLinkReplicator->Activate()
```

<a id="sym-663419"></a>

## FLiveLinkOverNDisplayModule::OnDisplayClusterEndSceneCallback

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/LiveLinkOverNDisplayModule.cpp, строка 90 · function

```
void FLiveLinkOverNDisplayModule::OnDisplayClusterEndSceneCallback() const
```

Передаёт управление LiveLinkReplicator->Deactivate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–94

```
93 Вызывает LiveLinkReplicator->Deactivate()
```

<a id="sym-663420"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/LiveLinkOverNDisplayModule.cpp, строка 99 · prototype

```
IMPLEMENT_MODULE(FLiveLinkOverNDisplayModule,LiveLinkOverNDisplay)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-663421"></a>

## FLiveLinkOverNDisplayModule::FLiveLinkOverNDisplayModule

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/LiveLinkOverNDisplayModule.h, строка 19 · prototype

```
FLiveLinkOverNDisplayModule::FLiveLinkOverNDisplayModule()
```

[Разбор связанной реализации](symbols-0664.md#sym-663413)

<a id="sym-663422"></a>

## FLiveLinkOverNDisplayModule::StartupModule

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/LiveLinkOverNDisplayModule.h, строка 22 · prototype

```
void FLiveLinkOverNDisplayModule::StartupModule()
```

[Разбор связанной реализации](symbols-0664.md#sym-663414)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-663423"></a>

## FLiveLinkOverNDisplayModule::ShutdownModule

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/LiveLinkOverNDisplayModule.h, строка 23 · prototype

```
void FLiveLinkOverNDisplayModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0664.md#sym-663415)

<a id="sym-663424"></a>

## FLiveLinkOverNDisplayModule::GetSubjectReplicator

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/LiveLinkOverNDisplayModule.h, строка 26 · prototype

```
FNDisplayLiveLinkSubjectReplicator & FLiveLinkOverNDisplayModule::GetSubjectReplicator()
```

[Разбор связанной реализации](symbols-0664.md#sym-663416)

<a id="sym-663425"></a>

## FLiveLinkOverNDisplayModule::OnEngineLoopInitComplete

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/LiveLinkOverNDisplayModule.h, строка 31 · prototype

```
void FLiveLinkOverNDisplayModule::OnEngineLoopInitComplete()
```

[Разбор связанной реализации](symbols-0664.md#sym-663417)

<a id="sym-663426"></a>

## FLiveLinkOverNDisplayModule::OnDisplayClusterStartSceneCallback

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/LiveLinkOverNDisplayModule.h, строка 32 · prototype

```
void FLiveLinkOverNDisplayModule::OnDisplayClusterStartSceneCallback() const
```

[Разбор связанной реализации](symbols-0664.md#sym-663418)

<a id="sym-663427"></a>

## FLiveLinkOverNDisplayModule::OnDisplayClusterEndSceneCallback

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/LiveLinkOverNDisplayModule.h, строка 33 · prototype

```
void FLiveLinkOverNDisplayModule::OnDisplayClusterEndSceneCallback() const
```

[Разбор связанной реализации](symbols-0664.md#sym-663419)

<a id="sym-663428"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/LiveLinkOverNDisplayPrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkOverNDisplay,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-663429"></a>

## ULiveLinkOverNDisplaySettings::ULiveLinkOverNDisplaySettings

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/LiveLinkOverNDisplaySettings.cpp, строка 9 · function

```
ULiveLinkOverNDisplaySettings::ULiveLinkOverNDisplaySettings()
```

AST · строки 9–19

```
11 Объявляет — FString BoolValue;
12 Объявляет — const bool bIsFoundOnCommandLine = FParse::Value(FCommandLine::Get(), TEXT("-EnableLiveLinkOverNDisplay="), BoolValue);
14 Если (bIsFoundOnCommandLine)
16   Вызывает UE_LOGF(LogLiveLinkOverNDisplay, Log, "Overriding LiveLinkOverNDisplay enable flag from command line with value '%ls'", *BoolValue)
17   Записывает в bIsEnabledFromCommandLine значение BoolValue.ToBool()
```

<a id="sym-663430"></a>

## UNDisplayAgentVirtualSubject::Update

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayAgentVirtualSubject.cpp, строка 8 · function

```
void UNDisplayAgentVirtualSubject::Update()
```

Передаёт управление UpdateTranslatorsForThisFrame без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 8–11

```
10 Вызывает UpdateTranslatorsForThisFrame()
```

<a id="sym-663431"></a>

## UNDisplayAgentVirtualSubject::UpdateFrameData

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayAgentVirtualSubject.cpp, строка 13 · function

```
void UNDisplayAgentVirtualSubject::UpdateFrameData(FLiveLinkFrameDataStruct && NewFrameData)
```

AST · строки 13–16

```
15 Вызывает UpdateFrameDataSnapshot(MoveTemp(NewFrameData))
```

<a id="sym-663432"></a>

## UNDisplayAgentVirtualSubject::SetTrackedSubjectInfo

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayAgentVirtualSubject.cpp, строка 18 · function

```
void UNDisplayAgentVirtualSubject::SetTrackedSubjectInfo(const FLiveLinkSubjectKey & InSubjectKey,TSubclassOf<ULiveLinkRole> InRole)
```

AST · строки 18–22

```
20 Записывает в AssociatedSubject значение InSubjectKey
21 Записывает в Role значение InRole
```

<a id="sym-663433"></a>

## UNDisplayAgentVirtualSubject::UpdateTranslators

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayAgentVirtualSubject.cpp, строка 24 · function

```
void UNDisplayAgentVirtualSubject::UpdateTranslators(const TArray<ULiveLinkFrameTranslator * > & SourceTranslators)
```

AST · строки 24–31

```
26 Перебор — for (const ULiveLinkFrameTranslator* SourceTranslator : SourceTranslators)
28   Объявляет — ULiveLinkFrameTranslator* NewTranslator = DuplicateObject(SourceTranslator, this);
29   Вызывает FrameTranslators.Add(NewTranslator)
```

<a id="sym-663434"></a>

## UNDisplayAgentVirtualSubject::Update

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayAgentVirtualSubject.h, строка 26 · prototype

```
void UNDisplayAgentVirtualSubject::Update()
```

[Разбор связанной реализации](symbols-0664.md#sym-663430)

Комментарий исходника

```
~ Begin ULiveLinkVirtualSubject interface
```

<a id="sym-663435"></a>

## UNDisplayAgentVirtualSubject::UpdateFrameData

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayAgentVirtualSubject.h, строка 29 · prototype

```
void UNDisplayAgentVirtualSubject::UpdateFrameData(FLiveLinkFrameDataStruct && NewFrameData)
```

[Разбор связанной реализации](symbols-0664.md#sym-663431)

<a id="sym-663436"></a>

## UNDisplayAgentVirtualSubject::SetTrackedSubjectInfo

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayAgentVirtualSubject.h, строка 32 · prototype

```
void UNDisplayAgentVirtualSubject::SetTrackedSubjectInfo(const FLiveLinkSubjectKey & SubjectKey,TSubclassOf<ULiveLinkRole> Role)
```

[Разбор связанной реализации](symbols-0664.md#sym-663432)

<a id="sym-663437"></a>

## UNDisplayAgentVirtualSubject::UpdateTranslators

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayAgentVirtualSubject.h, строка 34 · prototype

```
void UNDisplayAgentVirtualSubject::UpdateTranslators(const TArray<ULiveLinkFrameTranslator * > & SourceTranslators)
```

[Разбор связанной реализации](symbols-0664.md#sym-663433)

<a id="sym-663438"></a>

## UNDisplayAgentVirtualSubject::GetAssociatedSubjectKey

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayAgentVirtualSubject.h, строка 36 · function

```
FLiveLinkSubjectKey UNDisplayAgentVirtualSubject::GetAssociatedSubjectKey() const
```

AST · строки 36–36

```
36 Возвращает AssociatedSubject
```

<a id="sym-663439"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNDisplayLiveLinkSubjectReplicator,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-663440"></a>

## FNDisplayLiveLinkSubjectReplicator::~FNDisplayLiveLinkSubjectReplicator

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 24 · function

```
FNDisplayLiveLinkSubjectReplicator::~FNDisplayLiveLinkSubjectReplicator()
```

AST · строки 24–28

```
26 Вызывает Deactivate()
27 Вызывает Release()
```

<a id="sym-663441"></a>

## FNDisplayLiveLinkSubjectReplicator::IsActive

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 30 · function

```
bool FNDisplayLiveLinkSubjectReplicator::IsActive() const
```

Результат определяет оператор != для левого операнда LiveLinkClient и правого операнда nullptr.

AST · строки 30–33

```
32 Возвращает LiveLinkClient != nullptr
```

<a id="sym-663442"></a>

## FNDisplayLiveLinkSubjectReplicator::GetSyncId

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 35 · function

```
FString FNDisplayLiveLinkSubjectReplicator::GetSyncId() const
```

AST · строки 35–39

```
37 Объявляет — static const FString SyncId = TEXT("NDisplayLiveLinkSyncObject");
38 Возвращает SyncId
```

<a id="sym-663443"></a>

## FNDisplayLiveLinkSubjectReplicator::SerializeDC

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 41 · function

```
void FNDisplayLiveLinkSubjectReplicator::SerializeDC(FArchive & Ar)
```

AST · строки 41–55

```
45 Если (Ar.IsLoading())
47   Если (IDisplayCluster::Get().GetClusterMgr()->IsPrimary())
49     Завершает вызов без значения
54 Вызывает OnDataSynchronization(Ar)
```

<a id="sym-663444"></a>

## FNDisplayLiveLinkSubjectReplicator::AddReferencedObjects

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 57 · function

```
void FNDisplayLiveLinkSubjectReplicator::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 57–63

```
59 Перебор — for (auto& Subject : TrackedSubjects)
61   Вызывает Collector.AddReferencedObject(Subject)
```

<a id="sym-663445"></a>

## FNDisplayLiveLinkSubjectReplicator::Initialize

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 65 · function

```
void FNDisplayLiveLinkSubjectReplicator::Initialize()
```

AST · строки 65–97

```
67 Если (IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
70   Записывает в LiveLinkClient значение &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName)
71   Вызывает IModularFeatures::Get().OnModularFeatureUnregistered().AddRaw(this, &FNDisplayLiveLinkSubjectReplicator::OnModularFeatureRemoved)
73   Если (IDisplayCluster::IsAvailable())
75     Если (IDisplayCluster::Get().GetClusterMgr()->IsSecondary())
77       Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterFailoverPrimaryNodeChanged().AddRaw(this, &FNDisplayLiveLinkSubjectReplicator::OnDisplayClusterPrimaryNodeChanged)
80       Вызывает FCoreDelegates::OnBeginFrame.AddRaw(this, &FNDisplayLiveLinkSubjectReplicator::OnEngineBeginFrame)
83       Вызывает LiveLinkClient->OnLiveLinkSourceRemoved().AddRaw(this, &FNDisplayLiveLinkSubjectReplicator::OnLiveLinkSourceRemoved)
85       Вызывает ReInitializeVirtualSource()
88   Иначе
90     Вызывает UE_LOGF(LogNDisplayLiveLinkSubjectReplicator, Error, "Can't initialize LiveLink Subject Replicator for nDisplay because nDisplay is not available.")
93 Иначе
95   Вызывает UE_LOGF(LogNDisplayLiveLinkSubjectReplicator, Error, "Can't initialize LiveLink Subject Replicator for nDisplay because LiveLink is not available.")
```

<a id="sym-663446"></a>

## FNDisplayLiveLinkSubjectReplicator::Release

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 99 · function

```
void FNDisplayLiveLinkSubjectReplicator::Release()
```

AST · строки 99–117

```
101 Вызывает IModularFeatures::Get().OnModularFeatureUnregistered().RemoveAll(this)
102 Вызывает FCoreDelegates::OnBeginFrame.RemoveAll(this)
104 Если (LiveLinkClient && IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
106   Вызывает LiveLinkClient->OnLiveLinkSourceRemoved().RemoveAll(this)
107   Вызывает LiveLinkClient->RemoveSource(LiveLinkSourceGuid)
110 Если (IDisplayCluster::IsAvailable())
112   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterFailoverPrimaryNodeChanged().RemoveAll(this)
116 Вызывает TrackedSubjects.Empty()
```

<a id="sym-663447"></a>

## FNDisplayLiveLinkSubjectReplicator::Activate

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 119 · function

```
void FNDisplayLiveLinkSubjectReplicator::Activate()
```

AST · строки 119–138

```
121 Вызывает UE_LOGF(LogNDisplayLiveLinkSubjectReplicator, Log, "Registering sync object.")
129 Если (IDisplayCluster::IsAvailable())
131   Объявляет — IDisplayClusterClusterManager* ClusterManager = IDisplayCluster::Get().GetClusterMgr();
132   Вызывает ClusterManager->RegisterSyncObject(this, EDisplayClusterSyncGroup::PreTick)
134 Иначе
136   Вызывает UE_LOGF(LogNDisplayLiveLinkSubjectReplicator, Warning, "Can't activate LiveLink Subject Replicator for nDisplay because nDisplay is not available.")
```

<a id="sym-663448"></a>

## FNDisplayLiveLinkSubjectReplicator::Deactivate

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 140 · function

```
void FNDisplayLiveLinkSubjectReplicator::Deactivate()
```

AST · строки 140–151

```
142 Вызывает UE_LOGF(LogNDisplayLiveLinkSubjectReplicator, Log, "Unregistering sync object.")
144 Если (IDisplayCluster::IsAvailable())
146   Если (IDisplayClusterClusterManager* ClusterManager = IDisplayCluster::Get().GetClusterMgr())
148     Вызывает ClusterManager->UnregisterSyncObject(this)
```

<a id="sym-663449"></a>

## FNDisplayLiveLinkSubjectReplicator::OnEngineBeginFrame

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 153 · function

```
void FNDisplayLiveLinkSubjectReplicator::OnEngineBeginFrame()
```

AST · строки 153–185

```
155 Если (bBecamePrimary)
158   Вызывает Release()
159   Вызывает Initialize()
163   Объявляет — constexpr bool bIncludeDisabled = true;
164   Объявляет — constexpr bool bIncludeVirtual = true;
165   Вызывает SetSubjectsEnabled(bIncludeDisabled, bIncludeVirtual, true)
167   Записывает в bBecamePrimary значение false
171 Иначе
171   Если (LiveLinkClient)
173     Вызывает check(IDisplayCluster::Get().GetClusterMgr()->IsSecondary())
175     Объявляет — const bool bIncludeDisabled = false;
176     Объявляет — const bool bIncludeVirtual = true;
177     Вызывает SetSubjectsEnabled(bIncludeDisabled, bIncludeVirtual, false)
180     Перебор — for (const UNDisplayAgentVirtualSubject* OurSubject : TrackedSubjects)
182       Вызывает LiveLinkClient->SetSubjectEnabled(OurSubject->GetSubjectKey(), true)
```

<a id="sym-663450"></a>

## FNDisplayLiveLinkSubjectReplicator::OnDataSynchronization

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 187 · function

```
void FNDisplayLiveLinkSubjectReplicator::OnDataSynchronization(FArchive & Ar)
```

AST · строки 187–345

```
190 Объявляет — const bool bIsSaving = Ar.IsSaving();
191 Объявляет — bool bContinue = bIsSaving;
193 Объявляет — EFrameType FrameType = EFrameType::DataOnly;
196 Объявляет — TArray<FLiveLinkSubjectKey, TInlineAllocator<16>> LastFrameSubjectKeys;
197 Перебор — for (const UNDisplayAgentVirtualSubject* Subject : TrackedSubjects)
199   Вызывает LastFrameSubjectKeys.Add(Subject->GetAssociatedSubjectKey())
202 Если (bIsSaving)
204   Если (LiveLinkClient)
217     Объявляет — const bool bIncludeDisabled = false;
218     Объявляет — const bool bIncludeVirtuals = true;
219     Объявляет — TArray<FLiveLinkSubjectKey> ThisFramesSubjects = LiveLinkClient->GetSubjects(bIncludeDisabled, bIncludeVirtuals);
220     Перебор — for (FLiveLinkSubjectKey& SubjectKey : ThisFramesSubjects)
222       Объявляет — const FName SubjectName = SubjectKey.SubjectName;
223       Объявляет — TSubclassOf<ULiveLinkRole> SubjectRole = LiveLinkClient->GetSubjectRole_AnyThread(SubjectKey);
227       Объявляет — TArray<FGuid> ValidSources = LiveLinkClient->GetSources(false);
229       Если (bIncludeVirtuals)
231         Обновляет ValidSources операцией += с LiveLinkClient->GetVirtualSources(false)
234       Объявляет — const bool bIsSourceValid = ValidSources.ContainsByPredicate([SubjectKey](const FGuid& Other) { return Other == SubjectKey.Source; });
236       Если (!bIsSourceValid)
238         Вызывает UE_LOGF(LogNDisplayLiveLinkSubjectReplicator, Verbose, "Controller could not evaluate Subject '%ls'. Its source is marked as pending kill.", *SubjectName.ToString())
239         Переходит к следующей итерации — continue;
242       Объявляет — FLiveLinkSubjectFrameData SubjectFrameData;
243       Если (LiveLinkClient->EvaluateFrame_AnyThread(SubjectName, SubjectRole, SubjectFrameData))
245         Если (auto* FoundSujectDataPtr = TrackedSubjects.FindByPredicate( [SubjectKey](const UNDisplayAgentVirtualSubject* Other) { return Other->GetAssociatedSubjectKey().SubjectName == SubjectKey.SubjectName; }))
248           Объявляет — UNDisplayAgentVirtualSubject* FoundSubjectData = *FoundSujectDataPtr;
249           Если (SubjectFrameData.StaticData != FoundSubjectData->GetStaticData() || FoundSubjectData->GetAssociatedSubjectKey() != SubjectKey || FoundSubjectData->GetRole() != SubjectRole)
253             Записывает в FrameType значение EFrameType::UpdatedSubject
255           Иначе
257             Записывает в FrameType значение EFrameType::DataOnly
260         Иначе
262           Записывает в FrameType значение EFrameType::NewSubject
266         Вызывает LastFrameSubjectKeys.Remove(SubjectKey)
268         Операция — Ar << bContinue
270         Вызывает HandleFrame(Ar, FrameType, SubjectKey, SubjectRole, SubjectFrameData)
272       Иначе
274         Вызывает UE_LOGF(LogNDisplayLiveLinkSubjectReplicator, Verbose, "Controller could not evaluate Subject '%ls'. It could have starved.", *SubjectName.ToString())
281   Записывает в bContinue значение false
282   Операция — Ar << bContinue
284 Иначе
296   Объявляет — TSubclassOf<ULiveLinkRole> SubjectRole;
297   Объявляет — FLiveLinkSubjectKey SubjectKey;
298   Объявляет — FLiveLinkSubjectFrameData SubjectFrameData;
300   Цикл с условием — while (true)
302     Операция — Ar << bContinue
303     Если (bContinue)
306       Вызывает HandleFrame(Ar, FrameType, SubjectKey, SubjectRole, SubjectFrameData)
307       Если (!SubjectKey.SubjectName.IsNone())
309         Вызывает ProcessLiveLinkData_Agent(FrameType, SubjectKey, SubjectFrameData.FrameData)
311         Вызывает LastFrameSubjectKeys.RemoveSingleSwap(SubjectKey)
314     Иначе
316       Выходит из ближайшего цикла или switch — break;
322 Если (LiveLinkClient)
324   Перебор — for (const FLiveLinkSubjectKey& ItemSubjectKey : LastFrameSubjectKeys)
326     Вызывает UE_LOGF(LogNDisplayLiveLinkSubjectReplicator, Verbose, "Subject '%ls' was not processed. Removing it from our list.", *ItemSubjectKey.SubjectName.ToString())
328     Если (!bIsSaving)
330       Объявляет — const FLiveLinkSubjectKey ReplicatedSubjectKey(LiveLinkSourceGuid, ItemSubjectKey.SubjectName);
331       Вызывает LiveLinkClient->RemoveVirtualSubject(ReplicatedSubjectKey)
334     Объявляет — const int32 FoundIndex = TrackedSubjects.IndexOfByPredicate([ItemSubjectKey](const UNDisplayAgentVirtualSubject* Other) { return Other->GetAssociatedSubjectKey() == ItemSubjectKey; });
335     Если (TrackedSubjects.IsValidIndex(FoundIndex))
337       Вызывает TrackedSubjects.RemoveAtSwap(FoundIndex)
341 Иначе
343   Вызывает TrackedSubjects.Reset()
```

<a id="sym-663451"></a>

## FNDisplayLiveLinkSubjectReplicator::OnDataSynchronization::__anona8cab6c50102

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 234 · function

```
FNDisplayLiveLinkSubjectReplicator::OnDataSynchronization::__anona8cab6c50102(const FGuid& Other)
```

Лямбда AST · строки 234–234

```
234 Захват лямбды — [SubjectKey]
234 Возвращает Other == SubjectKey.Source
```

<a id="sym-663452"></a>

## FNDisplayLiveLinkSubjectReplicator::OnDataSynchronization::__anona8cab6c50202

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 246 · function

```
FNDisplayLiveLinkSubjectReplicator::OnDataSynchronization::__anona8cab6c50202(const UNDisplayAgentVirtualSubject* Other)
```

Лямбда AST · строки 246–246

```
246 Захват лямбды — [SubjectKey]
246 Возвращает Other->GetAssociatedSubjectKey().SubjectName == SubjectKey.SubjectName
```

<a id="sym-663453"></a>

## FNDisplayLiveLinkSubjectReplicator::OnDataSynchronization::__anona8cab6c50302

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 334 · function

```
FNDisplayLiveLinkSubjectReplicator::OnDataSynchronization::__anona8cab6c50302(const UNDisplayAgentVirtualSubject* Other)
```

Лямбда AST · строки 334–334

```
334 Захват лямбды — [ItemSubjectKey]
334 Возвращает Other->GetAssociatedSubjectKey() == ItemSubjectKey
```

<a id="sym-663454"></a>

## FNDisplayLiveLinkSubjectReplicator::HandleFrame

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 347 · function

```
void FNDisplayLiveLinkSubjectReplicator::HandleFrame(FArchive & Ar,EFrameType & FrameType,FLiveLinkSubjectKey & SubjectKey,TSubclassOf<ULiveLinkRole> & SubjectRole,FLiveLinkSubjectFrameData & SubjectFrame)
```

AST · строки 347–363

```
350 Операция — Ar << FrameType
351 Операция — Ar << SubjectKey
354 Если (FrameType == EFrameType::NewSubject || FrameType == EFrameType::UpdatedSubject)
356   Вызывает HandleNewSubject(Ar, SubjectKey, SubjectRole, SubjectFrame)
360 Операция — Ar << SubjectFrame.FrameData
362 Вызывает UE_LOGF(LogNDisplayLiveLinkSubjectReplicator, VeryVerbose, "HandleFrame SubjectName=%ls FrameType=%d", *SubjectKey.SubjectName.ToString(), static_cast<uint8>(FrameType))
```

<a id="sym-663455"></a>

## FNDisplayLiveLinkSubjectReplicator::HandleNewSubject

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 365 · function

```
void FNDisplayLiveLinkSubjectReplicator::HandleNewSubject(FArchive & Ar,FLiveLinkSubjectKey & SubjectKey,TSubclassOf<ULiveLinkRole> & SubjectRole,FLiveLinkSubjectFrameData & SubjectFrame)
```

AST · строки 365–472

```
368 Операция — Ar << SubjectFrame.StaticData
370 Вызывает UE_LOGF(LogNDisplayLiveLinkSubjectReplicator, Verbose, "HandleNewSubject SubjectName=%ls", *SubjectKey.SubjectName.ToString())
373 Объявляет — UNDisplayAgentVirtualSubject* TrackedSubject = nullptr;
374 Если (auto* FoundSujectDataPtr = TrackedSubjects.FindByPredicate( [SubjectKey](const UNDisplayAgentVirtualSubject* Other) { return Other->GetAssociatedSubjectKey().SubjectName == SubjectKey.SubjectName; }))
377   Записывает в TrackedSubject значение *FoundSujectDataPtr
378   Вызывает UE_LOGF(LogNDisplayLiveLinkSubjectReplicator, Verbose, "HandleNewSubject SubjectName=%ls but was already tracked. Updating its info.", *SubjectKey.SubjectName.ToString())
381 Если (Ar.IsSaving())
383   Объявляет — FString RoleClassName = SubjectRole->GetPathName();
384   Операция — Ar << RoleClassName
387   Если (TrackedSubject == nullptr)
389     Записывает в TrackedSubject значение NewObject<UNDisplayAgentVirtualSubject>(GetTransientPackage())
390     Вызывает TrackedSubjects.Add(TrackedSubject)
394   Вызывает TrackedSubject->SetTrackedSubjectInfo(SubjectKey, SubjectRole)
395   Вызывает TrackedSubject->GetStaticData().InitializeWith(SubjectFrame.StaticData)
397 Иначе
399   Объявляет — FString RoleClassName;
400   Операция — Ar << RoleClassName
401   Записывает в SubjectRole значение StaticLoadClass(UObject::StaticClass(), NULL, *RoleClassName, NULL, LOAD_None, NULL)
405   Если (!IsValid(SubjectRole))
407     Вызывает UE_LOGF(LogNDisplayLiveLinkSubjectReplicator, Warning, "Unknown subject role class: %ls", *RoleClassName)
408     Завершает вызов без значения
412   Объявляет — ULiveLinkVirtualSubject* ReplicatedSubject = Cast<ULiveLinkVirtualSubject>(LiveLinkClient->GetSubjectSettings(SubjectKey));
415   Вызывает LiveLinkClient->SetSubjectEnabled(SubjectKey, false)
418   Если (TrackedSubject == nullptr)
420     Объявляет — const FLiveLinkSubjectKey ReplicatedSubjectKey(LiveLinkSourceGuid, SubjectKey.SubjectName);
421     Если (LiveLinkClient->AddVirtualSubject(ReplicatedSubjectKey, UNDisplayAgentVirtualSubject::StaticClass()))
424       Объявляет — const bool bIncludeDisabled = false;
425       Объявляет — const bool bIncludeVirtual = true;
426       Перебор — for (const FLiveLinkSubjectKey& FoundSubjectKey : LiveLinkClient->GetSubjects(bIncludeDisabled, bIncludeVirtual))
428         Если (FoundSubjectKey.SubjectName == SubjectKey.SubjectName)
431           Если (UNDisplayAgentVirtualSubject* NewlyCreatedSubject = Cast<UNDisplayAgentVirtualSubject>(LiveLinkClient->GetSubjectSettings(FoundSubjectKey)))
433             Записывает в TrackedSubject значение NewlyCreatedSubject
434             Вызывает TrackedSubjects.Add(NewlyCreatedSubject)
439       Вызывает checkf(TrackedSubject, TEXT("TrackedSubject '%s' was added but could not be found afterwards."), *SubjectKey.SubjectName.ToString())
441     Иначе
443       Вызывает UE_LOGF(LogNDisplayLiveLinkSubjectReplicator, Warning, "Could not create new subject '%ls'. It won't be tracked correctly on this node.", *SubjectKey.SubjectName.ToString())
447   Если (TrackedSubject)
450     Если (ReplicatedSubject)
452       Объявляет — const TArray<ULiveLinkFrameTranslator*>& Translators = ReplicatedSubject->GetTranslators();
453       Вызывает TrackedSubject->UpdateTranslators(Translators)
455     Иначе
457       Если (ULiveLinkSubjectSettings* SubjectSetting = Cast<ULiveLinkSubjectSettings>(LiveLinkClient->GetSubjectSettings(SubjectKey)))
459         Вызывает TrackedSubject->UpdateTranslators(SubjectSetting->Translators)
461       Иначе
463         Вызывает UE_LOGF(LogNDisplayLiveLinkSubjectReplicator, Warning, "Replicating subject '%ls' but could not find its settings. Translators won't work.", *SubjectKey.SubjectName.ToString())
468     Вызывает TrackedSubject->SetTrackedSubjectInfo(SubjectKey, SubjectRole)
469     Вызывает TrackedSubject->GetStaticData().InitializeWith(SubjectFrame.StaticData)
```

<a id="sym-663456"></a>

## FNDisplayLiveLinkSubjectReplicator::HandleNewSubject::__anona8cab6c50402

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 375 · function

```
FNDisplayLiveLinkSubjectReplicator::HandleNewSubject::__anona8cab6c50402(const UNDisplayAgentVirtualSubject* Other)
```

Лямбда AST · строки 375–375

```
375 Захват лямбды — [SubjectKey]
375 Возвращает Other->GetAssociatedSubjectKey().SubjectName == SubjectKey.SubjectName
```

<a id="sym-663457"></a>

## FNDisplayLiveLinkSubjectReplicator::ProcessLiveLinkData_Agent

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 474 · function

```
void FNDisplayLiveLinkSubjectReplicator::ProcessLiveLinkData_Agent(EFrameType FrameType,const FLiveLinkSubjectKey & SubjectKey,FLiveLinkFrameDataStruct & FrameData)
```

AST · строки 474–494

```
477 Объявляет — auto* FoundTrackedSubjectPtr = TrackedSubjects.FindByPredicate([SubjectKey](const UNDisplayAgentVirtualSubject* Other) { return Other->GetAssociatedSubjectKey() == SubjectKey; });
480 Если (!FoundTrackedSubjectPtr)
482   Завершает вызов без значения
485 Объявляет — UNDisplayAgentVirtualSubject* FoundTrackedSubject = *FoundTrackedSubjectPtr;
487 Записывает в FrameData.GetBaseData()->WorldTime значение FPlatformTime::Seconds()
489 Вызывает UE_LOGF(LogNDisplayLiveLinkSubjectReplicator, VeryVerbose, "ProcessLiveLinkData SubjectUpdated=%ls UpdateType=%d Timecode=%ls" , *(SubjectKey.SubjectName.ToString()), static_cast<uint8>(FrameType) , *(FTimecode::FromFrameNumber(FrameData.GetBaseData()->MetaData.SceneTime.Time.FrameNumber, FrameData.GetBaseData()->MetaData.SceneTime.Rate, false).ToString()))
493 Вызывает FoundTrackedSubject->UpdateFrameData(MoveTemp(FrameData))
```

<a id="sym-663458"></a>

## FNDisplayLiveLinkSubjectReplicator::ProcessLiveLinkData_Agent::__anona8cab6c50502

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 477 · function

```
FNDisplayLiveLinkSubjectReplicator::ProcessLiveLinkData_Agent::__anona8cab6c50502(const UNDisplayAgentVirtualSubject* Other)
```

Лямбда AST · строки 477–477

```
477 Захват лямбды — [SubjectKey]
477 Возвращает Other->GetAssociatedSubjectKey() == SubjectKey
```

<a id="sym-663459"></a>

## FNDisplayLiveLinkSubjectReplicator::ReInitializeVirtualSource

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 496 · function

```
void FNDisplayLiveLinkSubjectReplicator::ReInitializeVirtualSource()
```

AST · строки 496–513

```
499 Перебор — for (const UNDisplayAgentVirtualSubject* Subject : TrackedSubjects)
501   Вызывает LiveLinkClient->RemoveVirtualSubject(Subject->GetSubjectKey())
505 Вызывает TrackedSubjects.Empty()
508 Записывает в LiveLinkSourceGuid значение LiveLinkClient->AddVirtualSubjectSource(TEXT("nDisplaySubjectReplicator"))
509 Если (!LiveLinkSourceGuid.IsValid())
511   Вызывает UE_LOGF(LogNDisplayLiveLinkSubjectReplicator, Error, "Could not add VirtualSubject Source for nDisplay replication.")
```

<a id="sym-663460"></a>

## FNDisplayLiveLinkSubjectReplicator::OnLiveLinkSourceRemoved

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 515 · function

```
void FNDisplayLiveLinkSubjectReplicator::OnLiveLinkSourceRemoved(FGuid SourceGuid)
```

AST · строки 515–522

```
517 Если (LiveLinkSourceGuid.IsValid() && LiveLinkSourceGuid == SourceGuid)
519   Вызывает UE_LOGF(LogNDisplayLiveLinkSubjectReplicator, Verbose, "nDisplay LiveLink Source was removed. Reinitializing ourself.")
520   Вызывает ReInitializeVirtualSource()
```

<a id="sym-663461"></a>

## FNDisplayLiveLinkSubjectReplicator::OnModularFeatureRemoved

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 524 · function

```
void FNDisplayLiveLinkSubjectReplicator::OnModularFeatureRemoved(const FName & Type,IModularFeature * ModularFeature)
```

AST · строки 524–533

```
528 Если (Type == ILiveLinkClient::ModularFeatureName)
530   Вызывает UE_LOGF(LogNDisplayLiveLinkSubjectReplicator, Verbose, "LiveLink feature was removed.")
531   Записывает в LiveLinkClient значение nullptr
```

<a id="sym-663462"></a>

## FNDisplayLiveLinkSubjectReplicator::OnDisplayClusterPrimaryNodeChanged

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 535 · function

```
void FNDisplayLiveLinkSubjectReplicator::OnDisplayClusterPrimaryNodeChanged(const FString & NewPrimaryId)
```

AST · строки 535–542

```
537 Объявляет — const FString ThisNodeId = IDisplayCluster::Get().GetClusterMgr()->GetNodeId();
538 Если (ThisNodeId.Equals(NewPrimaryId, ESearchCase::IgnoreCase))
540   Записывает в bBecamePrimary значение true
```

<a id="sym-663463"></a>

## FNDisplayLiveLinkSubjectReplicator::SetSubjectsEnabled

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.cpp, строка 544 · function

```
void FNDisplayLiveLinkSubjectReplicator::SetSubjectsEnabled(bool bIncludeDisabled,bool bIncludeVirtual,bool bEnabled)
```

AST · строки 544–554

```
546 Объявляет — const TArray<FLiveLinkSubjectKey> Subjects = LiveLinkClient->GetSubjects(bIncludeDisabled, bIncludeVirtual);
547 Перебор — for (const FLiveLinkSubjectKey& Subject : Subjects)
549   Если (Subject.Source != LiveLinkSourceGuid)
551     Вызывает LiveLinkClient->SetSubjectEnabled(Subject, bEnabled)
```

<a id="sym-663464"></a>

## FNDisplayLiveLinkSubjectReplicator::FNDisplayLiveLinkSubjectReplicator

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 37 · prototype

```
FNDisplayLiveLinkSubjectReplicator::FNDisplayLiveLinkSubjectReplicator()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-663465"></a>

## FNDisplayLiveLinkSubjectReplicator::~FNDisplayLiveLinkSubjectReplicator

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 38 · prototype

```
FNDisplayLiveLinkSubjectReplicator::~FNDisplayLiveLinkSubjectReplicator()
```

[Разбор связанной реализации](symbols-0664.md#sym-663440)

<a id="sym-663466"></a>

## FNDisplayLiveLinkSubjectReplicator::FNDisplayLiveLinkSubjectReplicator

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 41 · prototype

```
FNDisplayLiveLinkSubjectReplicator::FNDisplayLiveLinkSubjectReplicator(const FNDisplayLiveLinkSubjectReplicator &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-663467"></a>

## FNDisplayLiveLinkSubjectReplicator::operator =

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 42 · prototype

```
FNDisplayLiveLinkSubjectReplicator & FNDisplayLiveLinkSubjectReplicator::operator =(const FNDisplayLiveLinkSubjectReplicator &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-663468"></a>

## FNDisplayLiveLinkSubjectReplicator::IsActive

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 45 · prototype

```
bool FNDisplayLiveLinkSubjectReplicator::IsActive() const
```

[Разбор связанной реализации](symbols-0664.md#sym-663441)

Комментарий исходника

```
~ Begin IDisplayClusterClusterSyncObject interface
```

<a id="sym-663469"></a>

## FNDisplayLiveLinkSubjectReplicator::GetSyncId

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 46 · prototype

```
FString FNDisplayLiveLinkSubjectReplicator::GetSyncId() const
```

[Разбор связанной реализации](symbols-0664.md#sym-663442)

<a id="sym-663470"></a>

## FNDisplayLiveLinkSubjectReplicator::IsDirty

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 47 · function

```
bool FNDisplayLiveLinkSubjectReplicator::IsDirty() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-663471"></a>

## FNDisplayLiveLinkSubjectReplicator::SerializeDC

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 48 · prototype

```
void FNDisplayLiveLinkSubjectReplicator::SerializeDC(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0664.md#sym-663443)

<a id="sym-663472"></a>

## FNDisplayLiveLinkSubjectReplicator::AddReferencedObjects

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 52 · prototype

```
void FNDisplayLiveLinkSubjectReplicator::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0664.md#sym-663444)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-663473"></a>

## FNDisplayLiveLinkSubjectReplicator::GetReferencerName

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 53 · function

```
FString FNDisplayLiveLinkSubjectReplicator::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FNDisplayLiveLinkSubjectReplicator". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает TEXT("FNDisplayLiveLinkSubjectReplicator")
```

<a id="sym-663474"></a>

## FNDisplayLiveLinkSubjectReplicator::Initialize

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 60 · prototype

```
void FNDisplayLiveLinkSubjectReplicator::Initialize()
```

[Разбор связанной реализации](symbols-0664.md#sym-663445)

Комментарий исходника

```
Initializes all required callbacks and LiveLink source
```

<a id="sym-663475"></a>

## FNDisplayLiveLinkSubjectReplicator::Release

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 63 · prototype

```
void FNDisplayLiveLinkSubjectReplicator::Release()
```

[Разбор связанной реализации](symbols-0664.md#sym-663446)

Комментарий исходника

```
Releases all internal resources and callbacks
```

<a id="sym-663476"></a>

## FNDisplayLiveLinkSubjectReplicator::Activate

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 66 · prototype

```
void FNDisplayLiveLinkSubjectReplicator::Activate()
```

[Разбор связанной реализации](symbols-0664.md#sym-663447)

Комментарий исходника

```
Registers ourself as sync object in nDisplay
```

<a id="sym-663477"></a>

## FNDisplayLiveLinkSubjectReplicator::Deactivate

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 69 · prototype

```
void FNDisplayLiveLinkSubjectReplicator::Deactivate()
```

[Разбор связанной реализации](symbols-0664.md#sym-663448)

Комментарий исходника

```
Unregisters ourself as sync object from nDisplay
```

<a id="sym-663478"></a>

## FNDisplayLiveLinkSubjectReplicator::OnEngineBeginFrame

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 77 · prototype

```
void FNDisplayLiveLinkSubjectReplicator::OnEngineBeginFrame()
```

[Разбор связанной реализации](symbols-0664.md#sym-663449)

Комментарий исходника

```
Hook to beginning of frames to make sure our replicated virtual subjects are the ones enabled
@note Only called on Agent
```

<a id="sym-663479"></a>

## FNDisplayLiveLinkSubjectReplicator::OnDataSynchronization

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 80 · prototype

```
void FNDisplayLiveLinkSubjectReplicator::OnDataSynchronization(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0664.md#sym-663450)

Комментарий исходника

```
Synchronization point when object is going to be synchronized across nDisplay cluster
```

<a id="sym-663480"></a>

## FNDisplayLiveLinkSubjectReplicator::HandleNewSubject

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 83 · prototype

```
void FNDisplayLiveLinkSubjectReplicator::HandleNewSubject(FArchive & Ar,FLiveLinkSubjectKey & SubjectKey,TSubclassOf<ULiveLinkRole> & SubjectRole,FLiveLinkSubjectFrameData & SubjectFrame)
```

[Разбор связанной реализации](symbols-0664.md#sym-663455)

Комментарий исходника

```
Process new subject data when serializing SyncObject
```

<a id="sym-663481"></a>

## FNDisplayLiveLinkSubjectReplicator::HandleFrame

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 86 · prototype

```
void FNDisplayLiveLinkSubjectReplicator::HandleFrame(FArchive & Ar,EFrameType & FrameType,FLiveLinkSubjectKey & SubjectKey,TSubclassOf<ULiveLinkRole> & SubjectRole,FLiveLinkSubjectFrameData & SubjectFrame)
```

[Разбор связанной реализации](symbols-0664.md#sym-663454)

Комментарий исходника

```
Process a frame for a specific subject
```

<a id="sym-663482"></a>

## FNDisplayLiveLinkSubjectReplicator::ProcessLiveLinkData_Agent

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 89 · prototype

```
void FNDisplayLiveLinkSubjectReplicator::ProcessLiveLinkData_Agent(EFrameType FrameType,const FLiveLinkSubjectKey & SubjectKey,FLiveLinkFrameDataStruct & FrameData)
```

[Разбор связанной реализации](symbols-0664.md#sym-663457)

Комментарий исходника

```
Only used on agents, handles this frame data for a subject. If a new subject is handled, the associated VirtualSubject will be created
```

<a id="sym-663483"></a>

## FNDisplayLiveLinkSubjectReplicator::ReInitializeVirtualSource

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 92 · prototype

```
void FNDisplayLiveLinkSubjectReplicator::ReInitializeVirtualSource()
```

[Разбор связанной реализации](symbols-0664.md#sym-663459)

Комментарий исходника

```
For agent only, remove tracked subjets, add ourself as a source
```

<a id="sym-663484"></a>

## FNDisplayLiveLinkSubjectReplicator::OnLiveLinkSourceRemoved

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 95 · prototype

```
void FNDisplayLiveLinkSubjectReplicator::OnLiveLinkSourceRemoved(FGuid SourceGuid)
```

[Разбор связанной реализации](symbols-0664.md#sym-663460)

Комментарий исходника

```
If our source is removed (could happen if a new preset is applied), reinitialize ourself to stay awake
```

<a id="sym-663485"></a>

## FNDisplayLiveLinkSubjectReplicator::OnModularFeatureRemoved

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 98 · prototype

```
void FNDisplayLiveLinkSubjectReplicator::OnModularFeatureRemoved(const FName & Type,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0664.md#sym-663461)

Комментарий исходника

```
Listen for modular feature removed in case LiveLink gets unloaded
```

<a id="sym-663486"></a>

## FNDisplayLiveLinkSubjectReplicator::OnDisplayClusterPrimaryNodeChanged

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 101 · prototype

```
void FNDisplayLiveLinkSubjectReplicator::OnDisplayClusterPrimaryNodeChanged(const FString & NewPrimaryId)
```

[Разбор связанной реализации](symbols-0664.md#sym-663462)

Комментарий исходника

```
Post-failover handler. It's a callback that informs about new p-node ID
```

<a id="sym-663487"></a>

## FNDisplayLiveLinkSubjectReplicator::SetSubjectsEnabled

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Private/NDisplayLiveLinkSubjectReplicator.h, строка 104 · prototype

```
void FNDisplayLiveLinkSubjectReplicator::SetSubjectsEnabled(bool bIncludeDisabled,bool bIncludeVirtual,bool bEnabled)
```

[Разбор связанной реализации](symbols-0664.md#sym-663463)

Комментарий исходника

```
A helper to enable/disable all the subjects
```

<a id="sym-663488"></a>

## ILiveLinkOverNDisplayModule::Get

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Public/ILiveLinkOverNDisplayModule.h, строка 20 · function

```
ILiveLinkOverNDisplayModule & ILiveLinkOverNDisplayModule::Get()
```

Границы Ctags · строки 20–23

```
22 Возвращает FModuleManager::LoadModuleChecked<ILiveLinkOverNDisplayModule>("LiveLinkOverNDisplay")
```

<a id="sym-663489"></a>

## ILiveLinkOverNDisplayModule::IsAvailable

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Public/ILiveLinkOverNDisplayModule.h, строка 25 · function

```
bool ILiveLinkOverNDisplayModule::IsAvailable()
```

AST · строки 25–28

```
27 Возвращает FModuleManager::Get().IsModuleLoaded("LiveLinkOverNDisplay")
```

<a id="sym-663490"></a>

## ILiveLinkOverNDisplayModule::GetSubjectReplicator

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Public/ILiveLinkOverNDisplayModule.h, строка 30 · prototype

```
FNDisplayLiveLinkSubjectReplicator & ILiveLinkOverNDisplayModule::GetSubjectReplicator()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-663491"></a>

## ILiveLinkOverNDisplayModule::~ILiveLinkOverNDisplayModule

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Public/ILiveLinkOverNDisplayModule.h, строка 35 · function

```
ILiveLinkOverNDisplayModule::~ILiveLinkOverNDisplayModule()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-663492"></a>

## ULiveLinkOverNDisplaySettings::ULiveLinkOverNDisplaySettings

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Public/LiveLinkOverNDisplaySettings.h, строка 15 · prototype

```
ULiveLinkOverNDisplaySettings::ULiveLinkOverNDisplaySettings()
```

[Разбор связанной реализации](symbols-0664.md#sym-663429)

<a id="sym-663493"></a>

## ULiveLinkOverNDisplaySettings::IsLiveLinkOverNDisplayEnabled

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/Public/LiveLinkOverNDisplaySettings.h, строка 18 · function

```
bool ULiveLinkOverNDisplaySettings::IsLiveLinkOverNDisplayEnabled() const
```

AST · строки 18–18

```
18 Возвращает bIsEnabledFromCommandLine.IsSet() ? bIsEnabledFromCommandLine.GetValue() : bIsEnabled
```

<a id="sym-663494"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidEditor/Private/LocationServicesAndroidEditor.cpp, строка 13 · prototype

```
IMPLEMENT_MODULE(FLocationServicesAndroidEditorModule,LocationServicesAndroidEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-663495"></a>

## FLocationServicesAndroidEditorModule::StartupModule

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidEditor/Private/LocationServicesAndroidEditor.cpp, строка 17 · function

```
void FLocationServicesAndroidEditorModule::StartupModule()
```

AST · строки 17–32

```
19 Ветка препроцессора — #if WITH_EDITOR
21   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
23   Если (SettingsModule != nullptr)
25     Объявляет — ISettingsSectionPtr SettingsSection = SettingsModule->RegisterSettings("Project", "Plugins", "Location Services Android", LOCTEXT("LocationServicesAndroidSettingsName", "Location Services - Android"), LOCTEXT("LocationServicesAndroidSettingsDescription", "Configure the Location Services settings for Android"), GetMutableDefault<ULocationServicesAndroidSettings>() );
```

<a id="sym-663496"></a>

## FLocationServicesAndroidEditorModule::ShutdownModule

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidEditor/Private/LocationServicesAndroidEditor.cpp, строка 34 · function

```
void FLocationServicesAndroidEditorModule::ShutdownModule()
```

AST · строки 34–45

```
36 Ветка препроцессора — #if WITH_EDITOR
38   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
40   Если (SettingsModule != nullptr)
42     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Location Services Android")
```

<a id="sym-663497"></a>

## ULocationServicesAndroidSettings::ULocationServicesAndroidSettings

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidEditor/Private/LocationServicesAndroidEditor.cpp, строка 47 · function

```
ULocationServicesAndroidSettings::ULocationServicesAndroidSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 47–53

```
48 Инициализирует — : Super(ObjectInitializer)
50 Записывает в bCoarseLocationEnabled значение true
51 Записывает в bFineLocationEnabled значение true
52 Записывает в bLocationUpdatesEnabled значение true
```

<a id="sym-663498"></a>

## FLocationServicesAndroidEditorModule::StartupModule

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidEditor/Public/LocationServicesAndroidEditor.h, строка 10 · prototype

```
void FLocationServicesAndroidEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0664.md#sym-663495)

<a id="sym-663499"></a>

## FLocationServicesAndroidEditorModule::ShutdownModule

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidEditor/Public/LocationServicesAndroidEditor.h, строка 11 · prototype

```
void FLocationServicesAndroidEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0664.md#sym-663496)

<a id="sym-663500"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Classes/LocationServicesAndroidImpl.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLocationServicesAndroid,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-663501"></a>

## ULocationServicesAndroidImpl::~ULocationServicesAndroidImpl

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Classes/LocationServicesAndroidImpl.h, строка 17 · prototype

```
ULocationServicesAndroidImpl::~ULocationServicesAndroidImpl()
```

[Разбор связанной реализации](symbols-0664.md#sym-663510)

<a id="sym-663502"></a>

## ULocationServicesAndroidImpl::InitLocationServices

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Classes/LocationServicesAndroidImpl.h, строка 27 · prototype

```
bool ULocationServicesAndroidImpl::InitLocationServices(ELocationAccuracy Accuracy,float UpdateFrequency,float MinDistanceFilter)
```

[Разбор связанной реализации](symbols-0664.md#sym-663511)

Комментарий исходника

```
Called to set up the Location Service before use

@param Accuracy - as seen in the enum above
@param UpdateFrequency - in milliseconds. (Android only)
@param MinDistance - minDistance before a location update, in meters. 0 here means "update asap"
@return - true if Initialization was succesful
```

<a id="sym-663503"></a>

## ULocationServicesAndroidImpl::StartLocationService

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Classes/LocationServicesAndroidImpl.h, строка 33 · prototype

```
bool ULocationServicesAndroidImpl::StartLocationService()
```

[Разбор связанной реализации](symbols-0664.md#sym-663512)

Комментарий исходника

```
Starts requesting location updates from the appropriate Location Service
@return - true if startup successful
```

<a id="sym-663504"></a>

## ULocationServicesAndroidImpl::StopLocationService

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Classes/LocationServicesAndroidImpl.h, строка 39 · prototype

```
bool ULocationServicesAndroidImpl::StopLocationService()
```

[Разбор связанной реализации](symbols-0664.md#sym-663513)

Комментарий исходника

```
Stops the updates of location from the Location Service that was started with StartLocationService
@return - true if stop is successful
```

<a id="sym-663505"></a>

## ULocationServicesAndroidImpl::GetLastKnownLocation

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Classes/LocationServicesAndroidImpl.h, строка 46 · prototype

```
FLocationServicesData ULocationServicesAndroidImpl::GetLastKnownLocation()
```

[Разбор связанной реализации](symbols-0664.md#sym-663514)

Комментарий исходника

```
Returns the last location information returned by the location service. If no location update has been made, will return
a default-value-filled struct.
@return - the last known location from updates
```

<a id="sym-663506"></a>

## ULocationServicesAndroidImpl::IsLocationAccuracyAvailable

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Classes/LocationServicesAndroidImpl.h, строка 53 · prototype

```
bool ULocationServicesAndroidImpl::IsLocationAccuracyAvailable(ELocationAccuracy Accuracy)
```

[Разбор связанной реализации](symbols-0664.md#sym-663515)

Комментарий исходника

```
Checks if the supplied Accuracy is available on the current device.
@param Accuracy - the accuracy to check
@return - true if the mobile device can support the Accuracy, false if it will use a different accuracy
```

<a id="sym-663507"></a>

## ULocationServicesAndroidImpl::IsLocationServiceEnabled

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Classes/LocationServicesAndroidImpl.h, строка 59 · prototype

```
bool ULocationServicesAndroidImpl::IsLocationServiceEnabled()
```

[Разбор связанной реализации](symbols-0664.md#sym-663516)

Комментарий исходника

```
Checks if the Location Services on the mobile device are enabled for this application
@return - true if the mobile device has enabled the appropriate service for the app
```

<a id="sym-663508"></a>

## UE::Jni::FLocationServices::nativeHandleLocationChanged

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Private/AndroidJniLocationServices.h, строка 15 · prototype

```
void JNICALL UE::Jni::FLocationServices::nativeHandleLocationChanged(JNIEnv * env,jobject thiz,jlong time,jdouble longitude,jdouble latitude,jfloat accuracy,jdouble altitude)
```

[Разбор связанной реализации](symbols-0664.md#sym-663517)

<a id="sym-663509"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Private/LocationServicesAndroidImpl.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogLocationServicesAndroid)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-663510"></a>

## ULocationServicesAndroidImpl::~ULocationServicesAndroidImpl

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Private/LocationServicesAndroidImpl.cpp, строка 12 · function

```
ULocationServicesAndroidImpl::~ULocationServicesAndroidImpl()
```

AST · строки 12–15

```
13 Пустое тело функции.
```

<a id="sym-663511"></a>

## ULocationServicesAndroidImpl::InitLocationServices

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Private/LocationServicesAndroidImpl.cpp, строка 17 · function

```
bool ULocationServicesAndroidImpl::InitLocationServices(ELocationAccuracy Accuracy,float UpdateFrequency,float MinDistanceFilter)
```

AST · строки 17–29

```
19 Объявляет — TArray<FString> Permissions = { "android.permission.ACCESS_COARSE_LOCATION", "android.permission.ACCESS_FINE_LOCATION" };
20 Вызывает UAndroidPermissionFunctionLibrary::AcquirePermissions(Permissions)
22 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
24   Объявляет — static jmethodID InitLocationServicesMethod = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_InitLocationServices", "(IFF)Z", false);
25   Возвращает FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, InitLocationServicesMethod, (int)Accuracy, UpdateFrequency, MinDistanceFilter)
28 Возвращает false
```

<a id="sym-663512"></a>

## ULocationServicesAndroidImpl::StartLocationService

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Private/LocationServicesAndroidImpl.cpp, строка 31 · function

```
bool ULocationServicesAndroidImpl::StartLocationService()
```

AST · строки 31–40

```
33 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
35   Объявляет — static jmethodID StartLocationServiceMethod = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_StartLocationService", "()Z", false);
36   Возвращает FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, StartLocationServiceMethod)
39 Возвращает false
```

<a id="sym-663513"></a>

## ULocationServicesAndroidImpl::StopLocationService

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Private/LocationServicesAndroidImpl.cpp, строка 43 · function

```
bool ULocationServicesAndroidImpl::StopLocationService()
```

AST · строки 43–52

```
45 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
47   Объявляет — static jmethodID StopLocationServiceMethod = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_StopLocationService", "()Z", false);
48   Возвращает FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, StopLocationServiceMethod)
51 Возвращает false
```

<a id="sym-663514"></a>

## ULocationServicesAndroidImpl::GetLastKnownLocation

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Private/LocationServicesAndroidImpl.cpp, строка 54 · function

```
FLocationServicesData ULocationServicesAndroidImpl::GetLastKnownLocation()
```

AST · строки 54–80

```
56 Объявляет — FLocationServicesData LocData;
58 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
60   Объявляет — static jmethodID GetLastKnownLocationMethod = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_GetLastKnownLocation", "()[F", false);
62   Объявляет — auto FloatValuesArray = NewScopedJavaObject(Env, (jfloatArray)FJavaWrapper::CallObjectMethod(Env, FJavaWrapper::GameActivityThis, GetLastKnownLocationMethod));
64   Объявляет — jfloat* FloatValues = Env->GetFloatArrayElements(*FloatValuesArray, 0);
66   Если (Env->GetArrayLength(*FloatValuesArray) >= 6)
68     Записывает в LocData.Timestamp значение FloatValues[0]
69     Записывает в LocData.Longitude значение FloatValues[1]
70     Записывает в LocData.Latitude значение FloatValues[2]
71     Записывает в LocData.HorizontalAccuracy значение FloatValues[3]
72     Записывает в LocData.VerticalAccuracy значение FloatValues[4]
73     Записывает в LocData.Altitude значение FloatValues[5]
76   Вызывает Env->ReleaseFloatArrayElements(*FloatValuesArray, FloatValues, 0)
79 Возвращает LocData
```

<a id="sym-663515"></a>

## ULocationServicesAndroidImpl::IsLocationAccuracyAvailable

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Private/LocationServicesAndroidImpl.cpp, строка 82 · function

```
bool ULocationServicesAndroidImpl::IsLocationAccuracyAvailable(ELocationAccuracy Accuracy)
```

AST · строки 82–91

```
84 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
86   Объявляет — static jmethodID IsLocationAccuracyAvailableMethod = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_IsLocationAccuracyAvailable", "(I)Z", false);
87   Возвращает FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, IsLocationAccuracyAvailableMethod, (int)Accuracy)
90 Возвращает false
```

<a id="sym-663516"></a>

## ULocationServicesAndroidImpl::IsLocationServiceEnabled

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Private/LocationServicesAndroidImpl.cpp, строка 93 · function

```
bool ULocationServicesAndroidImpl::IsLocationServiceEnabled()
```

AST · строки 93–102

```
95 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
97   Объявляет — static jmethodID IsLocationServiceEnabledMethod = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_IsLocationServiceEnabled", "()Z", false);
98   Возвращает FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, IsLocationServiceEnabledMethod)
101 Возвращает false
```

<a id="sym-663517"></a>

## UE::Jni::FLocationServices::nativeHandleLocationChanged

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Private/LocationServicesAndroidImpl.cpp, строка 105 · function

```
void JNICALL UE::Jni::FLocationServices::nativeHandleLocationChanged(JNIEnv * jenv,jobject thiz,jlong time,jdouble longitude,jdouble latitude,jfloat accuracy,jdouble altitude)
```

Границы Ctags · строки 105–123

```
108 Объявляет — FLocationServicesData LocationData;
109 Записывает в LocationData.Timestamp значение (float)time
110 Записывает в LocationData.Longitude значение (float)longitude
111 Записывает в LocationData.Latitude значение (float)latitude
112 Записывает в LocationData.HorizontalAccuracy значение accuracy
113 Записывает в LocationData.VerticalAccuracy значение 0.0f
114 Записывает в LocationData.Altitude значение (float)altitude
116 Если (FTaskGraphInterface::IsRunning())
118   Объявляет — FGraphEventRef BroadcastLocationTask = FFunctionGraphTask::CreateAndDispatchWhenReady([LocationData]() { ULocationServices::GetLocationServicesImpl()->OnLocationChanged.Broadcast(LocationData); }, TStatId(), NULL, ENamedThreads::GameThread);
```

<a id="sym-663518"></a>

## UE::Jni::FLocationServices::nativeHandleLocationChanged::__anone2c900f20102

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Private/LocationServicesAndroidImpl.cpp, строка 119 · function

```
UE::Jni::FLocationServices::nativeHandleLocationChanged::__anone2c900f20102()
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [LocationData]
120 Вызывает ULocationServices::GetLocationServicesImpl()->OnLocationChanged.Broadcast(LocationData)
```

<a id="sym-663519"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Private/LocationServicesAndroidImplModule.cpp, строка 7 · function

```
IMPLEMENT_MODULE(FLocationServicesAndroidImplModule,LocationServicesAndroidImpl)
```

Границы Ctags · строки 7–13

```
11 Записывает в ImplInstance значение NewObject<ULocationServicesAndroidImpl>()
12 Вызывает ULocationServices::SetLocationServicesImpl(ImplInstance)
```

<a id="sym-663520"></a>

## FLocationServicesAndroidImplModule::ShutdownModule

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Private/LocationServicesAndroidImplModule.cpp, строка 15 · function

```
void FLocationServicesAndroidImplModule::ShutdownModule()
```

AST · строки 15–19

```
17 Вызывает ULocationServices::ClearLocationServicesImpl()
18 Записывает в ImplInstance значение NULL
```

<a id="sym-663521"></a>

## FLocationServicesAndroidImplModule::Get

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Public/LocationServicesAndroidImplModule.h, строка 26 · function

```
FLocationServicesAndroidImplModule & FLocationServicesAndroidImplModule::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked< FLocationServicesAndroidImplModule >( "LocationServicesAndroidImpl" )
```

<a id="sym-663522"></a>

## FLocationServicesAndroidImplModule::StartupModule

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Public/LocationServicesAndroidImplModule.h, строка 34 · prototype

```
void FLocationServicesAndroidImplModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-663523"></a>

## FLocationServicesAndroidImplModule::ShutdownModule

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/Public/LocationServicesAndroidImplModule.h, строка 35 · prototype

```
void FLocationServicesAndroidImplModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0664.md#sym-663520)

<a id="sym-663524"></a>

## FLocationServicesData::GENERATED_USTRUCT_BODY

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Classes/LocationServicesBPLibrary.h, строка 35 · prototype

```
FLocationServicesData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-663525"></a>

## FLocationServicesData::FLocationServicesData

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Classes/LocationServicesBPLibrary.h, строка 59 · function

```
FLocationServicesData::FLocationServicesData()
```

AST · строки 59–67

```
61 Записывает в Timestamp значение 0.0f
62 Записывает в Longitude значение 0.0f
63 Записывает в Latitude значение 0.0f
64 Записывает в HorizontalAccuracy значение 0.0f
65 Записывает в VerticalAccuracy значение 0.0f
66 Записывает в Altitude значение 0.0f
```

<a id="sym-663526"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Classes/LocationServicesBPLibrary.h, строка 71 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FLocationServicesData_OnLocationChanged,FLocationServicesData,LocationData)
```

Явное объявление · строки 71–71

```
Объявляет многоадресный делегат. Аргументы объявления — (FLocationServicesData_OnLocationChanged,FLocationServicesData,LocationData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-663527"></a>

## ULocationServices::InitLocationServices

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Classes/LocationServicesBPLibrary.h, строка 91 · prototype

```
UE_API bool ULocationServices::InitLocationServices(ELocationAccuracy Accuracy,float UpdateFrequency,float MinDistanceFilter)
```

[Разбор связанной реализации](symbols-0664.md#sym-663545)

Комментарий исходника

```
Called to set up the Location Service before use

@param Accuracy - as seen in the enum above
@param UpdateFrequency - in milliseconds. (Android only)
@param MinDistance - minDistance before a location update, in meters. 0 here means "update asap"
@return - true if Initialization was succesful
```

<a id="sym-663528"></a>

## ULocationServices::StartLocationServices

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Classes/LocationServicesBPLibrary.h, строка 98 · prototype

```
UE_API bool ULocationServices::StartLocationServices()
```

[Разбор связанной реализации](symbols-0664.md#sym-663546)

Комментарий исходника

```
Starts requesting location updates from the appropriate Location Service
@return - true if startup successful
```

<a id="sym-663529"></a>

## ULocationServices::StopLocationServices

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Classes/LocationServicesBPLibrary.h, строка 105 · prototype

```
UE_API bool ULocationServices::StopLocationServices()
```

[Разбор связанной реализации](symbols-0664.md#sym-663547)

Комментарий исходника

```
Stops the updates of location from the Location Service that was started with StartLocationService
@return - true if stop is successful
```

<a id="sym-663530"></a>

## ULocationServices::GetLastKnownLocation

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Classes/LocationServicesBPLibrary.h, строка 113 · prototype

```
UE_API FLocationServicesData ULocationServices::GetLastKnownLocation()
```

[Разбор связанной реализации](symbols-0664.md#sym-663548)

Комментарий исходника

```
Returns the last location information returned by the location service. If no location update has been made, will return
a default-value-filled struct. 
@return - the last known location from updates
```

<a id="sym-663531"></a>

## ULocationServices::AreLocationServicesEnabled

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Classes/LocationServicesBPLibrary.h, строка 120 · prototype

```
UE_API bool ULocationServices::AreLocationServicesEnabled()
```

[Разбор связанной реализации](symbols-0664.md#sym-663550)

Комментарий исходника

```
Checks if the Location Services on the mobile device are enabled for this application
@return - true if the mobile device has enabled the appropriate service for the app
```

<a id="sym-663532"></a>

## ULocationServices::IsLocationAccuracyAvailable

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Classes/LocationServicesBPLibrary.h, строка 128 · prototype

```
UE_API bool ULocationServices::IsLocationAccuracyAvailable(ELocationAccuracy Accuracy)
```

[Разбор связанной реализации](symbols-0664.md#sym-663549)

Комментарий исходника

```
Checks if the supplied Accuracy is available on the current device.
@param Accuracy - the accuracy to check
@return - true if the mobile device can support the Accuracy, false if it will use a different accuracy
```

<a id="sym-663533"></a>

## ULocationServices::SetLocationServicesImpl

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Classes/LocationServicesBPLibrary.h, строка 134 · prototype

```
UE_API void ULocationServices::SetLocationServicesImpl(ULocationServicesImpl * Impl)
```

[Разбор связанной реализации](symbols-0664.md#sym-663543)

Комментарий исходника

```
Set and clear the Location Services implementation object. Used by the module at startup and shutdown, not intended
for use outside of that
```

<a id="sym-663534"></a>

## ULocationServices::ClearLocationServicesImpl

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Classes/LocationServicesBPLibrary.h, строка 135 · prototype

```
UE_API void ULocationServices::ClearLocationServicesImpl()
```

[Разбор связанной реализации](symbols-0664.md#sym-663544)

<a id="sym-663535"></a>

## ULocationServices::GetLocationServicesImpl

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Classes/LocationServicesBPLibrary.h, строка 143 · function

```
ULocationServicesImpl * ULocationServices::GetLocationServicesImpl()
```

AST · строки 143–143

```
143 Возвращает ImplInstance
```

<a id="sym-663536"></a>

## ULocationServicesImpl::InitLocationServices

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Classes/LocationServicesImpl.h, строка 23 · function

```
bool ULocationServicesImpl::InitLocationServices(ELocationAccuracy Accuracy,float UpdateFrequency,float MinDistanceFilter)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-663537"></a>

## ULocationServicesImpl::StartLocationService

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Classes/LocationServicesImpl.h, строка 29 · function

```
bool ULocationServicesImpl::StartLocationService()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-663538"></a>

## ULocationServicesImpl::StopLocationService

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Classes/LocationServicesImpl.h, строка 35 · function

```
bool ULocationServicesImpl::StopLocationService()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-663539"></a>

## ULocationServicesImpl::GetLastKnownLocation

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Classes/LocationServicesImpl.h, строка 42 · function

```
FLocationServicesData ULocationServicesImpl::GetLastKnownLocation()
```

Возвращает результат FLocationServicesData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает FLocationServicesData()
```

<a id="sym-663540"></a>

## ULocationServicesImpl::IsLocationAccuracyAvailable

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Classes/LocationServicesImpl.h, строка 49 · function

```
bool ULocationServicesImpl::IsLocationAccuracyAvailable(ELocationAccuracy Accuracy)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-663541"></a>

## ULocationServicesImpl::IsLocationServiceEnabled

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Classes/LocationServicesImpl.h, строка 52 · function

```
bool ULocationServicesImpl::IsLocationServiceEnabled()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-663542"></a>

## ULocationServices::ULocationServices

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Private/LocationServicesBPLibrary.cpp, строка 10 · function

```
ULocationServices::ULocationServices(const class FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-663543"></a>

## ULocationServices::SetLocationServicesImpl

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Private/LocationServicesBPLibrary.cpp, строка 15 · function

```
void ULocationServices::SetLocationServicesImpl(ULocationServicesImpl * Impl)
```

AST · строки 15–20

```
17 Вызывает checkf(ImplInstance == NULL, TEXT("Location services already set."))
19 Записывает в ImplInstance значение Impl
```

<a id="sym-663544"></a>

## ULocationServices::ClearLocationServicesImpl

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Private/LocationServicesBPLibrary.cpp, строка 22 · function

```
void ULocationServices::ClearLocationServicesImpl()
```

Выполняет присваивание ImplInstance из NULL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–25

```
24 Записывает в ImplInstance значение NULL
```

<a id="sym-663545"></a>

## ULocationServices::InitLocationServices

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Private/LocationServicesBPLibrary.cpp, строка 27 · function

```
bool ULocationServices::InitLocationServices(ELocationAccuracy Accuracy,float UpdateFrequency,float MinDistanceFilter)
```

AST · строки 27–35

```
29 Если (ImplInstance != NULL)
31   Возвращает ImplInstance->InitLocationServices(Accuracy, UpdateFrequency, MinDistanceFilter)
34 Возвращает false
```

<a id="sym-663546"></a>

## ULocationServices::StartLocationServices

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Private/LocationServicesBPLibrary.cpp, строка 37 · function

```
bool ULocationServices::StartLocationServices()
```

AST · строки 37–45

```
39 Если (ImplInstance != NULL)
41   Возвращает ImplInstance->StartLocationService()
44 Возвращает false
```

<a id="sym-663547"></a>

## ULocationServices::StopLocationServices

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Private/LocationServicesBPLibrary.cpp, строка 48 · function

```
bool ULocationServices::StopLocationServices()
```

AST · строки 48–56

```
50 Если (ImplInstance != NULL)
52   Возвращает ImplInstance->StopLocationService()
55 Возвращает false
```

<a id="sym-663548"></a>

## ULocationServices::GetLastKnownLocation

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Private/LocationServicesBPLibrary.cpp, строка 58 · function

```
FLocationServicesData ULocationServices::GetLastKnownLocation()
```

AST · строки 58–66

```
60 Если (ImplInstance != NULL)
62   Возвращает ImplInstance->GetLastKnownLocation()
65 Возвращает FLocationServicesData()
```

<a id="sym-663549"></a>

## ULocationServices::IsLocationAccuracyAvailable

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Private/LocationServicesBPLibrary.cpp, строка 68 · function

```
bool ULocationServices::IsLocationAccuracyAvailable(ELocationAccuracy Accuracy)
```

AST · строки 68–76

```
70 Если (ImplInstance != NULL)
72   Возвращает ImplInstance->IsLocationAccuracyAvailable(Accuracy)
75 Возвращает false
```

<a id="sym-663550"></a>

## ULocationServices::AreLocationServicesEnabled

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Private/LocationServicesBPLibrary.cpp, строка 78 · function

```
bool ULocationServices::AreLocationServicesEnabled()
```

AST · строки 78–86

```
80 Если (ImplInstance != NULL)
82   Возвращает ImplInstance->IsLocationServiceEnabled()
85 Возвращает false
```

<a id="sym-663551"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Private/LocationServicesBPLibraryModule.cpp, строка 5 · function

```
IMPLEMENT_MODULE(FLocationServicesBPLibraryModule,LocationServicesBPLibrary)
```

Границы Ctags · строки 5–9

```
8 Пустое тело функции.
```

<a id="sym-663552"></a>

## FLocationServicesBPLibraryModule::ShutdownModule

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Private/LocationServicesBPLibraryModule.cpp, строка 11 · function

```
void FLocationServicesBPLibraryModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-663553"></a>

## FLocationServicesBPLibraryModule::Get

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Public/LocationServicesBPLibraryModule.h, строка 23 · function

```
FLocationServicesBPLibraryModule & FLocationServicesBPLibraryModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked< FLocationServicesBPLibraryModule >( "LocationServicesBPLibrary" )
```

<a id="sym-663554"></a>

## FLocationServicesBPLibraryModule::StartupModule

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Public/LocationServicesBPLibraryModule.h, строка 29 · prototype

```
void FLocationServicesBPLibraryModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-663555"></a>

## FLocationServicesBPLibraryModule::ShutdownModule

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/Public/LocationServicesBPLibraryModule.h, строка 30 · prototype

```
void FLocationServicesBPLibraryModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0664.md#sym-663552)

<a id="sym-663556"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSEditor/Private/LocationServicesIOSEditor.cpp, строка 13 · prototype

```
IMPLEMENT_MODULE(FLocationServicesIOSEditorModule,LocationServicesIOSEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-663557"></a>

## FLocationServicesIOSEditorModule::StartupModule

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSEditor/Private/LocationServicesIOSEditor.cpp, строка 17 · function

```
void FLocationServicesIOSEditorModule::StartupModule()
```

AST · строки 17–32

```
19 Ветка препроцессора — #if WITH_EDITOR
21   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
23   Если (SettingsModule != nullptr)
25     Объявляет — ISettingsSectionPtr SettingsSection = SettingsModule->RegisterSettings("Project", "Plugins", "Location Services IOS", LOCTEXT("LocationServicesIOSSettingsName", "Location Services - IOS"), LOCTEXT("LocationServicesIOSSettingsDescription", "Configure the Location Services settings for IOS"), GetMutableDefault<ULocationServicesIOSSettings>() );
```

<a id="sym-663558"></a>

## FLocationServicesIOSEditorModule::ShutdownModule

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSEditor/Private/LocationServicesIOSEditor.cpp, строка 34 · function

```
void FLocationServicesIOSEditorModule::ShutdownModule()
```

AST · строки 34–45

```
36 Ветка препроцессора — #if WITH_EDITOR
38   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
40   Если (SettingsModule != nullptr)
42     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Location Services IOS")
```

<a id="sym-663559"></a>

## ULocationServicesIOSSettings::ULocationServicesIOSSettings

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSEditor/Private/LocationServicesIOSEditor.cpp, строка 47 · function

```
ULocationServicesIOSSettings::ULocationServicesIOSSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 47–50

```
48 Инициализирует — : Super(ObjectInitializer)
49 Пустое тело функции.
```

<a id="sym-663560"></a>

## FLocationServicesIOSEditorModule::StartupModule

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSEditor/Public/LocationServicesIOSEditor.h, строка 10 · prototype

```
void FLocationServicesIOSEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0664.md#sym-663557)

<a id="sym-663561"></a>

## FLocationServicesIOSEditorModule::ShutdownModule

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSEditor/Public/LocationServicesIOSEditor.h, строка 11 · prototype

```
void FLocationServicesIOSEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0664.md#sym-663558)

<a id="sym-663562"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSImpl/Classes/LocationServicesIOSImpl.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLocationServicesIOS,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-663563"></a>

## ULocationServicesIOSImpl::~ULocationServicesIOSImpl

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSImpl/Classes/LocationServicesIOSImpl.h, строка 20 · prototype

```
ULocationServicesIOSImpl::~ULocationServicesIOSImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-663564"></a>

## ULocationServicesIOSImpl::InitLocationServices

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSImpl/Classes/LocationServicesIOSImpl.h, строка 30 · prototype

```
bool ULocationServicesIOSImpl::InitLocationServices(ELocationAccuracy Accuracy,float UpdateFrequency,float MinDistance)
```

[Разбор связанной реализации](symbols-0664.md#sym-663573)

Комментарий исходника

```
Called to set up the Location Service before use

@param Accuracy - as seen in the enum above
@param UpdateFrequency - in milliseconds. (Android only)
@param MinDistance - minDistance before a location update, in meters. 0 here means "update asap"
@return - true if Initialization was succesful
```

<a id="sym-663565"></a>

## ULocationServicesIOSImpl::StartLocationService

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSImpl/Classes/LocationServicesIOSImpl.h, строка 36 · prototype

```
bool ULocationServicesIOSImpl::StartLocationService()
```

[Разбор связанной реализации](symbols-0664.md#sym-663574)

Комментарий исходника

```
Starts requesting location updates from the appropriate Location Service
@return - true if startup successful
```

<a id="sym-663566"></a>

## ULocationServicesIOSImpl::StopLocationService

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSImpl/Classes/LocationServicesIOSImpl.h, строка 42 · prototype

```
bool ULocationServicesIOSImpl::StopLocationService()
```

[Разбор связанной реализации](symbols-0664.md#sym-663575)

Комментарий исходника

```
Stops the updates of location from the Location Service that was started with StartLocationService
@return - true if stop is successful
```

<a id="sym-663567"></a>

## ULocationServicesIOSImpl::GetLastKnownLocation

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSImpl/Classes/LocationServicesIOSImpl.h, строка 49 · prototype

```
FLocationServicesData ULocationServicesIOSImpl::GetLastKnownLocation()
```

[Разбор связанной реализации](symbols-0664.md#sym-663576)

Комментарий исходника

```
Returns the last location information returned by the location service. If no location update has been made, will return
a default-value-filled struct.
@return - the last known location from updates
```

<a id="sym-663568"></a>

## ULocationServicesIOSImpl::IsLocationAccuracyAvailable

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSImpl/Classes/LocationServicesIOSImpl.h, строка 56 · prototype

```
bool ULocationServicesIOSImpl::IsLocationAccuracyAvailable(ELocationAccuracy Accuracy)
```

[Разбор связанной реализации](symbols-0664.md#sym-663577)

Комментарий исходника

```
Checks if the supplied Accuracy is available on the current device.
@param Accuracy - the accuracy to check
@return - true if the mobile device can support the Accuracy, false if it will use a different accuracy
```

<a id="sym-663569"></a>

## ULocationServicesIOSImpl::IsLocationServiceEnabled

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSImpl/Classes/LocationServicesIOSImpl.h, строка 62 · prototype

```
bool ULocationServicesIOSImpl::IsLocationServiceEnabled()
```

[Разбор связанной реализации](symbols-0664.md#sym-663578)

Комментарий исходника

```
Checks if the Location Services on the mobile device are enabled for this application
@return - true if the mobile device has enabled the appropriate service for the app
```

<a id="sym-663570"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSImpl/Private/LocationServicesIOSImpl.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogLocationServicesIOS)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-663571"></a>

## ULocationServices::GetLocationServicesImpl

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSImpl/Private/LocationServicesIOSImpl.cpp, строка 105 · prototype

```
ULocationServices::GetLocationServicesImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-663572"></a>

## ULocationServicesIOSImpl::~ULocationServicesIOSImpl

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSImpl/Private/LocationServicesIOSImpl.cpp, строка 127 · function

```
@end ULocationServicesIOSImpl::~ULocationServicesIOSImpl()
```

AST · строки 127–130

```
128 Пустое тело функции.
```

<a id="sym-663573"></a>

## ULocationServicesIOSImpl::InitLocationServices

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSImpl/Private/LocationServicesIOSImpl.cpp, строка 132 · function

```
bool ULocationServicesIOSImpl::InitLocationServices(ELocationAccuracy Accuracy,float UpdateFrequency,float MinDistance)
```

AST с фрагментами · строки 132–166

```
135 Объявляет — FLocationManagerDelegate* locDelegate = [[FLocationManagerDelegate alloc] init]; LocationDelegate = [locDelegate retain];
139 Объявляет — CLLocationDistance distanceFilter = (CLLocationDistance)MinDistance;
141 Объявляет — CLLocationAccuracy locationAccuracy;
143 Выбор ветви — switch (Accuracy)
145   Ветка ELocationAccuracy::LA_ThreeKilometers
146     Записывает в locationAccuracy значение kCLLocationAccuracyThreeKilometers
147     Выходит из ближайшего цикла или switch — break;
148   Ветка ELocationAccuracy::LA_OneKilometer
149     Записывает в locationAccuracy значение kCLLocationAccuracyKilometer
150     Выходит из ближайшего цикла или switch — break;
151   Ветка ELocationAccuracy::LA_TenMeters
152     Записывает в locationAccuracy значение kCLLocationAccuracyNearestTenMeters
153     Выходит из ближайшего цикла или switch — break;
154   Ветка ELocationAccuracy::LA_Best
155     Записывает в locationAccuracy значение kCLLocationAccuracyBest
156     Выходит из ближайшего цикла или switch — break;
157   Ветка ELocationAccuracy::LA_Navigation
158     Записывает в locationAccuracy значение kCLLocationAccuracyBestForNavigation
159     Выходит из ближайшего цикла или switch — break;
160   Ветка default
161     Записывает в locationAccuracy значение kCLLocationAccuracyHundredMeters
162     Выходит из ближайшего цикла или switch — break;
165 Возвращает [LocationDelegate initLocationServices:locationAccuracy distanceFilterValue:distanceFilter]
```

<a id="sym-663574"></a>

## ULocationServicesIOSImpl::StartLocationService

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSImpl/Private/LocationServicesIOSImpl.cpp, строка 168 · function

```
bool ULocationServicesIOSImpl::StartLocationService()
```

AST с фрагментами · строки 168–180

```
170 Если (LocationDelegate != nil)
172   Вызывает dispatch_async(dispatch_get_main_queue(),^ { [LocationDelegate startUpdatingLocation]; })
176   Возвращает true
179 Возвращает false
```

<a id="sym-663575"></a>

## ULocationServicesIOSImpl::StopLocationService

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSImpl/Private/LocationServicesIOSImpl.cpp, строка 183 · function

```
bool ULocationServicesIOSImpl::StopLocationService()
```

AST с фрагментами · строки 183–195

```
185 Если (LocationDelegate != nil)
187   Вызывает dispatch_async(dispatch_get_main_queue(),^ { [LocationDelegate stopUpdatingLocation]; })
191   Возвращает true
194 Возвращает false
```

<a id="sym-663576"></a>

## ULocationServicesIOSImpl::GetLastKnownLocation

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSImpl/Private/LocationServicesIOSImpl.cpp, строка 197 · function

```
FLocationServicesData ULocationServicesIOSImpl::GetLastKnownLocation()
```

AST с фрагментами · строки 197–216

```
199 Объявляет — FLocationServicesData LocData;
201 Если (LocationDelegate != nil)
203   Объявляет — CLLocation* CurrentLocation = [LocationDelegate getLastKnownLocation];
204   Если (CurrentLocation != nil)
206     Записывает в LocData.Timestamp значение (float)CurrentLocation.timestamp.timeIntervalSince1970
207     Записывает в LocData.Longitude значение (float)CurrentLocation.coordinate.longitude
208     Записывает в LocData.Latitude значение (float)CurrentLocation.coordinate.latitude
209     Записывает в LocData.HorizontalAccuracy значение (float)CurrentLocation.horizontalAccuracy
210     Записывает в LocData.VerticalAccuracy значение (float)CurrentLocation.verticalAccuracy
211     Записывает в LocData.Altitude значение (float)CurrentLocation.altitude
215 Возвращает LocData
```

<a id="sym-663577"></a>

## ULocationServicesIOSImpl::IsLocationAccuracyAvailable

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSImpl/Private/LocationServicesIOSImpl.cpp, строка 218 · function

```
bool ULocationServicesIOSImpl::IsLocationAccuracyAvailable(ELocationAccuracy Accuracy)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 218–222

```
221 Возвращает true
```

<a id="sym-663578"></a>

## ULocationServicesIOSImpl::IsLocationServiceEnabled

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSImpl/Private/LocationServicesIOSImpl.cpp, строка 224 · function

```
bool ULocationServicesIOSImpl::IsLocationServiceEnabled()
```

AST с фрагментами · строки 224–243

```
226 Объявляет — CLLocationManager *LocManager = [[CLLocationManager alloc] init];
226 Операция — ;
228 Объявляет — bool bEnabled = [CLLocationManager locationServicesEnabled];
229 Если (!bEnabled)
231   Вызывает UE_LOGF(LogLocationServicesIOS, Log, "ULocationServicesIOSImpl::IsServiceEnabled() - location services disabled in settings")
233 Объявляет — bool bAuthorized = LocManager.authorizationStatus == kCLAuthorizationStatusDenied;
234 Если (!bAuthorized)
236   Вызывает UE_LOGF(LogLocationServicesIOS, Log, "ULocationServicesIOSImpl::IsServiceEnabled() - location services have not been authorized for use")
239 Фрагмент с неоднозначным синтаксисом — [LocManager release]
239 Операция — ;
240 Записывает в LocManager значение nil
242 Возвращает bEnabled && bAuthorized
```

<a id="sym-663579"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSImpl/Private/LocationServicesIOSImplModule.cpp, строка 7 · function

```
IMPLEMENT_MODULE(FLocationServicesIOSImplModule,LocationServicesIOSImpl)
```

Границы Ctags · строки 7–13

```
11 Записывает в ImplInstance значение NewObject<ULocationServicesIOSImpl>()
12 Вызывает ULocationServices::SetLocationServicesImpl(ImplInstance)
```

<a id="sym-663580"></a>

## FLocationServicesIOSImplModule::ShutdownModule

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSImpl/Private/LocationServicesIOSImplModule.cpp, строка 15 · function

```
void FLocationServicesIOSImplModule::ShutdownModule()
```

AST · строки 15–20

```
17 Вызывает ULocationServices::ClearLocationServicesImpl()
19 Записывает в ImplInstance значение NULL
```

<a id="sym-663581"></a>

## FLocationServicesIOSImplModule::Get

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSImpl/Public/LocationServicesIOSImplModule.h, строка 26 · function

```
FLocationServicesIOSImplModule & FLocationServicesIOSImplModule::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked< FLocationServicesIOSImplModule >( "LocationServicesIOSImpl" )
```

<a id="sym-663582"></a>

## FLocationServicesIOSImplModule::StartupModule

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSImpl/Public/LocationServicesIOSImplModule.h, строка 34 · prototype

```
void FLocationServicesIOSImplModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-663583"></a>

## FLocationServicesIOSImplModule::ShutdownModule

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSImpl/Public/LocationServicesIOSImplModule.h, строка 35 · prototype

```
void FLocationServicesIOSImplModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0664.md#sym-663580)

<a id="sym-663584"></a>

## UMIDIDeviceController::~UMIDIDeviceController

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceController.cpp, строка 13 · function

```
UMIDIDeviceController::~UMIDIDeviceController()
```

Передаёт управление UMIDIDeviceController::ShutdownDevice без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–17

```
16 Вызывает UMIDIDeviceController::ShutdownDevice()
```

<a id="sym-663585"></a>

## UMIDIDeviceController::StartupDevice

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceController.cpp, строка 22 · function

```
void UMIDIDeviceController::StartupDevice(const int32 InitDeviceID,const int32 InitMIDIBufferSize,bool & bOutWasSuccessful)
```

AST · строки 22–78

```
24 Записывает в bOutWasSuccessful значение false
26 Записывает в this->DeviceID значение InitDeviceID
27 Записывает в this->PMMIDIInputStream значение nullptr
28 Записывает в this->MIDIBufferSize значение 0
30 Объявляет — const PmDeviceID PMDeviceID = DeviceID;
32 Если (InitMIDIBufferSize > 0)
34   Объявляет — const PmDeviceInfo* PMDeviceInfo = Pm_GetDeviceInfo(PMDeviceID);
35   Если (PMDeviceInfo != nullptr)
38     Если (PMDeviceInfo->opened != 0)
40       Вызывает UE_LOGF(LogMIDIDevice, Warning, "Warning while creating a MIDI device controller:  PortMidi reports that device ID %i (%ls) is already in use.", PMDeviceID, ANSI_TO_TCHAR(PMDeviceInfo->name))
44     Если ( PMDeviceInfo->input == 0 )
46       Вызывает UE_LOGF(LogMIDIDevice, Warning, "Warning while creating a MIDI device controller:  PortMidi reports that device ID %i (%ls) does is not setup to transmit MIDI data.", PMDeviceID, ANSI_TO_TCHAR(PMDeviceInfo->name))
51     Объявляет — const PmError PMError = Pm_OpenInput( &this->PMMIDIInputStream, PMDeviceID, NULL, MIDIBufferSize, NULL, NULL );
52     Если (PMError == pmNoError)
54       Вызывает check(this->PMMIDIInputStream != nullptr)
56       Записывает в this->DeviceName значение ANSI_TO_TCHAR(PMDeviceInfo->name)
57       Записывает в this->MIDIBufferSize значение InitMIDIBufferSize
60       Записывает в bOutWasSuccessful значение true
62     Иначе
64       Записывает в this->PMMIDIInputStream значение nullptr
65       Объявляет — const FString ErrorText = MIDIDeviceInternal::ParsePmError(PMError);
66       Вызывает UE_LOGF(LogMIDIDevice, Error, "Unable to open input connection to MIDI device ID %i (%ls) (PortMidi error: %ls).", PMDeviceID, ANSI_TO_TCHAR(PMDeviceInfo->name), *ErrorText)
69   Иначе
71     Вызывает UE_LOGF(LogMIDIDevice, Error, "Unable to query information about MIDI device (PortMidi device ID: %i).", PMDeviceID)
74 Иначе
76   Вызывает UE_LOGF(LogMIDIDevice, Error, "The specified MIDI Buffer Size must be greater than zero.")
```

<a id="sym-663586"></a>

## UMIDIDeviceController::ShutdownDevice

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceController.cpp, строка 80 · function

```
void UMIDIDeviceController::ShutdownDevice()
```

AST · строки 80–89

```
82 Объявляет — const PmDeviceID PMDeviceID = this->DeviceID;
84 Если (this->PMMIDIInputStream != nullptr)
86   Вызывает Pm_Close(this->PMMIDIInputStream)
87   Записывает в this->PMMIDIInputStream значение nullptr
```

<a id="sym-663587"></a>

## UMIDIDeviceController::ProcessIncomingMIDIEvents

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceController.cpp, строка 92 · function

```
void UMIDIDeviceController::ProcessIncomingMIDIEvents()
```

AST · строки 92–154

```
94 Если (this->PMMIDIInputStream != nullptr)
96   Объявляет — const PmDeviceID PMDeviceID = this->DeviceID;
99   Объявляет — static TArray<PmEvent> PMMIDIEvents;
100   Вызывает PMMIDIEvents.SetNum(MIDIBufferSize, EAllowShrinking::No)
102   Объявляет — const int32 PMEventCount = Pm_Read(this->PMMIDIInputStream, PMMIDIEvents.GetData(), PMMIDIEvents.Num());
105   Если (PMEventCount < 0)
107     Объявляет — const FString ErrorText = MIDIDeviceInternal::ParsePmError(static_cast<const PmError>(PMEventCount));
108     Вызывает UE_LOGF(LogMIDIDevice, Error, "Encountered an error when processing incoming MIDI events for device ID %i (%ls) (PortMidi error: %ls).", this->DeviceID, *this->DeviceName, *ErrorText)
110   Иначе
112     Цикл — for(int32 PMEventIndex = 0; PMEventIndex < PMEventCount; ++PMEventIndex)
114       Объявляет — const PmEvent& PMEvent = PMMIDIEvents[PMEventIndex];
115       Объявляет — const int32 PMTimestamp = PMEvent.timestamp;
117       Объявляет — const PmMessage& PMMessage = PMEvent.message;
119       Объявляет — const int PMMessageStatus = Pm_MessageStatus(PMMessage);
120       Объявляет — const int PMMessageData1 = Pm_MessageData1( PMMessage );
121       Объявляет — const int PMMessageData2 = Pm_MessageData2( PMMessage );
122       Объявляет — const int32 PMType = (PMMessageStatus & 0xF0) >> 4;
123       Объявляет — const int32 PMChannel = (PMMessageStatus % 16) + 1;
127       Объявляет — const int32 Timestamp = PMTimestamp;
128       Объявляет — EMIDIEventType EventType = EMIDIEventType::Unknown;
130       Объявляет — EMIDIEventType PossibleEventType = (EMIDIEventType)PMType;
131       Выбор ветви — switch(PossibleEventType)
133         Ветка EMIDIEventType::NoteOff
134         Ветка EMIDIEventType::NoteOn
135         Ветка EMIDIEventType::NoteAfterTouch
136         Ветка EMIDIEventType::ControlChange
137         Ветка EMIDIEventType::ProgramChange
138         Ветка EMIDIEventType::ChannelAfterTouch
139         Ветка EMIDIEventType::PitchBend
140           Записывает в EventType значение PossibleEventType
141           Выходит из ближайшего цикла или switch — break;
144       Объявляет — const int32 Channel = PMChannel;
145       Объявляет — const int32 ControlID = PMMessageData1;
146       Объявляет — const int32 Velocity = PMMessageData2;
147       Объявляет — const int32 RawEventType = PMType;
149       Вызывает this->OnMIDIEvent.Broadcast(this, Timestamp, EventType, Channel, ControlID, Velocity, RawEventType)
```

<a id="sym-663588"></a>

## UMIDIDeviceInputController::~UMIDIDeviceInputController

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceInputController.cpp, строка 11 · function

```
UMIDIDeviceInputController::~UMIDIDeviceInputController()
```

Передаёт управление UMIDIDeviceInputController::ShutdownDevice без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11–15

```
14 Вызывает UMIDIDeviceInputController::ShutdownDevice()
```

<a id="sym-663589"></a>

## UMIDIDeviceInputController::StartupDevice

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceInputController.cpp, строка 17 · function

```
void UMIDIDeviceInputController::StartupDevice(const int32 InitDeviceID,const int32 InitMIDIBufferSize,bool & bOutWasSuccessful)
```

AST · строки 17–76

```
19 Записывает в bOutWasSuccessful значение false
21 Записывает в this->DeviceID значение InitDeviceID
22 Записывает в this->PMMIDIStream значение nullptr
23 Записывает в this->MIDIBufferSize значение 0
25 Объявляет — const PmDeviceID PMDeviceID = this->DeviceID;
27 Если (InitMIDIBufferSize > 0)
29   Объявляет — const PmDeviceInfo* PMDeviceInfo = Pm_GetDeviceInfo(PMDeviceID);
30   Если (PMDeviceInfo != nullptr)
33     Если (PMDeviceInfo->opened != 0)
35       Вызывает UE_LOGF(LogMIDIDevice, Warning, "Failed to bind to MIDI device '%ls' (ID: %i): Device is already in use", ANSI_TO_TCHAR(PMDeviceInfo->name), PMDeviceID)
36       Завершает вызов без значения
40     Если (PMDeviceInfo->input == 0)
42       Вызывает UE_LOGF(LogMIDIDevice, Warning, "Failed to bind to MIDI device '%ls' (ID: %i): Device not setup to receive MIDI", ANSI_TO_TCHAR(PMDeviceInfo->name), PMDeviceID)
43       Завершает вызов без значения
49     Объявляет — const PmError PMError = Pm_OpenInput(&this->PMMIDIStream, PMDeviceID, NULL, MIDIBufferSize, NULL, NULL);
50     Если (PMError == pmNoError)
52       Вызывает check(this->PMMIDIStream != nullptr)
54       Записывает в this->DeviceName значение ANSI_TO_TCHAR(PMDeviceInfo->name)
55       Записывает в this->MIDIBufferSize значение InitMIDIBufferSize
58       Записывает в bOutWasSuccessful значение true
60     Иначе
62       Записывает в this->PMMIDIStream значение nullptr
63       Объявляет — const FString ErrorText = MIDIDeviceInternal::ParsePmError(PMError);
64       Вызывает UE_LOGF(LogMIDIDevice, Error, "Unable to open input connection to MIDI device ID %i (%ls) (PortMidi error: %ls).", PMDeviceID, ANSI_TO_TCHAR(PMDeviceInfo->name), *ErrorText)
67   Иначе
69     Вызывает UE_LOGF(LogMIDIDevice, Error, "Unable to query information about MIDI device (PortMidi device ID: %i).", PMDeviceID)
72 Иначе
74   Вызывает UE_LOGF(LogMIDIDevice, Error, "The specified MIDI Buffer Size must be greater than zero.")
```

<a id="sym-663590"></a>

## UMIDIDeviceInputController::ShutdownDevice

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceInputController.cpp, строка 78 · function

```
void UMIDIDeviceInputController::ShutdownDevice()
```

AST · строки 78–92

```
80 Если (this->PMMIDIStream != nullptr)
82   Объявляет — const PmError PMError = Pm_Close(this->PMMIDIStream);
84   Если (PMError != pmNoError)
86     Объявляет — const FString ErrorText = MIDIDeviceInternal::ParsePmError(PMError);
87     Вызывает UE_LOGF(LogMIDIDevice, Error, "Encounter an error when closing the input connection to MIDI device ID %i (%ls) (PortMidi error: %ls).", this->DeviceID, *this->DeviceName, *ErrorText)
90   Записывает в this->PMMIDIStream значение nullptr
```

<a id="sym-663591"></a>

## UMIDIDeviceInputController::ProcessIncomingMIDIEvents

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceInputController.cpp, строка 94 · function

```
void UMIDIDeviceInputController::ProcessIncomingMIDIEvents()
```

AST · строки 94–205

```
96 Если (this->PMMIDIStream != nullptr)
99   Объявляет — static TArray<PmEvent> PMMIDIEvents;
100   Вызывает PMMIDIEvents.SetNum(MIDIBufferSize, EAllowShrinking::No)
102   Объявляет — const int32 PMEventCount = Pm_Read(this->PMMIDIStream, PMMIDIEvents.GetData(), PMMIDIEvents.Num());
105   Если (PMEventCount < 0)
107     Объявляет — const FString ErrorText = MIDIDeviceInternal::ParsePmError(static_cast<const PmError>(PMEventCount));
108     Вызывает UE_LOGF(LogMIDIDevice, Error, "Encountered an error when processing incoming MIDI events for device ID %i (%ls) (PortMidi error: %ls).", this->DeviceID, *this->DeviceName, *ErrorText)
110   Иначе
112     Цикл — for(int32 PMEventIndex = 0; PMEventIndex < PMEventCount; ++PMEventIndex)
114       Объявляет — const PmEvent& PMEvent = PMMIDIEvents[PMEventIndex];
115       Объявляет — const PmMessage& PMMessage = PMEvent.message;
117       Объявляет — const int32 PMTimestamp = PMEvent.timestamp;
118       Объявляет — const int32 PMMessageStatus = Pm_MessageStatus(PMMessage);
119       Объявляет — const int32 PMMessageData1 = Pm_MessageData1(PMMessage);
120       Объявляет — const int32 PMMessageData2 = Pm_MessageData2(PMMessage);
121       Объявляет — const int32 PMType = (PMMessageStatus & 0xF0) >> 4;
122       Объявляет — const int32 PMChannel = (PMMessageStatus % 16) + 1;
126       Объявляет — const int32 Channel = PMChannel;
127       Объявляет — const int32 RawEventType = PMType;
128       Объявляет — const int32 Timestamp = PMTimestamp;
130       Вызывает this->OnMIDIRawEvent.Broadcast(this, Timestamp, RawEventType, Channel, PMMessageData1, PMMessageData2)
132       Объявляет — EMIDIEventType EventType = EMIDIEventType::Unknown;
133       Объявляет — EMIDIEventType PossibleEventType = (EMIDIEventType)PMType;
134       Выбор ветви — switch(PossibleEventType)
136         Ветка EMIDIEventType::NoteOn
139           Если (PMMessageData2 > 0)
141             Вызывает this->OnMIDINoteOn.Broadcast(this, Timestamp, Channel, PMMessageData1, PMMessageData2)
142             Записывает в EventType значение PossibleEventType
144           Иначе
147             Вызывает this->OnMIDINoteOff.Broadcast(this, Timestamp, Channel, PMMessageData1, PMMessageData2)
148             Записывает в EventType значение EMIDIEventType::NoteOff
152           Выходит из ближайшего цикла или switch — break;
154         Ветка EMIDIEventType::NoteOff
156           Вызывает this->OnMIDINoteOff.Broadcast(this, Timestamp, Channel, PMMessageData1, PMMessageData2)
157           Записывает в EventType значение PossibleEventType
159           Выходит из ближайшего цикла или switch — break;
161         Ветка EMIDIEventType::PitchBend
163           Объявляет — int32 pitchBend = (PMMessageData2 & 0x7F) << 7;
165           Обновляет pitchBend операцией |= с (PMMessageData1 & 0x7F)
167           Вызывает this->OnMIDIPitchBend.Broadcast(this, Timestamp, Channel, pitchBend)
169           Записывает в EventType значение PossibleEventType
171           Выходит из ближайшего цикла или switch — break;
173         Ветка EMIDIEventType::NoteAfterTouch
175           Вызывает this->OnMIDIAftertouch.Broadcast(this, Timestamp, Channel, PMMessageData1, PMMessageData2)
176           Записывает в EventType значение PossibleEventType
178           Выходит из ближайшего цикла или switch — break;
180         Ветка EMIDIEventType::ControlChange
182           Вызывает this->OnMIDIControlChange.Broadcast(this, Timestamp, Channel, PMMessageData1, PMMessageData2)
183           Записывает в EventType значение PossibleEventType
185           Выходит из ближайшего цикла или switch — break;
187         Ветка EMIDIEventType::ProgramChange
189           Вызывает this->OnMIDIProgramChange.Broadcast(this, Timestamp, Channel, PMMessageData1, PMMessageData2)
190           Записывает в EventType значение PossibleEventType
192           Выходит из ближайшего цикла или switch — break;
194         Ветка EMIDIEventType::ChannelAfterTouch
196           Вызывает this->OnMIDIChannelAftertouch.Broadcast(this, Timestamp, Channel, PMMessageData1)
197           Записывает в EventType значение PossibleEventType
199           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-663592"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMIDIDevice,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-663593"></a>

## MIDIDeviceInternal::ParsePmError

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceLog.h, строка 13 · function

```
FString MIDIDeviceInternal::ParsePmError(const PmError & InError)
```

AST · строки 13–23

```
15 Объявляет — FString ErrorText = ANSI_TO_TCHAR(Pm_GetErrorText(InError));
16 Если (InError == pmHostError)
18   Объявляет — char ErrorTextBuffer[1024];
19   Вызывает Pm_GetHostErrorText(ErrorTextBuffer, 1024)
20   Записывает в ErrorText значение ANSI_TO_TCHAR(ErrorTextBuffer)
22 Возвращает ErrorText
```

<a id="sym-663594"></a>

## UMIDIDeviceManager::StartupMIDIDeviceManager

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceManager.cpp, строка 21 · function

```
void UMIDIDeviceManager::StartupMIDIDeviceManager()
```

AST · строки 21–36

```
23 Если (ensure(!bIsInitialized))
25   Объявляет — const PmError PMError = Pm_Initialize();
26   Если (PMError == pmNoError)
28     Записывает в bIsInitialized значение true
30   Иначе
32     Объявляет — const FString ErrorText = MIDIDeviceInternal::ParsePmError(PMError);
33     Вызывает UE_LOGF(LogMIDIDevice, Error, "Unable to open initialize the MIDI device manager (PortMidi error: %ls).  You won't be use MIDI features in this session.", *ErrorText)
```

<a id="sym-663595"></a>

## UMIDIDeviceManager::ShutdownMIDIDeviceManager

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceManager.cpp, строка 39 · function

```
void UMIDIDeviceManager::ShutdownMIDIDeviceManager()
```

AST · строки 39–57

```
41 Если (bIsInitialized)
43   Записывает в bIsInitialized значение false
46   Цикл — for(TObjectIterator<UMIDIDeviceControllerBase> ControllerIter; ControllerIter; ++ControllerIter)
48     Объявляет — UMIDIDeviceControllerBase* MIDIDeviceController = *ControllerIter;
49     Если (MIDIDeviceController != nullptr && !IsValidChecked(MIDIDeviceController))
51       Вызывает MIDIDeviceController->ShutdownDevice()
55   Вызывает Pm_Terminate()
```

<a id="sym-663596"></a>

## UMIDIDeviceManager::ProcessMIDIEvents

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceManager.cpp, строка 60 · function

```
void UMIDIDeviceManager::ProcessMIDIEvents()
```

AST · строки 60–74

```
62 Если (bIsInitialized)
65   Цикл — for(TObjectIterator<UMIDIDeviceControllerBase> ControllerIter; ControllerIter; ++ControllerIter)
67     Объявляет — UMIDIDeviceControllerBase* MIDIDeviceController = *ControllerIter;
68     Если (MIDIDeviceController != nullptr && IsValidChecked(MIDIDeviceController))
70       Вызывает MIDIDeviceController->ProcessIncomingMIDIEvents()
```

<a id="sym-663597"></a>

## UMIDIDeviceManager::ReinitializeDeviceManager

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceManager.cpp, строка 77 · function

```
void UMIDIDeviceManager::ReinitializeDeviceManager()
```

AST · строки 77–118

```
79 Вызывает ShutdownMIDIDeviceManager()
80 Вызывает StartupMIDIDeviceManager()
83 Объявляет — TArray<FFoundMIDIDevice> FoundDevices;
84 Вызывает FindMIDIDevicesInternal(FoundDevices)
87 Цикл — for(TObjectIterator<UMIDIDeviceControllerBase> ControllerIter; ControllerIter; ++ControllerIter)
89   Объявляет — UMIDIDeviceControllerBase* MIDIDeviceController = *ControllerIter;
90   Если (MIDIDeviceController != nullptr && IsValidChecked(MIDIDeviceController))
92     Объявляет — FString ExistingDeviceName = MIDIDeviceController->GetDeviceName();
95     Объявляет — FFoundMIDIDevice* FoundDevice = FoundDevices.FindByPredicate([&](const FFoundMIDIDevice& InFoundDevice) { return InFoundDevice.DeviceName.Equals(ExistingDeviceName); });
100     Объявляет — bool bStartedSuccessfully = false;
102     Если (FoundDevice)
104       Вызывает MIDIDeviceController->StartupDevice(FoundDevice->DeviceID, MIDIDeviceController->GetMIDIBufferSize(), bStartedSuccessfully)
108     Если (!bStartedSuccessfully)
111       Вызывает MIDIDeviceController->MarkAsGarbage()
112       Записывает в MIDIDeviceController значение nullptr
114       Вызывает UE_LOGF(LogMIDIDevice, Warning, "MIDI Device Controller re-initialization failed.")
```

<a id="sym-663598"></a>

## UMIDIDeviceManager::ReinitializeDeviceManager::__anon6da07db60102

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceManager.cpp, строка 96 · function

```
UMIDIDeviceManager::ReinitializeDeviceManager::__anon6da07db60102(const FFoundMIDIDevice& InFoundDevice)
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — [&]
97 Возвращает InFoundDevice.DeviceName.Equals(ExistingDeviceName)
```

<a id="sym-663599"></a>

## UMIDIDeviceManager::FindMIDIDevicesInternal

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceManager.cpp, строка 121 · function

```
void UMIDIDeviceManager::FindMIDIDevicesInternal(TArray<FFoundMIDIDevice> & OutMIDIDevices)
```

AST · строки 121–155

```
123 Если (bIsInitialized)
126   Объявляет — const PmDeviceID DefaultInputPMDeviceID = Pm_GetDefaultInputDeviceID();
127   Объявляет — const PmDeviceID DefaultOutputPMDeviceID = Pm_GetDefaultOutputDeviceID();
129   Объявляет — const int PMDeviceCount = Pm_CountDevices();
130   Цикл — for(PmDeviceID PMDeviceID = 0; PMDeviceID < PMDeviceCount; ++PMDeviceID)
132     Объявляет — const PmDeviceInfo* PMDeviceInfo = Pm_GetDeviceInfo(PMDeviceID);
133     Если (PMDeviceInfo != nullptr)
135       Объявляет — FFoundMIDIDevice& FoundMIDIDevice = *new(OutMIDIDevices) FFoundMIDIDevice();
137       Записывает в FoundMIDIDevice.DeviceID значение PMDeviceID
138       Записывает в FoundMIDIDevice.DeviceName значение ANSI_TO_TCHAR(PMDeviceInfo->name)
139       Записывает в FoundMIDIDevice.bCanReceiveFrom значение PMDeviceInfo->input != 0
140       Записывает в FoundMIDIDevice.bCanSendTo значение PMDeviceInfo->output != 0
141       Записывает в FoundMIDIDevice.bIsAlreadyInUse значение PMDeviceInfo->opened != 0
142       Записывает в FoundMIDIDevice.bIsDefaultInputDevice значение (PMDeviceID == DefaultInputPMDeviceID)
143       Записывает в FoundMIDIDevice.bIsDefaultOutputDevice значение (PMDeviceID == DefaultOutputPMDeviceID)
145     Иначе
147       Вызывает UE_LOGF(LogMIDIDevice, Error, "Unable to query information about MIDI device (PortMidi device ID: %i).  This device won't be available for input or output.", PMDeviceID)
151 Иначе
153   Вызывает UE_LOGF(LogMIDIDevice, Warning, "Find MIDI Devices cannot be used because the MIDI device manager failed to initialize.  Check earlier in the log to see why.")
```

<a id="sym-663600"></a>

## UMIDIDeviceManager::ShutDownAllMIDIDevices

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceManager.cpp, строка 157 · function

```
void UMIDIDeviceManager::ShutDownAllMIDIDevices()
```

AST · строки 157–167

```
159 Цикл — for (TObjectIterator<UMIDIDeviceControllerBase> ControllerIter; ControllerIter; ++ControllerIter)
161   Объявляет — UMIDIDeviceControllerBase* MIDIDeviceController = *ControllerIter;
162   Если (IsValid(MIDIDeviceController))
164     Вызывает MIDIDeviceController->ShutdownDevice()
```

<a id="sym-663601"></a>

## UMIDIDeviceManager::FindMIDIDevices

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceManager.cpp, строка 169 · function

```
void UMIDIDeviceManager::FindMIDIDevices(TArray<FFoundMIDIDevice> & OutMIDIDevices)
```

AST · строки 169–180

```
171 Вызывает OutMIDIDevices.Reset()
174 Если (bIsInitialized)
176   Вызывает ReinitializeDeviceManager()
179 Вызывает FindMIDIDevicesInternal(OutMIDIDevices)
```

<a id="sym-663602"></a>

## UMIDIDeviceManager::FindAllMIDIDeviceInfoInternal

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceManager.cpp, строка 183 · function

```
void UMIDIDeviceManager::FindAllMIDIDeviceInfoInternal(TArray<FMIDIDeviceInfo> & OutMIDIInputDevicesInfo,TArray<FMIDIDeviceInfo> & OutMIDIOutputDevicesInfo)
```

AST · строки 183–230

```
185 Вызывает OutMIDIInputDevicesInfo.Reset()
186 Вызывает OutMIDIOutputDevicesInfo.Reset()
188 Если (bIsInitialized)
191   Объявляет — const PmDeviceID DefaultInputPMDeviceID = Pm_GetDefaultInputDeviceID();
192   Объявляет — const PmDeviceID DefaultOutputPMDeviceID = Pm_GetDefaultOutputDeviceID();
194   Объявляет — const int PMDeviceCount = Pm_CountDevices();
195   Цикл — for (PmDeviceID PMDeviceID = 0; PMDeviceID < PMDeviceCount; ++PMDeviceID)
197     Объявляет — const PmDeviceInfo* PMDeviceInfo = Pm_GetDeviceInfo(PMDeviceID);
198     Если (PMDeviceInfo != nullptr)
200       Если (PMDeviceInfo->input != 0)
202         Объявляет — FMIDIDeviceInfo& FoundMIDIInputDeviceInfo = *new(OutMIDIInputDevicesInfo) FMIDIDeviceInfo();
203         Записывает в FoundMIDIInputDeviceInfo.DeviceID значение PMDeviceID
204         Записывает в FoundMIDIInputDeviceInfo.DeviceName значение ANSI_TO_TCHAR(PMDeviceInfo->name)
205         Записывает в FoundMIDIInputDeviceInfo.bIsAlreadyInUse значение PMDeviceInfo->opened != 0
206         Записывает в FoundMIDIInputDeviceInfo.bIsDefaultDevice значение (PMDeviceID == DefaultInputPMDeviceID)
208       Иначе
208         Если (PMDeviceInfo->output != 0)
210           Объявляет — FMIDIDeviceInfo& FoundMIDIOutputDeviceInfo = *new(OutMIDIOutputDevicesInfo) FMIDIDeviceInfo();
211           Записывает в FoundMIDIOutputDeviceInfo.DeviceID значение PMDeviceID
212           Записывает в FoundMIDIOutputDeviceInfo.DeviceName значение ANSI_TO_TCHAR(PMDeviceInfo->name)
213           Записывает в FoundMIDIOutputDeviceInfo.bIsAlreadyInUse значение PMDeviceInfo->opened != 0
214           Записывает в FoundMIDIOutputDeviceInfo.bIsDefaultDevice значение (PMDeviceID == DefaultInputPMDeviceID)
217       Записывает в MIDIInputDevicesInfo значение OutMIDIInputDevicesInfo
218       Записывает в MIDIOutputDevicesInfo значение OutMIDIOutputDevicesInfo
220     Иначе
222       Вызывает UE_LOGF(LogMIDIDevice, Error, "Unable to query information about MIDI device (PortMidi device ID: %i).  This device won't be available for input or output.", PMDeviceID)
226 Иначе
228   Вызывает UE_LOGF(LogMIDIDevice, Warning, "Find MIDI Devices cannot be used because the MIDI device manager failed to initialize.  Check earlier in the log to see why.")
```

<a id="sym-663603"></a>

## UMIDIDeviceManager::FindAllMIDIDeviceInfo

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceManager.cpp, строка 233 · function

```
void UMIDIDeviceManager::FindAllMIDIDeviceInfo(TArray<FMIDIDeviceInfo> & OutMIDIInputDevicesInfo,TArray<FMIDIDeviceInfo> & OutMIDIOutputDevicesInfo)
```

AST · строки 233–241

```
236 Если (bIsInitialized)
238   Вызывает ReinitializeDeviceManager()
240 Вызывает FindAllMIDIDeviceInfoInternal(OutMIDIInputDevicesInfo, OutMIDIOutputDevicesInfo)
```

<a id="sym-663604"></a>

## UMIDIDeviceManager::GetMIDIInputDeviceIDByName

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceManager.cpp, строка 243 · function

```
void UMIDIDeviceManager::GetMIDIInputDeviceIDByName(const FString DeviceName,int32 & DeviceID)
```

AST · строки 243–261

```
245 Если (bIsInitialized)
247   Цикл — for (int32 i = 0; i < MIDIInputDevicesInfo.Num(); ++i)
249     Объявляет — const FMIDIDeviceInfo& MIDIInputDevice = MIDIInputDevicesInfo[i];
251     Если (MIDIInputDevice.DeviceName == DeviceName)
253       Записывает в DeviceID значение MIDIInputDevice.DeviceID
257 Иначе
259   Вызывает UE_LOGF(LogMIDIDevice, Warning, "MIDI device manager not initialized")
```

<a id="sym-663605"></a>

## UMIDIDeviceManager::GetDefaultMIDIInputDeviceID

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceManager.cpp, строка 263 · function

```
void UMIDIDeviceManager::GetDefaultMIDIInputDeviceID(int32 & DeviceID)
```

AST · строки 263–273

```
265 Если (bIsInitialized)
267   Записывает в DeviceID значение Pm_GetDefaultInputDeviceID()
269 Иначе
271   Вызывает UE_LOGF(LogMIDIDevice, Warning, "MIDI device manager not initialized")
```

<a id="sym-663606"></a>

## UMIDIDeviceManager::GetMIDIOutputDeviceIDByName

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceManager.cpp, строка 275 · function

```
void UMIDIDeviceManager::GetMIDIOutputDeviceIDByName(const FString DeviceName,int32 & DeviceID)
```

AST · строки 275–293

```
277 Если (bIsInitialized)
279   Цикл — for (int32 i = 0; i < MIDIOutputDevicesInfo.Num(); ++i)
281     Объявляет — const FMIDIDeviceInfo& MIDIOutputDevice = MIDIOutputDevicesInfo[i];
283     Если (MIDIOutputDevice.DeviceName == DeviceName)
285       Записывает в DeviceID значение MIDIOutputDevice.DeviceID
289 Иначе
291   Вызывает UE_LOGF(LogMIDIDevice, Warning, "MIDI device manager not initialized")
```

<a id="sym-663607"></a>

## UMIDIDeviceManager::GetDefaultMIDIOutputDeviceID

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceManager.cpp, строка 295 · function

```
void UMIDIDeviceManager::GetDefaultMIDIOutputDeviceID(int32 & DeviceID)
```

AST · строки 295–305

```
297 Если (bIsInitialized)
299   Записывает в DeviceID значение Pm_GetDefaultOutputDeviceID()
301 Иначе
303   Вызывает UE_LOGF(LogMIDIDevice, Warning, "MIDI device manager not initialized")
```

<a id="sym-663608"></a>

## UMIDIDeviceManager::CreateMIDIDeviceController

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceManager.cpp, строка 307 · function

```
UMIDIDeviceController * UMIDIDeviceManager::CreateMIDIDeviceController(const int32 DeviceID,const int32 MIDIBufferSize)
```

AST · строки 307–334

```
309 Объявляет — UMIDIDeviceController* NewMIDIDeviceController = nullptr;
311 Если (bIsInitialized)
314   Записывает в NewMIDIDeviceController значение NewObject<UMIDIDeviceController>()
316   Объявляет — bool bStartedSuccessfully = false;
317   Вызывает NewMIDIDeviceController->StartupDevice(DeviceID, MIDIBufferSize, /* Out */ bStartedSuccessfully)
319   Если (!bStartedSuccessfully)
322     Вызывает NewMIDIDeviceController->MarkAsGarbage()
323     Записывает в NewMIDIDeviceController значение nullptr
325     Вызывает UE_LOGF(LogMIDIDevice, Warning, "Create MIDI Device Controller wasn't able to create the controller successfully. Returning a null reference.")
328 Иначе
330   Вызывает UE_LOGF(LogMIDIDevice, Warning, "Create MIDI Device Controller isn't able to create a controller because the MIDI Device Manager failed to initialize. Look earlier in the log to see why it failed to startup.  Returning a null reference.")
333 Возвращает NewMIDIDeviceController
```

<a id="sym-663609"></a>

## UMIDIDeviceManager::CreateMIDIDeviceInputController

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceManager.cpp, строка 336 · function

```
UMIDIDeviceInputController * UMIDIDeviceManager::CreateMIDIDeviceInputController(const int32 DeviceID,const int32 MIDIBufferSize)
```

AST · строки 336–356

```
338 Объявляет — UMIDIDeviceInputController* NewMIDIDeviceController = nullptr;
341 Записывает в NewMIDIDeviceController значение NewObject<UMIDIDeviceInputController>()
343 Объявляет — bool bStartedSuccessfully = false;
344 Вызывает NewMIDIDeviceController->StartupDevice(DeviceID, MIDIBufferSize, /* Out */ bStartedSuccessfully)
346 Если (!bStartedSuccessfully)
349   Вызывает NewMIDIDeviceController->MarkAsGarbage()
350   Записывает в NewMIDIDeviceController значение nullptr
352   Вызывает UE_LOGF(LogMIDIDevice, Warning, "Create MIDI Device Controller wasn't able to create the controller successfully. Returning a null reference.")
355 Возвращает NewMIDIDeviceController
```

<a id="sym-663610"></a>

## UMIDIDeviceManager::CreateMIDIDeviceOutputController

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceManager.cpp, строка 358 · function

```
UMIDIDeviceOutputController * UMIDIDeviceManager::CreateMIDIDeviceOutputController(const int32 DeviceID)
```

AST · строки 358–380

```
360 Объявляет — UMIDIDeviceOutputController* NewMIDIDeviceController = nullptr;
363 Записывает в NewMIDIDeviceController значение NewObject<UMIDIDeviceOutputController>()
365 Объявляет — bool bStartedSuccessfully = false;
368 Вызывает NewMIDIDeviceController->StartupDevice(DeviceID, 1024, /* Out */ bStartedSuccessfully)
370 Если (!bStartedSuccessfully)
373   Вызывает NewMIDIDeviceController->MarkAsGarbage()
374   Записывает в NewMIDIDeviceController значение nullptr
376   Вызывает UE_LOGF(LogMIDIDevice, Warning, "Create MIDI Device Controller wasn't able to create the controller successfully. Returning a null reference.")
379 Возвращает NewMIDIDeviceController
```

<a id="sym-663611"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceModule.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogMIDIDevice)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-663612"></a>

## FMIDIDeviceModule::StartupModule

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceModule.cpp, строка 21 · prototype

```
void FMIDIDeviceModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-663613"></a>

## FMIDIDeviceModule::ShutdownModule

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceModule.cpp, строка 22 · prototype

```
void FMIDIDeviceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0664.md#sym-663620)

<a id="sym-663614"></a>

## FMIDIDeviceModule::Tick

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceModule.cpp, строка 26 · prototype

```
void FMIDIDeviceModule::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0664.md#sym-663621)

Комментарий исходника

```
FTickableGameObject interface
```

<a id="sym-663615"></a>

## FMIDIDeviceModule::GetTickableTickType

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceModule.cpp, строка 28 · function

```
ETickableTickType FMIDIDeviceModule::GetTickableTickType() const
```

AST · строки 28–31

```
30 Возвращает ETickableTickType::Always
```

<a id="sym-663616"></a>

## FMIDIDeviceModule::GetStatId

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceModule.cpp, строка 32 · function

```
TStatId FMIDIDeviceModule::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами  UMIDIDeviceManager, STATGROUP_Tickables . Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT( UMIDIDeviceManager, STATGROUP_Tickables )
```

<a id="sym-663617"></a>

## FMIDIDeviceModule::IsTickableWhenPaused

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceModule.cpp, строка 36 · function

```
bool FMIDIDeviceModule::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–39

```
38 Возвращает true
```

<a id="sym-663618"></a>

## FMIDIDeviceModule::IsTickableInEditor

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceModule.cpp, строка 40 · function

```
bool FMIDIDeviceModule::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–43

```
42 Возвращает true
```

<a id="sym-663619"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceModule.cpp, строка 54 · function

```
IMPLEMENT_MODULE(FMIDIDeviceModule,MIDIDevice)
```

Границы Ctags · строки 54–63

```
60 Записывает в this->LastFrameNumberWeTicked значение INDEX_NONE
62 Вызывает UMIDIDeviceManager::StartupMIDIDeviceManager()
```

<a id="sym-663620"></a>

## FMIDIDeviceModule::ShutdownModule

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceModule.cpp, строка 66 · function

```
void FMIDIDeviceModule::ShutdownModule()
```

Передаёт управление UMIDIDeviceManager::ShutdownMIDIDeviceManager без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает UMIDIDeviceManager::ShutdownMIDIDeviceManager()
```

<a id="sym-663621"></a>

## FMIDIDeviceModule::Tick

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceModule.cpp, строка 72 · function

```
void FMIDIDeviceModule::Tick(float DeltaTime)
```

AST · строки 72–81

```
74 Если ( LastFrameNumberWeTicked != GFrameCounter )
77   Вызывает UMIDIDeviceManager::ProcessMIDIEvents()
79   Записывает в LastFrameNumberWeTicked значение GFrameCounter
```

<a id="sym-663622"></a>

## UMIDIDeviceOutputController::~UMIDIDeviceOutputController

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceOutputController.cpp, строка 9 · function

```
UMIDIDeviceOutputController::~UMIDIDeviceOutputController()
```

Передаёт управление UMIDIDeviceOutputController::ShutdownDevice без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 9–13

```
12 Вызывает UMIDIDeviceOutputController::ShutdownDevice()
```

<a id="sym-663623"></a>

## UMIDIDeviceOutputController::StartupDevice

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceOutputController.cpp, строка 15 · function

```
void UMIDIDeviceOutputController::StartupDevice(const int32 InitDeviceID,const int32 InitMIDIBufferSize,bool & bOutWasSuccessful)
```

AST · строки 15–62

```
17 Записывает в bOutWasSuccessful значение false
19 Записывает в this->DeviceID значение InitDeviceID
20 Записывает в this->PMMIDIStream значение nullptr
22 Объявляет — const PmDeviceID PMDeviceID = this->DeviceID;
23 Объявляет — const PmDeviceInfo* PMDeviceInfo = Pm_GetDeviceInfo(PMDeviceID);
24 Если (PMDeviceInfo != nullptr)
27   Если (PMDeviceInfo->opened != 0)
29     Вызывает UE_LOGF(LogMIDIDevice, Warning, "Failed to bind to MIDI device '%ls' (ID: %i): Device is already in use", ANSI_TO_TCHAR(PMDeviceInfo->name), PMDeviceID)
30     Завершает вызов без значения
33   Если (PMDeviceInfo->output == 0)
35     Вызывает UE_LOGF(LogMIDIDevice, Warning, "Failed to bind to MIDI device '%ls' (ID: %i): Device not setup to receive MIDI", ANSI_TO_TCHAR(PMDeviceInfo->name), PMDeviceID)
36     Завершает вызов без значения
41   Объявляет — const PmError PMError = Pm_OpenOutput(&this->PMMIDIStream, PMDeviceID, nullptr, 1, nullptr, nullptr, 0);
42   Если (PMError == pmNoError)
44     Вызывает check(this->PMMIDIStream != nullptr)
46     Записывает в this->DeviceName значение ANSI_TO_TCHAR(PMDeviceInfo->name)
49     Записывает в bOutWasSuccessful значение true
51   Иначе
53     Записывает в this->PMMIDIStream значение nullptr
54     Объявляет — const FString ErrorText = MIDIDeviceInternal::ParsePmError(PMError);
55     Вызывает UE_LOGF(LogMIDIDevice, Error, "Unable to open output connection to MIDI device ID %i (%ls) (PortMidi error: %ls).", PMDeviceID, ANSI_TO_TCHAR(PMDeviceInfo->name), *ErrorText)
58 Иначе
60   Вызывает UE_LOGF(LogMIDIDevice, Error, "Unable to query information about MIDI device (PortMidi device ID: %i).", PMDeviceID)
```

<a id="sym-663624"></a>

## UMIDIDeviceOutputController::ShutdownDevice

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceOutputController.cpp, строка 64 · function

```
void UMIDIDeviceOutputController::ShutdownDevice()
```

AST · строки 64–77

```
66 Если (this->PMMIDIStream != nullptr)
68   Объявляет — const PmError PMError = Pm_Close(this->PMMIDIStream);
69   Если (PMError != pmNoError)
71     Объявляет — const FString ErrorText = MIDIDeviceInternal::ParsePmError(PMError);
72     Вызывает UE_LOGF(LogMIDIDevice, Error, "Encounter an error when closing the output connection to MIDI device ID %i (%ls) (PortMidi error: %ls).", this->DeviceID, *this->DeviceName, *ErrorText)
75   Записывает в this->PMMIDIStream значение nullptr
```

<a id="sym-663625"></a>

## UMIDIDeviceOutputController::SendMIDIEvent

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceOutputController.cpp, строка 79 · function

```
void UMIDIDeviceOutputController::SendMIDIEvent(EMIDIEventType EventType,int32 Channel,int32 data1,int32 data2)
```

AST · строки 79–88

```
81 Если (this->PMMIDIStream != nullptr)
83   Объявляет — const int32 Status = ((int32)EventType << 4) | Channel;
86   Вызывает Pm_WriteShort(this->PMMIDIStream, 0, Pm_Message(Status, data1, data2))
```

<a id="sym-663626"></a>

## UMIDIDeviceOutputController::SendMIDINoteOn

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceOutputController.cpp, строка 90 · function

```
void UMIDIDeviceOutputController::SendMIDINoteOn(int32 Channel,int32 Note,int32 Velocity)
```

Передаёт управление SendMIDIEvent с аргументами EMIDIEventType::NoteOn, Channel, Note, Velocity. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает SendMIDIEvent(EMIDIEventType::NoteOn, Channel, Note, Velocity)
```

<a id="sym-663627"></a>

## UMIDIDeviceOutputController::SendMIDINoteOff

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceOutputController.cpp, строка 95 · function

```
void UMIDIDeviceOutputController::SendMIDINoteOff(int32 Channel,int32 Note,int32 Velocity)
```

Передаёт управление SendMIDIEvent с аргументами EMIDIEventType::NoteOff, Channel, Note, Velocity. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает SendMIDIEvent(EMIDIEventType::NoteOff, Channel, Note, Velocity)
```

<a id="sym-663628"></a>

## UMIDIDeviceOutputController::SendMIDIPitchBend

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceOutputController.cpp, строка 100 · function

```
void UMIDIDeviceOutputController::SendMIDIPitchBend(int32 Channel,int32 Pitch)
```

AST · строки 100–105

```
102 Записывает в Pitch значение FMath::Clamp<int32>(Pitch, 0, 16383)
104 Вызывает SendMIDIEvent(EMIDIEventType::PitchBend, Channel, Pitch & 0x7F, Pitch >> 7)
```

<a id="sym-663629"></a>

## UMIDIDeviceOutputController::SendMIDINoteAftertouch

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceOutputController.cpp, строка 107 · function

```
void UMIDIDeviceOutputController::SendMIDINoteAftertouch(int32 Channel,int32 Note,float Amount)
```

Передаёт управление SendMIDIEvent с аргументами EMIDIEventType::NoteAfterTouch, Channel, Note, Amount. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает SendMIDIEvent(EMIDIEventType::NoteAfterTouch, Channel, Note, Amount)
```

<a id="sym-663630"></a>

## UMIDIDeviceOutputController::SendMIDIControlChange

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceOutputController.cpp, строка 112 · function

```
void UMIDIDeviceOutputController::SendMIDIControlChange(int32 Channel,int32 Type,int32 Value)
```

Передаёт управление SendMIDIEvent с аргументами EMIDIEventType::ControlChange, Channel, Type, Value. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает SendMIDIEvent(EMIDIEventType::ControlChange, Channel, Type, Value)
```

<a id="sym-663631"></a>

## UMIDIDeviceOutputController::SendMIDIProgramChange

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceOutputController.cpp, строка 117 · function

```
void UMIDIDeviceOutputController::SendMIDIProgramChange(int32 Channel,int32 ProgramNumber)
```

Передаёт управление SendMIDIEvent с аргументами EMIDIEventType::ProgramChange, Channel, ProgramNumber, 0. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает SendMIDIEvent(EMIDIEventType::ProgramChange, Channel, ProgramNumber, 0)
```

<a id="sym-663632"></a>

## UMIDIDeviceOutputController::SendMIDIChannelAftertouch

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Private/MIDIDeviceOutputController.cpp, строка 122 · function

```
void UMIDIDeviceOutputController::SendMIDIChannelAftertouch(int32 Channel,float Amount)
```

Передаёт управление SendMIDIEvent с аргументами EMIDIEventType::ChannelAfterTouch, Channel, Amount, 0. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает SendMIDIEvent(EMIDIEventType::ChannelAfterTouch, Channel, Amount, 0)
```

<a id="sym-663633"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_SevenParams

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceController.h, строка 47 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_SevenParams(FOnMIDIEvent,class UMIDIDeviceController *,MIDIDeviceController,int32,Timestamp,EMIDIEventType,EventType,int32,Channel,int32,ControlID,int32,Velocity,int32,RawEventType)
```

Явное объявление · строки 47–47

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMIDIEvent,class UMIDIDeviceController *,MIDIDeviceController,int32,Timestamp,EMIDIEventType,EventType,int32,Channel,int32,ControlID,int32,Velocity,int32,RawEventType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:107  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name, Param6Type Param6Name, Param7Type Param7Name))
```

<a id="sym-663634"></a>

## UMIDIDeviceController::~UMIDIDeviceController

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceController.h, строка 58 · prototype

```
UE_API UMIDIDeviceController::~UMIDIDeviceController()
```

[Разбор связанной реализации](symbols-0664.md#sym-663584)

Комментарий исходника

```
Destructor that shuts down the device if it's still in use
```

<a id="sym-663635"></a>

## UMIDIDeviceController::StartupDevice

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceController.h, строка 65 · prototype

```
UE_API void UMIDIDeviceController::StartupDevice(const int32 InitDeviceID,const int32 InitMIDIBufferSize,bool & bOutWasSuccessful)
```

[Разбор связанной реализации](symbols-0664.md#sym-663585)

Комментарий исходника

```
Called from UMIDIDeviceManager after the controller is created to get it ready to use.  Don't call this directly.
```

<a id="sym-663636"></a>

## UMIDIDeviceController::ProcessIncomingMIDIEvents

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceController.h, строка 68 · prototype

```
UE_API void UMIDIDeviceController::ProcessIncomingMIDIEvents()
```

[Разбор связанной реализации](symbols-0664.md#sym-663587)

Комментарий исходника

```
Called every frame by UMIDIDeviceManager to poll for new MIDI events and broadcast them out to subscribers of OnMIDIEvent.  Don't call this directly.
```

<a id="sym-663637"></a>

## UMIDIDeviceController::ShutdownDevice

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceController.h, строка 71 · prototype

```
UE_API void UMIDIDeviceController::ShutdownDevice()
```

[Разбор связанной реализации](symbols-0664.md#sym-663586)

Комментарий исходника

```
Called during destruction to clean up this device.  Don't call this directly.
```

<a id="sym-663638"></a>

## UMIDIDeviceController::GetDeviceName

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceController.h, строка 74 · function

```
FString UMIDIDeviceController::GetDeviceName() const
```

AST · строки 74–74

```
74 Возвращает DeviceName
```

<a id="sym-663639"></a>

## UMIDIDeviceController::GetMIDIBufferSize

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceController.h, строка 77 · function

```
int32 UMIDIDeviceController::GetMIDIBufferSize() const
```

AST · строки 77–77

```
77 Возвращает MIDIBufferSize
```

<a id="sym-663640"></a>

## UMIDIDeviceControllerBase::StartupDevice

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceControllerBase.h, строка 19 · function

```
void UMIDIDeviceControllerBase::StartupDevice(const int32 InitDeviceID,const int32 InitMIDIBufferSize,bool & bOutWasSuccessful)
```

Границы Ctags · строки 19–22

```
22 Пустое тело функции.
```

<a id="sym-663641"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceInputController.h, строка 17 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams(FOnMIDINoteOn,class UMIDIDeviceInputController *,MIDIDeviceController,int32,Timestamp,int32,Channel,int32,Note,int32,Velocity)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMIDINoteOn,class UMIDIDeviceInputController *,MIDIDeviceController,int32,Timestamp,int32,Channel,int32,Note,int32,Velocity). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:89  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name))
```

<a id="sym-663642"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceInputController.h, строка 20 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams(FOnMIDINoteOff,class UMIDIDeviceInputController *,MIDIDeviceController,int32,Timestamp,int32,Channel,int32,Note,int32,Velocity)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMIDINoteOff,class UMIDIDeviceInputController *,MIDIDeviceController,int32,Timestamp,int32,Channel,int32,Note,int32,Velocity). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:89  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name))
```

<a id="sym-663643"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_FourParams

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceInputController.h, строка 23 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_FourParams(FOnMIDIPitchBend,class UMIDIDeviceInputController *,MIDIDeviceController,int32,Timestamp,int32,Channel,int32,Pitch)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMIDIPitchBend,class UMIDIDeviceInputController *,MIDIDeviceController,int32,Timestamp,int32,Channel,int32,Pitch). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:80  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name))
```

<a id="sym-663644"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceInputController.h, строка 26 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams(FOnMIDIAftertouch,class UMIDIDeviceInputController *,MIDIDeviceController,int32,Timestamp,int32,Channel,int32,Note,int32,Amount)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMIDIAftertouch,class UMIDIDeviceInputController *,MIDIDeviceController,int32,Timestamp,int32,Channel,int32,Note,int32,Amount). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:89  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name))
```

<a id="sym-663645"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceInputController.h, строка 29 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams(FOnMIDIControlChange,class UMIDIDeviceInputController *,MIDIDeviceController,int32,Timestamp,int32,Channel,int32,Type,int32,Value)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMIDIControlChange,class UMIDIDeviceInputController *,MIDIDeviceController,int32,Timestamp,int32,Channel,int32,Type,int32,Value). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:89  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name))
```

<a id="sym-663646"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceInputController.h, строка 32 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams(FOnMIDIProgramChange,class UMIDIDeviceInputController *,MIDIDeviceController,int32,Timestamp,int32,Channel,int32,ControlID,int32,Velocity)
```

Явное объявление · строки 32–32

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMIDIProgramChange,class UMIDIDeviceInputController *,MIDIDeviceController,int32,Timestamp,int32,Channel,int32,ControlID,int32,Velocity). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:89  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name))
```

<a id="sym-663647"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_FourParams

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceInputController.h, строка 35 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_FourParams(FOnMIDIChannelAftertouch,class UMIDIDeviceInputController *,MIDIDeviceController,int32,Timestamp,int32,Channel,int32,Amount)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMIDIChannelAftertouch,class UMIDIDeviceInputController *,MIDIDeviceController,int32,Timestamp,int32,Channel,int32,Amount). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:80  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name))
```

<a id="sym-663648"></a>

## DECLARE_MULTICAST_DELEGATE_SixParams

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceInputController.h, строка 38 · prototype

```
DECLARE_MULTICAST_DELEGATE_SixParams(FOnMIDIRawEvent,class UMIDIDeviceInputController *,int32,int32,int32,int32,int32)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMIDIRawEvent,class UMIDIDeviceInputController *,int32,int32,int32,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:94  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type))
```

<a id="sym-663649"></a>

## UMIDIDeviceInputController::~UMIDIDeviceInputController

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceInputController.h, строка 49 · prototype

```
UE_API UMIDIDeviceInputController::~UMIDIDeviceInputController()
```

[Разбор связанной реализации](symbols-0664.md#sym-663588)

Комментарий исходника

```
Destructor that shuts down the device if it's still in use
```

<a id="sym-663650"></a>

## UMIDIDeviceInputController::StartupDevice

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceInputController.h, строка 83 · prototype

```
UE_API void UMIDIDeviceInputController::StartupDevice(const int32 InitDeviceID,const int32 InitMIDIBufferSize,bool & bOutWasSuccessful)
```

[Разбор связанной реализации](symbols-0664.md#sym-663589)

Комментарий исходника

```
Called from UMIDIDeviceManager after the controller is created to get it ready to use.  Don't call this directly.
```

<a id="sym-663651"></a>

## UMIDIDeviceInputController::ProcessIncomingMIDIEvents

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceInputController.h, строка 86 · prototype

```
UE_API void UMIDIDeviceInputController::ProcessIncomingMIDIEvents()
```

[Разбор связанной реализации](symbols-0664.md#sym-663591)

Комментарий исходника

```
Called every frame by UMIDIDeviceManager to poll for new MIDI events and broadcast them out to subscribers of OnMIDIEvent.  Don't call this directly.
```

<a id="sym-663652"></a>

## UMIDIDeviceInputController::ShutdownDevice

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceInputController.h, строка 89 · prototype

```
UE_API void UMIDIDeviceInputController::ShutdownDevice()
```

[Разбор связанной реализации](symbols-0664.md#sym-663590)

Комментарий исходника

```
Called during destruction to clean up this device.  Don't call this directly.
```

<a id="sym-663653"></a>

## UMIDIDeviceInputController::GetDeviceName

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceInputController.h, строка 92 · function

```
FString UMIDIDeviceInputController::GetDeviceName() const
```

AST · строки 92–92

```
92 Возвращает DeviceName
```

<a id="sym-663654"></a>

## UMIDIDeviceInputController::GetMIDIBufferSize

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceInputController.h, строка 95 · function

```
int32 UMIDIDeviceInputController::GetMIDIBufferSize() const
```

AST · строки 95–95

```
95 Возвращает MIDIBufferSize
```

<a id="sym-663655"></a>

## UMIDIDeviceManager::ShutDownAllMIDIDevices

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceManager.h, строка 82 · prototype

```
UE_API void UMIDIDeviceManager::ShutDownAllMIDIDevices()
```

[Разбор связанной реализации](symbols-0664.md#sym-663600)

Комментарий исходника

```
Shuts down any existing midi devices to ensure no dangling streams are left, and mark any input or output controller for cleanup
```

<a id="sym-663656"></a>

## UMIDIDeviceManager::FindMIDIDevices

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceManager.h, строка 90 · prototype

```
UE_API void UMIDIDeviceManager::FindMIDIDevices(TArray<FFoundMIDIDevice> & OutMIDIDevices)
```

[Разбор связанной реализации](symbols-0664.md#sym-663601)

Комментарий исходника

```
Enumerates all of the connected MIDI devices and reports back with the IDs and names of those devices.  This operation is a little expensive
so only do it once at startup, or if you think that a new device may have been connected.

@param	OutMIDIDevices	A list of available MIDI devices
```

<a id="sym-663657"></a>

## UMIDIDeviceManager::FindAllMIDIDeviceInfo

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceManager.h, строка 100 · prototype

```
UE_API void UMIDIDeviceManager::FindAllMIDIDeviceInfo(TArray<FMIDIDeviceInfo> & OutMIDIInputDevices,TArray<FMIDIDeviceInfo> & OutMIDIOutputDevices)
```

[Разбор связанной реализации](symbols-0664.md#sym-663603)

Комментарий исходника

```
Enumerates all of the MIDI input and output devices and reports back useful infos such as IDs and names of those devices. This operation is a little expensive
so only do it once at startup, or if you think that a new device may have been connected.

@param 	OutMIDIInputDevices		A list of available MIDI Input devices
@param 	OutMIDIOutputDevices	A list of available MIDI Output devices
```

<a id="sym-663658"></a>

## UMIDIDeviceManager::GetMIDIInputDeviceIDByName

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceManager.h, строка 109 · prototype

```
UE_API void UMIDIDeviceManager::GetMIDIInputDeviceIDByName(const FString DeviceName,int32 & DeviceID)
```

[Разбор связанной реализации](symbols-0664.md#sym-663604)

Комментарий исходника

```
Retrieves the MIDI input device ID by name. Call "Find All MIDI Device Info" beforehand to enumerate the available input devices. 

@param	DeviceName		The Name of the MIDI device you want to talk to.
@param	DeviceID		The Device ID of the MIDI device with that name.
```

<a id="sym-663659"></a>

## UMIDIDeviceManager::GetDefaultMIDIInputDeviceID

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceManager.h, строка 117 · prototype

```
UE_API void UMIDIDeviceManager::GetDefaultMIDIInputDeviceID(int32 & DeviceID)
```

[Разбор связанной реализации](symbols-0664.md#sym-663605)

Комментарий исходника

```
Retrieves the default MIDI input device ID. Call "Find All MIDI Device Info" beforehand to enumerate the available input devices.

@param	DeviceID		The Device ID of the MIDI input device with that name.
```

<a id="sym-663660"></a>

## UMIDIDeviceManager::GetMIDIOutputDeviceIDByName

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceManager.h, строка 126 · prototype

```
UE_API void UMIDIDeviceManager::GetMIDIOutputDeviceIDByName(const FString DeviceName,int32 & DeviceID)
```

[Разбор связанной реализации](symbols-0664.md#sym-663606)

Комментарий исходника

```
Retrieves the MIDI output device ID by name. Call "Find All MIDI Device Info" beforehand to enumerate the available output devices.

@param	DeviceName		The Name of the MIDI device you want to talk to.
@param	DeviceID		The Device ID of the MIDI output device associated with that name.
```

<a id="sym-663661"></a>

## UMIDIDeviceManager::GetDefaultMIDIOutputDeviceID

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceManager.h, строка 134 · prototype

```
UE_API void UMIDIDeviceManager::GetDefaultMIDIOutputDeviceID(int32 & DeviceID)
```

[Разбор связанной реализации](symbols-0664.md#sym-663607)

Комментарий исходника

```
Retrieves the default MIDI output device ID. Call "Find All MIDI Device Info" beforehand to enumerate the available input devices.

@param	DeviceID		The Device ID of the MIDI output device with that name.
```

<a id="sym-663662"></a>

## UMIDIDeviceManager::CreateMIDIDeviceController

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceManager.h, строка 145 · prototype

```
UE_API class UMIDIDeviceController * UMIDIDeviceManager::CreateMIDIDeviceController(const int32 DeviceID,const int32 MIDIBufferSize=1024)
```

[Разбор связанной реализации](symbols-0664.md#sym-663608)

Комментарий исходника

```
Creates an instance of a MIDI device controller that can be used to interact with a connected MIDI device

@param	DeviceID		The ID of the MIDI device you want to talk to.  Call "Find MIDI Devices" to enumerate the available devices.
@param	MIDIBufferSize	How large the buffer size (in number of MIDI events) should be for incoming MIDI data.  Larger values can incur higher latency costs for incoming events, but don't set it too low or you'll miss events and your stuff will sound bad.

@return	If everything goes okay, a valid MIDI device controller object will be returned.  If anything goes wrong, a null reference will be returned.
```

<a id="sym-663663"></a>

## UMIDIDeviceManager::CreateMIDIDeviceInputController

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceManager.h, строка 156 · prototype

```
UE_API class UMIDIDeviceInputController * UMIDIDeviceManager::CreateMIDIDeviceInputController(const int32 DeviceID,const int32 MIDIBufferSize=1024)
```

[Разбор связанной реализации](symbols-0664.md#sym-663609)

Комментарий исходника

```
Creates an instance of a MIDI device controller that can be used to interact with a connected MIDI device

@param	DeviceID		The ID of the MIDI device you want to talk to.  Call "Find MIDI Devices" to enumerate the available devices.
@param	MIDIBufferSize	How large the buffer size (in number of MIDI events) should be for incoming MIDI data.  Larger values can incur higher latency costs for incoming events, but don't set it too low or you'll miss events and your stuff will sound bad.

@return	If everything goes okay, a valid MIDI device controller object will be returned.  If anything goes wrong, a null reference will be returned.
```

<a id="sym-663664"></a>

## UMIDIDeviceManager::CreateMIDIDeviceOutputController

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceManager.h, строка 166 · prototype

```
UE_API class UMIDIDeviceOutputController * UMIDIDeviceManager::CreateMIDIDeviceOutputController(const int32 DeviceID)
```

[Разбор связанной реализации](symbols-0664.md#sym-663610)

Комментарий исходника

```
Creates an instance of a MIDI output device controller that can be used to interact with a connected MIDI device

@param	DeviceID		The ID of the MIDI device you want to talk to.  Call "Find MIDI Devices" to enumerate the available devices.

@return	If everything goes okay, a valid MIDI device controller object will be returned.  If anything goes wrong, a null reference will be returned.
```

<a id="sym-663665"></a>

## UMIDIDeviceManager::StartupMIDIDeviceManager

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceManager.h, строка 169 · prototype

```
UE_API void UMIDIDeviceManager::StartupMIDIDeviceManager()
```

[Разбор связанной реализации](symbols-0664.md#sym-663594)

Комментарий исходника

```
Called from FMIDIDeviceModule to startup the device manager.  Don't call this yourself.
```

<a id="sym-663666"></a>

## UMIDIDeviceManager::ShutdownMIDIDeviceManager

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceManager.h, строка 172 · prototype

```
UE_API void UMIDIDeviceManager::ShutdownMIDIDeviceManager()
```

[Разбор связанной реализации](symbols-0664.md#sym-663595)

Комментарий исходника

```
Called from FMIDIDeviceModule to shutdown the device manager.  Don't call this yourself.
```

<a id="sym-663667"></a>

## UMIDIDeviceManager::ProcessMIDIEvents

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceManager.h, строка 176 · prototype

```
UE_API void UMIDIDeviceManager::ProcessMIDIEvents()
```

[Разбор связанной реализации](symbols-0664.md#sym-663596)

Комментарий исходника

```
Called every frame to look for any new MIDI events that were received, and routes those events to subscribers.  Don't call this yourself.
It will be called by FMIDIDeviceModule::Tick().
```

<a id="sym-663668"></a>

## UMIDIDeviceManager::ReinitializeDeviceManager

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceManager.h, строка 181 · prototype

```
void UMIDIDeviceManager::ReinitializeDeviceManager()
```

[Разбор связанной реализации](symbols-0664.md#sym-663597)

Комментарий исходника

```
Called internally to update device info.
```

<a id="sym-663669"></a>

## UMIDIDeviceManager::FindMIDIDevicesInternal

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceManager.h, строка 184 · prototype

```
void UMIDIDeviceManager::FindMIDIDevicesInternal(TArray<FFoundMIDIDevice> & OutMIDIDevices)
```

[Разбор связанной реализации](symbols-0664.md#sym-663599)

Комментарий исходника

```
Implementation of FindMIDIDevices that does't reinitialize the Device Manager.
```

<a id="sym-663670"></a>

## UMIDIDeviceManager::FindAllMIDIDeviceInfoInternal

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceManager.h, строка 187 · prototype

```
void UMIDIDeviceManager::FindAllMIDIDeviceInfoInternal(TArray<FMIDIDeviceInfo> & OutMIDIInputDevices,TArray<FMIDIDeviceInfo> & OutMIDIOutputDevices)
```

[Разбор связанной реализации](symbols-0664.md#sym-663602)

Комментарий исходника

```
Implementation of FindMIDIDeviceInfo that does't reinitialize the Device Manager.
```

<a id="sym-663671"></a>

## UMIDIDeviceOutputController::~UMIDIDeviceOutputController

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceOutputController.h, строка 23 · prototype

```
UE_API UMIDIDeviceOutputController::~UMIDIDeviceOutputController()
```

[Разбор связанной реализации](symbols-0664.md#sym-663622)

Комментарий исходника

```
Destructor that shuts down the device if it's still in use
```

<a id="sym-663672"></a>

## UMIDIDeviceOutputController::SendMIDIEvent

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceOutputController.h, строка 34 · prototype

```
UE_API void UMIDIDeviceOutputController::SendMIDIEvent(EMIDIEventType EventType,int32 Channel,int32 data1,int32 data2)
```

[Разбор связанной реализации](symbols-0664.md#sym-663625)

Комментарий исходника

```
Sends MIDI event raw data for an event type 

@param	EventType		The event type as specified in the EMIDIEventType struct
@param	Channel			The MIDI channel to send 
@param	Data1			The first part of the MIDI data
@param	Data2			The second part of the MIDI data
```

<a id="sym-663673"></a>

## UMIDIDeviceOutputController::SendMIDINoteOn

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceOutputController.h, строка 44 · prototype

```
UE_API void UMIDIDeviceOutputController::SendMIDINoteOn(int32 Channel,int32 Note,int32 Velocity)
```

[Разбор связанной реализации](symbols-0664.md#sym-663626)

Комментарий исходника

```
Sends MIDI Note On event type 

@param	Channel			The MIDI channel to send
@param	Note			The MIDI Note value
@param	Velocity		The MIDI Velocity value
```

<a id="sym-663674"></a>

## UMIDIDeviceOutputController::SendMIDINoteOff

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceOutputController.h, строка 54 · prototype

```
UE_API void UMIDIDeviceOutputController::SendMIDINoteOff(int32 Channel,int32 Note,int32 Velocity)
```

[Разбор связанной реализации](symbols-0664.md#sym-663627)

Комментарий исходника

```
Sends MIDI Note Off event type 

@param	Channel			The MIDI channel to send
@param	Note			The MIDI Note value
@param	Velocity		The MIDI Velocity value
```

<a id="sym-663675"></a>

## UMIDIDeviceOutputController::SendMIDIPitchBend

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceOutputController.h, строка 63 · prototype

```
UE_API void UMIDIDeviceOutputController::SendMIDIPitchBend(int32 Channel,int32 Pitch)
```

[Разбор связанной реализации](symbols-0664.md#sym-663628)

Комментарий исходника

```
Sends MIDI Pitch Bend event type

@param	Channel			The MIDI channel to send
@param	Pitch			The MIDI Pitch Bend value (0-16383)
```

<a id="sym-663676"></a>

## UMIDIDeviceOutputController::SendMIDINoteAftertouch

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceOutputController.h, строка 73 · prototype

```
UE_API void UMIDIDeviceOutputController::SendMIDINoteAftertouch(int32 Channel,int32 Note,float Amount)
```

[Разбор связанной реализации](symbols-0664.md#sym-663629)

Комментарий исходника

```
Sends MIDI Note Aftertouch event type 

@param	Channel			The MIDI channel to send
@param	Note			The MIDI Note value
@param	Amount			The MIDI aftertouch amount
```

<a id="sym-663677"></a>

## UMIDIDeviceOutputController::SendMIDIControlChange

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceOutputController.h, строка 83 · prototype

```
UE_API void UMIDIDeviceOutputController::SendMIDIControlChange(int32 Channel,int32 Type,int32 Value)
```

[Разбор связанной реализации](symbols-0664.md#sym-663630)

Комментарий исходника

```
Sends MIDI Control Change event type 

@param	Channel			The MIDI channel to send
@param	Type			The MIDI control type change
@param	Value			The MIDI Value for the control change
```

<a id="sym-663678"></a>

## UMIDIDeviceOutputController::SendMIDIProgramChange

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceOutputController.h, строка 92 · prototype

```
UE_API void UMIDIDeviceOutputController::SendMIDIProgramChange(int32 Channel,int32 ProgramNumber)
```

[Разбор связанной реализации](symbols-0664.md#sym-663631)

Комментарий исходника

```
Sends MIDI Program Change event type 

@param	Channel				The MIDI channel to send
@param	ProgramNumberType	The MIDI Program Number value
```

<a id="sym-663679"></a>

## UMIDIDeviceOutputController::SendMIDIChannelAftertouch

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceOutputController.h, строка 101 · prototype

```
UE_API void UMIDIDeviceOutputController::SendMIDIChannelAftertouch(int32 Channel,float Amount)
```

[Разбор связанной реализации](symbols-0664.md#sym-663632)

Комментарий исходника

```
Sends MIDI Channel Aftertouch event type 

@param	Channel				The MIDI channel to send
@param	Amount				The MIDI Amount of aftertouch
```

<a id="sym-663680"></a>

## UMIDIDeviceOutputController::StartupDevice

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceOutputController.h, строка 105 · prototype

```
UE_API void UMIDIDeviceOutputController::StartupDevice(const int32 InitDeviceID,const int32 InitMIDIBufferSize,bool & bOutWasSuccessful)
```

[Разбор связанной реализации](symbols-0664.md#sym-663623)

Комментарий исходника

```
Called from UMIDIDeviceManager after the controller is created to get it ready to use.  Don't call this directly.
```

<a id="sym-663681"></a>

## UMIDIDeviceOutputController::ShutdownDevice

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceOutputController.h, строка 108 · prototype

```
UE_API void UMIDIDeviceOutputController::ShutdownDevice()
```

[Разбор связанной реализации](symbols-0664.md#sym-663624)

Комментарий исходника

```
Called during destruction to clean up this device.  Don't call this directly.
```

<a id="sym-663682"></a>

## UMIDIDeviceOutputController::GetDeviceName

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceOutputController.h, строка 111 · function

```
FString UMIDIDeviceOutputController::GetDeviceName() const
```

AST · строки 111–111

```
111 Возвращает DeviceName
```

<a id="sym-663683"></a>

## UMIDIDeviceOutputController::GetMIDIBufferSize

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/Public/MIDIDeviceOutputController.h, строка 114 · function

```
int32 UMIDIDeviceOutputController::GetMIDIBufferSize() const
```

AST · строки 114–114

```
114 Возвращает 0
```

<a id="sym-663684"></a>

## UE::MassActor::AddEntityTagToActor

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorHelper.cpp, строка 12 · function

```
bool UE::MassActor::AddEntityTagToActor(const AActor & Actor,const UScriptStruct & TagType)
```

AST · строки 12–36

```
14 Объявляет — UWorld* World = Actor.GetWorld();
15 Объявляет — UMassEntitySubsystem* EntitySubsystem = UWorld::GetSubsystem<UMassEntitySubsystem>(World);
16 Объявляет — UMassActorSubsystem* MassActorSubsystem = UWorld::GetSubsystem<UMassActorSubsystem>(World);
17 Если (EntitySubsystem && MassActorSubsystem)
19   Объявляет — FMassEntityManager& EntityManager = EntitySubsystem->GetMutableEntityManager();
20   Объявляет — const FMassEntityHandle AgentHandle = MassActorSubsystem->GetEntityHandleFromActor(&Actor);
21   Если (AgentHandle.IsValid())
23     Вызывает EntityManager.AddTagToEntity(AgentHandle, &TagType)
24     Возвращает true
26   Вызывает UE_LOGF(LogMassActor, Warning, "Failed to add tag %ls to actor %ls due to it not having an associated entity" , *TagType.GetName(), *Actor.GetName())
29 Иначе
31   Вызывает UE_LOGF(LogMassActor, Warning, "Failed to add tag %ls to actor %ls due to missing: %ls%ls" , *TagType.GetName(), *Actor.GetName(), EntitySubsystem ? TEXT("EntitySubsystem, ") : TEXT("") , MassActorSubsystem ? TEXT("MassActorSubsystem, ") : TEXT(""))
35 Возвращает false
```

<a id="sym-663685"></a>

## UE::MassActor::RemoveEntityTagFromActor

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorHelper.cpp, строка 38 · function

```
bool UE::MassActor::RemoveEntityTagFromActor(const AActor & Actor,const UScriptStruct & TagType)
```

AST · строки 38–62

```
40 Объявляет — UWorld* World = Actor.GetWorld();
41 Объявляет — UMassEntitySubsystem* EntitySubsystem = UWorld::GetSubsystem<UMassEntitySubsystem>(World);
42 Объявляет — UMassActorSubsystem* MassActorSubsystem = UWorld::GetSubsystem<UMassActorSubsystem>(World);
43 Если (EntitySubsystem && MassActorSubsystem)
45   Объявляет — const FMassEntityHandle AgentHandle = MassActorSubsystem->GetEntityHandleFromActor(&Actor);
46   Если (AgentHandle.IsValid())
48     Объявляет — FMassEntityManager& EntityManager = EntitySubsystem->GetMutableEntityManager();
49     Вызывает EntityManager.RemoveTagFromEntity(AgentHandle, &TagType)
50     Возвращает true
52   Вызывает UE_LOGF(LogMassActor, Warning, "Failed to remove tag %ls from actor %ls due to it not having an associated entity" , *TagType.GetName(), *Actor.GetName())
55 Иначе
57   Вызывает UE_LOGF(LogMassActor, Warning, "Failed to remove tag %ls from actor %ls due to missing: %ls%ls" , *TagType.GetName(), *Actor.GetName(), EntitySubsystem ? TEXT("EntitySubsystem, ") : TEXT("") , MassActorSubsystem ? TEXT("MassActorSubsystem, ") : TEXT(""))
61 Возвращает false
```

<a id="sym-663686"></a>

## UMassActorPoolableInterface::UMassActorPoolableInterface

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorPoolableInterface.cpp, строка 8 · function

```
UMassActorPoolableInterface::UMassActorPoolableInterface(FObjectInitializer const & InOI)
```

AST · строки 8–11

```
9 Инициализирует — : UInterface(InOI)
10 Пустое тело функции.
```

<a id="sym-663687"></a>

## CSV_DEFINE_CATEGORY

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 20 · prototype

```
CSV_DEFINE_CATEGORY(MassActors,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-663688"></a>

## UMassActorSpawnerSubsystem::RetryActorSpawnRequest

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 41 · function

```
void UMassActorSpawnerSubsystem::RetryActorSpawnRequest(const FMassActorSpawnRequestHandle SpawnRequestHandle)
```

AST · строки 41–56

```
43 Вызывает check(SpawnRequestHandleManager.IsValidHandle(SpawnRequestHandle))
44 Объявляет — const int32 Index = SpawnRequestHandle.GetIndex();
45 Вызывает check(SpawnRequests.IsValidIndex(Index))
46 Объявляет — FMassActorSpawnRequest& SpawnRequest = SpawnRequests[SpawnRequestHandle.GetIndex()].GetMutable<FMassActorSpawnRequest>();
47 Если (ensureMsgf(SpawnRequest.SpawnStatus == ESpawnRequestStatus::Failed, TEXT("Can only retry failed spawn requests")))
49   Объявляет — UWorld* World = GetWorld();
50   Вызывает check(World)
52   Записывает в SpawnRequest.SpawnStatus значение ESpawnRequestStatus::RetryPending
53   Записывает в SpawnRequest.SerialNumber значение RequestSerialNumberCounter.fetch_add(1)
54   Записывает в SpawnRequest.RequestedTime значение World->GetTimeSeconds()
```

<a id="sym-663689"></a>

## UMassActorSpawnerSubsystem::RemoveActorSpawnRequest

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 58 · function

```
bool UMassActorSpawnerSubsystem::RemoveActorSpawnRequest(FMassActorSpawnRequestHandle & SpawnRequestHandle)
```

AST · строки 58–71

```
60 Если (!ensureMsgf(SpawnRequestHandleManager.RemoveHandle(SpawnRequestHandle), TEXT("Invalid spawn request handle")))
62   Возвращает false
65 Вызывает check(SpawnRequests.IsValidIndex(SpawnRequestHandle.GetIndex()))
66 Объявляет — FMassActorSpawnRequest& SpawnRequest = SpawnRequests[SpawnRequestHandle.GetIndex()].GetMutable<FMassActorSpawnRequest>();
67 Вызывает check(SpawnRequest.SpawnStatus != ESpawnRequestStatus::Processing)
68 Вызывает SpawnRequestHandle.Invalidate()
69 Вызывает SpawnRequest.Reset()
70 Возвращает true
```

<a id="sym-663690"></a>

## UMassActorSpawnerSubsystem::ConditionalDestroyActor

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 73 · function

```
void UMassActorSpawnerSubsystem::ConditionalDestroyActor(UWorld & World,AActor & ActorToDestroy)
```

AST · строки 73–88

```
75 Объявляет — UWorld* ActorsWorld = ActorToDestroy.GetWorld();
79 Если (ActorsWorld == &World)
81   Вызывает World.DestroyActor(&ActorToDestroy)
83 Иначе
85   Вызывает ensureMsgf(ActorToDestroy.HasActorBegunPlay() == false, TEXT("Failed to destroy %s due to world mismatch, while the actor is still being valid (as indicated by HasActorBegunPlay() == true)") , *ActorToDestroy.GetName())
```

<a id="sym-663691"></a>

## UMassActorSpawnerSubsystem::DestroyActor

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 90 · function

```
void UMassActorSpawnerSubsystem::DestroyActor(AActor * Actor,bool bImmediate)
```

AST · строки 90–117

```
92 Вызывает check(Actor)
95 Если (UMassAgentComponent* AgentComp = Actor->FindComponentByClass<UMassAgentComponent>())
98   Вызывает AgentComp->UnregisterWithAgentSubsystem()
101 Если (bImmediate)
103   Если (!ReleaseActorToPool(Actor))
106     Объявляет — UWorld* World = GetWorld();
107     Вызывает check(World)
108     Вызывает ConditionalDestroyActor(*World, *Actor)
110     Операция — --NumActorSpawned
113 Иначе
115   Вызывает ActorsToDestroy.Add(Actor)
```

<a id="sym-663692"></a>

## UMassActorSpawnerSubsystem::ReleaseActorToPool

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 119 · function

```
bool UMassActorSpawnerSubsystem::ReleaseActorToPool(AActor * Actor)
```

AST · строки 119–147

```
121 Если (!IsActorPoolingEnabled())
123   Возвращает false
126 Объявляет — const bool bIsPoolableActor = Actor->Implements<UMassActorPoolableInterface>();
127 Если (bIsPoolableActor && IMassActorPoolableInterface::Execute_CanBePooled(Actor))
129   Объявляет — UMassAgentComponent* AgentComp = Actor->FindComponentByClass<UMassAgentComponent>();
130   Если (!AgentComp || AgentComp->IsReadyForPooling())
132     Вызывает IMassActorPoolableInterface::Execute_PrepareForPooling(Actor)
133     Вызывает Actor->SetActorHiddenInGame(true)
134     Если (AgentComp)
136       Вызывает AgentComp->UnregisterWithAgentSubsystem()
139     Объявляет — auto& Pool = PooledActors.FindOrAdd(Actor->GetClass());
140     Вызывает checkf(Pool.Find(Actor) == INDEX_NONE, TEXT("Actor%s is already in the pool"), *AActor::GetDebugName(Actor))
141     Вызывает Pool.Add(Actor)
142     Операция — ++NumActorPooled
143     Возвращает true
146 Возвращает false
```

<a id="sym-663693"></a>

## UMassActorSpawnerSubsystem::RequestActorSpawnInternal

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 149 · function

```
FMassActorSpawnRequestHandle UMassActorSpawnerSubsystem::RequestActorSpawnInternal(const FConstStructView SpawnRequestView)
```

AST · строки 149–176

```
152 Объявляет — const FMassActorSpawnRequestHandle SpawnRequestHandle = SpawnRequestHandleManager.GetNextHandle();
153 Объявляет — const int32 Index = SpawnRequestHandle.GetIndex();
156 Если (!SpawnRequests.IsValidIndex(Index))
158   Вызывает checkf(SpawnRequests.Num() == Index, TEXT("This case should only be when we need to grow the array of one element."))
159   Вызывает SpawnRequests.Emplace(SpawnRequestView)
161 Иначе
163   Записывает в SpawnRequests[Index] значение SpawnRequestView
166 Объявляет — UWorld* World = GetWorld();
167 Вызывает check(World)
170 Объявляет — FMassActorSpawnRequest& SpawnRequest = GetMutableSpawnRequest<FMassActorSpawnRequest>(SpawnRequestHandle);
171 Записывает в SpawnRequest.SpawnStatus значение ESpawnRequestStatus::Pending
172 Записывает в SpawnRequest.SerialNumber значение RequestSerialNumberCounter.fetch_add(1)
173 Записывает в SpawnRequest.RequestedTime значение World->GetTimeSeconds()
175 Возвращает SpawnRequestHandle
```

<a id="sym-663694"></a>

## UMassActorSpawnerSubsystem::GetNextRequestToSpawn

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 180 · function

```
FMassActorSpawnRequestHandle UMassActorSpawnerSubsystem::GetNextRequestToSpawn(int32 & InOutHandleIndex) const
```

AST · строки 180–233

```
182 Объявляет — const TArray<FMassActorSpawnRequestHandle>& AllHandles = SpawnRequestHandleManager.GetHandles();
183 Если (AllHandles.Num() == 0)
185   Записывает в InOutHandleIndex значение INDEX_NONE
186   Возвращает FMassActorSpawnRequestHandle()
189 Объявляет — FMassActorSpawnRequestHandle BestSpawnRequestHandle;
190 Объявляет — float BestPriority = MAX_FLT;
191 Объявляет — bool bBestIsPending = false;
192 Объявляет — uint32 BestSerialNumber = MAX_uint32;
193 Объявляет — int32 BestIndex = INDEX_NONE;
195 Объявляет — int32 HandleIndex = InOutHandleIndex != INDEX_NONE ? ((InOutHandleIndex + 1) % AllHandles.Num()) : 0;
196 Объявляет — const int32 IterationsLimit = (InOutHandleIndex == INDEX_NONE) ? AllHandles.Num() : (AllHandles.Num() - 1);
198 Цикл — for (int32 IterationIndex = 0; IterationIndex < IterationsLimit; ++IterationIndex, HandleIndex = (HandleIndex + 1) % AllHandles.Num())
200   Объявляет — const FMassActorSpawnRequestHandle SpawnRequestHandle = AllHandles[HandleIndex];
201   Если (!SpawnRequestHandle.IsValid())
203     Переходит к следующей итерации — continue;
205   Объявляет — const FMassActorSpawnRequest& SpawnRequest = GetSpawnRequest<FMassActorSpawnRequest>(SpawnRequestHandle);
206   Если (SpawnRequest.SpawnStatus == ESpawnRequestStatus::Pending)
208     Если (!bBestIsPending || SpawnRequest.Priority < BestPriority || (SpawnRequest.Priority == BestPriority && SpawnRequest.SerialNumber < BestSerialNumber))
212       Записывает в BestSpawnRequestHandle значение SpawnRequestHandle
213       Записывает в BestSerialNumber значение SpawnRequest.SerialNumber
214       Записывает в BestPriority значение SpawnRequest.Priority
215       Записывает в bBestIsPending значение true
216       Записывает в BestIndex значение HandleIndex
219   Иначе
219     Если (!bBestIsPending && SpawnRequest.SpawnStatus == ESpawnRequestStatus::RetryPending)
222       Если (SpawnRequest.SerialNumber < BestSerialNumber)
224         Записывает в BestSpawnRequestHandle значение SpawnRequestHandle
225         Записывает в BestSerialNumber значение SpawnRequest.SerialNumber
226         Записывает в BestIndex значение HandleIndex
231 Записывает в InOutHandleIndex значение BestIndex
232 Возвращает BestSpawnRequestHandle
```

<a id="sym-663695"></a>

## UMassActorSpawnerSubsystem::SpawnOrRetrieveFromPool

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 235 · function

```
ESpawnRequestStatus UMassActorSpawnerSubsystem::SpawnOrRetrieveFromPool(const FSpawnArgs & Args)
```

AST · строки 235–292

```
237 Если (IsActorPoolingEnabled())
239   Объявляет — auto* Pool = PooledActors.Find(Args.Request.Template);
241   Если (Pool && Pool->Num() > 0)
243     Объявляет — AActor* PooledActor = nullptr;
244     Тело цикла — do
246       Записывает в PooledActor значение Pool->Pop(EAllowShrinking::No)
247       Операция — --NumActorPooled
244     Условие продолжения — (IsValid(PooledActor) == false && Pool->Num() > 0)
250     Если (IsValid(PooledActor))
252       Вызывает PooledActor->SetActorHiddenInGame(false)
253       Вызывает PooledActor->SetActorTransform(Args.Request.Transform, false, nullptr, ETeleportType::ResetPhysics)
255       Вызывает IMassActorPoolableInterface::Execute_PrepareForGame(PooledActor)
257       Если (UMassAgentComponent* AgentComp = PooledActor->FindComponentByClass<UMassAgentComponent>())
261         Вызывает AgentComp->RegisterWithAgentSubsystem()
264       Записывает в Args.Request.SpawnedActor значение PooledActor
265       Возвращает ESpawnRequestStatus::Succeeded
270 Объявляет — FActorSpawnParameters ActorSpawnParameters;
271 Объявляет — ESpawnRequestStatus SpawnStatus = SpawnActor(Args, ActorSpawnParameters);
273 Если (SpawnStatus == ESpawnRequestStatus::Succeeded)
275   Если (IsValidChecked(Args.Request.SpawnedActor))
277     Операция — ++NumActorSpawned
280 Иначе
282   Вызывает UE_VLOG_CAPSULE(this, LogMassActor, Error, Args.Request.Transform.GetLocation(), Args.Request.Template.GetDefaultObject()->GetSimpleCollisionHalfHeight(), Args.Request.Template.GetDefaultObject()->GetSimpleCollisionRadius(), Args.Request.Transform.GetRotation(), FColor::Red, TEXT("Unable to spawn actor for Mass entity [%s]"), *Args.Request.MassAgent.DebugGetDescription())
291 Возвращает SpawnStatus
```

<a id="sym-663696"></a>

## UMassActorSpawnerSubsystem::FindActorByName

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 294 · function

```
TObjectPtr<AActor> UMassActorSpawnerSubsystem::FindActorByName(const FName ActorName,ULevel * OverrideLevel) const
```

AST · строки 294–312

```
296 Объявляет — TObjectPtr<AActor> FoundActor;
297 Вызывает check(GetWorld())
298 Записывает в OverrideLevel значение OverrideLevel ? OverrideLevel : GetWorld()->GetCurrentLevel()
300 Если (UObject* FoundObject = StaticFindObjectFast(nullptr, OverrideLevel, ActorName))
302   Записывает в FoundActor значение Cast<AActor>(FoundObject)
303   Если (FoundObject)
305     Если (IsValid(FoundActor) == false)
307       Вызывает FoundActor->ClearGarbage()
311 Возвращает FoundActor
```

<a id="sym-663697"></a>

## UMassActorSpawnerSubsystem::SpawnActor

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 314 · function

```
ESpawnRequestStatus UMassActorSpawnerSubsystem::SpawnActor(const FSpawnArgs & Args,FActorSpawnParameters & InOutSpawnParameters) const
```

AST · строки 314–355

```
316 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMassActorSpawnerSubsystem::SpawnActor)
318 Если (UE::Mass::Actors::bUseGUIDToNameActors && Args.Request.Guid.IsValid())
321   Записывает в InOutSpawnParameters.Name значение FName(FString::Printf(TEXT("%s_%ud_%ud_%ud"), *Args.Request.Template->GetName(), Args.Request.Guid.A, Args.Request.Guid.B, Args.Request.Guid.C), Args.Request.Guid.D + 1)
324   Записывает в Args.Request.SpawnedActor значение FindActorByName(InOutSpawnParameters.Name, InOutSpawnParameters.OverrideLevel ? InOutSpawnParameters.OverrideLevel : Args.World->GetCurrentLevel())
325   Если (Args.Request.SpawnedActor)
327     Вызывает Args.Request.SpawnedActor->SetActorEnableCollision(true)
328     Вызывает Args.Request.SpawnedActor->SetActorHiddenInGame(false)
329     Возвращает ESpawnRequestStatus::Succeeded
333 Записывает в InOutSpawnParameters.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
334 Записывает в Args.Request.SpawnedActor значение Args.World->SpawnActor<AActor>(Args.Request.Template, Args.Request.Transform, InOutSpawnParameters)
335 Если (IsValid(Args.Request.SpawnedActor))
337   Ветка препроцессора — #if WITH_EDITOR
338     Объявляет — const FMassCreatedBySpawner* CreatedBy = Args.EntityManager.GetFragmentDataPtr<FMassCreatedBySpawner>(Args.Request.MassAgent);
339     Если (CreatedBy && CreatedBy->Spawner)
341       Объявляет — const FString& FolderName = CreatedBy->Spawner->GetActorLabel();
342       Вызывает Args.Request.SpawnedActor->SetFolderPath(FName(FolderName))
345   Возвращает ESpawnRequestStatus::Succeeded
347 Иначе
352   Записывает в Args.Request.SpawnedActor значение nullptr
353   Возвращает ESpawnRequestStatus::Failed
```

<a id="sym-663698"></a>

## UMassActorSpawnerSubsystem::ProcessPendingSpawningRequest

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 357 · function

```
void UMassActorSpawnerSubsystem::ProcessPendingSpawningRequest(const double MaxTimeSlicePerTick)
```

AST · строки 357–402

```
359 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMassActorSpawnerSubsystem::ProcessPendingSpawningRequest)
361 Вызывает SpawnRequestHandleManager.ShrinkHandles()
363 Объявляет — const double TimeSliceEnd = FPlatformTime::Seconds() + MaxTimeSlicePerTick;
365 Объявляет — const int32 IterationsLimit = SpawnRequestHandleManager.CalcNumUsedHandles();
366 Объявляет — int32 IterationsCount = 0;
368 Объявляет — TNotNull<UWorld*> World = GetWorld();
369 Объявляет — FMassEntityManager& EntityManager = World->GetSubsystem<UMassEntitySubsystem>()->GetMutableEntityManager();
371 Цикл с условием — while (FPlatformTime::Seconds() < TimeSliceEnd && IterationsCount++ < IterationsLimit)
373   Объявляет — const FMassActorSpawnRequestHandle SpawnRequestHandle = GetNextRequestToSpawn(StartingHandleIndex);
376   Если (!SpawnRequestHandle.IsValid() || !SpawnRequestHandleManager.IsValidHandle(SpawnRequestHandle))
379     Завершает вызов без значения
382   Объявляет — FStructView SpawnRequestView = SpawnRequests[SpawnRequestHandle.GetIndex()];
384   Объявляет — FSpawnArgs Args = { .World = World, .EntityManager = EntityManager, .RequestHandle = SpawnRequestHandle, .RequestView = SpawnRequestView, .Request = SpawnRequestView.Get<FMassActorSpawnRequest>(), };
393   Если (!ensureMsgf(Args.Request.SpawnStatus == ESpawnRequestStatus::Pending || Args.Request.SpawnStatus == ESpawnRequestStatus::RetryPending, TEXT("GetNextRequestToSpawn returned a request that was already processed, need to return only request with pending status.")))
396     Завершает вызов без значения
399   Объявляет — ESpawnRequestStatus Result = ProcessSpawnRequestImpl(Args);
400   Вызывает ensureMsgf(Result != ESpawnRequestStatus::None, TEXT("Getting ESpawnRequestStatus::None as a result in this context is unexpected. Needs to be investigated."))
```

<a id="sym-663699"></a>

## UMassActorSpawnerSubsystem::ProcessSpawnRequest

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 404 · function

```
ESpawnRequestStatus UMassActorSpawnerSubsystem::ProcessSpawnRequest(const FMassActorSpawnRequestHandle SpawnRequestHandle)
```

AST · строки 404–416

```
406 Если (!SpawnRequestHandle.IsValid() || !SpawnRequestHandleManager.IsValidHandle(SpawnRequestHandle))
409   Возвращает ESpawnRequestStatus::None
412 Объявляет — FStructView SpawnRequestView = SpawnRequests[SpawnRequestHandle.GetIndex()];
413 Объявляет — FMassActorSpawnRequest& SpawnRequest = SpawnRequestView.Get<FMassActorSpawnRequest>();
415 Возвращает ProcessSpawnRequest(SpawnRequestHandle, SpawnRequestView, SpawnRequest)
```

<a id="sym-663700"></a>

## UMassActorSpawnerSubsystem::ProcessSpawnRequest

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 418 · function

```
ESpawnRequestStatus UMassActorSpawnerSubsystem::ProcessSpawnRequest(const FMassActorSpawnRequestHandle SpawnRequestHandle,FStructView SpawnRequestView,FMassActorSpawnRequest & SpawnRequest)
```

AST · строки 418–430

```
420 Объявляет — UWorld* World = GetWorld();
421 Объявляет — FSpawnArgs Args = { .World = World, .EntityManager = World->GetSubsystem<UMassEntitySubsystem>()->GetMutableEntityManager(), .RequestHandle = SpawnRequestHandle, .RequestView = SpawnRequestView, .Request = SpawnRequest, };
429 Возвращает ProcessSpawnRequestImpl(Args)
```

<a id="sym-663701"></a>

## UMassActorSpawnerSubsystem::ProcessSpawnRequestImpl

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 432 · function

```
ESpawnRequestStatus UMassActorSpawnerSubsystem::ProcessSpawnRequestImpl(const FSpawnArgs & Args)
```

AST · строки 432–498

```
434 Если (!ensureMsgf(Args.Request.IsFinished() == false, TEXT("Finished spawn requests are not expected to be processed again. Bailing out.")))
437   Возвращает ESpawnRequestStatus::None
441 Записывает в Args.Request.SpawnStatus значение ESpawnRequestStatus::Processing
444 Если (Args.Request.ActorPreSpawnDelegate.IsBound())
446   Вызывает Args.Request.ActorPreSpawnDelegate.Execute(Args.RequestHandle, Args.RequestView)
449 Записывает в Args.Request.SpawnStatus значение SpawnOrRetrieveFromPool(Args)
451 Если (Args.Request.IsFinished())
453   Если (Args.Request.SpawnStatus == ESpawnRequestStatus::Succeeded && IsValid(Args.Request.SpawnedActor))
455     Если (UMassAgentComponent* AgentComp = Args.Request.SpawnedActor->FindComponentByClass<UMassAgentComponent>())
457       Если (AgentComp->IsEntityPendingCreation() == false && AgentComp->IsPuppet() == false && AgentComp->IsPuppetReplicationPending() == false && AgentComp->IsNetSimulating() == false)
466         Вызывает UE_VLOG_UELOG(this, LogMassActor, Warning , TEXT("%hs: %s's agent component expected to be in EntityPendingCreation state but has entity handle %s. Re-registering the component.") , __FUNCTION__, *GetNameSafe(Args.Request.SpawnedActor), *AgentComp->GetEntityHandle().DebugGetDescription())
470         Вызывает AgentComp->UnregisterWithAgentSubsystem()
471         Вызывает AgentComp->RegisterWithAgentSubsystem()
473       Вызывает AgentComp->SetPuppetHandle(Args.Request.MassAgent)
477   Объявляет — EMassActorSpawnRequestAction PostAction = EMassActorSpawnRequestAction::Remove;
480   Если (Args.Request.ActorPostSpawnDelegate.IsBound())
482     Записывает в PostAction значение Args.Request.ActorPostSpawnDelegate.Execute(Args.RequestHandle, Args.RequestView)
485   Если (PostAction == EMassActorSpawnRequestAction::Remove)
488     Вызывает ensureMsgf(SpawnRequestHandleManager.RemoveHandle(Args.RequestHandle), TEXT("When providing a delegate, the spawn request gets automatically removed, no need to remove it on your side"))
491 Иначе
494   Записывает в Args.Request.SpawnStatus значение ESpawnRequestStatus::RetryPending
497 Возвращает Args.Request.SpawnStatus
```

<a id="sym-663702"></a>

## UMassActorSpawnerSubsystem::ProcessPendingDestruction

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 500 · function

```
void UMassActorSpawnerSubsystem::ProcessPendingDestruction(const double MaxTimeSlicePerTick)
```

AST · строки 500–544

```
502 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMassActorSpawnerSubsystem::ProcessPendingDestruction)
504 Объявляет — UWorld* World = GetWorld();
505 Вызывает check(World)
507 Объявляет — const ENetMode CurrentWorldNetMode = World->GetNetMode();
508 Объявляет — const bool bHasToDestroyAllActorsOnServerSide = CurrentWorldNetMode != NM_Client && CurrentWorldNetMode != NM_Standalone;
509 Объявляет — const double TimeSliceEnd = FPlatformTime::Seconds() + MaxTimeSlicePerTick;
513 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DestroyActors)
514 Цикл с условием — while ((DeactivatedActorsToDestroy.Num() || ActorsToDestroy.Num()) && (bHasToDestroyAllActorsOnServerSide || FPlatformTime::Seconds() <= TimeSliceEnd))
517   Объявляет — AActor* ActorToDestroy = DeactivatedActorsToDestroy.Num() ? DeactivatedActorsToDestroy.Pop(EAllowShrinking::No) : ActorsToDestroy.Pop(EAllowShrinking::No);
518   Если (ActorToDestroy && !ReleaseActorToPool(ActorToDestroy))
521     Вызывает ConditionalDestroyActor(*World, *ActorToDestroy)
522     Операция — --NumActorSpawned
527 Если (ActorsToDestroy.Num())
530   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DeactivateActors)
531   Перебор — for (AActor* ActorToDestroy : ActorsToDestroy)
533     Если (!ReleaseActorToPool(ActorToDestroy))
536       Вызывает ActorToDestroy->SetActorEnableCollision(false)
537       Вызывает ActorToDestroy->SetActorHiddenInGame(true)
538       Вызывает ActorToDestroy->SetActorTickEnabled(false)
539       Вызывает DeactivatedActorsToDestroy.Add(ActorToDestroy)
542   Вызывает ActorsToDestroy.Reset()
```

<a id="sym-663703"></a>

## UMassActorSpawnerSubsystem::Initialize

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 546 · function

```
void UMassActorSpawnerSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 546–555

```
548 Объявляет — UMassSimulationSubsystem* SimSystem = Collection.InitializeDependency<UMassSimulationSubsystem>();
549 Вызывает check(SimSystem)
551 Вызывает Super::Initialize(Collection)
553 Вызывает SimSystem->GetOnProcessingPhaseStarted(EMassProcessingPhase::PrePhysics).AddUObject(this, &UMassActorSpawnerSubsystem::OnPrePhysicsPhaseStarted)
554 Вызывает SimSystem->GetOnProcessingPhaseFinished(EMassProcessingPhase::PrePhysics).AddUObject(this, &UMassActorSpawnerSubsystem::OnPrePhysicsPhaseFinished)
```

<a id="sym-663704"></a>

## UMassActorSpawnerSubsystem::Deinitialize

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 557 · function

```
void UMassActorSpawnerSubsystem::Deinitialize()
```

AST · строки 557–569

```
559 Вызывает Super::Deinitialize()
561 Если (const UWorld* World = GetWorld())
563   Если (UMassSimulationSubsystem* SimSystem = UWorld::GetSubsystem<UMassSimulationSubsystem>(World))
565     Вызывает SimSystem->GetOnProcessingPhaseStarted(EMassProcessingPhase::PrePhysics).RemoveAll(this)
566     Вызывает SimSystem->GetOnProcessingPhaseFinished(EMassProcessingPhase::PrePhysics).RemoveAll(this)
```

<a id="sym-663705"></a>

## UMassActorSpawnerSubsystem::OnPrePhysicsPhaseStarted

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 571 · function

```
void UMassActorSpawnerSubsystem::OnPrePhysicsPhaseStarted(const float DeltaSeconds)
```

AST · строки 571–583

```
577 Объявляет — const UMassSimulationSettings* SimSettings = GetDefault<UMassSimulationSettings>();
578 Вызывает check(SimSettings)
579 Вызывает ProcessPendingSpawningRequest(SimSettings->DesiredActorSpawningTimeSlicePerTick)
581 Вызывает CSV_CUSTOM_STAT(MassActors, NumSpawned, NumActorSpawned, ECsvCustomStatOp::Accumulate)
582 Вызывает CSV_CUSTOM_STAT(MassActors, NumPooled, NumActorPooled, ECsvCustomStatOp::Accumulate)
```

<a id="sym-663706"></a>

## UMassActorSpawnerSubsystem::OnPrePhysicsPhaseFinished

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 585 · function

```
void UMassActorSpawnerSubsystem::OnPrePhysicsPhaseFinished(const float DeltaSeconds)
```

AST · строки 585–595

```
592 Объявляет — const UMassSimulationSettings* SimSettings = GetDefault<UMassSimulationSettings>();
593 Вызывает check(SimSettings)
594 Вызывает ProcessPendingDestruction(SimSettings->DesiredActorDestructionTimeSlicePerTick)
```

<a id="sym-663707"></a>

## UMassActorSpawnerSubsystem::AddReferencedObjects

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 597 · function

```
void UMassActorSpawnerSubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 597–609

```
599 Объявляет — UMassActorSpawnerSubsystem* MASS = Cast<UMassActorSpawnerSubsystem>(InThis);
600 Если (MASS)
602   Цикл — for (auto It = MASS->PooledActors.CreateIterator(); It; ++It)
604     Вызывает Collector.AddReferencedObjects<AActor>(It.Value())
608 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-663708"></a>

## UMassActorSpawnerSubsystem::EnableActorPooling

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 611 · function

```
void UMassActorSpawnerSubsystem::EnableActorPooling()
```

Выполняет присваивание bActorPoolingEnabled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 611–614

```
613 Записывает в bActorPoolingEnabled значение true
```

<a id="sym-663709"></a>

## UMassActorSpawnerSubsystem::DisableActorPooling

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 616 · function

```
void UMassActorSpawnerSubsystem::DisableActorPooling()
```

AST · строки 616–622

```
618 Записывает в bActorPoolingEnabled значение false
620 Вызывает ReleaseAllResources()
```

<a id="sym-663710"></a>

## UMassActorSpawnerSubsystem::IsActorPoolingEnabled

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 624 · function

```
bool UMassActorSpawnerSubsystem::IsActorPoolingEnabled()
```

AST · строки 624–627

```
626 Возвращает UE::Mass::Actors::bUseActorPooling && bActorPoolingEnabled
```

<a id="sym-663711"></a>

## UMassActorSpawnerSubsystem::ReleaseAllResources

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSpawnerSubsystem.cpp, строка 629 · function

```
void UMassActorSpawnerSubsystem::ReleaseAllResources()
```

AST · строки 629–651

```
631 Если (UWorld* World = GetWorld())
633   Цикл — for (auto It = PooledActors.CreateIterator(); It; ++It)
635     Объявляет — auto& ActorArray = It.Value();
636     Цикл — for (int i = 0; i < ActorArray.Num(); i++)
638       Если (ActorArray[i])
640         Вызывает ConditionalDestroyActor(*World, *ActorArray[i])
643     Обновляет NumActorSpawned операцией -= с ActorArray.Num()
646 Вызывает PooledActors.Empty()
648 Записывает в NumActorPooled значение 0
649 Вызывает CSV_CUSTOM_STAT(MassActors, NumSpawned, NumActorSpawned, ECsvCustomStatOp::Accumulate)
650 Вызывает CSV_CUSTOM_STAT(MassActors, NumPooled, NumActorPooled, ECsvCustomStatOp::Accumulate)
```

<a id="sym-663712"></a>

## FMassActorFragment::SetAndUpdateHandleMap

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSubsystem.cpp, строка 18 · function

```
void FMassActorFragment::SetAndUpdateHandleMap(const FMassEntityHandle MassAgent,AActor * InActor,const bool bInIsOwnedByMass)
```

AST · строки 18–31

```
20 Вызывает SetNoHandleMapUpdate(MassAgent, InActor, bInIsOwnedByMass)
22 Если (InActor)
24   Объявляет — UWorld* World = InActor->GetWorld();
25   Вызывает check(World)
26   Если (UMassActorSubsystem* MassActorSubsystem = UWorld::GetSubsystem<UMassActorSubsystem>(World))
28     Вызывает MassActorSubsystem->SetHandleForActor(InActor, MassAgent)
```

<a id="sym-663713"></a>

## FMassActorFragment::ResetAndUpdateHandleMap

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSubsystem.cpp, строка 33 · function

```
void FMassActorFragment::ResetAndUpdateHandleMap(UMassActorSubsystem * CachedActorSubsystem)
```

AST · строки 33–52

```
35 Если (AActor* ActorPtr = Cast<AActor>(Actor.Get()))
37   Если (CachedActorSubsystem == nullptr)
39     Объявляет — UWorld* World = Actor->GetWorld();
40     Вызывает UE_CLOGF(World == nullptr, LogMassActor, Warning, "%s: got Null while fetching World for actor %ls. Can cause issues down the line. Pass in the optional CachedActorSubsystem parameter to address" , __FUNCTION__, *GetNameSafe(ActorPtr))
42     Записывает в CachedActorSubsystem значение UWorld::GetSubsystem<UMassActorSubsystem>(World)
45   Если (CachedActorSubsystem)
47     Вызывает CachedActorSubsystem->RemoveHandleForActor(ActorPtr)
51 Вызывает ResetNoHandleMapUpdate()
```

<a id="sym-663714"></a>

## FMassActorFragment::SetNoHandleMapUpdate

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSubsystem.cpp, строка 54 · function

```
void FMassActorFragment::SetNoHandleMapUpdate(const FMassEntityHandle MassAgent,AActor * InActor,const bool bInIsOwnedByMass)
```

AST · строки 54–61

```
56 Вызывает check(InActor)
57 Вызывает check(!Actor.IsValid())
58 Вызывает check(MassAgent.IsValid())
59 Записывает в Actor значение InActor
60 Записывает в bIsOwnedByMass значение bInIsOwnedByMass
```

<a id="sym-663715"></a>

## FMassActorFragment::ResetNoHandleMapUpdate

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSubsystem.cpp, строка 63 · function

```
void FMassActorFragment::ResetNoHandleMapUpdate()
```

AST · строки 63–67

```
65 Вызывает Actor.Reset()
66 Записывает в bIsOwnedByMass значение false
```

<a id="sym-663716"></a>

## FMassActorFragment::GetMutable

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSubsystem.cpp, строка 69 · function

```
AActor * FMassActorFragment::GetMutable(EActorAccess Access)
```

AST · строки 69–83

```
71 Выбор ветви — switch (Access)
73   Ветка EActorAccess::OnlyWhenAlive
74     Возвращает Actor.Get()
75   Ветка EActorAccess::IncludePendingKill
76     Возвращает Actor.Get(true)
77   Ветка EActorAccess::IncludeUnreachable
78     Возвращает Actor.GetEvenIfUnreachable()
79   Ветка default
80     Вызывает checkf(false, TEXT("Invalid ActorAccess value: %i."), static_cast<int32>(Access))
81     Возвращает nullptr
```

<a id="sym-663717"></a>

## FMassActorFragment::Get

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSubsystem.cpp, строка 85 · function

```
const AActor * FMassActorFragment::Get(EActorAccess Access) const
```

AST · строки 85–88

```
87 Возвращает const_cast<FMassActorFragment*>(this)->GetMutable(Access)
```

<a id="sym-663718"></a>

## UMassActorSubsystem::Initialize

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSubsystem.cpp, строка 93 · function

```
void UMassActorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 93–105

```
95 Вызывает Super::Initialize(Collection)
97 Вызывает Collection.InitializeDependency<UMassSimulationSubsystem>()
99 Если (UMassEntitySubsystem* EntitySubsystem = UWorld::GetSubsystem<UMassEntitySubsystem>(GetWorld()))
101   Записывает в ActorManager значение MakeShareable(new FMassActorManager(EntitySubsystem->GetMutableEntityManager().AsShared()))
104 Вызывает OverrideSubsystemTraits<UMassActorSubsystem>(Collection)
```

<a id="sym-663719"></a>

## UMassActorSubsystem::Deinitialize

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSubsystem.cpp, строка 107 · function

```
void UMassActorSubsystem::Deinitialize()
```

AST · строки 107–111

```
109 Вызывает ActorManager.Reset()
110 Вызывает Super::Deinitialize()
```

<a id="sym-663720"></a>

## FMassActorManager::FMassActorManager

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSubsystem.cpp, строка 116 · function

```
FMassActorManager::FMassActorManager(const TSharedPtr<FMassEntityManager> & InEntityManager,UObject * InOwner)
```

AST · строки 116–121

```
117 Инициализирует — : EntityManager(InEntityManager) , Owner(InOwner)
119 Пустое тело функции.
```

<a id="sym-663721"></a>

## FMassActorManager::GetEntityHandleFromActor

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSubsystem.cpp, строка 123 · function

```
FMassEntityHandle FMassActorManager::GetEntityHandleFromActor(const TObjectKey<const AActor> Actor)
```

AST с фрагментами · строки 123–142

```
125 Вызывает checkSlow(EntityManager)
127 Вызывает UE_MT_SCOPED_READ_ACCESS(ActorHandleMapDetector)
128 Объявляет — FMassEntityHandle* Entity = ActorHandleMap.Find(Actor);
129 Если (Entity == nullptr || EntityManager->IsEntityValid(*Entity) == false)
131   Возвращает FMassEntityManager::InvalidEntity
134 Фрагмент с неоднозначным синтаксисом — checkCode ( const TObjectKey<const AActor> ActorKey(GetActorFromHandle(*Entity, FMassActorFragment::EActorAccess::IncludeUnreachable))
136 Операция — ;
137 Вызывает checkf(ActorKey == Actor || ActorKey == TObjectKey<const AActor>() , TEXT("Actor associated to the Entity handle should either match or not be set (FMassActorFragment/UMassAgentComponent not used)"))
139 Фрагмент с неоднозначным синтаксисом — )
139 Операция — ;
141 Возвращает *Entity
```

<a id="sym-663722"></a>

## FMassActorManager::GetActorFromHandle

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSubsystem.cpp, строка 144 · function

```
AActor * FMassActorManager::GetActorFromHandle(const FMassEntityHandle Handle,FMassActorFragment::EActorAccess Access) const
```

AST · строки 144–149

```
146 Вызывает check(EntityManager)
147 Объявляет — FMassActorFragment* Data = EntityManager->GetFragmentDataPtr<FMassActorFragment>(Handle);
148 Возвращает Data != nullptr ? Data->GetMutable(Access) : nullptr
```

<a id="sym-663723"></a>

## FMassActorManager::SetHandleForActor

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSubsystem.cpp, строка 151 · function

```
void FMassActorManager::SetHandleForActor(const TObjectKey<const AActor> Actor,const FMassEntityHandle Handle)
```

AST · строки 151–155

```
153 Вызывает UE_MT_SCOPED_WRITE_ACCESS(ActorHandleMapDetector)
154 Вызывает ActorHandleMap.Add(Actor, Handle)
```

<a id="sym-663724"></a>

## FMassActorManager::RemoveHandleForActor

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSubsystem.cpp, строка 157 · function

```
void FMassActorManager::RemoveHandleForActor(const TObjectKey<const AActor> Actor)
```

AST · строки 157–161

```
159 Вызывает UE_MT_SCOPED_WRITE_ACCESS(ActorHandleMapDetector)
160 Вызывает ActorHandleMap.Remove(Actor)
```

<a id="sym-663725"></a>

## FMassActorManager::DisconnectActor

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorSubsystem.cpp, строка 163 · function

```
void FMassActorManager::DisconnectActor(const TObjectKey<const AActor> Actor,const FMassEntityHandle Handle)
```

AST · строки 163–199

```
165 Если (Handle.IsValid() == false)
167   Завершает вызов без значения
170 Объявляет — FMassEntityHandle FoundEntity;
172 Вызывает UE_MT_SCOPED_WRITE_ACCESS(ActorHandleMapDetector)
175 Если (ActorHandleMap.RemoveAndCopyValue(Actor, FoundEntity) == false)
178   Завершает вызов без значения
182 Если (FoundEntity == Handle)
184   Вызывает check(EntityManager)
185   Если (FMassActorFragment* Data = EntityManager->GetFragmentDataPtr<FMassActorFragment>(Handle))
187     Вызывает Data->ResetAndUpdateHandleMap()
189     Вызывает EntityManager->RemoveFragmentFromEntity(Handle, FMassActorFragment::StaticStruct())
192 Иначе
195   Вызывает UE_VLOG_UELOG(Owner.Get(), LogMass, Warning, TEXT("%s: Trying to disconnect actor %s while the Handle given doesn't match the system\'s records") , ANSI_TO_TCHAR(__FUNCTION__), *AActor::GetDebugName(Actor.ResolveObjectPtr()))
197   Вызывает SetHandleForActor(Actor, Handle)
```

<a id="sym-663726"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorTypes.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogMassActor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-663727"></a>

## FMassActorsModule::StartupModule

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorsModule.cpp, строка 10 · prototype

```
void FMassActorsModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-663728"></a>

## FMassActorsModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorsModule.cpp, строка 11 · prototype

```
void FMassActorsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0664.md#sym-663730)

<a id="sym-663729"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorsModule.cpp, строка 14 · function

```
IMPLEMENT_MODULE(FMassActorsModule,MassActors)
```

Границы Ctags · строки 14–21

```
19 Пустое тело функции.
```

<a id="sym-663730"></a>

## FMassActorsModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassActorsModule.cpp, строка 24 · function

```
void FMassActorsModule::ShutdownModule()
```

AST · строки 24–28

```
25 Пустое тело функции.
```

<a id="sym-663731"></a>

## UMassAgentComponent::UMassAgentComponent

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 40 · function

```
UMassAgentComponent::UMassAgentComponent()
```

AST · строки 40–49

```
41 Инициализирует — : EntityConfig(*this)
43 Ветка препроцессора — #if WITH_EDITORONLY_DATA
44   Записывает в bAutoRegisterInEditorMode значение true
46 Записывает в bAutoRegister значение true
47 Записывает в State значение EAgentComponentState::None
48 Вызывает SetIsReplicatedByDefault(true)
```

<a id="sym-663732"></a>

## UMassAgentComponent::PostInitProperties

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 52 · function

```
void UMassAgentComponent::PostInitProperties()
```

AST · строки 52–65

```
54 Вызывает Super::PostInitProperties()
56 Если (HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject | RF_NeedLoad) || GetOuter() == nullptr || GetOuter()->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
58   Завершает вызов без значения
61 Если (GetWorld())
63   Записывает в bAutoRegister значение bAutoRegisterInEditorMode || GetWorld()->IsGameWorld()
```

<a id="sym-663733"></a>

## UMassAgentComponent::PostLoad

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 66 · function

```
void UMassAgentComponent::PostLoad()
```

AST · строки 66–78

```
68 Вызывает Super::PostLoad()
69 Если (HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject) || GetOuter() == nullptr || GetOuter()->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
71   Завершает вызов без значения
74 Если (GetWorld())
76   Записывает в bAutoRegister значение bAutoRegisterInEditorMode || GetWorld()->IsGameWorld()
```

<a id="sym-663734"></a>

## UMassAgentComponent::PostDuplicate

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 80 · function

```
void UMassAgentComponent::PostDuplicate(const bool bDuplicateForPIE)
```

AST · строки 80–84

```
82 Вызывает Super::PostDuplicate(bDuplicateForPIE)
83 Вызывает EntityConfig.PostDuplicate(bDuplicateForPIE)
```

<a id="sym-663735"></a>

## UMassAgentComponent::PostEditChangeProperty

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 86 · function

```
void UMassAgentComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 86–96

```
88 Объявляет — static const FName NAME_EntityConfig = GET_MEMBER_NAME_CHECKED(UMassAgentComponent, EntityConfig);
90 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
92 Если (PropertyChangedEvent.MemberProperty && PropertyChangedEvent.MemberProperty->GetFName() == NAME_EntityConfig)
94   Вызывает EntityConfig.ForceRegenerateGUID()
```

<a id="sym-663736"></a>

## UMassAgentComponent::OnRegister

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 99 · function

```
void UMassAgentComponent::OnRegister()
```

AST с фрагментами · строки 99–129

```
101 Вызывает Super::OnRegister()
103 Если (IsRunningCommandlet() || IsRunningCookCommandlet() || GIsCookerLoadingPackage)
106   Завершает вызов без значения
109 Если (GetOuter() == nullptr || GetOuter()->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject) || HasAnyFlags(RF_ArchetypeObject))
112   Вызывает ensure(false && "temp, wanna know this happened")
113   Завершает вызов без значения
116 Объявляет — UWorld* World = GetWorld();
117 Если (World == nullptr || World->WorldType == EWorldType::None || World->WorldType == EWorldType::Inactive #if WITH_EDITOR || World->IsPreviewWorld() || (bAutoRegisterInEditorMode == false && World->IsGameWorld() == false) #endif // WITH_EDITOR )
124   Завершает вызов без значения
128 Вызывает RegisterWithAgentSubsystem()
```

<a id="sym-663737"></a>

## UMassAgentComponent::IsReadyForPooling

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 131 · function

```
bool UMassAgentComponent::IsReadyForPooling() const
```

AST · строки 131–140

```
134 Если (IsPuppetPendingInitialization())
136   Возвращает false
139 Возвращает true
```

<a id="sym-663738"></a>

## UMassAgentComponent::RegisterWithAgentSubsystem

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 142 · function

```
void UMassAgentComponent::RegisterWithAgentSubsystem()
```

AST · строки 142–150

```
144 Объявляет — UMassAgentSubsystem* AgentSubsystem = UWorld::GetSubsystem<UMassAgentSubsystem>(GetWorld());
145 Вызывает UE_CVLOG_UELOG(AgentSubsystem == nullptr, GetOwner(), LogMass, Error, TEXT("Unable to find UMassAgentSubsystem instance. Make sure the world is initialized"))
146 Если (ensureMsgf(AgentSubsystem, TEXT("Unable to find UMassAgentSubsystem instance. Make sure the world is initialized")))
148   Записывает в TemplateID значение AgentSubsystem->RegisterAgentComponent(*this)
```

<a id="sym-663739"></a>

## UMassAgentComponent::UnregisterWithAgentSubsystem

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 152 · function

```
void UMassAgentComponent::UnregisterWithAgentSubsystem()
```

AST · строки 152–180

```
154 Объявляет — UWorld* World = GetWorld();
155 Если (World && World->bIsTearingDown)
158   Завершает вызов без значения
160 Если (State != EAgentComponentState::None)
162   Если (UMassAgentSubsystem* AgentSubsystem = UWorld::GetSubsystem<UMassAgentSubsystem>(World))
164     Вызывает UE_VLOG(GetOwner(), LogMass, Verbose, TEXT("%s"), ANSI_TO_TCHAR(__FUNCTION__))
165     Вызывает AgentSubsystem->ShutdownAgentComponent(*this)
166     Вызывает MASSAGENT_CHECK(State == EAgentComponentState::None || State == EAgentComponentState::PuppetPaused || State == EAgentComponentState::PuppetReplicatedOrphan, TEXT("%s is expecting to be in state[None|PuppetPaused|PuppetReplicatedOrphan] state but is in %s"), ANSI_TO_TCHAR(__FUNCTION__), *UEnum::GetValueAsString(State))
172 Вызывает DebugCheckStateConsistency()
173 Если (AgentHandle.IsValid())
175   Вызывает ClearEntityHandleInternal()
178 Записывает в State значение EAgentComponentState::None
179 Записывает в TemplateID значение FMassEntityTemplateID()
```

<a id="sym-663740"></a>

## UMassAgentComponent::OnUnregister

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 182 · function

```
void UMassAgentComponent::OnUnregister()
```

AST · строки 182–188

```
184 Вызывает UE_VLOG(GetOwner(), LogMass, Verbose, TEXT("%s"), ANSI_TO_TCHAR(__FUNCTION__))
185 Вызывает UnregisterWithAgentSubsystem()
187 Вызывает Super::OnUnregister()
```

<a id="sym-663741"></a>

## UMassAgentComponent::SetEntityHandle

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 190 · function

```
void UMassAgentComponent::SetEntityHandle(const FMassEntityHandle NewHandle)
```

AST · строки 190–197

```
192 Вызывает MASSAGENT_CHECK(State == EAgentComponentState::EntityPendingCreation, TEXT("%s is expecting to be in state[EntityPendingCreation] but is in %s"), ANSI_TO_TCHAR(__FUNCTION__), *UEnum::GetValueAsString(State))
195 Вызывает SetEntityHandleInternal(NewHandle)
196 Вызывает SwitchToState(EAgentComponentState::EntityCreated)
```

<a id="sym-663742"></a>

## UMassAgentComponent::SetEntityHandleInternal

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 199 · function

```
void UMassAgentComponent::SetEntityHandleInternal(const FMassEntityHandle NewHandle)
```

AST · строки 199–271

```
201 Вызывает ensureMsgf((AgentHandle.IsValid() && NewHandle.IsValid()) == false, TEXT("Overriding an existing entity ID might result in a dangling entity still affecting the simulation"))
202 Записывает в AgentHandle значение NewHandle
204 Объявляет — UMassEntitySubsystem* EntitySubsystem = UWorld::GetSubsystem<UMassEntitySubsystem>(GetWorld());
205 Ветка препроцессора — #if UE_REPLICATION_COMPILE_SERVER_CODE
207   Если (EntitySubsystem)
209     Если (const FMassNetworkIDFragment* NetIDFragment = EntitySubsystem->GetEntityManager().GetFragmentDataPtr<FMassNetworkIDFragment>(AgentHandle))
211       Если (!IsNetSimulating())
213         Записывает в NetID значение NetIDFragment->NetID
215       Иначе
217         Вызывает check(NetID == NetIDFragment->NetID)
223 Если (const UMassAgentSubsystem* AgentSubsystem = UWorld::GetSubsystem<UMassAgentSubsystem>(GetWorld()))
225   Вызывает AgentSubsystem->NotifyMassAgentComponentEntityAssociated(*this)
229 Если (EntitySubsystem)
231   Если (IsNetSimulating())
233     Объявляет — const FMassEntityView EntityView(EntitySubsystem->GetEntityManager(), AgentHandle);
238     Если (FMassActorFragment* ActorInfo = EntityView.GetFragmentDataPtr<FMassActorFragment>())
240       Вызывает checkf(!ActorInfo->IsValid(), TEXT("Expecting ActorInfo fragment to be null"))
241       Вызывает ActorInfo->SetAndUpdateHandleMap(AgentHandle, GetOwner(), !IsNetSimulating()/*bIsOwnedByMass*/)
245     Если (const FTransformFragment* TransformFragment = EntityView.GetFragmentDataPtr<FTransformFragment>())
247       Вызывает GetOwner()->SetActorTransform(TransformFragment->GetTransform(), /*bSweep*/false, /*OutSweepHitResult*/nullptr, ETeleportType::TeleportPhysics)
251     Если (const FMassVelocityFragment* Velocity = EntityView.GetFragmentDataPtr<FMassVelocityFragment>())
253       Если (UCharacterMovementComponent* MovementComp = GetOwner()->FindComponentByClass<UCharacterMovementComponent>())
255         Записывает в MovementComp->Velocity значение Velocity->Value
259   Иначе
259     Если (IsPuppet() == false)
263       Если (FMassActorFragment* ActorInfo = EntitySubsystem->GetEntityManager().GetFragmentDataPtr<FMassActorFragment>(AgentHandle))
265         Вызывает checkf(!ActorInfo->IsValid(), TEXT("Expecting ActorInfo fragment to be null"))
266         Вызывает ActorInfo->SetAndUpdateHandleMap(AgentHandle, GetOwner(), !IsNetSimulating()/*bIsOwnedByMass*/)
```

<a id="sym-663743"></a>

## UMassAgentComponent::SetPuppetHandle

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 273 · function

```
void UMassAgentComponent::SetPuppetHandle(const FMassEntityHandle NewHandle)
```

AST · строки 273–286

```
275 Вызывает MASSAGENT_CHECK(State == EAgentComponentState::EntityPendingCreation, TEXT("%s is expecting to be in state[EntityPendingCreation] but is in %s"), ANSI_TO_TCHAR(__FUNCTION__), *UEnum::GetValueAsString(State))
277 Вызывает DebugCheckStateConsistency()
279 Вызывает checkf(AgentHandle.IsValid() == false, TEXT("Can't set a new puppet handle of top of a regular agent handle. Entities would end up dangling."))
280 Вызывает SetEntityHandleInternal(NewHandle)
282 Если (UMassAgentSubsystem* AgentSubsystem = UWorld::GetSubsystem<UMassAgentSubsystem>(GetWorld()))
284   Вызывает AgentSubsystem->MakePuppet(*this)
```

<a id="sym-663744"></a>

## UMassAgentComponent::PuppetInitializationPending

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 288 · function

```
void UMassAgentComponent::PuppetInitializationPending()
```

AST · строки 288–296

```
290 Вызывает MASSAGENT_CHECK(State == EAgentComponentState::EntityPendingCreation || State == EAgentComponentState::PuppetPendingReplication || State == EAgentComponentState::PuppetPaused || State == EAgentComponentState::PuppetReplicatedOrphan, TEXT("%s is expecting to be in state[EntityPendingCreation|PuppetPendingReplication|PuppetPaused|PuppetReplicatedOrphan] but is in %s"), ANSI_TO_TCHAR(__FUNCTION__), *UEnum::GetValueAsString(State))
295 Вызывает SwitchToState(EAgentComponentState::PuppetPendingInitialization)
```

<a id="sym-663745"></a>

## UMassAgentComponent::PuppetInitializationDone

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 298 · function

```
void UMassAgentComponent::PuppetInitializationDone()
```

AST · строки 298–303

```
300 Вызывает MASSAGENT_CHECK(State == EAgentComponentState::PuppetPendingInitialization, TEXT("%s is expecting to be in state[PuppetPendingInitialization] but is in %s"), ANSI_TO_TCHAR(__FUNCTION__), *UEnum::GetValueAsString(State))
302 Вызывает SwitchToState(EAgentComponentState::PuppetInitialized)
```

<a id="sym-663746"></a>

## UMassAgentComponent::PuppetInitializationAborted

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 305 · function

```
void UMassAgentComponent::PuppetInitializationAborted()
```

AST · строки 305–310

```
307 Вызывает MASSAGENT_CHECK(State == EAgentComponentState::PuppetPendingInitialization, TEXT("%s is expecting to be in state[PuppetPendingInitialization] but is in %s"), ANSI_TO_TCHAR(__FUNCTION__), *UEnum::GetValueAsString(State))
309 Вызывает SwitchToState(EAgentComponentState::PuppetPaused)
```

<a id="sym-663747"></a>

## UMassAgentComponent::PuppetReplicationAborted

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 312 · function

```
void UMassAgentComponent::PuppetReplicationAborted()
```

AST · строки 312–318

```
314 Вызывает MASSAGENT_CHECK(State == EAgentComponentState::PuppetPendingReplication, TEXT("%s is expecting to be in state[PuppetPendingReplication] but is in %s"), ANSI_TO_TCHAR(__FUNCTION__), *UEnum::GetValueAsString(State))
317 Вызывает SwitchToState(EAgentComponentState::None)
```

<a id="sym-663748"></a>

## UMassAgentComponent::ClearEntityHandle

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 320 · function

```
void UMassAgentComponent::ClearEntityHandle()
```

AST · строки 320–327

```
322 Вызывает MASSAGENT_CHECK(State == EAgentComponentState::EntityCreated, TEXT("%s is expecting to be in state[EntityCreated] but is in %s"), ANSI_TO_TCHAR(__FUNCTION__), *UEnum::GetValueAsString(State))
325 Вызывает ClearEntityHandleInternal()
326 Вызывает SwitchToState(EAgentComponentState::None)
```

<a id="sym-663749"></a>

## UMassAgentComponent::ClearEntityHandleInternal

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 329 · function

```
void UMassAgentComponent::ClearEntityHandleInternal()
```

AST · строки 329–352

```
331 Если (UWorld* World = GetWorld())
333   Если (const UMassAgentSubsystem* AgentSubsystem = World->GetSubsystem<UMassAgentSubsystem>())
335     Вызывает AgentSubsystem->NotifyMassAgentComponentEntityDetaching(*this)
338   Если (const UMassEntitySubsystem* EntitySubsystem = World->GetSubsystem<UMassEntitySubsystem>())
341     Объявляет — FMassActorFragment* ActorInfo = EntitySubsystem->GetEntityManager().GetFragmentDataPtr<FMassActorFragment>(AgentHandle);
342     Если (ActorInfo && (IsNetSimulating() == true || IsPuppet() == false))
344       Вызывает checkf(!ActorInfo->IsValid() || ActorInfo->Get() == GetOwner(), TEXT("[%s] Expecting actor pointer to be the Component\'s owner") , IsNetSimulating() ? TEXT("NetSimulating") : TEXT("Non-Puppet"))
346       Вызывает ActorInfo->ResetAndUpdateHandleMap(World->GetSubsystem<UMassActorSubsystem>())
351 Записывает в AgentHandle значение FMassEntityManager::InvalidEntity
```

<a id="sym-663750"></a>

## UMassAgentComponent::PuppetUnregistrationDone

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 354 · function

```
void UMassAgentComponent::PuppetUnregistrationDone()
```

AST · строки 354–367

```
356 Вызывает MASSAGENT_CHECK(State == EAgentComponentState::PuppetPaused || State == EAgentComponentState::PuppetInitialized, TEXT("%s is expecting to be in state[PuppetPaused|PuppetInitialized] state but is in %s"), ANSI_TO_TCHAR(__FUNCTION__), *UEnum::GetValueAsString(State))
360 Вызывает SwitchToState(EAgentComponentState::PuppetPaused)
362 Вызывает PuppetSpecificAddition.Reset()
```

<a id="sym-663751"></a>

## UMassAgentComponent::EntityCreationPending

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 369 · function

```
void UMassAgentComponent::EntityCreationPending()
```

AST · строки 369–374

```
371 Вызывает MASSAGENT_CHECK(State == EAgentComponentState::None, TEXT("%s is expecting to be in state[None] but is in %s"), ANSI_TO_TCHAR(__FUNCTION__), *UEnum::GetValueAsString(State))
373 Вызывает SwitchToState(EAgentComponentState::EntityPendingCreation)
```

<a id="sym-663752"></a>

## UMassAgentComponent::EntityCreationAborted

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 376 · function

```
void UMassAgentComponent::EntityCreationAborted()
```

AST · строки 376–381

```
378 Вызывает MASSAGENT_CHECK(State == EAgentComponentState::EntityPendingCreation, TEXT("%s is expecting to be in state[EntityPendingCreation] but is in %s"), ANSI_TO_TCHAR(__FUNCTION__), *UEnum::GetValueAsString(State))
380 Вызывает SwitchToState(EAgentComponentState::None)
```

<a id="sym-663753"></a>

## UMassAgentComponent::SwitchToState

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 383 · function

```
void UMassAgentComponent::SwitchToState(EAgentComponentState NewState)
```

AST · строки 383–388

```
385 Вызывает UE_VLOG(GetOwner(), LogMass, Verbose, TEXT("Entity[%s] %s From:%s To:%s"), *AgentHandle.DebugGetDescription(), ANSI_TO_TCHAR(__FUNCTION__), *UEnum::GetValueAsString(State), *UEnum::GetValueAsString(NewState))
386 Записывает в State значение NewState
387 Вызывает DebugCheckStateConsistency()
```

<a id="sym-663754"></a>

## UMassAgentComponent::DebugCheckStateConsistency

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 390 · function

```
void UMassAgentComponent::DebugCheckStateConsistency()
```

AST с фрагментами · строки 390–450

```
392 Ветка препроцессора — #if DO_CHECK
393   Если (GetWorld() && GetWorld()->bIsTearingDown)
396     Завершает вызов без значения
398   Выбор ветви — switch (State)
400     Ветка EAgentComponentState::None
401     Ветка EAgentComponentState::EntityPendingCreation
402       Вызывает MASSAGENT_CHECK(AgentHandle.IsValid() == false, TEXT("Not expecting a valid mass agent handle in state %s"), *UEnum::GetValueAsString(State))
403       Выходит из ближайшего цикла или switch — break;
404     Ветка EAgentComponentState::EntityCreated
405       Вызывает MASSAGENT_CHECK(AgentHandle.IsValid() == true, TEXT("Expecting a valid mass agent handle in state %s"), *UEnum::GetValueAsString(State))
406       Выходит из ближайшего цикла или switch — break;
407     Ветка EAgentComponentState::PuppetPendingInitialization
408     Ветка EAgentComponentState::PuppetInitialized
409     Ветка EAgentComponentState::PuppetPaused
411       Объявляет — const bool bValidAgentHandle = AgentHandle.IsValid();
412       Вызывает MASSAGENT_CHECK(bValidAgentHandle, TEXT("Expecting a valid mass agent handle in state %s"), *UEnum::GetValueAsString(State))
413       Если (bValidAgentHandle)
415         Если (const UMassEntitySubsystem* EntitySubsystem = UWorld::GetSubsystem<UMassEntitySubsystem>(GetWorld()))
417           Объявляет — const FMassEntityManager& EntityManager = EntitySubsystem->GetEntityManager();
418           Объявляет — const bool bIsValidEntity = EntityManager.IsEntityValid(AgentHandle);
419           Вызывает MASSAGENT_CHECK(bIsValidEntity, TEXT("Exepecting a valid entity in state %s"), *UEnum::GetValueAsString(State))
420           Если (bIsValidEntity)
422             Объявляет — const bool bIsBuiltEntity = EntityManager.IsEntityBuilt(AgentHandle);
423             Вызывает MASSAGENT_CHECK(bIsBuiltEntity, TEXT("Expecting a fully built entity in state %s"), *UEnum::GetValueAsString(State))
424             Если (bIsBuiltEntity)
426               Объявляет — AActor* Owner = GetOwner();
427               Объявляет — const AActor* Actor = EntityManager.GetFragmentDataChecked<FMassActorFragment>(AgentHandle).Get();
428               Вызывает MASSAGENT_CHECK(Actor == nullptr || Actor == Owner, TEXT("Mass Actor and Owner mismatched in state %s"), *UEnum::GetValueAsString(State))
433       Выходит из ближайшего цикла или switch — break;
435     Ветка EAgentComponentState::PuppetPendingReplication
436       Вызывает MASSAGENT_CHECK(IsNetSimulating(), TEXT("Expecting to be a replicated none authoritative actor in state %s"), *UEnum::GetValueAsString(State))
437       Вызывает MASSAGENT_CHECK(AgentHandle.IsValid() == false, TEXT("Not expecting a valid mass agent handle in state %s"), *UEnum::GetValueAsString(State))
438       Вызывает MASSAGENT_CHECK(NetID.IsValid() == false, TEXT("Not expecting a valid net id in state %s"), *UEnum::GetValueAsString(State))
439       Выходит из ближайшего цикла или switch — break;
440     Ветка EAgentComponentState::PuppetReplicatedOrphan
441       Вызывает MASSAGENT_CHECK(IsNetSimulating(), TEXT("Expecting to be a replicated none authoritative actor in state %s"), *UEnum::GetValueAsString(State))
442       Вызывает MASSAGENT_CHECK(AgentHandle.IsValid() == false, TEXT("Not expecting a valid mass agent handle in state %s"), *UEnum::GetValueAsString(State))
443       Вызывает MASSAGENT_CHECK(NetID.IsValid() == true, TEXT("Expecting a valid net id in state %s"), *UEnum::GetValueAsString(State))
444       Выходит из ближайшего цикла или switch — break;
445     Ветка default
446       Вызывает MASSAGENT_CHECK(false, TEXT("Unsuported agent component state"))
447       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-663755"></a>

## UMassAgentComponent::SetEntityConfig

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 452 · function

```
void UMassAgentComponent::SetEntityConfig(const FMassEntityConfig & InEntityConfig)
```

AST · строки 452–456

```
454 Записывает в EntityConfig значение InEntityConfig
455 Вызывает EntityConfig.SetOwner(*this)
```

<a id="sym-663756"></a>

## UMassAgentComponent::Enable

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 458 · function

```
void UMassAgentComponent::Enable()
```

AST · строки 458–465

```
460 Если (IsRegistered() == false)
462   Вызывает UE_VLOG(GetOwner(), LogMass, Verbose, TEXT("%s"), ANSI_TO_TCHAR(__FUNCTION__))
463   Вызывает RegisterComponent()
```

<a id="sym-663757"></a>

## UMassAgentComponent::Disable

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 467 · function

```
void UMassAgentComponent::Disable()
```

AST · строки 467–474

```
469 Если (IsRegistered())
471   Вызывает UE_VLOG(GetOwner(), LogMass, Verbose, TEXT("%s"), ANSI_TO_TCHAR(__FUNCTION__))
472   Вызывает UnregisterComponent()
```

<a id="sym-663758"></a>

## UMassAgentComponent::KillEntity

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 477 · function

```
void UMassAgentComponent::KillEntity(const bool bDestroyActor)
```

AST · строки 477–525

```
479 Вызывает UE_VLOG(GetOwner(), LogMass, Verbose, TEXT("%s"), ANSI_TO_TCHAR(__FUNCTION__))
481 Объявляет — AActor* Owner = GetOwner();
482 Объявляет — UWorld* World = GetWorld();
483 Если (Owner == nullptr)
485   Завершает вызов без значения
489 Объявляет — const FMassEntityHandle EntityHandleToDespawn = AgentHandle;
490 Объявляет — const bool bDisconnectActor = IsPuppet() && bDestroyActor == false;
491 Если (State != EAgentComponentState::None)
493   Если (UMassAgentSubsystem* AgentSubsystem = UWorld::GetSubsystem<UMassAgentSubsystem>(World))
495     Вызывает AgentSubsystem->UnregisterAgentComponent(*this)
496     Вызывает MASSAGENT_CHECK(State == EAgentComponentState::None || State == EAgentComponentState::PuppetPaused, TEXT("%s is expecting to be in state[None|PuppetPaused] but is in %s"), ANSI_TO_TCHAR(__FUNCTION__), *UEnum::GetValueAsString(State))
500     Вызывает ClearEntityHandleInternal()
502     Вызывает SwitchToState(EAgentComponentState::None)
506 Если (bDisconnectActor)
510   Если (UMassActorSubsystem* ActorSubsystem = UWorld::GetSubsystem<UMassActorSubsystem>(World))
512     Вызывает ActorSubsystem->DisconnectActor(Owner, EntityHandleToDespawn)
518 Если (EntityHandleToDespawn.IsValid())
520   Цикл — for (TActorIterator<AMassSpawner> It(World); It; ++It)
522     Вызывает (*It)->DespawnEntity(EntityHandleToDespawn)
```

<a id="sym-663759"></a>

## UMassAgentComponent::PausePuppet

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 527 · function

```
void UMassAgentComponent::PausePuppet(const bool bPause)
```

AST · строки 527–552

```
529 Если (ensureMsgf(IsPuppet(), TEXT("%s can only be called when the the mass agent component acts as a puppet. Current state is %s"), ANSI_TO_TCHAR(__FUNCTION__), *UEnum::GetValueAsString(State)) && IsPuppetPaused() != bPause)
532   Если (UMassAgentSubsystem* AgentSubsystem = UWorld::GetSubsystem<UMassAgentSubsystem>(GetWorld()))
534     Если (bPause)
536       Вызывает MASSAGENT_CHECK(State == EAgentComponentState::PuppetPendingInitialization || State == EAgentComponentState::PuppetInitialized, TEXT("%s(true) is expecting to be in state[PuppetPendingInitialization|PuppetInitialized] but is in %s"), ANSI_TO_TCHAR(__FUNCTION__), *UEnum::GetValueAsString(State))
540       Вызывает AgentSubsystem->UnregisterAgentComponent(*this)
542     Иначе
544       Вызывает MASSAGENT_CHECK(State == EAgentComponentState::PuppetPaused, TEXT("%s(false) is expecting to be in state[PuppetPaused] but is in %s"), ANSI_TO_TCHAR(__FUNCTION__), *UEnum::GetValueAsString(State))
547       Вызывает AgentSubsystem->RegisterAgentComponent(*this)
551 Вызывает DebugCheckStateConsistency()
```

<a id="sym-663760"></a>

## UMassAgentComponent::PuppetReplicationPending

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 554 · function

```
void UMassAgentComponent::PuppetReplicationPending()
```

AST · строки 554–561

```
556 Вызывает checkf(IsNetSimulating(), TEXT("Expecting a replicated puppet"))
557 Вызывает MASSAGENT_CHECK(State == EAgentComponentState::None, TEXT("%s is expecting to be in state[None] but is in %s"), ANSI_TO_TCHAR(__FUNCTION__), *UEnum::GetValueAsString(State))
560 Вызывает SwitchToState(EAgentComponentState::PuppetPendingReplication)
```

<a id="sym-663761"></a>

## UMassAgentComponent::SetReplicatedPuppetHandle

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 563 · function

```
void UMassAgentComponent::SetReplicatedPuppetHandle(FMassEntityHandle NewHandle)
```

AST · строки 563–571

```
565 Вызывает checkf(IsNetSimulating(), TEXT("Expecting a replicated puppet"))
566 Вызывает MASSAGENT_CHECK(State == EAgentComponentState::PuppetPendingReplication || State == EAgentComponentState::PuppetReplicatedOrphan, TEXT("%s is expecting to be in state [PuppetPendingReplication|PuppetReplicatedOrphan] but is in %s"), ANSI_TO_TCHAR(__FUNCTION__), *UEnum::GetValueAsString(State))
570 Вызывает SetEntityHandleInternal(NewHandle)
```

<a id="sym-663762"></a>

## UMassAgentComponent::ClearReplicatedPuppetHandle

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 573 · function

```
void UMassAgentComponent::ClearReplicatedPuppetHandle()
```

AST · строки 573–586

```
575 Вызывает checkf(IsNetSimulating(), TEXT("Expecting a replicated puppet"))
576 Вызывает MASSAGENT_CHECK(State == EAgentComponentState::PuppetPaused, TEXT("%s is expecting to be in state [PuppetPaused] but is in %s"), ANSI_TO_TCHAR(__FUNCTION__), *UEnum::GetValueAsString(State))
579 Если (UMassAgentSubsystem* AgentSubsystem = UWorld::GetSubsystem<UMassAgentSubsystem>(GetWorld()))
581   Вызывает UE_VLOG(GetOwner(), LogMass, Verbose, TEXT("%s"), ANSI_TO_TCHAR(__FUNCTION__))
582   Вызывает AgentSubsystem->UnregisterAgentComponent(*this)
584 Вызывает ClearEntityHandleInternal()
585 Вызывает SwitchToState(EAgentComponentState::PuppetReplicatedOrphan)
```

<a id="sym-663763"></a>

## UMassAgentComponent::MakePuppetAReplicatedOrphan

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 588 · function

```
void UMassAgentComponent::MakePuppetAReplicatedOrphan()
```

AST · строки 588–593

```
590 Вызывает checkf(IsNetSimulating(), TEXT("Expecting a replicated puppet"))
592 Вызывает SwitchToState(EAgentComponentState::PuppetReplicatedOrphan)
```

<a id="sym-663764"></a>

## UMassAgentComponent::GetLifetimeReplicatedProps

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 595 · function

```
void UMassAgentComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 595–601

```
597 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
599 Объявляет — FDoRepLifetimeParams SharedParams;
600 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UMassAgentComponent, NetID, SharedParams)
```

<a id="sym-663765"></a>

## UMassAgentComponent::OnRep_NetID

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentComponent.cpp, строка 603 · function

```
void UMassAgentComponent::OnRep_NetID()
```

AST · строки 603–611

```
605 Ветка препроцессора — #if UE_REPLICATION_COMPILE_CLIENT_CODE
606   Если (UMassAgentSubsystem* AgentSubsystem = UWorld::GetSubsystem<UMassAgentSubsystem>(GetWorld()))
608     Вызывает AgentSubsystem->NotifyMassAgentComponentReplicated(*this)
```

<a id="sym-663766"></a>

## FMassAgentSubsystemHelper::InitializeAgentComponentFragments

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentSubsystem.cpp, строка 24 · function

```
void FMassAgentSubsystemHelper::InitializeAgentComponentFragments(const UMassAgentComponent & AgentComp,FMassEntityView & EntityView,const EMassTranslationDirection Direction,TConstArrayView<FMassEntityTemplateData::FObjectFragmentInitializerFunction> ObjectFragmentInitializers)
```

AST · строки 24–33

```
27 Объявляет — AActor* Owner = AgentComp.GetOwner();
28 Вызывает check(Owner)
29 Перебор — for (const FMassEntityTemplateData::FObjectFragmentInitializerFunction& Initializer : ObjectFragmentInitializers)
31   Вызывает Initializer(*Owner, EntityView, Direction)
```

<a id="sym-663767"></a>

## UMassAgentSubsystem::Initialize

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentSubsystem.cpp, строка 40 · function

```
void UMassAgentSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 40–68

```
42 Вызывает Super::Initialize(Collection)
45 Вызывает Collection.InitializeDependency<UMassSimulationSubsystem>()
46 Вызывает Collection.InitializeDependency<UMassSpawnerSubsystem>()
47 Ветка препроцессора — #if UE_REPLICATION_COMPILE_CLIENT_CODE
48   Вызывает Collection.InitializeDependency<UMassReplicationSubsystem>()
51 Объявляет — UWorld* World = GetWorld();
52 Вызывает check(World)
54 Записывает в EntityManager значение UE::Mass::Utils::GetEntityManagerChecked(*World).AsShared()
56 Записывает в SpawnerSystem значение UWorld::GetSubsystem<UMassSpawnerSubsystem>(World)
58 Записывает в SimulationSystem значение UWorld::GetSubsystem<UMassSimulationSubsystem>(World)
59 Вызывает SimulationSystem->GetOnProcessingPhaseStarted(EMassProcessingPhase::PrePhysics).AddUObject(this, &UMassAgentSubsystem::OnProcessingPhaseStarted, EMassProcessingPhase::PrePhysics)
61 Ветка препроцессора — #if UE_REPLICATION_COMPILE_CLIENT_CODE
62   Записывает в ReplicationSubsystem значение UWorld::GetSubsystem<UMassReplicationSubsystem>(World)
63   Вызывает check(ReplicationSubsystem)
65   Вызывает ReplicationSubsystem->GetOnMassAgentAdded().AddUObject(this, &UMassAgentSubsystem::OnMassAgentAddedToReplication)
66   Вызывает ReplicationSubsystem->GetOnRemovingMassAgent().AddUObject(this, &UMassAgentSubsystem::OnMassAgentRemovedFromReplication)
```

<a id="sym-663768"></a>

## UMassAgentSubsystem::Deinitialize

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentSubsystem.cpp, строка 70 · function

```
void UMassAgentSubsystem::Deinitialize()
```

AST · строки 70–74

```
72 Вызывает EntityManager.Reset()
73 Вызывает Super::Deinitialize()
```

<a id="sym-663769"></a>

## UMassAgentSubsystem::RegisterAgentComponent

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentSubsystem.cpp, строка 76 · function

```
FMassEntityTemplateID UMassAgentSubsystem::RegisterAgentComponent(UMassAgentComponent & AgentComp)
```

AST с фрагментами · строки 76–127

```
78 Вызывает check(EntityManager)
79 Вызывает check(SpawnerSystem)
81 Если (AgentComp.IsPuppet())
83   Вызывает MakePuppet(AgentComp)
84   Возвращает AgentComp.GetTemplateID()
94 Если (AgentComp.GetTemplateID().IsValid())
96   Вызывает UE_VLOG_UELOG(this, LogMassActor, Warning, TEXT("UMassAgentSubsystem::RegisterAgentComponent called while the given agent component has already been registered (Owner: %s, entity handle %s, template ID %s)") , *GetNameSafe(AgentComp.GetOwner()), *AgentComp.GetEntityHandle().DebugGetDescription(), *AgentComp.GetTemplateID().ToString())
98   Возвращает FMassEntityTemplateID()
101 Объявляет — AActor* AgentActor = AgentComp.GetOwner();
102 Вызывает check(AgentActor)
103 Объявляет — UWorld* World = AgentActor->GetWorld();
104 Вызывает check(World)
106 Объявляет — const FMassEntityConfig& EntityConfig = AgentComp.GetEntityConfig();
107 Объявляет — const FMassEntityTemplate& EntityTemplate = EntityConfig.GetOrCreateEntityTemplate(*World);
109 Ветка препроцессора — #if UE_REPLICATION_COMPILE_CLIENT_CODE
110   Если (AgentComp.IsNetSimulating())
112     Вызывает AgentComp.PuppetReplicationPending()
114   Фрагмент с неоднозначным синтаксисом — else
117 Объявляет — FMassAgentInitializationQueue& AgentQueue = PendingAgentEntities.FindOrAdd(EntityTemplate.GetTemplateID());
119 Вызывает check(AgentQueue.AgentComponents.Find(&AgentComp) == INDEX_NONE)
120 Вызывает AgentQueue.AgentComponents.Add(&AgentComp)
122 Вызывает UE_VLOG(this, LogMassActor, Verbose, TEXT("%s registered and PENDING entity creation."), *AgentActor->GetName())
123 Вызывает AgentComp.EntityCreationPending()
126 Возвращает EntityTemplate.GetTemplateID()
```

<a id="sym-663770"></a>

## UMassAgentSubsystem::UpdateAgentComponent

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentSubsystem.cpp, строка 129 · function

```
void UMassAgentSubsystem::UpdateAgentComponent(const UMassAgentComponent & AgentComp)
```

AST с фрагментами · строки 129–166

```
131 Вызывает check(EntityManager)
132 Вызывает check(SpawnerSystem)
134 Если (!ensureMsgf(AgentComp.GetEntityHandle().IsValid(), TEXT("Caling %s is valid only for already registered MassAgentComponents"), ANSI_TO_TCHAR(__FUNCTION__)))
136   Вызывает UE_VLOG(this, LogMassActor, Warning, TEXT("%s: called while the given agent component has not been registered yet (Owner: %s)") , ANSI_TO_TCHAR(__FUNCTION__), *GetNameSafe(AgentComp.GetOwner()))
138   Завершает вызов без значения
141 Объявляет — AActor* AgentActor = AgentComp.GetOwner();
142 Вызывает check(AgentActor)
143 Объявляет — UWorld* World = AgentActor->GetWorld();
144 Вызывает check(World)
146 Объявляет — const FMassEntityConfig& EntityConfig = AgentComp.GetEntityConfig();
147 Объявляет — const FMassEntityTemplate& EntityTemplate = EntityConfig.GetOrCreateEntityTemplate(*World);
149 Объявляет — const FMassEntityHandle Entity = AgentComp.GetEntityHandle();
150 Объявляет — const FMassArchetypeHandle CurrentArchetypeHandle = EntityManager->GetArchetypeForEntity(Entity);
151 Если (CurrentArchetypeHandle == EntityTemplate.GetArchetype())
153   Вызывает UE_VLOG(this, LogMassActor, Log, TEXT("%s called for %s but no archetype changes have been found") , ANSI_TO_TCHAR(__FUNCTION__), *AgentActor->GetName())
156 Иначе
160   Вызывает ensureMsgf(false, TEXT("Not implemented yet"))
165 Вызывает check(AgentComp.GetEntityHandle().IsValid())
```

<a id="sym-663771"></a>

## UMassAgentSubsystem::UnregisterAgentComponent

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentSubsystem.cpp, строка 168 · function

```
void UMassAgentSubsystem::UnregisterAgentComponent(UMassAgentComponent & AgentComp)
```

AST · строки 168–262

```
170 Если (!EntityManager || SpawnerSystem == nullptr || SimulationSystem == nullptr)
172   Завершает вызов без значения
175 Если (AgentComp.IsPuppetReplicationPending())
180   Вызывает AgentComp.PuppetReplicationAborted()
182 Иначе
182   Если (AgentComp.IsPuppet())
184     Если (AgentComp.IsPuppetPendingInitialization())
186       Объявляет — FMassAgentInitializationQueue* PuppetQueue = PendingPuppets.Find(AgentComp.GetTemplateID());
188       Если (ensureMsgf(PuppetQueue, TEXT("Trying to remove a puppet's agent component from initialization queue but there's no such queue")))
190         Вызывает ensureMsgf(PuppetQueue->AgentComponents.Remove(&AgentComp), TEXT("Trying to remove a puppet's agent component from initialization queue while it's not in the queue"))
192       Вызывает AgentComp.PuppetInitializationAborted()
194     Иначе
194       Если (ensureMsgf(AgentComp.GetEntityHandle().IsValid(), TEXT("Trying to unregister a puppet's agent component while it's neither pending initialization nor having a valid entity handle")) )
196         Если (AgentComp.GetPuppetSpecificAddition().IsEmpty() == false)
198           Объявляет — const FMassEntityHandle Entity = AgentComp.GetEntityHandle();
201           Если (EntityManager->IsProcessing())
204             Объявляет — FMassArchetypeCompositionDescriptor Composition = AgentComp.GetPuppetSpecificAddition();
205             Вызывает EntityManager->Defer().PushCommand<FMassDeferredRemoveCommand>([Entity, Composition](FMassEntityManager& InOutEntityManager) { if (InOutEntityManager.IsEntityValid(Entity) == false) { return; } InOutEntityManager.RemoveCompositionFromEntity(Entity, Composition); })
214           Иначе
216             Вызывает EntityManager->RemoveCompositionFromEntity(Entity, AgentComp.GetPuppetSpecificAddition())
219         Вызывает AgentComp.PuppetUnregistrationDone()
222   Иначе
224     Если (AgentComp.GetEntityHandle().IsValid())
227       Объявляет — const FMassEntityTemplate* EntityTemplate = nullptr;
228       Объявляет — AActor* AgentActor = AgentComp.GetOwner();
229       Объявляет — UWorld* World = AgentActor ? AgentActor->GetWorld() : nullptr;
230       Если (ensure(World))
232         Объявляет — const FMassEntityConfig& EntityConfig = AgentComp.GetEntityConfig();
233         Записывает в EntityTemplate значение &EntityConfig.GetEntityTemplateChecked(*World)
236       Объявляет — FMassEntityHandle Entity = AgentComp.GetEntityHandle();
238       Вызывает AgentComp.ClearEntityHandle()
241       Если (EntityManager->IsProcessing())
244         Вызывает EntityManager->Defer().DestroyEntity(Entity)
246       Иначе
246         Если (ensure(EntityTemplate))
248           Вызывает SpawnerSystem->DestroyEntities(TArrayView<FMassEntityHandle>(&Entity, 1))
251     Иначе
251       Если (AgentComp.IsEntityPendingCreation())
254         Объявляет — FMassAgentInitializationQueue* AgentQueue = PendingAgentEntities.Find(AgentComp.GetTemplateID());
255         Если (ensureMsgf(AgentQueue, TEXT("Trying to remove an agent component from initialization queue but there's no such queue")))
257           Вызывает ensureMsgf(AgentQueue->AgentComponents.Remove(&AgentComp), TEXT("Trying to remove an agent component from initialization queue it's missing from the queue"))
259         Вызывает AgentComp.EntityCreationAborted()
```

<a id="sym-663772"></a>

## UMassAgentSubsystem::UnregisterAgentComponent::__anon71d086180102

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentSubsystem.cpp, строка 206 · function

```
UMassAgentSubsystem::UnregisterAgentComponent::__anon71d086180102(FMassEntityManager& InOutEntityManager)
```

Лямбда AST · строки 206–212

```
205 Захват лямбды — [Entity, Composition]
207 Если (InOutEntityManager.IsEntityValid(Entity) == false)
209   Завершает вызов без значения
211 Вызывает InOutEntityManager.RemoveCompositionFromEntity(Entity, Composition)
```

<a id="sym-663773"></a>

## UMassAgentSubsystem::ShutdownAgentComponent

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentSubsystem.cpp, строка 264 · function

```
void UMassAgentSubsystem::ShutdownAgentComponent(UMassAgentComponent & AgentComp)
```

AST · строки 264–272

```
266 Вызывает UnregisterAgentComponent(AgentComp)
268 Ветка препроцессора — #if UE_REPLICATION_COMPILE_CLIENT_CODE
269   Вызывает ReplicatedAgentComponents.Remove(AgentComp.GetNetID())
```

<a id="sym-663774"></a>

## UMassAgentSubsystem::MakePuppet

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentSubsystem.cpp, строка 274 · function

```
void UMassAgentSubsystem::MakePuppet(UMassAgentComponent & AgentComp)
```

AST · строки 274–296

```
276 Если (!ensureMsgf(AgentComp.GetTemplateID().IsValid(), TEXT("%s tried to used %s as puppet but it doesn't have a valid entity template ID"), ANSI_TO_TCHAR(__FUNCTION__), *GetNameSafe(AgentComp.GetOwner())))
278   Завершает вызов без значения
281 Если (AgentComp.IsEntityPendingCreation())
283   Объявляет — FMassAgentInitializationQueue* AgentQueue = PendingAgentEntities.Find(AgentComp.GetTemplateID());
284   Если (ensureMsgf(AgentQueue, TEXT("Trying to remove an agent component from initialization queue but there's no such queue")))
286     Вызывает ensureMsgf(AgentQueue->AgentComponents.Remove(&AgentComp), TEXT("Trying to remove an agent component from initialization queue it's missing from the queue"))
290 Объявляет — FMassAgentInitializationQueue& PuppetQueue = PendingPuppets.FindOrAdd(AgentComp.GetTemplateID());
292 Вызывает check(PuppetQueue.AgentComponents.Find(&AgentComp) == INDEX_NONE)
293 Вызывает PuppetQueue.AgentComponents.Add(&AgentComp)
295 Вызывает AgentComp.PuppetInitializationPending()
```

<a id="sym-663775"></a>

## UMassAgentSubsystem::OnProcessingPhaseStarted

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentSubsystem.cpp, строка 298 · function

```
void UMassAgentSubsystem::OnProcessingPhaseStarted(const float DeltaSeconds,const EMassProcessingPhase Phase)
```

AST · строки 298–313

```
300 Выбор ветви — switch (Phase)
302   Ветка EMassProcessingPhase::PrePhysics
304     Если (PendingAgentEntities.Num() > 0 || PendingPuppets.Num() > 0)
306       Вызывает HandlePendingInitialization()
308     Выходит из ближайшего цикла или switch — break;
309   Ветка default
311     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-663776"></a>

## UMassAgentSubsystem::HandlePendingInitialization

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentSubsystem.cpp, строка 315 · function

```
void UMassAgentSubsystem::HandlePendingInitialization()
```

AST · строки 315–406

```
317 Вызывает check(EntityManager)
318 Вызывает check(SpawnerSystem)
319 Вызывает check(SimulationSystem)
320 Вызывает check(SimulationSystem->IsDuringMassProcessing() == false)
324 Объявляет — TSharedPtr<FMassEntityManager::FEntityCreationContext> CreationContext = EntityManager->GetOrMakeCreationContext();
326 Перебор — for (TTuple<FMassEntityTemplateID, FMassAgentInitializationQueue>& Data : PendingAgentEntities)
328   Объявляет — const FMassEntityTemplateID EntityTemplateID = Data.Get<0>();
329   Объявляет — const TSharedRef<FMassEntityTemplate>* EntityTemplatePtr = SpawnerSystem->GetTemplateRegistryInstance().FindTemplateFromTemplateID(EntityTemplateID);
330   Вызывает check(EntityTemplatePtr)
331   Объявляет — const FMassEntityTemplate& EntityTemplate = EntityTemplatePtr->Get();
333   Объявляет — TArray<TObjectPtr<UMassAgentComponent>>& AgentComponents = Data.Get<1>().AgentComponents;
334   Объявляет — const int32 NewEntityCount = AgentComponents.Num();
336   Если (NewEntityCount <= 0)
339     Переходит к следующей итерации — continue;
342   Объявляет — TArray<FMassEntityHandle> Entities;
343   Записывает в CreationContext значение SpawnerSystem->SpawnEntities(EntityTemplate, NewEntityCount, Entities)
344   Вызывает check(Entities.Num() == NewEntityCount)
346   Если (EntityTemplate.GetObjectFragmentInitializers().Num())
348     Объявляет — const TConstArrayView<FMassEntityTemplateData::FObjectFragmentInitializerFunction> ObjectFragmentInitializers = EntityTemplate.GetObjectFragmentInitializers();
350     Цикл — for (int AgentIndex = 0; AgentIndex < Entities.Num(); ++AgentIndex)
352       Объявляет — FMassEntityView EntityView(EntityTemplate.GetArchetype(), Entities[AgentIndex]);
353       Вызывает FMassAgentSubsystemHelper::InitializeAgentComponentFragments(*AgentComponents[AgentIndex], EntityView, EMassTranslationDirection::ActorToMass, ObjectFragmentInitializers)
357   Цикл — for (int AgentIndex = 0; AgentIndex < Entities.Num(); ++AgentIndex)
359     Вызывает AgentComponents[AgentIndex]->SetEntityHandle(Entities[AgentIndex])
364 Вызывает PendingAgentEntities.Reset()
366 Перебор — for (TTuple<FMassEntityTemplateID, FMassAgentInitializationQueue>& Data : PendingPuppets)
368   Объявляет — const FMassEntityTemplateID EntityTemplateID = Data.Get<0>();
369   Объявляет — const TSharedRef<FMassEntityTemplate>* EntityTemplatePtr = SpawnerSystem->GetTemplateRegistryInstance().FindTemplateFromTemplateID(EntityTemplateID);
371   Если (!ensure(EntityTemplatePtr))
374     Переходит к следующей итерации — continue;
376   Объявляет — const FMassEntityTemplate& EntityTemplate = EntityTemplatePtr->Get();
378   Объявляет — const FMassArchetypeCompositionDescriptor TemplateDescriptor = EntityTemplate.GetCompositionDescriptor();
380   Объявляет — TArray<TObjectPtr<UMassAgentComponent>>& AgentComponents = Data.Get<1>().AgentComponents;
382   Перебор — for (UMassAgentComponent* AgentComp : AgentComponents)
384     Объявляет — const FMassEntityHandle PuppetEntity = AgentComp->GetEntityHandle();
385     Если (!ensureMsgf(PuppetEntity.IsSet(), TEXT("Trying to initialize puppet's fragments while the pupped doesn't have a corresponding Entity identifier set. This should not happen.")))
387       Переходит к следующей итерации — continue;
390     Объявляет — FMassArchetypeCompositionDescriptor& PuppetDescriptor = AgentComp->GetMutablePuppetSpecificAddition();
391     Записывает в PuppetDescriptor значение TemplateDescriptor
392     Вызывает EntityManager->AddCompositionToEntity_GetDelta(PuppetEntity, PuppetDescriptor)
394     Если (EntityTemplate.GetObjectFragmentInitializers().Num())
396       Объявляет — const FMassArchetypeHandle ArchetypeHandle = EntityManager->GetArchetypeForEntity(PuppetEntity);
397       Объявляет — FMassEntityView EntityView(ArchetypeHandle, PuppetEntity);
398       Вызывает FMassAgentSubsystemHelper::InitializeAgentComponentFragments(*AgentComp, EntityView, EMassTranslationDirection::MassToActor, EntityTemplate.GetObjectFragmentInitializers())
401     Вызывает AgentComp->PuppetInitializationDone()
405 Вызывает PendingPuppets.Reset()
```

<a id="sym-663777"></a>

## UMassAgentSubsystem::NotifyMassAgentComponentReplicated

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentSubsystem.cpp, строка 408 · function

```
void UMassAgentSubsystem::NotifyMassAgentComponentReplicated(UMassAgentComponent & AgentComp)
```

AST · строки 408–432

```
410 Ветка препроцессора — #if UE_REPLICATION_COMPILE_CLIENT_CODE
411   Объявляет — UWorld* World = GetWorld();
412   Если (World && ensureMsgf(World->IsNetMode(NM_Client), TEXT("%s: Expecting to only be called in network game on the client"), ANSI_TO_TCHAR(__FUNCTION__)))
414     Вызывает check(ReplicationSubsystem)
415     Вызывает check(AgentComp.GetNetID().IsValid())
416     Вызывает check(!ReplicatedAgentComponents.Find(AgentComp.GetNetID()))
417     Вызывает ReplicatedAgentComponents.Add(AgentComp.GetNetID(), &AgentComp)
418     Объявляет — const FMassEntityHandle Entity = ReplicationSubsystem->FindEntity(AgentComp.GetNetID());
421     Если (Entity.IsSet())
423       Вызывает AgentComp.SetReplicatedPuppetHandle(FMassEntityHandle(Entity))
424       Вызывает MakePuppet(AgentComp)
426     Иначе
428       Вызывает AgentComp.MakePuppetAReplicatedOrphan()
```

<a id="sym-663778"></a>

## UMassAgentSubsystem::NotifyMassAgentComponentEntityAssociated

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentSubsystem.cpp, строка 434 · function

```
void UMassAgentSubsystem::NotifyMassAgentComponentEntityAssociated(const UMassAgentComponent & AgentComp) const
```

Передаёт управление OnMassAgentComponentEntityAssociated.Broadcast с аргументами AgentComp. Сам вызов записан как отдельная инструкция.

AST · строки 434–437

```
436 Вызывает OnMassAgentComponentEntityAssociated.Broadcast(AgentComp)
```

<a id="sym-663779"></a>

## UMassAgentSubsystem::NotifyMassAgentComponentEntityDetaching

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentSubsystem.cpp, строка 439 · function

```
void UMassAgentSubsystem::NotifyMassAgentComponentEntityDetaching(const UMassAgentComponent & AgentComp) const
```

Передаёт управление OnMassAgentComponentEntityDetaching.Broadcast с аргументами AgentComp. Сам вызов записан как отдельная инструкция.

AST · строки 439–442

```
441 Вызывает OnMassAgentComponentEntityDetaching.Broadcast(AgentComp)
```

<a id="sym-663780"></a>

## UMassAgentSubsystem::OnMassAgentAddedToReplication

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentSubsystem.cpp, строка 444 · function

```
void UMassAgentSubsystem::OnMassAgentAddedToReplication(FMassNetworkID NetID,FMassEntityHandle Entity)
```

AST · строки 444–457

```
446 Ветка препроцессора — #if UE_REPLICATION_COMPILE_CLIENT_CODE
447   Объявляет — UWorld* World = GetWorld();
448   Если (World && World->IsNetMode(NM_Client))
450     Если (TObjectPtr<UMassAgentComponent>* AgentComp = ReplicatedAgentComponents.Find(NetID))
452       Вызывает (*AgentComp)->SetReplicatedPuppetHandle(FMassEntityHandle(Entity))
453       Вызывает MakePuppet(**AgentComp)
```

<a id="sym-663781"></a>

## UMassAgentSubsystem::OnMassAgentRemovedFromReplication

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentSubsystem.cpp, строка 459 · function

```
void UMassAgentSubsystem::OnMassAgentRemovedFromReplication(FMassNetworkID NetID,FMassEntityHandle Entity)
```

AST · строки 459–472

```
461 Ветка препроцессора — #if UE_REPLICATION_COMPILE_CLIENT_CODE
462   Объявляет — UWorld* World = GetWorld();
463   Если (World && World->IsNetMode(NM_Client))
465     Если (TObjectPtr<UMassAgentComponent>* AgentComp = ReplicatedAgentComponents.Find(NetID))
467       Вызывает UnregisterAgentComponent(**AgentComp)
468       Вызывает (*AgentComp)->ClearReplicatedPuppetHandle()
```

<a id="sym-663782"></a>

## FMassAgentTraitsHelper::AsComponent

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentTraits.cpp, строка 22 · function

```
T * FMassAgentTraitsHelper::AsComponent(UObject & Owner)
```

AST · строки 22–38

```
24 Объявляет — T* Component = nullptr;
25 Если (AActor* AsActor = Cast<AActor>(&Owner))
27   Записывает в Component значение AsActor->FindComponentByClass<T>()
29 Иначе
31   Записывает в Component значение Cast<T>(&Owner)
34 Вызывает UE_CVLOG_UELOG(Component == nullptr, &Owner, LogMass, Error, TEXT("Trying to extract %s from %s failed") , *T::StaticClass()->GetName(), *Owner.GetName())
37 Возвращает Component
```

<a id="sym-663783"></a>

## UMassAgentCapsuleCollisionSyncTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentTraits.cpp, строка 44 · function

```
void UMassAgentCapsuleCollisionSyncTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 44–83

```
46 Вызывает BuildContext.AddFragment<FCapsuleComponentWrapperFragment>()
47 Вызывает BuildContext.AddFragment<FAgentRadiusFragment>()
48 Если (bSyncTransform || BuildContext.IsInspectingData())
50   Вызывает BuildContext.AddFragment<FTransformFragment>()
53 Вызывает BuildContext.GetMutableObjectFragmentInitializers().Add([this](UObject& Owner, FMassEntityView& EntityView, const EMassTranslationDirection CurrentDirection) { if (UCapsuleComponent* CapsuleComponent = FMassAgentTraitsHelper::AsComponent<UCapsuleComponent>(Owner)) { FCapsuleComponentWrapperFragment& CapsuleFragment = EntityView.GetFragmentData<FCapsuleComponentWrapperFragment>(); CapsuleFragment.Component = CapsuleComponent; FAgentRadiusFragment& RadiusFragment = EntityView.GetFragmentData<FAgentRadiusFragment>(); RadiusFragment.Radius = CapsuleComponent->GetScaledCapsuleRadius(); if (bSyncTransform) { FTransformFragment& TransformFragment = EntityView.GetFragmentData<FTransformFragment>(); TransformFragment.GetMutableTransform() = CapsuleComponent->GetComponentTransform(); } } })
71 Если (bSyncTransform || BuildContext.IsInspectingData())
73   Если (EnumHasAnyFlags(SyncDirection, EMassTranslationDirection::ActorToMass) || BuildContext.IsInspectingData())
75     Вызывает BuildContext.AddTranslator<UMassCapsuleTransformToMassTranslator>()
78   Если (EnumHasAnyFlags(SyncDirection, EMassTranslationDirection::MassToActor) || BuildContext.IsInspectingData())
80     Вызывает BuildContext.AddTranslator<UMassTransformToActorCapsuleTranslator>()
```

<a id="sym-663784"></a>

## UMassAgentCapsuleCollisionSyncTrait::BuildTemplate::__anon3bf5d6600102

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentTraits.cpp, строка 54 · function

```
UMassAgentCapsuleCollisionSyncTrait::BuildTemplate::__anon3bf5d6600102(UObject& Owner, FMassEntityView& EntityView, const EMassTranslationDirection CurrentDirection)
```

Лямбда AST · строки 54–69

```
53 Захват лямбды — [this]
55 Если (UCapsuleComponent* CapsuleComponent = FMassAgentTraitsHelper::AsComponent<UCapsuleComponent>(Owner))
57   Объявляет — FCapsuleComponentWrapperFragment& CapsuleFragment = EntityView.GetFragmentData<FCapsuleComponentWrapperFragment>();
58   Записывает в CapsuleFragment.Component значение CapsuleComponent
60   Объявляет — FAgentRadiusFragment& RadiusFragment = EntityView.GetFragmentData<FAgentRadiusFragment>();
61   Записывает в RadiusFragment.Radius значение CapsuleComponent->GetScaledCapsuleRadius()
63   Если (bSyncTransform)
65     Объявляет — FTransformFragment& TransformFragment = EntityView.GetFragmentData<FTransformFragment>();
66     Записывает в TransformFragment.GetMutableTransform() значение CapsuleComponent->GetComponentTransform()
```

<a id="sym-663785"></a>

## UMassAgentMovementSyncTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentTraits.cpp, строка 88 · function

```
void UMassAgentMovementSyncTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 88–126

```
90 Вызывает BuildContext.AddFragment<FCharacterMovementComponentWrapperFragment>()
91 Вызывает BuildContext.AddFragment<FMassVelocityFragment>()
93 Вызывает BuildContext.GetMutableObjectFragmentInitializers().Add([=](UObject& Owner, FMassEntityView& EntityView, const EMassTranslationDirection CurrentDirection) { if (UCharacterMovementComponent* MovementComp = FMassAgentTraitsHelper::AsComponent<UCharacterMovementComponent>(Owner)) { FCharacterMovementComponentWrapperFragment& ComponentFragment = EntityView.GetFragmentData<FCharacterMovementComponentWrapperFragment>(); ComponentFragment.Component = MovementComp; FMassVelocityFragment& VelocityFragment = EntityView.GetFragmentData<FMassVelocityFragment>(); // the entity is the authority if (CurrentDirection == EMassTranslationDirection::MassToActor) { MovementComp->bRunPhysicsWithNoController = true; MovementComp->SetMovementMode(EMovementMode::MOVE_Walking); MovementComp->Velocity = VelocityFragment.Value; } // actor is the authority else { VelocityFragment.Value = MovementComp->GetLastUpdateVelocity(); } } })
117 Если (EnumHasAnyFlags(SyncDirection, EMassTranslationDirection::ActorToMass) || BuildContext.IsInspectingData())
119   Вызывает BuildContext.AddTranslator<UMassCharacterMovementToMassTranslator>()
122 Если (EnumHasAnyFlags(SyncDirection, EMassTranslationDirection::MassToActor) || BuildContext.IsInspectingData())
124   Вызывает BuildContext.AddTranslator<UMassCharacterMovementToActorTranslator>()
```

<a id="sym-663786"></a>

## UMassAgentMovementSyncTrait::BuildTemplate::__anon3bf5d6600202

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentTraits.cpp, строка 94 · function

```
UMassAgentMovementSyncTrait::BuildTemplate::__anon3bf5d6600202(UObject& Owner, FMassEntityView& EntityView, const EMassTranslationDirection CurrentDirection)
```

Лямбда AST · строки 94–115

```
93 Захват лямбды — [=]
95 Если (UCharacterMovementComponent* MovementComp = FMassAgentTraitsHelper::AsComponent<UCharacterMovementComponent>(Owner))
97   Объявляет — FCharacterMovementComponentWrapperFragment& ComponentFragment = EntityView.GetFragmentData<FCharacterMovementComponentWrapperFragment>();
98   Записывает в ComponentFragment.Component значение MovementComp
100   Объявляет — FMassVelocityFragment& VelocityFragment = EntityView.GetFragmentData<FMassVelocityFragment>();
103   Если (CurrentDirection == EMassTranslationDirection::MassToActor)
105     Записывает в MovementComp->bRunPhysicsWithNoController значение true
106     Вызывает MovementComp->SetMovementMode(EMovementMode::MOVE_Walking)
107     Записывает в MovementComp->Velocity значение VelocityFragment.Value
110   Иначе
112     Записывает в VelocityFragment.Value значение MovementComp->GetLastUpdateVelocity()
```

<a id="sym-663787"></a>

## UMassAgentOrientationSyncTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentTraits.cpp, строка 131 · function

```
void UMassAgentOrientationSyncTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 131–146

```
133 Вызывает BuildContext.RequireFragment<FCharacterMovementComponentWrapperFragment>()
135 Если (EnumHasAnyFlags(SyncDirection, EMassTranslationDirection::ActorToMass) || BuildContext.IsInspectingData())
138   Вызывает BuildContext.AddTranslator<UMassCharacterOrientationToMassTranslator>()
141 Если (EnumHasAnyFlags(SyncDirection, EMassTranslationDirection::MassToActor) || BuildContext.IsInspectingData())
144   Вызывает BuildContext.AddTranslator<UMassCharacterOrientationToActorTranslator>()
```

<a id="sym-663788"></a>

## UMassAgentFeetLocationSyncTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentTraits.cpp, строка 151 · function

```
void UMassAgentFeetLocationSyncTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 151–196

```
153 Вызывает BuildContext.AddFragment<FMassSceneComponentWrapperFragment>()
154 Вызывает BuildContext.AddFragment<FTransformFragment>()
156 Вызывает BuildContext.GetMutableObjectFragmentInitializers().Add([=](UObject& Owner, FMassEntityView& EntityView, const EMassTranslationDirection CurrentDirection) { AActor* AsActor = Cast<AActor>(&Owner); if (AsActor && AsActor->GetRootComponent()) { USceneComponent* Component = AsActor->GetRootComponent(); FMassSceneComponentWrapperFragment& ComponentFragment = EntityView.GetFragmentData<FMassSceneComponentWrapperFragment>(); ComponentFragment.Component = Component; FTransformFragment& TransformFragment = EntityView.GetFragmentData<FTransformFragment>(); REDIRECT_OBJECT_TO_VLOG(Component, &Owner); UE_VLOG_LOCATION(&Owner, LogMass, Log, Component->GetComponentLocation(), 30, FColor::Yellow, TEXT("Initial component location")); UE_VLOG_LOCATION(&Owner, LogMass, Log, TransformFragment.GetTransform().GetLocation(), 30, FColor::Red, TEXT("Initial entity location")); // the entity is the authority if (CurrentDirection == EMassTranslationDirection::MassToActor) { // Temporary disabling this as it is already done earlier in the MassRepresentation and we needed to do a sweep to find the floor //Component->SetWorldLocation(FeetLocation, /*bSweep*/true, nullptr, ETeleportType::TeleportPhysics); } // actor is the authority else { TransformFragment.GetMutableTransform().SetLocation(Component->GetComponentTransform().GetLocation() - FVector(0.f, 0.f, Component->Bounds.BoxExtent.Z)); } } })
185 Если (EnumHasAnyFlags(SyncDirection, EMassTranslationDirection::ActorToMass) || BuildContext.IsInspectingData())
188   Вызывает BuildContext.AddTranslator<UMassSceneComponentLocationToMassTranslator>()
191 Если (EnumHasAnyFlags(SyncDirection, EMassTranslationDirection::MassToActor) || BuildContext.IsInspectingData())
194   Вызывает BuildContext.AddTranslator<UMassSceneComponentLocationToActorTranslator>()
```

<a id="sym-663789"></a>

## UMassAgentFeetLocationSyncTrait::BuildTemplate::__anon3bf5d6600302

Plugins/Runtime/MassGameplay/Source/MassActors/Private/MassAgentTraits.cpp, строка 157 · function

```
UMassAgentFeetLocationSyncTrait::BuildTemplate::__anon3bf5d6600302(UObject& Owner, FMassEntityView& EntityView, const EMassTranslationDirection CurrentDirection)
```

Лямбда AST · строки 157–183

```
156 Захват лямбды — [=]
158 Объявляет — AActor* AsActor = Cast<AActor>(&Owner);
159 Если (AsActor && AsActor->GetRootComponent())
161   Объявляет — USceneComponent* Component = AsActor->GetRootComponent();
162   Объявляет — FMassSceneComponentWrapperFragment& ComponentFragment = EntityView.GetFragmentData<FMassSceneComponentWrapperFragment>();
163   Записывает в ComponentFragment.Component значение Component
165   Объявляет — FTransformFragment& TransformFragment = EntityView.GetFragmentData<FTransformFragment>();
167   Вызывает REDIRECT_OBJECT_TO_VLOG(Component, &Owner)
168   Вызывает UE_VLOG_LOCATION(&Owner, LogMass, Log, Component->GetComponentLocation(), 30, FColor::Yellow, TEXT("Initial component location"))
169   Вызывает UE_VLOG_LOCATION(&Owner, LogMass, Log, TransformFragment.GetTransform().GetLocation(), 30, FColor::Red, TEXT("Initial entity location"))
172   Если (CurrentDirection == EMassTranslationDirection::MassToActor)
178   Иначе
180     Вызывает TransformFragment.GetMutableTransform().SetLocation(Component->GetComponentTransform().GetLocation() - FVector(0.f, 0.f, Component->Bounds.BoxExtent.Z))
```

<a id="sym-663790"></a>

## UMassCapsuleTransformToMassTranslator::UMassCapsuleTransformToMassTranslator

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCapsuleComponentTranslators.cpp, строка 15 · function

```
UMassCapsuleTransformToMassTranslator::UMassCapsuleTransformToMassTranslator()
```

AST · строки 15–24

```
16 Инициализирует — : EntityQuery(*this)
18 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
19 Вызывает RequiredTags.Add<FMassCapsuleTransformCopyToMassTag>()
20 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::SyncWorldToMass
23 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-663791"></a>

## UMassCapsuleTransformToMassTranslator::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCapsuleComponentTranslators.cpp, строка 26 · function

```
void UMassCapsuleTransformToMassTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 26–31

```
28 Вызывает AddRequiredTagsToQuery(EntityQuery)
29 Вызывает EntityQuery.AddRequirement<FCapsuleComponentWrapperFragment>(EMassFragmentAccess::ReadOnly)
30 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-663792"></a>

## UMassCapsuleTransformToMassTranslator::Execute

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCapsuleComponentTranslators.cpp, строка 33 · function

```
void UMassCapsuleTransformToMassTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 33–47

```
35 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const TConstArrayView<FCapsuleComponentWrapperFragment> CapsuleComponentList = Context.GetFragmentView<FCapsuleComponentWrapperFragment>(); const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>(); for (int i = 0; i < CapsuleComponentList.Num(); ++i) { if (const UCapsuleComponent* CapsuleComp = CapsuleComponentList[i].Component.Get()) { LocationList[i].GetMutableTransform() = CapsuleComp->GetComponentTransform(); } } })
```

<a id="sym-663793"></a>

## UMassCapsuleTransformToMassTranslator::Execute::__anon05f2c6830102

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCapsuleComponentTranslators.cpp, строка 36 · function

```
UMassCapsuleTransformToMassTranslator::Execute::__anon05f2c6830102(FMassExecutionContext& Context)
```

Лямбда AST · строки 36–46

```
35 Захват лямбды — [this]
37 Объявляет — const TConstArrayView<FCapsuleComponentWrapperFragment> CapsuleComponentList = Context.GetFragmentView<FCapsuleComponentWrapperFragment>();
38 Объявляет — const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>();
39 Цикл — for (int i = 0; i < CapsuleComponentList.Num(); ++i)
41   Если (const UCapsuleComponent* CapsuleComp = CapsuleComponentList[i].Component.Get())
43     Записывает в LocationList[i].GetMutableTransform() значение CapsuleComp->GetComponentTransform()
```

<a id="sym-663794"></a>

## UMassTransformToActorCapsuleTranslator::UMassTransformToActorCapsuleTranslator

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCapsuleComponentTranslators.cpp, строка 52 · function

```
UMassTransformToActorCapsuleTranslator::UMassTransformToActorCapsuleTranslator()
```

AST · строки 52–60

```
53 Инициализирует — : EntityQuery(*this)
55 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
56 Вызывает RequiredTags.Add<FMassCapsuleTransformCopyToActorTag>()
57 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::UpdateWorldFromMass
58 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::Movement)
59 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-663795"></a>

## UMassTransformToActorCapsuleTranslator::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCapsuleComponentTranslators.cpp, строка 62 · function

```
void UMassTransformToActorCapsuleTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 62–68

```
64 Вызывает AddRequiredTagsToQuery(EntityQuery)
65 Вызывает EntityQuery.AddRequirement<FCapsuleComponentWrapperFragment>(EMassFragmentAccess::ReadWrite)
66 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
67 Вызывает EntityQuery.RequireMutatingWorldAccess()
```

<a id="sym-663796"></a>

## UMassTransformToActorCapsuleTranslator::Execute

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCapsuleComponentTranslators.cpp, строка 70 · function

```
void UMassTransformToActorCapsuleTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 70–84

```
72 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const TArrayView<FCapsuleComponentWrapperFragment> CapsuleComponentList = Context.GetMutableFragmentView<FCapsuleComponentWrapperFragment>(); const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>(); for (int i = 0; i < CapsuleComponentList.Num(); ++i) { if (UCapsuleComponent* CapsuleComp = CapsuleComponentList[i].Component.Get()) { CapsuleComp->SetWorldTransform(LocationList[i].GetTransform(), /*bSweep=*/false); } } })
```

<a id="sym-663797"></a>

## UMassTransformToActorCapsuleTranslator::Execute::__anon05f2c6830202

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCapsuleComponentTranslators.cpp, строка 73 · function

```
UMassTransformToActorCapsuleTranslator::Execute::__anon05f2c6830202(FMassExecutionContext& Context)
```

Лямбда AST · строки 73–83

```
72 Захват лямбды — [this]
74 Объявляет — const TArrayView<FCapsuleComponentWrapperFragment> CapsuleComponentList = Context.GetMutableFragmentView<FCapsuleComponentWrapperFragment>();
75 Объявляет — const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>();
76 Цикл — for (int i = 0; i < CapsuleComponentList.Num(); ++i)
78   Если (UCapsuleComponent* CapsuleComp = CapsuleComponentList[i].Component.Get())
80     Вызывает CapsuleComp->SetWorldTransform(LocationList[i].GetTransform(), /*bSweep=*/false)
```

<a id="sym-663798"></a>

## UMassCharacterMovementToMassTranslator::UMassCharacterMovementToMassTranslator

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCharacterMovementTranslators.cpp, строка 18 · function

```
UMassCharacterMovementToMassTranslator::UMassCharacterMovementToMassTranslator()
```

AST · строки 18–25

```
19 Инициализирует — : EntityQuery(*this)
21 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
22 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::SyncWorldToMass
23 Вызывает RequiredTags.Add<FMassCharacterMovementCopyToMassTag>()
24 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-663799"></a>

## UMassCharacterMovementToMassTranslator::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCharacterMovementTranslators.cpp, строка 27 · function

```
void UMassCharacterMovementToMassTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 27–33

```
29 Вызывает AddRequiredTagsToQuery(EntityQuery)
30 Вызывает EntityQuery.AddRequirement<FCharacterMovementComponentWrapperFragment>(EMassFragmentAccess::ReadOnly)
31 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadWrite)
32 Вызывает EntityQuery.AddRequirement<FMassVelocityFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-663800"></a>

## UMassCharacterMovementToMassTranslator::Execute

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCharacterMovementTranslators.cpp, строка 35 · function

```
void UMassCharacterMovementToMassTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 35–53

```
37 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const TConstArrayView<FCharacterMovementComponentWrapperFragment> ComponentList = Context.GetFragmentView<FCharacterMovementComponentWrapperFragment>(); const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>(); const TArrayView<FMassVelocityFragment> VelocityList = Context.GetMutableFragmentView<FMassVelocityFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { if (const UCharacterMovementComponent* AsMovementComponent = ComponentList[EntityIt].Component.Get()) { LocationList[EntityIt].GetMutableTransform().SetLocation(AsMovementComponent->GetActorNavLocation()); VelocityList[EntityIt].Value = AsMovementComponent->Velocity; } } })
```

<a id="sym-663801"></a>

## UMassCharacterMovementToMassTranslator::Execute::__anon332cb87b0102

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCharacterMovementTranslators.cpp, строка 38 · function

```
UMassCharacterMovementToMassTranslator::Execute::__anon332cb87b0102(FMassExecutionContext& Context)
```

Лямбда AST · строки 38–52

```
37 Захват лямбды — [this]
39 Объявляет — const TConstArrayView<FCharacterMovementComponentWrapperFragment> ComponentList = Context.GetFragmentView<FCharacterMovementComponentWrapperFragment>();
40 Объявляет — const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>();
41 Объявляет — const TArrayView<FMassVelocityFragment> VelocityList = Context.GetMutableFragmentView<FMassVelocityFragment>();
43 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
45   Если (const UCharacterMovementComponent* AsMovementComponent = ComponentList[EntityIt].Component.Get())
47     Вызывает LocationList[EntityIt].GetMutableTransform().SetLocation(AsMovementComponent->GetActorNavLocation())
49     Записывает в VelocityList[EntityIt].Value значение AsMovementComponent->Velocity
```

<a id="sym-663802"></a>

## UMassCharacterMovementToActorTranslator::UMassCharacterMovementToActorTranslator

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCharacterMovementTranslators.cpp, строка 58 · function

```
UMassCharacterMovementToActorTranslator::UMassCharacterMovementToActorTranslator()
```

AST · строки 58–66

```
59 Инициализирует — : EntityQuery(*this)
61 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
62 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::UpdateWorldFromMass
63 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::Movement)
64 Вызывает RequiredTags.Add<FMassCharacterMovementCopyToActorTag>()
65 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-663803"></a>

## UMassCharacterMovementToActorTranslator::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCharacterMovementTranslators.cpp, строка 68 · function

```
void UMassCharacterMovementToActorTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 68–73

```
70 Вызывает AddRequiredTagsToQuery(EntityQuery)
71 Вызывает EntityQuery.AddRequirement<FCharacterMovementComponentWrapperFragment>(EMassFragmentAccess::ReadWrite)
72 Вызывает EntityQuery.AddRequirement<FMassVelocityFragment>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-663804"></a>

## UMassCharacterMovementToActorTranslator::Execute

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCharacterMovementTranslators.cpp, строка 75 · function

```
void UMassCharacterMovementToActorTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 75–90

```
77 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const TArrayView<FCharacterMovementComponentWrapperFragment> ComponentList = Context.GetMutableFragmentView<FCharacterMovementComponentWrapperFragment>(); const TConstArrayView<FMassVelocityFragment> VelocityList = Context.GetFragmentView<FMassVelocityFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { if (UCharacterMovementComponent* AsMovementComponent = ComponentList[EntityIt].Component.Get()) { AsMovementComponent->RequestDirectMove(VelocityList[EntityIt].Value, /*bForceMaxSpeed=*/false); } } })
```

<a id="sym-663805"></a>

## UMassCharacterMovementToActorTranslator::Execute::__anon332cb87b0202

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCharacterMovementTranslators.cpp, строка 78 · function

```
UMassCharacterMovementToActorTranslator::Execute::__anon332cb87b0202(FMassExecutionContext& Context)
```

Лямбда AST · строки 78–89

```
77 Захват лямбды — [this]
79 Объявляет — const TArrayView<FCharacterMovementComponentWrapperFragment> ComponentList = Context.GetMutableFragmentView<FCharacterMovementComponentWrapperFragment>();
80 Объявляет — const TConstArrayView<FMassVelocityFragment> VelocityList = Context.GetFragmentView<FMassVelocityFragment>();
82 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
84   Если (UCharacterMovementComponent* AsMovementComponent = ComponentList[EntityIt].Component.Get())
86     Вызывает AsMovementComponent->RequestDirectMove(VelocityList[EntityIt].Value, /*bForceMaxSpeed=*/false)
```

<a id="sym-663806"></a>

## UMassCharacterOrientationToMassTranslator::UMassCharacterOrientationToMassTranslator

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCharacterMovementTranslators.cpp, строка 95 · function

```
UMassCharacterOrientationToMassTranslator::UMassCharacterOrientationToMassTranslator()
```

AST · строки 95–102

```
96 Инициализирует — : EntityQuery(*this)
98 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
99 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::SyncWorldToMass
100 Вызывает RequiredTags.Add<FMassCharacterOrientationCopyToMassTag>()
101 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-663807"></a>

## UMassCharacterOrientationToMassTranslator::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCharacterMovementTranslators.cpp, строка 104 · function

```
void UMassCharacterOrientationToMassTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 104–109

```
106 Вызывает AddRequiredTagsToQuery(EntityQuery)
107 Вызывает EntityQuery.AddRequirement<FCharacterMovementComponentWrapperFragment>(EMassFragmentAccess::ReadOnly)
108 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-663808"></a>

## UMassCharacterOrientationToMassTranslator::Execute

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCharacterMovementTranslators.cpp, строка 111 · function

```
void UMassCharacterOrientationToMassTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 111–129

```
113 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const TConstArrayView<FCharacterMovementComponentWrapperFragment> ComponentList = Context.GetFragmentView<FCharacterMovementComponentWrapperFragment>(); const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { if (const UCharacterMovementComponent* AsMovementComponent = ComponentList[EntityIt].Component.Get()) { if (AsMovementComponent->UpdatedComponent != nullptr) { LocationList[EntityIt].GetMutableTransform().SetRotation(AsMovementComponent->UpdatedComponent->GetComponentTransform().GetRotation()); } } } })
```

<a id="sym-663809"></a>

## UMassCharacterOrientationToMassTranslator::Execute::__anon332cb87b0302

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCharacterMovementTranslators.cpp, строка 114 · function

```
UMassCharacterOrientationToMassTranslator::Execute::__anon332cb87b0302(FMassExecutionContext& Context)
```

Лямбда AST · строки 114–128

```
113 Захват лямбды — [this]
115 Объявляет — const TConstArrayView<FCharacterMovementComponentWrapperFragment> ComponentList = Context.GetFragmentView<FCharacterMovementComponentWrapperFragment>();
116 Объявляет — const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>();
118 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
120   Если (const UCharacterMovementComponent* AsMovementComponent = ComponentList[EntityIt].Component.Get())
122     Если (AsMovementComponent->UpdatedComponent != nullptr)
124       Вызывает LocationList[EntityIt].GetMutableTransform().SetRotation(AsMovementComponent->UpdatedComponent->GetComponentTransform().GetRotation())
```

<a id="sym-663810"></a>

## UMassCharacterOrientationToActorTranslator::UMassCharacterOrientationToActorTranslator

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCharacterMovementTranslators.cpp, строка 134 · function

```
UMassCharacterOrientationToActorTranslator::UMassCharacterOrientationToActorTranslator()
```

AST · строки 134–142

```
135 Инициализирует — : EntityQuery(*this)
137 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
138 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::UpdateWorldFromMass
139 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::Movement)
140 Вызывает RequiredTags.Add<FMassCharacterOrientationCopyToActorTag>()
141 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-663811"></a>

## UMassCharacterOrientationToActorTranslator::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCharacterMovementTranslators.cpp, строка 144 · function

```
void UMassCharacterOrientationToActorTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 144–150

```
146 Вызывает AddRequiredTagsToQuery(EntityQuery)
147 Вызывает EntityQuery.AddRequirement<FCharacterMovementComponentWrapperFragment>(EMassFragmentAccess::ReadWrite)
148 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
149 Вызывает EntityQuery.RequireMutatingWorldAccess()
```

<a id="sym-663812"></a>

## UMassCharacterOrientationToActorTranslator::Execute

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCharacterMovementTranslators.cpp, строка 152 · function

```
void UMassCharacterOrientationToActorTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 152–172

```
154 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const TArrayView<FCharacterMovementComponentWrapperFragment> ComponentList = Context.GetMutableFragmentView<FCharacterMovementComponentWrapperFragment>(); const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { if (UCharacterMovementComponent* AsMovementComponent = ComponentList[EntityIt].Component.Get()) { if (AsMovementComponent->UpdatedComponent != nullptr) { const FTransformFragment& Transform = TransformList[EntityIt]; AsMovementComponent->bOrientRotationToMovement = false; AsMovementComponent->UpdatedComponent->SetWorldRotation(Transform.GetTransform().GetRotation()); } } } })
```

<a id="sym-663813"></a>

## UMassCharacterOrientationToActorTranslator::Execute::__anon332cb87b0402

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassCharacterMovementTranslators.cpp, строка 155 · function

```
UMassCharacterOrientationToActorTranslator::Execute::__anon332cb87b0402(FMassExecutionContext& Context)
```

Лямбда AST · строки 155–171

```
154 Захват лямбды — [this]
156 Объявляет — const TArrayView<FCharacterMovementComponentWrapperFragment> ComponentList = Context.GetMutableFragmentView<FCharacterMovementComponentWrapperFragment>();
157 Объявляет — const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>();
159 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
161   Если (UCharacterMovementComponent* AsMovementComponent = ComponentList[EntityIt].Component.Get())
163     Если (AsMovementComponent->UpdatedComponent != nullptr)
165       Объявляет — const FTransformFragment& Transform = TransformList[EntityIt];
166       Записывает в AsMovementComponent->bOrientRotationToMovement значение false
167       Вызывает AsMovementComponent->UpdatedComponent->SetWorldRotation(Transform.GetTransform().GetRotation())
```

<a id="sym-663814"></a>

## UMassSceneComponentLocationToMassTranslator::UMassSceneComponentLocationToMassTranslator

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassSceneComponentLocationTranslator.cpp, строка 13 · function

```
UMassSceneComponentLocationToMassTranslator::UMassSceneComponentLocationToMassTranslator()
```

AST · строки 13–20

```
14 Инициализирует — : EntityQuery(*this)
16 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
17 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::SyncWorldToMass
18 Вызывает RequiredTags.Add<FMassSceneComponentLocationCopyToMassTag>()
19 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-663815"></a>

## UMassSceneComponentLocationToMassTranslator::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassSceneComponentLocationTranslator.cpp, строка 22 · function

```
void UMassSceneComponentLocationToMassTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 22–27

```
24 Вызывает AddRequiredTagsToQuery(EntityQuery)
25 Вызывает EntityQuery.AddRequirement<FMassSceneComponentWrapperFragment>(EMassFragmentAccess::ReadOnly)
26 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-663816"></a>

## UMassSceneComponentLocationToMassTranslator::Execute

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassSceneComponentLocationTranslator.cpp, строка 29 · function

```
void UMassSceneComponentLocationToMassTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 29–44

```
31 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const TConstArrayView<FMassSceneComponentWrapperFragment> ComponentList = Context.GetFragmentView<FMassSceneComponentWrapperFragment>(); const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { if (const USceneComponent* AsComponent = ComponentList[EntityIt].Component.Get()) { LocationList[EntityIt].GetMutableTransform().SetLocation(AsComponent->GetComponentTransform().GetLocation() - FVector(0.f, 0.f, AsComponent->Bounds.BoxExtent.Z)); } } })
```

<a id="sym-663817"></a>

## UMassSceneComponentLocationToMassTranslator::Execute::__anon7891570a0102

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassSceneComponentLocationTranslator.cpp, строка 32 · function

```
UMassSceneComponentLocationToMassTranslator::Execute::__anon7891570a0102(FMassExecutionContext& Context)
```

Лямбда AST · строки 32–43

```
31 Захват лямбды — [this]
33 Объявляет — const TConstArrayView<FMassSceneComponentWrapperFragment> ComponentList = Context.GetFragmentView<FMassSceneComponentWrapperFragment>();
34 Объявляет — const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>();
36 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
38   Если (const USceneComponent* AsComponent = ComponentList[EntityIt].Component.Get())
40     Вызывает LocationList[EntityIt].GetMutableTransform().SetLocation(AsComponent->GetComponentTransform().GetLocation() - FVector(0.f, 0.f, AsComponent->Bounds.BoxExtent.Z))
```

<a id="sym-663818"></a>

## UMassSceneComponentLocationToActorTranslator::UMassSceneComponentLocationToActorTranslator

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassSceneComponentLocationTranslator.cpp, строка 49 · function

```
UMassSceneComponentLocationToActorTranslator::UMassSceneComponentLocationToActorTranslator()
```

AST · строки 49–57

```
50 Инициализирует — : EntityQuery(*this)
52 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
53 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::UpdateWorldFromMass
54 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::Movement)
55 Вызывает RequiredTags.Add<FMassSceneComponentLocationCopyToActorTag>()
56 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-663819"></a>

## UMassSceneComponentLocationToActorTranslator::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassSceneComponentLocationTranslator.cpp, строка 59 · function

```
void UMassSceneComponentLocationToActorTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 59–65

```
61 Вызывает AddRequiredTagsToQuery(EntityQuery)
62 Вызывает EntityQuery.AddRequirement<FMassSceneComponentWrapperFragment>(EMassFragmentAccess::ReadOnly)
63 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadWrite)
64 Вызывает EntityQuery.RequireMutatingWorldAccess()
```

<a id="sym-663820"></a>

## UMassSceneComponentLocationToActorTranslator::Execute

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassSceneComponentLocationTranslator.cpp, строка 67 · function

```
void UMassSceneComponentLocationToActorTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 67–82

```
69 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const TConstArrayView<FMassSceneComponentWrapperFragment> ComponentList = Context.GetFragmentView<FMassSceneComponentWrapperFragment>(); const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { if (USceneComponent* AsComponent = ComponentList[EntityIt].Component.Get()) { AsComponent->SetWorldLocation(LocationList[EntityIt].GetTransform().GetLocation() + FVector(0.f, 0.f, AsComponent->Bounds.BoxExtent.Z)); } } })
```

<a id="sym-663821"></a>

## UMassSceneComponentLocationToActorTranslator::Execute::__anon7891570a0202

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassSceneComponentLocationTranslator.cpp, строка 70 · function

```
UMassSceneComponentLocationToActorTranslator::Execute::__anon7891570a0202(FMassExecutionContext& Context)
```

Лямбда AST · строки 70–81

```
69 Захват лямбды — [this]
71 Объявляет — const TConstArrayView<FMassSceneComponentWrapperFragment> ComponentList = Context.GetFragmentView<FMassSceneComponentWrapperFragment>();
72 Объявляет — const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>();
74 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
76   Если (USceneComponent* AsComponent = ComponentList[EntityIt].Component.Get())
78     Вызывает AsComponent->SetWorldLocation(LocationList[EntityIt].GetTransform().GetLocation() + FVector(0.f, 0.f, AsComponent->Bounds.BoxExtent.Z))
```

<a id="sym-663822"></a>

## UMassSceneComponentVelocityToMassTranslator::UMassSceneComponentVelocityToMassTranslator

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassSceneComponentVelocityTranslator.cpp, строка 15 · function

```
UMassSceneComponentVelocityToMassTranslator::UMassSceneComponentVelocityToMassTranslator()
```

AST · строки 15–21

```
16 Инициализирует — : EntityQuery(*this)
18 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
19 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::SyncWorldToMass
20 Вызывает RequiredTags.Add<FMassSceneComponentVelocityCopyToMassTag>()
```

<a id="sym-663823"></a>

## UMassSceneComponentVelocityToMassTranslator::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassSceneComponentVelocityTranslator.cpp, строка 23 · function

```
void UMassSceneComponentVelocityToMassTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 23–28

```
25 Вызывает AddRequiredTagsToQuery(EntityQuery)
26 Вызывает EntityQuery.AddRequirement<FMassSceneComponentWrapperFragment>(EMassFragmentAccess::ReadOnly)
27 Вызывает EntityQuery.AddRequirement<FMassVelocityFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-663824"></a>

## UMassSceneComponentVelocityToMassTranslator::Execute

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassSceneComponentVelocityTranslator.cpp, строка 30 · function

```
void UMassSceneComponentVelocityToMassTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 30–45

```
32 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const TConstArrayView<FMassSceneComponentWrapperFragment> ComponentList = Context.GetFragmentView<FMassSceneComponentWrapperFragment>(); const TArrayView<FMassVelocityFragment> VelocityList = Context.GetMutableFragmentView<FMassVelocityFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { if (const USceneComponent* AsComponent = ComponentList[EntityIt].Component.Get()) { VelocityList[EntityIt].Value = AsComponent->GetComponentVelocity(); } } })
```

<a id="sym-663825"></a>

## UMassSceneComponentVelocityToMassTranslator::Execute::__anon13bfe1c00102

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassSceneComponentVelocityTranslator.cpp, строка 33 · function

```
UMassSceneComponentVelocityToMassTranslator::Execute::__anon13bfe1c00102(FMassExecutionContext& Context)
```

Лямбда AST · строки 33–44

```
32 Захват лямбды — [this]
34 Объявляет — const TConstArrayView<FMassSceneComponentWrapperFragment> ComponentList = Context.GetFragmentView<FMassSceneComponentWrapperFragment>();
35 Объявляет — const TArrayView<FMassVelocityFragment> VelocityList = Context.GetMutableFragmentView<FMassVelocityFragment>();
37 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
39   Если (const USceneComponent* AsComponent = ComponentList[EntityIt].Component.Get())
41     Записывает в VelocityList[EntityIt].Value значение AsComponent->GetComponentVelocity()
```

<a id="sym-663826"></a>

## UMassTranslator_BehaviorTree::UMassTranslator_BehaviorTree

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassTranslators_BehaviorTree.cpp, строка 9 · function

```
UMassTranslator_BehaviorTree::UMassTranslator_BehaviorTree()
```

AST · строки 9–13

```
10 Инициализирует — : EntityQuery(*this)
12 Записывает в bAutoRegisterWithProcessingPhases значение false
```

<a id="sym-663827"></a>

## UMassTranslator_BehaviorTree::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassActors/Private/Translators/MassTranslators_BehaviorTree.cpp, строка 15 · function

```
void UMassTranslator_BehaviorTree::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 15–18

```
17 Вызывает EntityQuery.AddRequirement<FDataFragment_BehaviorTreeComponentWrapper>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-663828"></a>

## IMassActorsModule::Get

Plugins/Runtime/MassGameplay/Source/MassActors/Public/IMassActorsModule.h, строка 25 · function

```
IMassActorsModule & IMassActorsModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IMassActorsModule>( "MassActors" )
```

<a id="sym-663829"></a>

## IMassActorsModule::IsAvailable

Plugins/Runtime/MassGameplay/Source/MassActors/Public/IMassActorsModule.h, строка 35 · function

```
bool IMassActorsModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "MassActors" )
```

<a id="sym-663830"></a>

## UE::MassActor::AddEntityTagToActor

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorHelper.h, строка 16 · prototype

```
bool UE::MassActor::AddEntityTagToActor(const AActor & Actor,const UScriptStruct & TagType)
```

[Разбор связанной реализации](symbols-0664.md#sym-663684)

Комментарий исходника

```
Finds the entity associated with Actor and adds TagType to it,
@return true if successful, false otherwise (see log for details)
```

<a id="sym-663831"></a>

## UE::MassActor::AddEntityTagToActor

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorHelper.h, строка 23 · function

```
bool UE::MassActor::AddEntityTagToActor(const AActor & Actor)
```

AST · строки 23–27

```
25 Операция — static_assert(UE::Mass::CTag<TagType>, "Given struct doesn't represent a valid tag type.");
26 Возвращает AddEntityTagToActor(Actor, *TagType::StaticStruct())
```

<a id="sym-663832"></a>

## UE::MassActor::RemoveEntityTagFromActor

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorHelper.h, строка 33 · prototype

```
bool UE::MassActor::RemoveEntityTagFromActor(const AActor & Actor,const UScriptStruct & TagType)
```

[Разбор связанной реализации](symbols-0664.md#sym-663685)

Комментарий исходника

```
Finds the entity associated with Actor and remove TagType from its composition
@return true if successful, false otherwise (see log for details)
```

<a id="sym-663833"></a>

## UE::MassActor::RemoveEntityTagFromActor

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorHelper.h, строка 40 · function

```
bool UE::MassActor::RemoveEntityTagFromActor(const AActor & Actor)
```

AST · строки 40–44

```
42 Операция — static_assert(UE::Mass::CTag<TagType>, "Given struct doesn't represent a valid tag type.");
43 Возвращает RemoveEntityTagFromActor(Actor, *TagType::StaticStruct())
```

<a id="sym-663834"></a>

## IMassActorPoolableInterface::CanBePooled

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorPoolableInterface.h, строка 23 · prototype

```
UE_API bool IMassActorPoolableInterface::CanBePooled()
```

Явное объявление · строки 23–23

```
23 Событие IMassActorPoolableInterface::CanBePooled допускает переопределение в Blueprint. Нативная точка реализации — CanBePooled_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-663835"></a>

## IMassActorPoolableInterface::PrepareForPooling

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorPoolableInterface.h, строка 26 · prototype

```
UE_API void IMassActorPoolableInterface::PrepareForPooling()
```

Явное объявление · строки 26–26

```
26 Событие IMassActorPoolableInterface::PrepareForPooling допускает переопределение в Blueprint. Нативная точка реализации — PrepareForPooling_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-663836"></a>

## IMassActorPoolableInterface::PrepareForGame

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorPoolableInterface.h, строка 29 · prototype

```
UE_API void IMassActorPoolableInterface::PrepareForGame()
```

Явное объявление · строки 29–29

```
29 Событие IMassActorPoolableInterface::PrepareForGame допускает переопределение в Blueprint. Нативная точка реализации — PrepareForGame_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-663837"></a>

## FMassActorSpawnRequestHandle::FMassActorSpawnRequestHandle

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 33 · prototype

```
FMassActorSpawnRequestHandle::FMassActorSpawnRequestHandle()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-663838"></a>

## FMassActorSpawnRequestHandle::FMassActorSpawnRequestHandle

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 36 · function

```
FMassActorSpawnRequestHandle::FMassActorSpawnRequestHandle(const int32 InIndex,const uint32 InSerialNumber)
```

AST · строки 36–38

```
36 Инициализирует — : FIndexedHandleBase(InIndex, InSerialNumber)
37 Пустое тело функции.
```

<a id="sym-663839"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 45 · prototype

```
DECLARE_DELEGATE_TwoParams(FMassActorPreSpawnDelegate,const FMassActorSpawnRequestHandle & SpawnRequestHandle,FConstStructView SpawnRequest)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (FMassActorPreSpawnDelegate,const FMassActorSpawnRequestHandle & SpawnRequestHandle,FConstStructView SpawnRequest). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-663840"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 51 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(EMassActorSpawnRequestAction,FMassActorPostSpawnDelegate,const FMassActorSpawnRequestHandle & SpawnRequestHandle,FConstStructView SpawnRequest)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (EMassActorSpawnRequestAction,FMassActorPostSpawnDelegate,const FMassActorSpawnRequestHandle & SpawnRequestHandle,FConstStructView SpawnRequest). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-663841"></a>

## FMassActorSpawnRequest::Reset

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 110 · function

```
void FMassActorSpawnRequest::Reset()
```

AST · строки 110–121

```
112 Записывает в MassAgent значение FMassEntityHandle()
113 Записывает в Template значение nullptr
114 Записывает в Priority значение MAX_FLT
115 Вызывает ActorPreSpawnDelegate.Unbind()
116 Вызывает ActorPostSpawnDelegate.Unbind()
117 Записывает в SpawnStatus значение ESpawnRequestStatus::None
118 Записывает в SpawnedActor значение nullptr
119 Записывает в SerialNumber значение 0
120 Записывает в RequestedTime значение 0.0f
```

<a id="sym-663842"></a>

## FMassActorSpawnRequest::IsFinished

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 123 · function

```
bool FMassActorSpawnRequest::IsFinished() const
```

AST · строки 123–123

```
123 Возвращает SpawnStatus == ESpawnRequestStatus::Failed || SpawnStatus == ESpawnRequestStatus::Succeeded
```

<a id="sym-663843"></a>

## UMassActorSpawnerSubsystem::Initialize

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 136 · prototype

```
void UMassActorSpawnerSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0664.md#sym-663703)

Комментарий исходника

```
USubsystem BEGIN
```

<a id="sym-663844"></a>

## UMassActorSpawnerSubsystem::Deinitialize

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 137 · prototype

```
void UMassActorSpawnerSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0664.md#sym-663704)

<a id="sym-663845"></a>

## UMassActorSpawnerSubsystem::AddReferencedObjects

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 141 · prototype

```
void UMassActorSpawnerSubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0664.md#sym-663707)

<a id="sym-663846"></a>

## UMassActorSpawnerSubsystem::RequestActorSpawn

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 149 · function

```
FMassActorSpawnRequestHandle UMassActorSpawnerSubsystem::RequestActorSpawn(const T & InSpawnRequest)
```

AST · строки 149–152

```
151 Возвращает RequestActorSpawnInternal(FConstStructView::Make(InSpawnRequest))
```

<a id="sym-663847"></a>

## UMassActorSpawnerSubsystem::ProcessSpawnRequest

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 160 · prototype

```
ESpawnRequestStatus UMassActorSpawnerSubsystem::ProcessSpawnRequest(const FMassActorSpawnRequestHandle SpawnRequestHandle)
```

[Разбор связанной реализации](symbols-0664.md#sym-663699)

Комментарий исходника

```
Process a valid spawn request indicated by given handle. Can be used to force instant-spawn of an actor provided 
a valid handle is obtained by calling RequestActorSpawn first. 
@return indicates the status of processed spawn request, with ESpawnRequestStatus::None indicating that "something 
went wrong" and spawning request has not been processed.
```

<a id="sym-663848"></a>

## UMassActorSpawnerSubsystem::ProcessSpawnRequest

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 165 · prototype

```
ESpawnRequestStatus UMassActorSpawnerSubsystem::ProcessSpawnRequest(const FMassActorSpawnRequestHandle SpawnRequestHandle,FStructView SpawnRequestView,FMassActorSpawnRequest & SpawnRequest)
```

[Разбор связанной реализации](symbols-0664.md#sym-663700)

Комментарий исходника

```
Similar to the other ProcessSpawnRequest flavor, but with SpawnRequestView and SpawnRequest already provided.
```

<a id="sym-663849"></a>

## UMassActorSpawnerSubsystem::RetryActorSpawnRequest

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 170 · prototype

```
void UMassActorSpawnerSubsystem::RetryActorSpawnRequest(const FMassActorSpawnRequestHandle SpawnRequestHandle)
```

[Разбор связанной реализации](symbols-0664.md#sym-663688)

Комментарий исходника

```
Retries a failed spawn request
@param SpawnRequestHandle the spawn request handle to retry
```

<a id="sym-663850"></a>

## UMassActorSpawnerSubsystem::RemoveActorSpawnRequest

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 179 · prototype

```
bool UMassActorSpawnerSubsystem::RemoveActorSpawnRequest(FMassActorSpawnRequestHandle & SpawnRequestHandle)
```

[Разбор связанной реализации](symbols-0664.md#sym-663689)

Комментарий исходника

```
Removes a spawn request
The only time a spawn request cannot be removed is when its state is processing
Also spawn requests are auto removed if you provided a spawn delegate after it was being executed.
@param SpawnRequestHandle [IN/OUT] the spawn request handle to remove
@return true if successfully removed the request
```

<a id="sym-663851"></a>

## UMassActorSpawnerSubsystem::GetSpawnRequest

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 187 · function

```
const T & UMassActorSpawnerSubsystem::GetSpawnRequest(const FMassActorSpawnRequestHandle SpawnRequestHandle) const
```

Границы Ctags · строки 187–192

```
189 Вызывает check(SpawnRequestHandleManager.IsValidHandle(SpawnRequestHandle))
190 Вызывает check(SpawnRequests.IsValidIndex(SpawnRequestHandle.GetIndex()))
191 Возвращает SpawnRequests[SpawnRequestHandle.GetIndex()].Get<T>()
```

<a id="sym-663852"></a>

## UMassActorSpawnerSubsystem::GetMutableSpawnRequest

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 200 · function

```
T & UMassActorSpawnerSubsystem::GetMutableSpawnRequest(const FMassActorSpawnRequestHandle SpawnRequestHandle)
```

Границы Ctags · строки 200–205

```
202 Вызывает check(SpawnRequestHandleManager.IsValidHandle(SpawnRequestHandle))
203 Вызывает check(SpawnRequests.IsValidIndex(SpawnRequestHandle.GetIndex()))
204 Возвращает SpawnRequests[SpawnRequestHandle.GetIndex()].GetMutable<T>()
```

<a id="sym-663853"></a>

## UMassActorSpawnerSubsystem::IsSpawnRequestHandleValid

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 207 · function

```
bool UMassActorSpawnerSubsystem::IsSpawnRequestHandleValid(const FMassActorSpawnRequestHandle SpawnRequestHandle) const
```

Возвращает результат SpawnRequestHandleManager.IsValidHandle с аргументами SpawnRequestHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает SpawnRequestHandleManager.IsValidHandle(SpawnRequestHandle)
```

<a id="sym-663854"></a>

## UMassActorSpawnerSubsystem::IsHandleReleased

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 217 · function

```
bool UMassActorSpawnerSubsystem::IsHandleReleased(const FMassActorSpawnRequestHandle SpawnRequestHandle) const
```

AST · строки 217–222

```
219 Возвращает IsSpawnRequestHandleValid(SpawnRequestHandle) == false && SpawnRequestHandleManager.GetHandles().IsValidIndex(SpawnRequestHandle.GetIndex()) && SpawnRequestHandleManager.GetHandles()[SpawnRequestHandle.GetIndex()].IsValid() == false
```

<a id="sym-663855"></a>

## UMassActorSpawnerSubsystem::DestroyActor

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 229 · prototype

```
void UMassActorSpawnerSubsystem::DestroyActor(AActor * Actor,bool bImmediate=false)
```

[Разбор связанной реализации](symbols-0664.md#sym-663691)

Комментарий исходника

```
Destroy an actor 
@param Actor to destroy
@param bImmediate to do the destruction immediately, otherwise will be queued up for later
```

<a id="sym-663856"></a>

## UMassActorSpawnerSubsystem::EnableActorPooling

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 231 · prototype

```
void UMassActorSpawnerSubsystem::EnableActorPooling()
```

[Разбор связанной реализации](symbols-0664.md#sym-663708)

<a id="sym-663857"></a>

## UMassActorSpawnerSubsystem::DisableActorPooling

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 232 · prototype

```
void UMassActorSpawnerSubsystem::DisableActorPooling()
```

[Разбор связанной реализации](symbols-0664.md#sym-663709)

<a id="sym-663858"></a>

## UMassActorSpawnerSubsystem::IsActorPoolingEnabled

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 233 · prototype

```
bool UMassActorSpawnerSubsystem::IsActorPoolingEnabled()
```

[Разбор связанной реализации](symbols-0664.md#sym-663710)

<a id="sym-663859"></a>

## UMassActorSpawnerSubsystem::ReleaseAllResources

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 235 · prototype

```
void UMassActorSpawnerSubsystem::ReleaseAllResources()
```

[Разбор связанной реализации](symbols-0664.md#sym-663711)

<a id="sym-663860"></a>

## UMassActorSpawnerSubsystem::ConditionalDestroyActor

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 242 · prototype

```
void UMassActorSpawnerSubsystem::ConditionalDestroyActor(UWorld & World,AActor & ActorToDestroy)
```

[Разбор связанной реализации](symbols-0664.md#sym-663690)

Комментарий исходника

```
Provides consistent way of conditional destroying Actor within World. The actual destruction depends on Actor's state
and whether it belongs to World
```

<a id="sym-663861"></a>

## UMassActorSpawnerSubsystem::OnPrePhysicsPhaseStarted

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 245 · prototype

```
void UMassActorSpawnerSubsystem::OnPrePhysicsPhaseStarted(const float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0664.md#sym-663705)

Комментарий исходника

```
Called at the start of the PrePhysics mass processing phase and calls ProcessPendingSpawningRequest
```

<a id="sym-663862"></a>

## UMassActorSpawnerSubsystem::OnPrePhysicsPhaseFinished

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 248 · prototype

```
void UMassActorSpawnerSubsystem::OnPrePhysicsPhaseFinished(const float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0664.md#sym-663706)

Комментарий исходника

```
Called at the end of the PrePhysics mass processing phase and calls ProcessPendingDestruction
```

<a id="sym-663863"></a>

## UMassActorSpawnerSubsystem::GetNextRequestToSpawn

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 259 · prototype

```
FMassActorSpawnRequestHandle UMassActorSpawnerSubsystem::GetNextRequestToSpawn(int32 & InOutHandleIndex) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663694)

Комментарий исходника

```
Retrieve what would be the next best spawning request to spawn, can be overridden to have different logic
 Default implementation is the first valid request in the list, no interesting logic yet
 @param InOutHandleIndex used to start the search in subsequent locations. Also the index ensures the same handle 
   won't get returned twice in a row. InOutHandleIndex being INDEX_NONE indicates this is the first run, so all 
   handles are to be considered. If it's a  valid index then we iterate all but one to not even consider the 
   handle indicated by InOutHandleIndex.
 @return the next best handle to spawn.
```

<a id="sym-663864"></a>

## UMassActorSpawnerSubsystem::ProcessSpawnRequestImpl

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 271 · prototype

```
ESpawnRequestStatus UMassActorSpawnerSubsystem::ProcessSpawnRequestImpl(const FSpawnArgs & Args)
```

[Разбор связанной реализации](symbols-0664.md#sym-663701)

<a id="sym-663865"></a>

## UMassActorSpawnerSubsystem::SpawnOrRetrieveFromPool

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 272 · prototype

```
ESpawnRequestStatus UMassActorSpawnerSubsystem::SpawnOrRetrieveFromPool(const FSpawnArgs & Args)
```

[Разбор связанной реализации](symbols-0664.md#sym-663695)

<a id="sym-663866"></a>

## UMassActorSpawnerSubsystem::SpawnOrRetrieveFromPool

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 275 · function

```
ESpawnRequestStatus UMassActorSpawnerSubsystem::SpawnOrRetrieveFromPool(FConstStructView SpawnRequestView,TObjectPtr<AActor> & OutSpawnedActor)
```

AST · строки 275–278

```
277 Возвращает ESpawnRequestStatus::Failed
```

<a id="sym-663867"></a>

## UMassActorSpawnerSubsystem::SpawnActor

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 281 · prototype

```
ESpawnRequestStatus UMassActorSpawnerSubsystem::SpawnActor(const FSpawnArgs & Args,FActorSpawnParameters & InOutSpawnParameters) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663697)

Комментарий исходника

```
Actual code that will spawn the actor, overridable by subclass if need to be.
```

<a id="sym-663868"></a>

## UMassActorSpawnerSubsystem::SpawnActor

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 284 · function

```
ESpawnRequestStatus UMassActorSpawnerSubsystem::SpawnActor(FConstStructView SpawnRequestView,TObjectPtr<AActor> & OutSpawnedActor,FActorSpawnParameters & InOutSpawnParameters) const
```

AST · строки 284–287

```
286 Возвращает ESpawnRequestStatus::Failed
```

<a id="sym-663869"></a>

## UMassActorSpawnerSubsystem::FindActorByName

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 289 · prototype

```
TObjectPtr<AActor> UMassActorSpawnerSubsystem::FindActorByName(const FName ActorName,ULevel * OverrideLevel) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663696)

<a id="sym-663870"></a>

## UMassActorSpawnerSubsystem::ProcessPendingSpawningRequest

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 293 · prototype

```
void UMassActorSpawnerSubsystem::ProcessPendingSpawningRequest(const double MaxTimeSlicePerTick)
```

[Разбор связанной реализации](symbols-0664.md#sym-663698)

Комментарий исходника

```
Go through the spawning request and spawn them until we reach the budget 
@param MaxTimeSlicePerTick is the budget in seconds allowed to do spawning
```

<a id="sym-663871"></a>

## UMassActorSpawnerSubsystem::ProcessPendingDestruction

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 297 · prototype

```
void UMassActorSpawnerSubsystem::ProcessPendingDestruction(const double MaxTimeSlicePerTick)
```

[Разбор связанной реализации](symbols-0664.md#sym-663702)

Комментарий исходника

```
Go through the queued actors to destroy and destroy them until we reach the budget
@param MaxTimeSlicePerTick is the budget in seconds allowed to do destruction
```

<a id="sym-663872"></a>

## UMassActorSpawnerSubsystem::ReleaseActorToPool

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 302 · prototype

```
bool UMassActorSpawnerSubsystem::ReleaseActorToPool(AActor * Actor)
```

[Разбор связанной реализации](symbols-0664.md#sym-663692)

Комментарий исходника

```
Try releasing this actor to pool if possible 
@param Actor to release to the pool
@return true if the actor was actually released to the pool
```

<a id="sym-663873"></a>

## UMassActorSpawnerSubsystem::RequestActorSpawnInternal

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSpawnerSubsystem.h, строка 306 · prototype

```
FMassActorSpawnRequestHandle UMassActorSpawnerSubsystem::RequestActorSpawnInternal(const FConstStructView SpawnRequest)
```

[Разбор связанной реализации](symbols-0664.md#sym-663693)

Комментарий исходника

```
Internal generic request actor spawn to make sure the request derives from FMassActorSpawnRequest 
 @param SpawnRequest the spawn request parameters, We are allowing any type of spawn request, let's store it internally as a FInstancedStruct. This parameter is the FStructView over provide user struct
```

<a id="sym-663874"></a>

## FMassGuidFragment::operator ==

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 27 · function

```
bool FMassGuidFragment::operator ==(const FMassGuidFragment & Other) const
```

Результат определяет оператор == для левого операнда Guid и правого операнда Other.Guid.

AST · строки 27–30

```
29 Возвращает Guid == Other.Guid
```

<a id="sym-663875"></a>

## FMassActorInstanceFragment::FMassActorInstanceFragment

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 44 · prototype

```
FMassActorInstanceFragment::FMassActorInstanceFragment()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-663876"></a>

## FMassActorInstanceFragment::FMassActorInstanceFragment

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 45 · function

```
FMassActorInstanceFragment::FMassActorInstanceFragment(const FActorInstanceHandle & InHandle)
```

AST · строки 45–48

```
46 Инициализирует — : Handle(InHandle)
47 Пустое тело функции.
```

<a id="sym-663877"></a>

## FMassActorFragment::SetAndUpdateHandleMap

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 90 · prototype

```
UE_API void FMassActorFragment::SetAndUpdateHandleMap(const FMassEntityHandle MassAgent,AActor * InActor,const bool bInIsOwnedByMass)
```

[Разбор связанной реализации](symbols-0664.md#sym-663712)

Комментарий исходника

```
Set the actor associated to a mass agent, will also keep the map back in MassActorSubsystem up to date.
@param MassAgent to associated with the actor
@param InActor the actor associated with the mass agent
@param bInIsOwnedByMass tell whether the actors was spawned by mass(MassVisualization) or externally(ReplicatedActors)
```

<a id="sym-663878"></a>

## FMassActorFragment::ResetAndUpdateHandleMap

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 97 · prototype

```
UE_API void FMassActorFragment::ResetAndUpdateHandleMap(UMassActorSubsystem * CachedActorSubsystem=nullptr)
```

[Разбор связанной реализации](symbols-0664.md#sym-663713)

Комментарий исходника

```
Resets the actor pointed by this fragment, will also keep the map back in UMassActorSubsystem up to date 
@param CachedActorSubsystem if provided will be used directly, otherwise an instance of UMassActorSubsystem will 
be deduced from Actor's world (at additional runtime cost)
```

<a id="sym-663879"></a>

## FMassActorFragment::SetNoHandleMapUpdate

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 107 · prototype

```
UE_API void FMassActorFragment::SetNoHandleMapUpdate(const FMassEntityHandle MassAgent,AActor * InActor,const bool bInIsOwnedByMass)
```

[Разбор связанной реализации](symbols-0664.md#sym-663714)

Комментарий исходника

```
Set the actor associated to a mass agent, will NOT keep map back in MassActorSubsystem up to date.
The user needs to do the map update by hand.
Useful in multithreaded environment, to queue the update of the map inside a deferred command
@param MassAgent to associated with the actor
@param InActor the actor associated with the mass agent
@param bInIsOwnedByMass tell whether the actors was spawned by mass(MassVisualization) or externally(ReplicatedActors)
```

<a id="sym-663880"></a>

## FMassActorFragment::ResetNoHandleMapUpdate

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 113 · prototype

```
UE_API void FMassActorFragment::ResetNoHandleMapUpdate()
```

[Разбор связанной реализации](symbols-0664.md#sym-663715)

Комментарий исходника

```
Resets the actor pointed by this fragment, will NOT keep map back in MassActorSubsystem up to date.
The user needs to do the map update by hand.
Useful in multithreaded environment, to queue the update of the map inside a deferred command
```

<a id="sym-663881"></a>

## FMassActorFragment::GetMutable

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 117 · function

```
AActor * FMassActorFragment::GetMutable()
```

Возвращает результат Actor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает Actor.Get()
```

<a id="sym-663882"></a>

## FMassActorFragment::GetMutable

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 118 · prototype

```
UE_API AActor * FMassActorFragment::GetMutable(EActorAccess Access)
```

[Разбор связанной реализации](symbols-0664.md#sym-663716)

<a id="sym-663883"></a>

## FMassActorFragment::GetOwnedByMassMutable

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 121 · function

```
AActor * FMassActorFragment::GetOwnedByMassMutable()
```

AST · строки 121–121

```
121 Возвращает bIsOwnedByMass ? Actor.Get() : nullptr
```

<a id="sym-663884"></a>

## FMassActorFragment::Get

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 124 · function

```
const AActor * FMassActorFragment::Get() const
```

Возвращает результат Actor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает Actor.Get()
```

<a id="sym-663885"></a>

## FMassActorFragment::Get

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 125 · prototype

```
UE_API const AActor * FMassActorFragment::Get(EActorAccess Access) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663717)

<a id="sym-663886"></a>

## FMassActorFragment::IsOwnedByMass

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 128 · function

```
bool FMassActorFragment::IsOwnedByMass() const
```

AST · строки 128–128

```
128 Возвращает bIsOwnedByMass
```

<a id="sym-663887"></a>

## FMassActorFragment::IsValid

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 131 · function

```
bool FMassActorFragment::IsValid() const
```

Возвращает результат Actor.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает Actor.IsValid()
```

<a id="sym-663888"></a>

## FMassActorManager::FMassActorManager

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 145 · prototype

```
UE_API FMassActorManager::FMassActorManager(const TSharedPtr<FMassEntityManager> & EntityManager,UObject * InOwner=nullptr)
```

[Разбор связанной реализации](symbols-0664.md#sym-663720)

<a id="sym-663889"></a>

## FMassActorManager::GetEntityHandleFromActor

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 148 · prototype

```
UE_API FMassEntityHandle FMassActorManager::GetEntityHandleFromActor(const TObjectKey<const AActor> Actor)
```

[Разбор связанной реализации](symbols-0664.md#sym-663721)

Комментарий исходника

```
Get mass handle from an actor
```

<a id="sym-663890"></a>

## FMassActorManager::SetHandleForActor

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 151 · prototype

```
UE_API void FMassActorManager::SetHandleForActor(const TObjectKey<const AActor> Actor,const FMassEntityHandle Handle)
```

[Разбор связанной реализации](symbols-0664.md#sym-663723)

Комментарий исходника

```
Set the mass handle associated to an actor
```

<a id="sym-663891"></a>

## FMassActorManager::RemoveHandleForActor

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 154 · prototype

```
UE_API void FMassActorManager::RemoveHandleForActor(const TObjectKey<const AActor> Actor)
```

[Разбор связанной реализации](symbols-0664.md#sym-663724)

Комментарий исходника

```
Remove entry associated to an actor
```

<a id="sym-663892"></a>

## FMassActorManager::GetActorFromHandle

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 157 · prototype

```
UE_API AActor * FMassActorManager::GetActorFromHandle(const FMassEntityHandle Handle,FMassActorFragment::EActorAccess Access=FMassActorFragment::EActorAccess::OnlyWhenAlive) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663722)

Комментарий исходника

```
Get an actor pointer from a mass handle
```

<a id="sym-663893"></a>

## FMassActorManager::DisconnectActor

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 164 · prototype

```
UE_API void FMassActorManager::DisconnectActor(const TObjectKey<const AActor> Actor,const FMassEntityHandle Handle)
```

[Разбор связанной реализации](symbols-0664.md#sym-663725)

Комментарий исходника

```
Removes the connection between Actor and the given entity. Does all the required book keeping 
 (as opposed to straight up RemoveHandleForActor call). If the Handle doesn't match Actor no action is taken.
```

<a id="sym-663894"></a>

## FMassActorManager::DebugGetRegisteredActorCount

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 167 · function

```
int32 FMassActorManager::DebugGetRegisteredActorCount() const
```

AST · строки 167–171

```
169 Вызывает UE_MT_SCOPED_READ_ACCESS(ActorHandleMapDetector)
170 Возвращает ActorHandleMap.Num()
```

<a id="sym-663895"></a>

## FMassActorManager::UE_MT_DECLARE_RW_ACCESS_DETECTOR

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 176 · prototype

```
FMassActorManager::UE_MT_DECLARE_RW_ACCESS_DETECTOR(ActorHandleMapDetector)
```

[Одноимённые определения макроса](macros.md#macro-1949)

<a id="sym-663896"></a>

## UMassActorSubsystem::GetEntityHandleFromActor

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 194 · prototype

```
FMassEntityHandle UMassActorSubsystem::GetEntityHandleFromActor(const TObjectKey<const AActor> Actor)
```

[Разбор связанной реализации](symbols-0664.md#sym-663904)

Комментарий исходника

```
Get mass handle from an actor
```

<a id="sym-663897"></a>

## UMassActorSubsystem::SetHandleForActor

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 197 · prototype

```
void UMassActorSubsystem::SetHandleForActor(const TObjectKey<const AActor> Actor,const FMassEntityHandle Handle)
```

[Разбор связанной реализации](symbols-0664.md#sym-663905)

Комментарий исходника

```
Set the mass handle associated to an actor
```

<a id="sym-663898"></a>

## UMassActorSubsystem::RemoveHandleForActor

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 200 · prototype

```
void UMassActorSubsystem::RemoveHandleForActor(const TObjectKey<const AActor> Actor)
```

[Разбор связанной реализации](symbols-0664.md#sym-663906)

Комментарий исходника

```
Remove entry associated to an actor
```

<a id="sym-663899"></a>

## UMassActorSubsystem::GetActorFromHandle

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 203 · prototype

```
AActor * UMassActorSubsystem::GetActorFromHandle(const FMassEntityHandle Handle,FMassActorFragment::EActorAccess Access=FMassActorFragment::EActorAccess::OnlyWhenAlive) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663907)

Комментарий исходника

```
Get an actor pointer from a mass handle
```

<a id="sym-663900"></a>

## UMassActorSubsystem::DisconnectActor

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 210 · prototype

```
void UMassActorSubsystem::DisconnectActor(const TObjectKey<const AActor> Actor,const FMassEntityHandle Handle)
```

[Разбор связанной реализации](symbols-0664.md#sym-663908)

Комментарий исходника

```
Removes the connection between Actor and the given entity. Does all the required book keeping 
 (as opposed to straight up RemoveHandleForActor call). If the Handle doesn't match Actor no action is taken.
```

<a id="sym-663901"></a>

## UMassActorSubsystem::DebugGetRegisteredActorCount

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 213 · prototype

```
int32 UMassActorSubsystem::DebugGetRegisteredActorCount() const
```

[Разбор связанной реализации](symbols-0664.md#sym-663909)

Комментарий исходника

```
@return The number of actors with their associated entity registered in the subsystem
```

<a id="sym-663902"></a>

## UMassActorSubsystem::Initialize

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 217 · prototype

```
UE_API void UMassActorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0664.md#sym-663718)

Комментарий исходника

```
USubsystem BEGIN
```

<a id="sym-663903"></a>

## UMassActorSubsystem::Deinitialize

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 218 · prototype

```
UE_API void UMassActorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0664.md#sym-663719)

<a id="sym-663904"></a>

## UMassActorSubsystem::GetEntityHandleFromActor

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 237 · function

```
FMassEntityHandle UMassActorSubsystem::GetEntityHandleFromActor(const TObjectKey<const AActor> Actor)
```

Возвращает результат ActorManager->GetEntityHandleFromActor с аргументами Actor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает ActorManager->GetEntityHandleFromActor(Actor)
```

<a id="sym-663905"></a>

## UMassActorSubsystem::SetHandleForActor

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 242 · function

```
void UMassActorSubsystem::SetHandleForActor(const TObjectKey<const AActor> Actor,const FMassEntityHandle Handle)
```

Передаёт управление ActorManager->SetHandleForActor с аргументами Actor, Handle. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает ActorManager->SetHandleForActor(Actor, Handle)
```

<a id="sym-663906"></a>

## UMassActorSubsystem::RemoveHandleForActor

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 247 · function

```
void UMassActorSubsystem::RemoveHandleForActor(const TObjectKey<const AActor> Actor)
```

Передаёт управление ActorManager->RemoveHandleForActor с аргументами Actor. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает ActorManager->RemoveHandleForActor(Actor)
```

<a id="sym-663907"></a>

## UMassActorSubsystem::GetActorFromHandle

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 252 · function

```
AActor * UMassActorSubsystem::GetActorFromHandle(const FMassEntityHandle Handle,FMassActorFragment::EActorAccess Access) const
```

Возвращает результат ActorManager->GetActorFromHandle с аргументами Handle, Access. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–256

```
255 Возвращает ActorManager->GetActorFromHandle(Handle, Access)
```

<a id="sym-663908"></a>

## UMassActorSubsystem::DisconnectActor

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 258 · function

```
void UMassActorSubsystem::DisconnectActor(const TObjectKey<const AActor> Actor,const FMassEntityHandle Handle)
```

Возвращает результат ActorManager->DisconnectActor с аргументами Actor, Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает ActorManager->DisconnectActor(Actor, Handle)
```

<a id="sym-663909"></a>

## UMassActorSubsystem::DebugGetRegisteredActorCount

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorSubsystem.h, строка 263 · function

```
int32 UMassActorSubsystem::DebugGetRegisteredActorCount() const
```

Возвращает результат ActorManager->DebugGetRegisteredActorCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает ActorManager->DebugGetRegisteredActorCount()
```

<a id="sym-663910"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassActorTypes.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMassActor,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-663911"></a>

## UMassAgentComponent::UMassAgentComponent

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 49 · prototype

```
UE_API UMassAgentComponent::UMassAgentComponent()
```

[Разбор связанной реализации](symbols-0664.md#sym-663731)

<a id="sym-663912"></a>

## UMassAgentComponent::OnRegister

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 52 · prototype

```
UE_API void UMassAgentComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0664.md#sym-663736)

<a id="sym-663913"></a>

## UMassAgentComponent::OnUnregister

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 53 · prototype

```
UE_API void UMassAgentComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0664.md#sym-663740)

<a id="sym-663914"></a>

## UMassAgentComponent::PostInitProperties

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 56 · prototype

```
UE_API void UMassAgentComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0664.md#sym-663732)

<a id="sym-663915"></a>

## UMassAgentComponent::PostLoad

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 57 · prototype

```
UE_API void UMassAgentComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0664.md#sym-663733)

<a id="sym-663916"></a>

## UMassAgentComponent::PostDuplicate

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 58 · prototype

```
UE_API void UMassAgentComponent::PostDuplicate(const bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0664.md#sym-663734)

<a id="sym-663917"></a>

## UMassAgentComponent::PostEditChangeProperty

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 59 · prototype

```
UE_API void UMassAgentComponent::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0664.md#sym-663735)

<a id="sym-663918"></a>

## UMassAgentComponent::RegisterWithAgentSubsystem

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 64 · prototype

```
UE_API void UMassAgentComponent::RegisterWithAgentSubsystem()
```

[Разбор связанной реализации](symbols-0664.md#sym-663738)

Комментарий исходника

```
Support poolable mass agents going into stasis
```

<a id="sym-663919"></a>

## UMassAgentComponent::UnregisterWithAgentSubsystem

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 65 · prototype

```
UE_API void UMassAgentComponent::UnregisterWithAgentSubsystem()
```

[Разбор связанной реализации](symbols-0664.md#sym-663739)

<a id="sym-663920"></a>

## UMassAgentComponent::IsReadyForPooling

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 66 · prototype

```
UE_API bool UMassAgentComponent::IsReadyForPooling() const
```

[Разбор связанной реализации](symbols-0664.md#sym-663737)

<a id="sym-663921"></a>

## UMassAgentComponent::GetEntityHandle

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 71 · function

```
FMassEntityHandle UMassAgentComponent::GetEntityHandle() const
```

AST · строки 71–71

```
71 Возвращает AgentHandle
```

<a id="sym-663922"></a>

## UMassAgentComponent::SetEntityHandle

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 72 · prototype

```
UE_API void UMassAgentComponent::SetEntityHandle(const FMassEntityHandle NewHandle)
```

[Разбор связанной реализации](symbols-0664.md#sym-663741)

<a id="sym-663923"></a>

## UMassAgentComponent::ClearEntityHandle

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 73 · prototype

```
UE_API void UMassAgentComponent::ClearEntityHandle()
```

[Разбор связанной реализации](symbols-0664.md#sym-663748)

<a id="sym-663924"></a>

## UMassAgentComponent::EntityCreationPending

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 74 · prototype

```
UE_API void UMassAgentComponent::EntityCreationPending()
```

[Разбор связанной реализации](symbols-0664.md#sym-663751)

<a id="sym-663925"></a>

## UMassAgentComponent::EntityCreationAborted

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 75 · prototype

```
UE_API void UMassAgentComponent::EntityCreationAborted()
```

[Разбор связанной реализации](symbols-0664.md#sym-663752)

<a id="sym-663926"></a>

## UMassAgentComponent::IsEntityPendingCreation

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 76 · function

```
bool UMassAgentComponent::IsEntityPendingCreation() const
```

AST · строки 76–76

```
76 Возвращает (State == EAgentComponentState::EntityPendingCreation)
```

<a id="sym-663927"></a>

## UMassAgentComponent::SetPuppetHandle

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 79 · prototype

```
UE_API void UMassAgentComponent::SetPuppetHandle(const FMassEntityHandle NewHandle)
```

[Разбор связанной реализации](symbols-0664.md#sym-663743)

Комментарий исходника

```
Methods handling the state of puppet actors that needs fragments initialization
```

<a id="sym-663928"></a>

## UMassAgentComponent::PuppetInitializationPending

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 80 · prototype

```
UE_API void UMassAgentComponent::PuppetInitializationPending()
```

[Разбор связанной реализации](symbols-0664.md#sym-663744)

<a id="sym-663929"></a>

## UMassAgentComponent::PuppetInitializationDone

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 81 · prototype

```
UE_API void UMassAgentComponent::PuppetInitializationDone()
```

[Разбор связанной реализации](symbols-0664.md#sym-663745)

<a id="sym-663930"></a>

## UMassAgentComponent::PuppetInitializationAborted

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 82 · prototype

```
UE_API void UMassAgentComponent::PuppetInitializationAborted()
```

[Разбор связанной реализации](symbols-0664.md#sym-663746)

<a id="sym-663931"></a>

## UMassAgentComponent::PuppetReplicationAborted

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 84 · prototype

```
UE_API void UMassAgentComponent::PuppetReplicationAborted()
```

[Разбор связанной реализации](symbols-0664.md#sym-663747)

Комментарий исходника

```
Called when a puppet actor is destroyed before its NetID was replicated (e.g., Iris relevancy).
```

<a id="sym-663932"></a>

## UMassAgentComponent::PuppetUnregistrationDone

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 85 · prototype

```
UE_API void UMassAgentComponent::PuppetUnregistrationDone()
```

[Разбор связанной реализации](symbols-0664.md#sym-663750)

<a id="sym-663933"></a>

## UMassAgentComponent::IsPuppetPendingInitialization

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 86 · function

```
bool UMassAgentComponent::IsPuppetPendingInitialization() const
```

AST · строки 86–86

```
86 Возвращает (State == EAgentComponentState::PuppetPendingInitialization)
```

<a id="sym-663934"></a>

## UMassAgentComponent::IsPuppetReplicationPending

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 87 · function

```
bool UMassAgentComponent::IsPuppetReplicationPending() const
```

AST · строки 87–87

```
87 Возвращает (State == EAgentComponentState::PuppetPendingReplication)
```

<a id="sym-663935"></a>

## UMassAgentComponent::IsPuppet

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 88 · function

```
bool UMassAgentComponent::IsPuppet() const
```

AST · строки 88–88

```
88 Возвращает State == EAgentComponentState::PuppetInitialized || State == EAgentComponentState::PuppetPendingInitialization || State == EAgentComponentState::PuppetPaused
```

<a id="sym-663936"></a>

## UMassAgentComponent::PausePuppet

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 94 · prototype

```
UE_API void UMassAgentComponent::PausePuppet(const bool bPause)
```

[Разбор связанной реализации](symbols-0664.md#sym-663759)

Комментарий исходника

```
Re-adds/Removes all puppet fragments added on the mass agent
This is only supported in Puppet flow
@param bPause true to pause or false to unpause
```

<a id="sym-663937"></a>

## UMassAgentComponent::IsPuppetPaused

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 96 · function

```
bool UMassAgentComponent::IsPuppetPaused() const
```

Результат определяет оператор == для левого операнда State и правого операнда EAgentComponentState::PuppetPaused.

AST · строки 96–96

```
96 Возвращает State == EAgentComponentState::PuppetPaused
```

<a id="sym-663938"></a>

## UMassAgentComponent::PuppetReplicationPending

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 99 · prototype

```
UE_API void UMassAgentComponent::PuppetReplicationPending()
```

[Разбор связанной реализации](symbols-0664.md#sym-663760)

Комментарий исходника

```
Methods handling the state of a server replicated puppet
```

<a id="sym-663939"></a>

## UMassAgentComponent::SetReplicatedPuppetHandle

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 100 · prototype

```
UE_API void UMassAgentComponent::SetReplicatedPuppetHandle(FMassEntityHandle NewHandle)
```

[Разбор связанной реализации](symbols-0664.md#sym-663761)

<a id="sym-663940"></a>

## UMassAgentComponent::ClearReplicatedPuppetHandle

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 101 · prototype

```
UE_API void UMassAgentComponent::ClearReplicatedPuppetHandle()
```

[Разбор связанной реализации](symbols-0664.md#sym-663762)

<a id="sym-663941"></a>

## UMassAgentComponent::MakePuppetAReplicatedOrphan

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 102 · prototype

```
UE_API void UMassAgentComponent::MakePuppetAReplicatedOrphan()
```

[Разбор связанной реализации](symbols-0664.md#sym-663763)

<a id="sym-663942"></a>

## UMassAgentComponent::GetTemplateID

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 104 · function

```
FMassEntityTemplateID UMassAgentComponent::GetTemplateID() const
```

AST · строки 104–104

```
104 Возвращает TemplateID
```

<a id="sym-663943"></a>

## UMassAgentComponent::GetEntityConfig

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 106 · function

```
const FMassEntityConfig & UMassAgentComponent::GetEntityConfig() const
```

Границы Ctags · строки 106–106

```
106 Возвращает EntityConfig
```

<a id="sym-663944"></a>

## UMassAgentComponent::SetEntityConfig

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 107 · prototype

```
UE_API void UMassAgentComponent::SetEntityConfig(const FMassEntityConfig & InEntityConfig)
```

[Разбор связанной реализации](symbols-0664.md#sym-663755)

<a id="sym-663945"></a>

## UMassAgentComponent::GetPuppetSpecificAddition

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 109 · function

```
const FMassArchetypeCompositionDescriptor & UMassAgentComponent::GetPuppetSpecificAddition() const
```

Границы Ctags · строки 109–109

```
109 Возвращает PuppetSpecificAddition
```

<a id="sym-663946"></a>

## UMassAgentComponent::GetMutablePuppetSpecificAddition

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 110 · function

```
FMassArchetypeCompositionDescriptor & UMassAgentComponent::GetMutablePuppetSpecificAddition()
```

Границы Ctags · строки 110–110

```
110 Возвращает PuppetSpecificAddition
```

<a id="sym-663947"></a>

## UMassAgentComponent::Enable

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 114 · prototype

```
UE_API void UMassAgentComponent::Enable()
```

[Разбор связанной реализации](symbols-0664.md#sym-663756)

Комментарий исходника

```
Registers the component with the owner effectively turning it on. Calling it multiple times won't break anything
```

<a id="sym-663948"></a>

## UMassAgentComponent::Disable

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 118 · prototype

```
UE_API void UMassAgentComponent::Disable()
```

[Разбор связанной реализации](symbols-0664.md#sym-663757)

Комментарий исходника

```
Registers the component with the owner effectively turning it off
```

<a id="sym-663949"></a>

## UMassAgentComponent::KillEntity

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 121 · prototype

```
UE_API void UMassAgentComponent::KillEntity(const bool bDestroyActor)
```

[Разбор связанной реализации](symbols-0664.md#sym-663758)

<a id="sym-663950"></a>

## UMassAgentComponent::GetLifetimeReplicatedProps

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 124 · prototype

```
UE_API void UMassAgentComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663764)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-663951"></a>

## UMassAgentComponent::GetNetID

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 127 · function

```
FMassNetworkID UMassAgentComponent::GetNetID() const
```

AST · строки 127–130

```
129 Возвращает NetID
```

<a id="sym-663952"></a>

## UMassAgentComponent::OnRep_NetID

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 133 · prototype

```
UE_API void UMassAgentComponent::OnRep_NetID()
```

[Разбор связанной реализации](symbols-0664.md#sym-663765)

<a id="sym-663953"></a>

## UMassAgentComponent::SwitchToState

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 137 · prototype

```
UE_API void UMassAgentComponent::SwitchToState(EAgentComponentState NewState)
```

[Разбор связанной реализации](symbols-0664.md#sym-663753)

<a id="sym-663954"></a>

## UMassAgentComponent::SetEntityHandleInternal

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 138 · prototype

```
UE_API void UMassAgentComponent::SetEntityHandleInternal(const FMassEntityHandle NewHandle)
```

[Разбор связанной реализации](symbols-0664.md#sym-663742)

<a id="sym-663955"></a>

## UMassAgentComponent::ClearEntityHandleInternal

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 139 · prototype

```
UE_API void UMassAgentComponent::ClearEntityHandleInternal()
```

[Разбор связанной реализации](symbols-0664.md#sym-663749)

<a id="sym-663956"></a>

## UMassAgentComponent::DebugCheckStateConsistency

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentComponent.h, строка 140 · prototype

```
UE_API void UMassAgentComponent::DebugCheckStateConsistency()
```

[Разбор связанной реализации](symbols-0664.md#sym-663754)

<a id="sym-663957"></a>

## UE::MassActor::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentSubsystem.h, строка 25 · prototype

```
UE::MassActor::DECLARE_MULTICAST_DELEGATE_OneParam(FMassAgentComponentDelegate,const UMassAgentComponent &)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FMassAgentComponentDelegate,const UMassAgentComponent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-663958"></a>

## UMassAgentSubsystem::Initialize

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentSubsystem.h, строка 48 · prototype

```
UE_API void UMassAgentSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0664.md#sym-663767)

Комментарий исходника

```
USubsystem BEGIN
```

<a id="sym-663959"></a>

## UMassAgentSubsystem::Deinitialize

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentSubsystem.h, строка 49 · prototype

```
UE_API void UMassAgentSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0664.md#sym-663768)

<a id="sym-663960"></a>

## UMassAgentSubsystem::RegisterAgentComponent

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentSubsystem.h, строка 55 · prototype

```
UE_API FMassEntityTemplateID UMassAgentSubsystem::RegisterAgentComponent(UMassAgentComponent & AgentComp)
```

[Разбор связанной реализации](symbols-0664.md#sym-663769)

Комментарий исходника

```
Registers given AgentComp with the Mass Simulation, including creation of a FMassEntityHandle using 
 UMassAgentComponent.LWComponentList to determine the Archetype to use.
```

<a id="sym-663961"></a>

## UMassAgentSubsystem::UpdateAgentComponent

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentSubsystem.h, строка 60 · prototype

```
UE_API void UMassAgentSubsystem::UpdateAgentComponent(const UMassAgentComponent & AgentComp)
```

[Разбор связанной реализации](symbols-0664.md#sym-663770)

Комментарий исходника

```
Called for AgentComp that has already been registered with the Agent Manager to notify it that AgentComp's 
 Mass-relevant properties had changed, most notably its fragment composition. The Agent Manager will update 
 the information on Mass side potentially reallocating the associated entity to a different archetype
```

<a id="sym-663962"></a>

## UMassAgentSubsystem::UnregisterAgentComponent

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentSubsystem.h, строка 67 · prototype

```
UE_API void UMassAgentSubsystem::UnregisterAgentComponent(UMassAgentComponent & AgentComp)
```

[Разбор связанной реализации](symbols-0664.md#sym-663771)

Комментарий исходника

```
Removes given AgentComp instance from the system. If there's an entity created with the AgentComp
 instance then it will be destroyed.
@param AgentComp the component to unregister from the system
```

<a id="sym-663963"></a>

## UMassAgentSubsystem::ShutdownAgentComponent

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentSubsystem.h, строка 73 · prototype

```
UE_API void UMassAgentSubsystem::ShutdownAgentComponent(UMassAgentComponent & AgentComp)
```

[Разбор связанной реализации](symbols-0664.md#sym-663773)

Комментарий исходника

```
Same as UnregisterAgentComponent, but on top of that it tells the system it will never register again
@param AgentComp the component to shutdown from the system
```

<a id="sym-663964"></a>

## UMassAgentSubsystem::MakePuppet

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentSubsystem.h, строка 76 · prototype

```
UE_API void UMassAgentSubsystem::MakePuppet(UMassAgentComponent & AgentComp)
```

[Разбор связанной реализации](symbols-0664.md#sym-663774)

Комментарий исходника

```
lets the system know given agent is a puppet (an unreal-side representation of a mass entity)
```

<a id="sym-663965"></a>

## UMassAgentSubsystem::NotifyMassAgentComponentReplicated

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentSubsystem.h, строка 82 · prototype

```
UE_API void UMassAgentSubsystem::NotifyMassAgentComponentReplicated(UMassAgentComponent & AgentComp)
```

[Разбор связанной реализации](symbols-0664.md#sym-663777)

Комментарий исходника

```
Notifies that this MassAgentComponent is now replicated with a valid NetID
@param AgentComp that is now replicated
```

<a id="sym-663966"></a>

## UMassAgentSubsystem::NotifyMassAgentComponentEntityAssociated

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentSubsystem.h, строка 88 · prototype

```
UE_API void UMassAgentSubsystem::NotifyMassAgentComponentEntityAssociated(const UMassAgentComponent & AgentComp) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663778)

Комментарий исходника

```
Notifies that this MassAgentComponent is now associated to a mass entity
@param AgentComp that is now associated to a mass entity
```

<a id="sym-663967"></a>

## UMassAgentSubsystem::NotifyMassAgentComponentEntityDetaching

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentSubsystem.h, строка 94 · prototype

```
UE_API void UMassAgentSubsystem::NotifyMassAgentComponentEntityDetaching(const UMassAgentComponent & AgentComp) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663779)

Комментарий исходника

```
Notifies that this MassAgentComponent is now detaching from its mass entity
@param AgentComp that is detaching from its mass entity
```

<a id="sym-663968"></a>

## UMassAgentSubsystem::GetOnMassAgentComponentEntityAssociated

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentSubsystem.h, строка 99 · function

```
UE::MassActor::FMassAgentComponentDelegate & UMassAgentSubsystem::GetOnMassAgentComponentEntityAssociated()
```

Границы Ctags · строки 99–102

```
101 Возвращает OnMassAgentComponentEntityAssociated
```

<a id="sym-663969"></a>

## UMassAgentSubsystem::GetOnMassAgentComponentEntityDetaching

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentSubsystem.h, строка 107 · function

```
UE::MassActor::FMassAgentComponentDelegate & UMassAgentSubsystem::GetOnMassAgentComponentEntityDetaching()
```

Границы Ctags · строки 107–110

```
109 Возвращает OnMassAgentComponentEntityDetaching
```

<a id="sym-663970"></a>

## UMassAgentSubsystem::HandlePendingInitialization

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentSubsystem.h, строка 117 · prototype

```
UE_API void UMassAgentSubsystem::HandlePendingInitialization()
```

[Разбор связанной реализации](symbols-0664.md#sym-663776)

Комментарий исходника

```
Processes PendingAgentEntities to initialize fragments of recently created agent entities and PendingPuppets 
to create and initialize puppet-specific fragments
```

<a id="sym-663971"></a>

## UMassAgentSubsystem::OnProcessingPhaseStarted

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentSubsystem.h, строка 120 · prototype

```
UE_API void UMassAgentSubsystem::OnProcessingPhaseStarted(const float DeltaSeconds,const EMassProcessingPhase Phase)
```

[Разбор связанной реализации](symbols-0664.md#sym-663775)

Комментарий исходника

```
Bound to UMassSimulationSubsystem.OnProcessingPhaseStartedDelegate and called before every processing phase start
```

<a id="sym-663972"></a>

## UMassAgentSubsystem::OnMassAgentAddedToReplication

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentSubsystem.h, строка 123 · prototype

```
UE_API void UMassAgentSubsystem::OnMassAgentAddedToReplication(FMassNetworkID NetID,FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-0664.md#sym-663780)

Комментарий исходника

```
Callback registered to the replication manager when a mass agent is added to the replication (client only)
```

<a id="sym-663973"></a>

## UMassAgentSubsystem::OnMassAgentRemovedFromReplication

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentSubsystem.h, строка 126 · prototype

```
UE_API void UMassAgentSubsystem::OnMassAgentRemovedFromReplication(FMassNetworkID NetID,FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-0664.md#sym-663781)

Комментарий исходника

```
Callback registered to the replication manager when a mass agent is removed from the replication (client only)
```

<a id="sym-663974"></a>

## UMassAgentSyncTrait::GetSyncDirection

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentTraits.h, строка 20 · function

```
EMassTranslationDirection UMassAgentSyncTrait::GetSyncDirection() const
```

AST · строки 20–20

```
20 Возвращает SyncDirection
```

<a id="sym-663975"></a>

## UMassAgentSyncTrait::SetSyncDirection

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentTraits.h, строка 21 · function

```
void UMassAgentSyncTrait::SetSyncDirection(const EMassTranslationDirection NewDirection)
```

Выполняет присваивание SyncDirection из NewDirection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–21

```
21 Записывает в SyncDirection значение NewDirection
```

<a id="sym-663976"></a>

## UMassAgentCapsuleCollisionSyncTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentTraits.h, строка 36 · prototype

```
void UMassAgentCapsuleCollisionSyncTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663783)

<a id="sym-663977"></a>

## UMassAgentMovementSyncTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentTraits.h, строка 48 · prototype

```
void UMassAgentMovementSyncTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663785)

<a id="sym-663978"></a>

## UMassAgentOrientationSyncTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentTraits.h, строка 57 · prototype

```
void UMassAgentOrientationSyncTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663787)

<a id="sym-663979"></a>

## UMassAgentFeetLocationSyncTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassActors/Public/MassAgentTraits.h, строка 66 · prototype

```
void UMassAgentFeetLocationSyncTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0664.md#sym-663788)

<a id="sym-663980"></a>

## UMassCapsuleTransformToMassTranslator::UMassCapsuleTransformToMassTranslator

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassCapsuleComponentTranslators.h, строка 42 · prototype

```
UE_API UMassCapsuleTransformToMassTranslator::UMassCapsuleTransformToMassTranslator()
```

[Разбор связанной реализации](symbols-0664.md#sym-663790)

<a id="sym-663981"></a>

## UMassCapsuleTransformToMassTranslator::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassCapsuleComponentTranslators.h, строка 45 · prototype

```
UE_API void UMassCapsuleTransformToMassTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0664.md#sym-663791)

<a id="sym-663982"></a>

## UMassCapsuleTransformToMassTranslator::Execute

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassCapsuleComponentTranslators.h, строка 46 · prototype

```
UE_API void UMassCapsuleTransformToMassTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0664.md#sym-663792)

<a id="sym-663983"></a>

## UMassTransformToActorCapsuleTranslator::UMassTransformToActorCapsuleTranslator

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassCapsuleComponentTranslators.h, строка 62 · prototype

```
UE_API UMassTransformToActorCapsuleTranslator::UMassTransformToActorCapsuleTranslator()
```

[Разбор связанной реализации](symbols-0664.md#sym-663794)

<a id="sym-663984"></a>

## UMassTransformToActorCapsuleTranslator::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassCapsuleComponentTranslators.h, строка 65 · prototype

```
UE_API void UMassTransformToActorCapsuleTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0664.md#sym-663795)

<a id="sym-663985"></a>

## UMassTransformToActorCapsuleTranslator::Execute

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassCapsuleComponentTranslators.h, строка 66 · prototype

```
UE_API void UMassTransformToActorCapsuleTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0664.md#sym-663796)

<a id="sym-663986"></a>

## UMassCharacterMovementToMassTranslator::UMassCharacterMovementToMassTranslator

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassCharacterMovementTranslators.h, строка 34 · prototype

```
UE_API UMassCharacterMovementToMassTranslator::UMassCharacterMovementToMassTranslator()
```

[Разбор связанной реализации](symbols-0664.md#sym-663798)

<a id="sym-663987"></a>

## UMassCharacterMovementToMassTranslator::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassCharacterMovementTranslators.h, строка 37 · prototype

```
UE_API void UMassCharacterMovementToMassTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0664.md#sym-663799)

<a id="sym-663988"></a>

## UMassCharacterMovementToMassTranslator::Execute

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassCharacterMovementTranslators.h, строка 38 · prototype

```
UE_API void UMassCharacterMovementToMassTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0664.md#sym-663800)

<a id="sym-663989"></a>

## UMassCharacterMovementToActorTranslator::UMassCharacterMovementToActorTranslator

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassCharacterMovementTranslators.h, строка 56 · prototype

```
UE_API UMassCharacterMovementToActorTranslator::UMassCharacterMovementToActorTranslator()
```

[Разбор связанной реализации](symbols-0664.md#sym-663802)

<a id="sym-663990"></a>

## UMassCharacterMovementToActorTranslator::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassCharacterMovementTranslators.h, строка 59 · prototype

```
UE_API void UMassCharacterMovementToActorTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0664.md#sym-663803)

<a id="sym-663991"></a>

## UMassCharacterMovementToActorTranslator::Execute

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassCharacterMovementTranslators.h, строка 60 · prototype

```
UE_API void UMassCharacterMovementToActorTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0664.md#sym-663804)

<a id="sym-663992"></a>

## UMassCharacterOrientationToMassTranslator::UMassCharacterOrientationToMassTranslator

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassCharacterMovementTranslators.h, строка 78 · prototype

```
UE_API UMassCharacterOrientationToMassTranslator::UMassCharacterOrientationToMassTranslator()
```

[Разбор связанной реализации](symbols-0664.md#sym-663806)

<a id="sym-663993"></a>

## UMassCharacterOrientationToMassTranslator::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassCharacterMovementTranslators.h, строка 81 · prototype

```
UE_API void UMassCharacterOrientationToMassTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0664.md#sym-663807)

<a id="sym-663994"></a>

## UMassCharacterOrientationToMassTranslator::Execute

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassCharacterMovementTranslators.h, строка 82 · prototype

```
UE_API void UMassCharacterOrientationToMassTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0664.md#sym-663808)

<a id="sym-663995"></a>

## UMassCharacterOrientationToActorTranslator::UMassCharacterOrientationToActorTranslator

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassCharacterMovementTranslators.h, строка 100 · prototype

```
UE_API UMassCharacterOrientationToActorTranslator::UMassCharacterOrientationToActorTranslator()
```

[Разбор связанной реализации](symbols-0664.md#sym-663810)

<a id="sym-663996"></a>

## UMassCharacterOrientationToActorTranslator::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassCharacterMovementTranslators.h, строка 103 · prototype

```
UE_API void UMassCharacterOrientationToActorTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0664.md#sym-663811)

<a id="sym-663997"></a>

## UMassCharacterOrientationToActorTranslator::Execute

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassCharacterMovementTranslators.h, строка 104 · prototype

```
UE_API void UMassCharacterOrientationToActorTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0664.md#sym-663812)

<a id="sym-663998"></a>

## UMassSceneComponentLocationToMassTranslator::UMassSceneComponentLocationToMassTranslator

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassSceneComponentLocationTranslator.h, строка 32 · prototype

```
UE_API UMassSceneComponentLocationToMassTranslator::UMassSceneComponentLocationToMassTranslator()
```

[Разбор связанной реализации](symbols-0664.md#sym-663814)

<a id="sym-663999"></a>

## UMassSceneComponentLocationToMassTranslator::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassSceneComponentLocationTranslator.h, строка 35 · prototype

```
UE_API void UMassSceneComponentLocationToMassTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0664.md#sym-663815)

<a id="sym-664000"></a>

## UMassSceneComponentLocationToMassTranslator::Execute

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassSceneComponentLocationTranslator.h, строка 36 · prototype

```
UE_API void UMassSceneComponentLocationToMassTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0664.md#sym-663816)

