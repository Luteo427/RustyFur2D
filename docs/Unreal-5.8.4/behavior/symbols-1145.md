# Записи 1144001–1145000

[По модулям](README.md) · [Предыдущий том](symbols-1144.md) · [Следующий том](symbols-1146.md)

<a id="sym-1144001"></a>

## FBuilderModifiedFiles::Append

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 23 · prototype

```
void FBuilderModifiedFiles::Append(EFileOperation FileOp,const TArray<FString> & InFiles)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136135)

<a id="sym-1144002"></a>

## FBuilderModifiedFiles::Append

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 24 · prototype

```
void FBuilderModifiedFiles::Append(const FBuilderModifiedFiles & Other)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136136)

<a id="sym-1144003"></a>

## FBuilderModifiedFiles::Empty

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 25 · prototype

```
void FBuilderModifiedFiles::Empty()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136137)

<a id="sym-1144004"></a>

## FBuilderModifiedFiles::GetAllFiles

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 26 · prototype

```
TArray<FString> FBuilderModifiedFiles::GetAllFiles() const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136138)

<a id="sym-1144005"></a>

## FSourceControlHelper::FSourceControlHelper

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 35 · prototype

```
FSourceControlHelper::FSourceControlHelper(FPackageSourceControlHelper & InPackageHelper,FBuilderModifiedFiles & InModifiedFiles)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136139)

<a id="sym-1144006"></a>

## FSourceControlHelper::~FSourceControlHelper

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 37 · prototype

```
FSourceControlHelper::~FSourceControlHelper()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136140)

<a id="sym-1144007"></a>

## FSourceControlHelper::GetFilename

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 38 · prototype

```
FString FSourceControlHelper::GetFilename(const FString & PackageName) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136141)

<a id="sym-1144008"></a>

## FSourceControlHelper::GetFilename

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 39 · prototype

```
FString FSourceControlHelper::GetFilename(UPackage * Package) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136142)

<a id="sym-1144009"></a>

## FSourceControlHelper::Checkout

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 40 · prototype

```
bool FSourceControlHelper::Checkout(UPackage * Package) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136143)

<a id="sym-1144010"></a>

## FSourceControlHelper::Add

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 41 · prototype

```
bool FSourceControlHelper::Add(UPackage * Package) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136146)

<a id="sym-1144011"></a>

## FSourceControlHelper::Delete

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 42 · prototype

```
bool FSourceControlHelper::Delete(const FString & PackageName) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136149)

<a id="sym-1144012"></a>

## FSourceControlHelper::Delete

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 43 · prototype

```
bool FSourceControlHelper::Delete(const TArray<FString> & PackageNames) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136150)

<a id="sym-1144013"></a>

## FSourceControlHelper::Delete

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 44 · prototype

```
bool FSourceControlHelper::Delete(UPackage * Package) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136151)

<a id="sym-1144014"></a>

## FSourceControlHelper::Delete

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 45 · prototype

```
bool FSourceControlHelper::Delete(const TArray<UPackage * > & Packages) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136152)

<a id="sym-1144015"></a>

## FSourceControlHelper::Save

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 46 · prototype

```
bool FSourceControlHelper::Save(UPackage * Package) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136154)

<a id="sym-1144016"></a>

## FSourceControlHelper::Save

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 47 · prototype

```
bool FSourceControlHelper::Save(const TArray<UPackage * > & Packages) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136155)

<a id="sym-1144017"></a>

## FSourceControlHelper::Copy

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 48 · prototype

```
bool FSourceControlHelper::Copy(const FString & SrcFilePath,const FString & DstFilePath) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136156)

<a id="sym-1144018"></a>

## FSourceControlHelper::Checkout

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 51 · prototype

```
bool FSourceControlHelper::Checkout(const FString & Filename) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136144)

<a id="sym-1144019"></a>

## FSourceControlHelper::Checkout

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 52 · prototype

```
bool FSourceControlHelper::Checkout(const TArray<FString> & Filenames) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136145)

<a id="sym-1144020"></a>

## FSourceControlHelper::Add

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 53 · prototype

```
bool FSourceControlHelper::Add(const FString & Filename) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136147)

<a id="sym-1144021"></a>

## FSourceControlHelper::Add

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionBuilderHelpers.h, строка 54 · prototype

```
bool FSourceControlHelper::Add(const TArray<FString> & Filenames) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136148)

<a id="sym-1144022"></a>

## UWorldPartitionFoliageBuilder::RequiresCommandletRendering

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionFoliageBuilder.h, строка 16 · function

```
bool UWorldPartitionFoliageBuilder::RequiresCommandletRendering() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-1144023"></a>

## UWorldPartitionFoliageBuilder::GetLoadingMode

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionFoliageBuilder.h, строка 17 · function

```
ELoadingMode UWorldPartitionFoliageBuilder::GetLoadingMode() const
```

AST · строки 17–17

```
17 Возвращает ELoadingMode::Custom
```

<a id="sym-1144024"></a>

## UWorldPartitionFoliageBuilder::RunInternal

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionFoliageBuilder.h, строка 18 · prototype

```
bool UWorldPartitionFoliageBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136159)

<a id="sym-1144025"></a>

## ENUM_CLASS_FLAGS

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 22 · prototype

```
ENUM_CLASS_FLAGS(EHLODBuildStep)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1144026"></a>

## UWorldPartitionHLODsBuilder::SetUseSlowTask

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 29 · function

```
void UWorldPartitionHLODsBuilder::SetUseSlowTask(bool bInUseSlowTask)
```

Выполняет присваивание bUseSlowTask из bInUseSlowTask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–29

```
29 Записывает в bUseSlowTask значение bInUseSlowTask
```

<a id="sym-1144027"></a>

## UWorldPartitionHLODsBuilder::SetSaveActors

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 30 · function

```
void UWorldPartitionHLODsBuilder::SetSaveActors(bool bInSaveActors)
```

Выполняет присваивание bSaveActors из bInSaveActors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в bSaveActors значение bInSaveActors
```

<a id="sym-1144028"></a>

## UWorldPartitionHLODsBuilder::SetConsiderUnsavedHLODActors

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 31 · function

```
void UWorldPartitionHLODsBuilder::SetConsiderUnsavedHLODActors(bool bInConsiderUnsavedHLODActors)
```

Выполняет присваивание bConsiderUnsavedHLODActors из bInConsiderUnsavedHLODActors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в bConsiderUnsavedHLODActors значение bInConsiderUnsavedHLODActors
```

<a id="sym-1144029"></a>

## UWorldPartitionHLODsBuilder::SetFilters

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 32 · function

```
void UWorldPartitionHLODsBuilder::SetFilters(const TArray<TSharedPtr<IHLODCreationFilter>> InFilters)
```

Выполняет присваивание Filters из InFilters. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в Filters значение InFilters
```

<a id="sym-1144030"></a>

## UWorldPartitionHLODsBuilder::BuildWithFilters

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 34 · prototype

```
bool UWorldPartitionHLODsBuilder::BuildWithFilters(UWorld * InWorld,const TArray<TSharedPtr<IHLODCreationFilter>> & InFilters)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136175)

<a id="sym-1144031"></a>

## UWorldPartitionHLODsBuilder::DECLARE_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 36 · prototype

```
UWorldPartitionHLODsBuilder::DECLARE_MULTICAST_DELEGATE(FOnWorldPartitionHLODBuildWithFiltersCompleted)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorldPartitionHLODBuildWithFiltersCompleted). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1144032"></a>

## UWorldPartitionHLODsBuilder::GetOnWorldPartitionHLODBuildWithFiltersCompleted

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 37 · function

```
FOnWorldPartitionHLODBuildWithFiltersCompleted & UWorldPartitionHLODsBuilder::GetOnWorldPartitionHLODBuildWithFiltersCompleted()
```

Границы Ctags · строки 37–37

```
37 Возвращает OnWorldPartitionHLODBuildWithFiltersCompleted
```

<a id="sym-1144033"></a>

## UWorldPartitionHLODsBuilder::RequiresCommandletRendering

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 40 · prototype

```
bool UWorldPartitionHLODsBuilder::RequiresCommandletRendering() const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136177)

Комментарий исходника

```
UWorldPartitionBuilder interface begin
```

<a id="sym-1144034"></a>

## UWorldPartitionHLODsBuilder::GetLoadingMode

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 41 · function

```
ELoadingMode UWorldPartitionHLODsBuilder::GetLoadingMode() const
```

AST · строки 41–41

```
41 Возвращает ELoadingMode::Custom
```

<a id="sym-1144035"></a>

## UWorldPartitionHLODsBuilder::PreWorldInitialization

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 42 · prototype

```
bool UWorldPartitionHLODsBuilder::PreWorldInitialization(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136183)

<a id="sym-1144036"></a>

## UWorldPartitionHLODsBuilder::RunInternal

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 50 · prototype

```
bool UWorldPartitionHLODsBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136184)

<a id="sym-1144037"></a>

## UWorldPartitionHLODsBuilder::CanProcessNonPartitionedWorlds

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 51 · function

```
bool UWorldPartitionHLODsBuilder::CanProcessNonPartitionedWorlds() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-1144038"></a>

## UWorldPartitionHLODsBuilder::ShouldProcessWorld

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 52 · prototype

```
bool UWorldPartitionHLODsBuilder::ShouldProcessWorld(UWorld * World) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136181)

<a id="sym-1144039"></a>

## UWorldPartitionHLODsBuilder::ShouldProcessAdditionalWorlds

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 53 · prototype

```
bool UWorldPartitionHLODsBuilder::ShouldProcessAdditionalWorlds(UWorld * InWorld,TArray<FString> & OutPackageNames) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136182)

<a id="sym-1144040"></a>

## UWorldPartitionHLODsBuilder::IsDistributedBuild

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 56 · function

```
bool UWorldPartitionHLODsBuilder::IsDistributedBuild() const
```

AST · строки 56–56

```
56 Возвращает bDistributedBuild
```

<a id="sym-1144041"></a>

## UWorldPartitionHLODsBuilder::IsUsingBuildManifest

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 57 · function

```
bool UWorldPartitionHLODsBuilder::IsUsingBuildManifest() const
```

AST · строки 57–57

```
57 Возвращает !BuildManifest.IsEmpty()
```

<a id="sym-1144042"></a>

## UWorldPartitionHLODsBuilder::ValidateParams

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 58 · prototype

```
bool UWorldPartitionHLODsBuilder::ValidateParams() const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136179)

<a id="sym-1144043"></a>

## UWorldPartitionHLODsBuilder::SetupHLODActors

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 60 · prototype

```
bool UWorldPartitionHLODsBuilder::SetupHLODActors()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136185)

<a id="sym-1144044"></a>

## UWorldPartitionHLODsBuilder::BuildHLODActors

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 61 · prototype

```
bool UWorldPartitionHLODsBuilder::BuildHLODActors()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136188)

<a id="sym-1144045"></a>

## UWorldPartitionHLODsBuilder::DeleteHLODActors

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 62 · prototype

```
bool UWorldPartitionHLODsBuilder::DeleteHLODActors()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136192)

<a id="sym-1144046"></a>

## UWorldPartitionHLODsBuilder::SubmitHLODActors

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 63 · prototype

```
bool UWorldPartitionHLODsBuilder::SubmitHLODActors()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136195)

<a id="sym-1144047"></a>

## UWorldPartitionHLODsBuilder::DumpStats

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 64 · prototype

```
bool UWorldPartitionHLODsBuilder::DumpStats()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136196)

<a id="sym-1144048"></a>

## UWorldPartitionHLODsBuilder::GenerateBuildManifest

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 66 · prototype

```
bool UWorldPartitionHLODsBuilder::GenerateBuildManifest(TMap<FString,TPair<int32,int32>> & FilesToBuilderAndWorldIndexMap) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136204)

<a id="sym-1144049"></a>

## UWorldPartitionHLODsBuilder::GetHLODActorsToBuild

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 67 · prototype

```
bool UWorldPartitionHLODsBuilder::GetHLODActorsToBuild(TArray<FGuid> & HLODActorsToBuild) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136197)

<a id="sym-1144050"></a>

## UWorldPartitionHLODsBuilder::GetHLODWorkloads

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 69 · prototype

```
TArray<FHLODWorkload> UWorldPartitionHLODsBuilder::GetHLODWorkloads(int32 NumWorkloads,bool bShouldConsiderExternalHLODActors) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1144051"></a>

## UWorldPartitionHLODsBuilder::ValidateWorkload

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 70 · prototype

```
bool UWorldPartitionHLODsBuilder::ValidateWorkload(const FHLODWorkload & Workload,bool bShouldConsiderExternalHLODActors) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136203)

<a id="sym-1144052"></a>

## UWorldPartitionHLODsBuilder::CopyFilesToWorkingDir

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 72 · prototype

```
bool UWorldPartitionHLODsBuilder::CopyFilesToWorkingDir(const FString & TargetDir,const FBuilderModifiedFiles & ModifiedFiles,const FString & WorkingDir,TArray<FString> & BuildProducts)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136205)

<a id="sym-1144053"></a>

## UWorldPartitionHLODsBuilder::CopyFilesFromWorkingDir

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 73 · prototype

```
bool UWorldPartitionHLODsBuilder::CopyFilesFromWorkingDir(const FString & SourceDir)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136210)

<a id="sym-1144054"></a>

## UWorldPartitionHLODsBuilder::ShouldRunStep

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 75 · prototype

```
bool UWorldPartitionHLODsBuilder::ShouldRunStep(const EHLODBuildStep BuildStep) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136178)

<a id="sym-1144055"></a>

## UWorldPartitionHLODsBuilder::AddBuildProducts

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 77 · prototype

```
bool UWorldPartitionHLODsBuilder::AddBuildProducts(const TArray<FString> & BuildProducts) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136212)

<a id="sym-1144056"></a>

## UWorldPartitionHLODsBuilder::AllowExternalDataLayerInjection

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 79 · prototype

```
void UWorldPartitionHLODsBuilder::AllowExternalDataLayerInjection(const UWorld * InWorld,const UExternalDataLayerAsset * InExternalDataLayerAsset,bool & bOutAllowInjection)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136176)

<a id="sym-1144057"></a>

## UWorldPartitionHLODsBuilder::EvaluateHLODBuildConditions

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 81 · prototype

```
EHLODRebuildPolicyDecision UWorldPartitionHLODsBuilder::EvaluateHLODBuildConditions(class AWorldPartitionHLOD * HLODActor,const FHLODRebuildPolicyDataSet & InOldData,const FHLODRebuildPolicyDataSet & InNewData)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136215)

<a id="sym-1144058"></a>

## UWorldPartitionHLODsBuilder::CopyParentBranchHLODFile

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionHLODsBuilder.h, строка 82 · prototype

```
void UWorldPartitionHLODsBuilder::CopyParentBranchHLODFile(UPackage * HLODActorPackage)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136217)

<a id="sym-1144059"></a>

## UWorldPartitionLandscapeBuilder::RequiresCommandletRendering

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionLandscapeBuilder.h, строка 18 · prototype

```
bool UWorldPartitionLandscapeBuilder::RequiresCommandletRendering() const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136220)

Комментарий исходника

```
UWorldPartitionBuilder interface begin
```

<a id="sym-1144060"></a>

## UWorldPartitionLandscapeBuilder::GetLoadingMode

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionLandscapeBuilder.h, строка 19 · prototype

```
ELoadingMode UWorldPartitionLandscapeBuilder::GetLoadingMode() const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136221)

<a id="sym-1144061"></a>

## UWorldPartitionLandscapeBuilder::RunInternal

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionLandscapeBuilder.h, строка 22 · prototype

```
bool UWorldPartitionLandscapeBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136222)

<a id="sym-1144062"></a>

## UWorldPartitionLandscapeBuilder::PostRun

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionLandscapeBuilder.h, строка 23 · prototype

```
bool UWorldPartitionLandscapeBuilder::PostRun(UWorld * World,FPackageSourceControlHelper & PackageHelper,const bool bInRunSuccess)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136223)

<a id="sym-1144063"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::RequiresCommandletRendering

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.h, строка 22 · function

```
bool UWorldPartitionLandscapeSplineMeshesBuilder::RequiresCommandletRendering() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–22

```
22 Возвращает false
```

<a id="sym-1144064"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::GetLoadingMode

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.h, строка 23 · function

```
ELoadingMode UWorldPartitionLandscapeSplineMeshesBuilder::GetLoadingMode() const
```

AST · строки 23–23

```
23 Возвращает ELoadingMode::Custom
```

<a id="sym-1144065"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::RunInternal

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.h, строка 24 · prototype

```
bool UWorldPartitionLandscapeSplineMeshesBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136234)

<a id="sym-1144066"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::RunOnInitializedWorld

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.h, строка 28 · prototype

```
bool UWorldPartitionLandscapeSplineMeshesBuilder::RunOnInitializedWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136238)

Комментарий исходника

```
Helper function that creates a builder and runs it on an already loaded/initialized world
```

<a id="sym-1144067"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::FilterStaticMeshComponents

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.h, строка 31 · prototype

```
void UWorldPartitionLandscapeSplineMeshesBuilder::FilterStaticMeshComponents(TArray<class UStaticMeshComponent * > & InOutComponents)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136232)

<a id="sym-1144068"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::CloneStaticMeshComponentInActor

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.h, строка 32 · prototype

```
void UWorldPartitionLandscapeSplineMeshesBuilder::CloneStaticMeshComponentInActor(ALandscapeSplineMeshesActor * InActor,const UStaticMeshComponent * InMeshComponent)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136229)

<a id="sym-1144069"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::CloneStaticMeshComponent

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.h, строка 33 · prototype

```
void UWorldPartitionLandscapeSplineMeshesBuilder::CloneStaticMeshComponent(const UStaticMeshComponent * InSrcMeshComponent,UStaticMeshComponent * DstMeshComponent)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136228)

<a id="sym-1144070"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::HashStaticMeshComponent

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.h, строка 34 · prototype

```
int32 UWorldPartitionLandscapeSplineMeshesBuilder::HashStaticMeshComponent(const UStaticMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136227)

<a id="sym-1144071"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::GetSplineCollisionProfileName

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.h, строка 35 · prototype

```
FName UWorldPartitionLandscapeSplineMeshesBuilder::GetSplineCollisionProfileName(const UStaticMeshComponent * InMeshComponent)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136226)

<a id="sym-1144072"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::GetOrCreatePartitionActorForComponent

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.h, строка 36 · prototype

```
ALandscapeSplineMeshesActor * UWorldPartitionLandscapeSplineMeshesBuilder::GetOrCreatePartitionActorForComponent(class UWorld * InWorld,const UStaticMeshComponent * InMeshComponent,const FGuid & InLandscapeGuid)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136230)

<a id="sym-1144073"></a>

## UWorldPartitionMiniMapBuilder::RequiresCommandletRendering

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionMiniMapBuilder.h, строка 20 · function

```
bool UWorldPartitionMiniMapBuilder::RequiresCommandletRendering() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-1144074"></a>

## UWorldPartitionMiniMapBuilder::GetLoadingMode

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionMiniMapBuilder.h, строка 21 · function

```
ELoadingMode UWorldPartitionMiniMapBuilder::GetLoadingMode() const
```

AST · строки 21–21

```
21 Возвращает ELoadingMode::IterativeCells2D
```

<a id="sym-1144075"></a>

## UWorldPartitionMiniMapBuilder::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionMiniMapBuilder.h, строка 23 · prototype

```
UWorldPartitionMiniMapBuilder::DECLARE_MULTICAST_DELEGATE_OneParam(FOnWarmupTickDelegate,UWorld *)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWarmupTickDelegate,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1144076"></a>

## UWorldPartitionMiniMapBuilder::PreRun

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionMiniMapBuilder.h, строка 27 · prototype

```
bool UWorldPartitionMiniMapBuilder::PreRun(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136241)

<a id="sym-1144077"></a>

## UWorldPartitionMiniMapBuilder::RunInternal

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionMiniMapBuilder.h, строка 28 · prototype

```
bool UWorldPartitionMiniMapBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136242)

<a id="sym-1144078"></a>

## UWorldPartitionMiniMapBuilder::PostRun

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionMiniMapBuilder.h, строка 29 · prototype

```
bool UWorldPartitionMiniMapBuilder::PostRun(UWorld * World,FPackageSourceControlHelper & PackageHelper,const bool bInRunSuccess)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136244)

<a id="sym-1144079"></a>

## UWorldPartitionNavigationDataBuilder::UWorldPartitionNavigationDataBuilder

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionNavigationDataBuilder.h, строка 17 · prototype

```
UWorldPartitionNavigationDataBuilder::UWorldPartitionNavigationDataBuilder(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136246)

<a id="sym-1144080"></a>

## UWorldPartitionNavigationDataBuilder::UWorldPartitionNavigationDataBuilder

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionNavigationDataBuilder.h, строка 18 · prototype

```
UWorldPartitionNavigationDataBuilder::UWorldPartitionNavigationDataBuilder(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136247)

<a id="sym-1144081"></a>

## UWorldPartitionNavigationDataBuilder::UWorldPartitionNavigationDataBuilder

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionNavigationDataBuilder.h, строка 19 · prototype

```
UWorldPartitionNavigationDataBuilder::UWorldPartitionNavigationDataBuilder()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1144082"></a>

## UWorldPartitionNavigationDataBuilder::~UWorldPartitionNavigationDataBuilder

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionNavigationDataBuilder.h, строка 20 · prototype

```
UWorldPartitionNavigationDataBuilder::~UWorldPartitionNavigationDataBuilder()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1144083"></a>

## UWorldPartitionNavigationDataBuilder::RequiresCommandletRendering

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionNavigationDataBuilder.h, строка 23 · function

```
bool UWorldPartitionNavigationDataBuilder::RequiresCommandletRendering() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-1144084"></a>

## UWorldPartitionNavigationDataBuilder::GetLoadingMode

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionNavigationDataBuilder.h, строка 24 · function

```
ELoadingMode UWorldPartitionNavigationDataBuilder::GetLoadingMode() const
```

AST · строки 24–24

```
24 Возвращает ELoadingMode::IterativeCells2D
```

<a id="sym-1144085"></a>

## UWorldPartitionNavigationDataBuilder::PreRun

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionNavigationDataBuilder.h, строка 27 · prototype

```
bool UWorldPartitionNavigationDataBuilder::PreRun(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136248)

<a id="sym-1144086"></a>

## UWorldPartitionNavigationDataBuilder::RunInternal

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionNavigationDataBuilder.h, строка 28 · prototype

```
bool UWorldPartitionNavigationDataBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136249)

<a id="sym-1144087"></a>

## UWorldPartitionNavigationDataBuilder::PostRun

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionNavigationDataBuilder.h, строка 29 · prototype

```
bool UWorldPartitionNavigationDataBuilder::PostRun(UWorld * World,FPackageSourceControlHelper & PackageHelper,const bool bInRunSuccess)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136251)

<a id="sym-1144088"></a>

## UWorldPartitionNavigationDataBuilder::GenerateNavigationData

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionNavigationDataBuilder.h, строка 32 · prototype

```
bool UWorldPartitionNavigationDataBuilder::GenerateNavigationData(UWorldPartition * WorldPartition,const FBox & LoadedBounds,const FBox & GeneratingBounds) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136253)

<a id="sym-1144089"></a>

## UWorldPartitionNavigationDataBuilder::SavePackages

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionNavigationDataBuilder.h, строка 34 · prototype

```
bool UWorldPartitionNavigationDataBuilder::SavePackages(const TArray<UPackage * > & PackagesToSave) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136255)

<a id="sym-1144090"></a>

## UWorldPartitionNavigationDataBuilder::DeletePackages

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionNavigationDataBuilder.h, строка 35 · prototype

```
bool UWorldPartitionNavigationDataBuilder::DeletePackages(const FPackageSourceControlHelper & PackageHelper,const TArray<UPackage * > & PackagesToDelete) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136256)

<a id="sym-1144091"></a>

## UWorldPartitionRenameDuplicateBuilder::RequiresCommandletRendering

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionRenameDuplicateBuilder.h, строка 16 · function

```
bool UWorldPartitionRenameDuplicateBuilder::RequiresCommandletRendering() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-1144092"></a>

## UWorldPartitionRenameDuplicateBuilder::GetLoadingMode

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionRenameDuplicateBuilder.h, строка 17 · function

```
ELoadingMode UWorldPartitionRenameDuplicateBuilder::GetLoadingMode() const
```

AST · строки 17–17

```
17 Возвращает ELoadingMode::Custom
```

<a id="sym-1144093"></a>

## UWorldPartitionRenameDuplicateBuilder::RunInternal

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionRenameDuplicateBuilder.h, строка 18 · prototype

```
bool UWorldPartitionRenameDuplicateBuilder::RunInternal(UWorld * World,const FCellInfo & CellInfo,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136263)

<a id="sym-1144094"></a>

## UWorldPartitionRenameDuplicateBuilder::PostWorldTeardown

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionRenameDuplicateBuilder.h, строка 19 · prototype

```
bool UWorldPartitionRenameDuplicateBuilder::PostWorldTeardown(FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136267)

<a id="sym-1144095"></a>

## UWorldPartitionResaveActorsBuilder::RequiresCommandletRendering

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionResaveActorsBuilder.h, строка 17 · function

```
bool UWorldPartitionResaveActorsBuilder::RequiresCommandletRendering() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-1144096"></a>

## UWorldPartitionResaveActorsBuilder::GetLoadingMode

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionResaveActorsBuilder.h, строка 18 · function

```
ELoadingMode UWorldPartitionResaveActorsBuilder::GetLoadingMode() const
```

AST · строки 18–18

```
18 Возвращает ELoadingMode::Custom
```

<a id="sym-1144097"></a>

## UWorldPartitionResaveActorsBuilder::PreRun

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionResaveActorsBuilder.h, строка 19 · prototype

```
bool UWorldPartitionResaveActorsBuilder::PreRun(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136271)

<a id="sym-1144098"></a>

## UWorldPartitionResaveActorsBuilder::RunInternal

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionResaveActorsBuilder.h, строка 20 · prototype

```
bool UWorldPartitionResaveActorsBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136274)

<a id="sym-1144099"></a>

## UWorldPartitionResaveActorsBuilder::CanProcessNonPartitionedWorlds

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionResaveActorsBuilder.h, строка 21 · function

```
bool UWorldPartitionResaveActorsBuilder::CanProcessNonPartitionedWorlds() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-1144100"></a>

## UWorldPartitionResaveActorsBuilder::GetActorClassesFilter

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionResaveActorsBuilder.h, строка 25 · prototype

```
TArray<TSubclassOf<AActor>> UWorldPartitionResaveActorsBuilder::GetActorClassesFilter()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136272)

<a id="sym-1144101"></a>

## UWorldPartitionRuntimeVirtualTextureBuilder::RequiresCommandletRendering

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionRuntimeVirtualTextureBuilder.h, строка 19 · function

```
bool UWorldPartitionRuntimeVirtualTextureBuilder::RequiresCommandletRendering() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-1144102"></a>

## UWorldPartitionRuntimeVirtualTextureBuilder::GetLoadingMode

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionRuntimeVirtualTextureBuilder.h, строка 20 · function

```
ELoadingMode UWorldPartitionRuntimeVirtualTextureBuilder::GetLoadingMode() const
```

AST · строки 20–20

```
20 Возвращает ELoadingMode::Custom
```

<a id="sym-1144103"></a>

## UWorldPartitionRuntimeVirtualTextureBuilder::RunInternal

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionRuntimeVirtualTextureBuilder.h, строка 21 · prototype

```
bool UWorldPartitionRuntimeVirtualTextureBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136286)

<a id="sym-1144104"></a>

## UWorldPartitionRuntimeVirtualTextureBuilder::CanProcessNonPartitionedWorlds

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionRuntimeVirtualTextureBuilder.h, строка 22 · function

```
bool UWorldPartitionRuntimeVirtualTextureBuilder::CanProcessNonPartitionedWorlds() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-1144105"></a>

## UWorldPartitionRuntimeVirtualTextureBuilder::LoadRuntimeVirtualTextureActors

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionRuntimeVirtualTextureBuilder.h, строка 26 · prototype

```
void UWorldPartitionRuntimeVirtualTextureBuilder::LoadRuntimeVirtualTextureActors(UWorldPartition * WorldPartition,FWorldPartitionHelpers::FForEachActorWithLoadingResult & Result)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136283)

Комментарий исходника

```
Helper method to load actors that contribute to the Runtime Virtual Texture
```

<a id="sym-1144106"></a>

## ENUM_CLASS_FLAGS

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionStaticLightingBuilder.h, строка 23 · prototype

```
ENUM_CLASS_FLAGS(EWPStaticLightingBuildStep)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1144107"></a>

## UWorldPartitionStaticLightingBuilder::RequiresCommandletRendering

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionStaticLightingBuilder.h, строка 31 · prototype

```
bool UWorldPartitionStaticLightingBuilder::RequiresCommandletRendering() const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136289)

Комментарий исходника

```
UWorldPartitionBuilder interface begin
```

<a id="sym-1144108"></a>

## UWorldPartitionStaticLightingBuilder::GetLoadingMode

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionStaticLightingBuilder.h, строка 32 · prototype

```
ELoadingMode UWorldPartitionStaticLightingBuilder::GetLoadingMode() const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136291)

<a id="sym-1144109"></a>

## UWorldPartitionStaticLightingBuilder::PreWorldInitialization

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionStaticLightingBuilder.h, строка 33 · prototype

```
bool UWorldPartitionStaticLightingBuilder::PreWorldInitialization(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136293)

<a id="sym-1144110"></a>

## UWorldPartitionStaticLightingBuilder::PreRun

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionStaticLightingBuilder.h, строка 36 · prototype

```
bool UWorldPartitionStaticLightingBuilder::PreRun(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136295)

<a id="sym-1144111"></a>

## UWorldPartitionStaticLightingBuilder::RunInternal

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionStaticLightingBuilder.h, строка 37 · prototype

```
bool UWorldPartitionStaticLightingBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136296)

<a id="sym-1144112"></a>

## UWorldPartitionStaticLightingBuilder::ValidateParams

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionStaticLightingBuilder.h, строка 41 · prototype

```
bool UWorldPartitionStaticLightingBuilder::ValidateParams() const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136292)

<a id="sym-1144113"></a>

## UWorldPartitionStaticLightingBuilder::ShouldRunStep

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionStaticLightingBuilder.h, строка 42 · prototype

```
bool UWorldPartitionStaticLightingBuilder::ShouldRunStep(const EWPStaticLightingBuildStep BuildStep) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136290)

<a id="sym-1144114"></a>

## UWorldPartitionStaticLightingBuilder::Run

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionStaticLightingBuilder.h, строка 44 · prototype

```
bool UWorldPartitionStaticLightingBuilder::Run(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136300)

<a id="sym-1144115"></a>

## UWorldPartitionStaticLightingBuilder::RunForVLM

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionStaticLightingBuilder.h, строка 45 · prototype

```
bool UWorldPartitionStaticLightingBuilder::RunForVLM(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136310)

<a id="sym-1144116"></a>

## UWorldPartitionStaticLightingBuilder::Finalize

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionStaticLightingBuilder.h, строка 46 · prototype

```
bool UWorldPartitionStaticLightingBuilder::Finalize(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136306)

<a id="sym-1144117"></a>

## UWorldPartitionStaticLightingBuilder::DeleteIntermediates

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionStaticLightingBuilder.h, строка 47 · prototype

```
bool UWorldPartitionStaticLightingBuilder::DeleteIntermediates()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136294)

<a id="sym-1144118"></a>

## UWorldPartitionStaticLightingBuilder::DeletePackage

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionStaticLightingBuilder.h, строка 48 · prototype

```
bool UWorldPartitionStaticLightingBuilder::DeletePackage(FStaticLightingDescriptors::FActorPackage & Package,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136298)

<a id="sym-1144119"></a>

## UWorldPartitionStaticLightingBuilder::DeleteStalePackages

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionStaticLightingBuilder.h, строка 49 · prototype

```
bool UWorldPartitionStaticLightingBuilder::DeleteStalePackages(FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136309)

<a id="sym-1144120"></a>

## UWorldPartitionStaticLightingBuilder::Submit

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionStaticLightingBuilder.h, строка 51 · prototype

```
bool UWorldPartitionStaticLightingBuilder::Submit(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136297)

<a id="sym-1144121"></a>

## UWorldPartitionStaticLightingBuilder::DeleteStaticLightingData

Source/Editor/UnrealEd/Public/WorldPartition/WorldPartitionStaticLightingBuilder.h, строка 52 · prototype

```
bool UWorldPartitionStaticLightingBuilder::DeleteStaticLightingData(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136299)

<a id="sym-1144122"></a>

## FWorldPersistentFolders::FWorldPersistentFolders

Source/Editor/UnrealEd/Public/WorldPersistentFolders.h, строка 21 · prototype

```
FWorldPersistentFolders::FWorldPersistentFolders(UWorldFolders & InWorldFolders)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136321)

<a id="sym-1144123"></a>

## FWorldPersistentFolders::~FWorldPersistentFolders

Source/Editor/UnrealEd/Public/WorldPersistentFolders.h, строка 22 · prototype

```
FWorldPersistentFolders::~FWorldPersistentFolders()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1144124"></a>

## FWorldPersistentFolders::GetActorFolder

Source/Editor/UnrealEd/Public/WorldPersistentFolders.h, строка 24 · prototype

```
UE_INTERNAL UActorFolder * FWorldPersistentFolders::GetActorFolder(const FFolder & InFolder,UWorld * InWorld,bool bInAllowCreate=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1144125"></a>

## FWorldPersistentFolders::AddFolder

Source/Editor/UnrealEd/Public/WorldPersistentFolders.h, строка 27 · prototype

```
UE_INTERNAL bool FWorldPersistentFolders::AddFolder(const FFolder & InFolder)
```

Комментарий исходника

```
~ Begin FWorldFoldersImplementation
```

<a id="sym-1144126"></a>

## FWorldPersistentFolders::RemoveFolder

Source/Editor/UnrealEd/Public/WorldPersistentFolders.h, строка 28 · prototype

```
UE_INTERNAL bool FWorldPersistentFolders::RemoveFolder(const FFolder & InFolder,bool bShouldDeleteFolder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1144127"></a>

## FWorldPersistentFolders::RenameFolder

Source/Editor/UnrealEd/Public/WorldPersistentFolders.h, строка 29 · prototype

```
UE_INTERNAL bool FWorldPersistentFolders::RenameFolder(const FFolder & InOldFolder,const FFolder & InNewFolder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1144128"></a>

## FWorldPersistentFolders::ContainsFolder

Source/Editor/UnrealEd/Public/WorldPersistentFolders.h, строка 30 · prototype

```
UE_INTERNAL bool FWorldPersistentFolders::ContainsFolder(const FFolder & InFolder) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1144129"></a>

## FWorldPersistentFolders::CreateActorFolder

Source/Editor/UnrealEd/Public/WorldPersistentFolders.h, строка 34 · prototype

```
UActorFolder * FWorldPersistentFolders::CreateActorFolder(const FFolder & InFolder,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136333)

<a id="sym-1144130"></a>

## FWorldPersistentFolders::GetRootObjectContainer

Source/Editor/UnrealEd/Public/WorldPersistentFolders.h, строка 35 · prototype

```
ULevel * FWorldPersistentFolders::GetRootObjectContainer(const FFolder & InFolder,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136332)

<a id="sym-1144131"></a>

## FWorldPersistentFolders::ModifyFolderAndDetectChanges

Source/Editor/UnrealEd/Public/WorldPersistentFolders.h, строка 37 · prototype

```
void FWorldPersistentFolders::ModifyFolderAndDetectChanges(ULevel * InLevel,const FFolder::FRootObject & InRootObject,TFunctionRef<void ()> Operation)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136328)

<a id="sym-1144132"></a>

## FWorldPersistentFolders::IsUsingActorFolders

Source/Editor/UnrealEd/Public/WorldPersistentFolders.h, строка 39 · prototype

```
bool FWorldPersistentFolders::IsUsingActorFolders(const FFolder & InFolder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1144133"></a>

## FWorldPersistentFolders::GetActorFolder

Source/Editor/UnrealEd/Public/WorldPersistentFolders.h, строка 40 · prototype

```
UActorFolder * FWorldPersistentFolders::GetActorFolder(const FFolder & InFolder) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136334)

<a id="sym-1144134"></a>

## FWorldPersistentFolders::CreateActorFolder

Source/Editor/UnrealEd/Public/WorldPersistentFolders.h, строка 41 · prototype

```
UActorFolder * FWorldPersistentFolders::CreateActorFolder(const FFolder & InFolder)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136335)

<a id="sym-1144135"></a>

## FWorldTransientFolders::FWorldTransientFolders

Source/Editor/UnrealEd/Public/WorldTransientFolders.h, строка 17 · function

```
FWorldTransientFolders::FWorldTransientFolders(UWorldFolders & Owner)
```

AST · строки 17–17

```
17 Инициализирует — : Super(Owner)
17 Пустое тело функции.
```

<a id="sym-1144136"></a>

## FWorldTransientFolders::~FWorldTransientFolders

Source/Editor/UnrealEd/Public/WorldTransientFolders.h, строка 18 · prototype

```
FWorldTransientFolders::~FWorldTransientFolders()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1144137"></a>

## FWorldTransientFolders::RenameFolder

Source/Editor/UnrealEd/Public/WorldTransientFolders.h, строка 21 · prototype

```
UE_INTERNAL bool FWorldTransientFolders::RenameFolder(const FFolder & InOldFolder,const FFolder & InNewFolder)
```

Комментарий исходника

```
~ Begin FWorldFoldersImplementation
```

<a id="sym-1144138"></a>

## FAssetEditorRequestOpenAsset::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEdMessages/Classes/AssetEditorMessages.h, строка 16 · prototype

```
FAssetEditorRequestOpenAsset::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1144139"></a>

## FAssetEditorRequestOpenAsset::FAssetEditorRequestOpenAsset

Source/Editor/UnrealEdMessages/Classes/AssetEditorMessages.h, строка 26 · function

```
FAssetEditorRequestOpenAsset::FAssetEditorRequestOpenAsset()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1144140"></a>

## FAssetEditorRequestOpenAsset::FAssetEditorRequestOpenAsset

Source/Editor/UnrealEdMessages/Classes/AssetEditorMessages.h, строка 29 · function

```
FAssetEditorRequestOpenAsset::FAssetEditorRequestOpenAsset(const FString & InAssetName)
```

AST · строки 29–31

```
30 Инициализирует — : AssetName(InAssetName)
31 Пустое тело функции.
```

<a id="sym-1144141"></a>

## FFileServerReady::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEdMessages/Classes/FileServerMessages.h, строка 17 · prototype

```
FFileServerReady::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1144142"></a>

## FFileServerReady::FFileServerReady

Source/Editor/UnrealEdMessages/Classes/FileServerMessages.h, строка 28 · function

```
FFileServerReady::FFileServerReady()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1144143"></a>

## FFileServerReady::FFileServerReady

Source/Editor/UnrealEdMessages/Classes/FileServerMessages.h, строка 31 · function

```
FFileServerReady::FFileServerReady(const TArray<FString> & InAddressList,const FGuid & InInstanceId)
```

AST · строки 31–34

```
32 Инициализирует — : AddressList(InAddressList) , InstanceId(InInstanceId)
34 Пустое тело функции.
```

<a id="sym-1144144"></a>

## FUnrealEdMessagesModule::StartupModule

Source/Editor/UnrealEdMessages/Private/UnrealEdMessagesModule.cpp, строка 17 · function

```
void FUnrealEdMessagesModule::StartupModule()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1144145"></a>

## FUnrealEdMessagesModule::ShutdownModule

Source/Editor/UnrealEdMessages/Private/UnrealEdMessagesModule.cpp, строка 18 · function

```
void FUnrealEdMessagesModule::ShutdownModule()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1144146"></a>

## FUnrealEdMessagesModule::SupportsDynamicReloading

Source/Editor/UnrealEdMessages/Private/UnrealEdMessagesModule.cpp, строка 20 · function

```
bool FUnrealEdMessagesModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–23

```
22 Возвращает true
```

<a id="sym-1144147"></a>

## IMPLEMENT_MODULE

Source/Editor/UnrealEdMessages/Private/UnrealEdMessagesModule.cpp, строка 27 · prototype

```
IMPLEMENT_MODULE(FUnrealEdMessagesModule,UnrealEdMessages)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1144148"></a>

## UAssetEditor_TaggedAssetBrowserConfiguration::SetObjectToEdit

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/AssetEditor_TaggedAssetBrowserConfiguration.cpp, строка 7 · function

```
void UAssetEditor_TaggedAssetBrowserConfiguration::SetObjectToEdit(UObject * InObject)
```

Выполняет присваивание ObjectToEdit из InObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7–10

```
9 Записывает в ObjectToEdit значение InObject
```

<a id="sym-1144149"></a>

## UAssetEditor_TaggedAssetBrowserConfiguration::GetObjectsToEdit

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/AssetEditor_TaggedAssetBrowserConfiguration.cpp, строка 12 · function

```
void UAssetEditor_TaggedAssetBrowserConfiguration::GetObjectsToEdit(TArray<UObject * > & OutObjectsToEdit)
```

Передаёт управление OutObjectsToEdit.Add с аргументами ObjectToEdit. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает OutObjectsToEdit.Add(ObjectToEdit)
```

<a id="sym-1144150"></a>

## UAssetEditor_TaggedAssetBrowserConfiguration::CreateToolkit

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/AssetEditor_TaggedAssetBrowserConfiguration.cpp, строка 17 · function

```
TSharedPtr<FBaseAssetToolkit> UAssetEditor_TaggedAssetBrowserConfiguration::CreateToolkit()
```

AST · строки 17–22

```
19 Объявляет — using namespace UE::UserAssetTags::AssetEditor;
21 Возвращает MakeShared<FTaggedAssetBrowserConfigurationToolkit>(this)
```

<a id="sym-1144151"></a>

## UAssetEditor_TaggedAssetBrowserConfiguration::SetObjectToEdit

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/AssetEditor_TaggedAssetBrowserConfiguration.h, строка 20 · prototype

```
UE_API void UAssetEditor_TaggedAssetBrowserConfiguration::SetObjectToEdit(UObject * InObject)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144148)

<a id="sym-1144152"></a>

## UAssetEditor_TaggedAssetBrowserConfiguration::GetObjectsToEdit

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/AssetEditor_TaggedAssetBrowserConfiguration.h, строка 23 · prototype

```
UE_API void UAssetEditor_TaggedAssetBrowserConfiguration::GetObjectsToEdit(TArray<UObject * > & OutObjectsToEdit)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144149)

<a id="sym-1144153"></a>

## UAssetEditor_TaggedAssetBrowserConfiguration::CreateToolkit

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/AssetEditor_TaggedAssetBrowserConfiguration.h, строка 24 · prototype

```
UE_API TSharedPtr<FBaseAssetToolkit> UAssetEditor_TaggedAssetBrowserConfiguration::CreateToolkit()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144150)

<a id="sym-1144154"></a>

## UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::FTaggedAssetBrowserConfigurationToolkit

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/TaggedAssetBrowserConfigurationToolkit.cpp, строка 20 · function

```
UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::FTaggedAssetBrowserConfigurationToolkit(UAssetEditor * InOwningAssetEditor)
```

AST · строки 20–43

```
20 Инициализирует — : FBaseAssetToolkit(InOwningAssetEditor)
22 Объявляет — using namespace UE::UserAssetTags::ViewModels;
23 Вызывает HierarchyViewModel.Reset(NewObject<UTaggedAssetBrowserConfigurationHierarchyViewModel>(GetTransientPackage()))
25 Объявляет — TArray<UObject*> ObjectsToEdit;
26 Вызывает InOwningAssetEditor->GetObjectsToEdit(ObjectsToEdit)
28 Если (ensureMsgf(ObjectsToEdit.Num() == 1 && ObjectsToEdit[0]->IsA<UTaggedAssetBrowserConfiguration>(), TEXT("This toolkit supports requires a single TaggedAssetBrowserConfiguration object to function.")))
30   Вызывает HierarchyViewModel->Initialize(*Cast<UTaggedAssetBrowserConfiguration>(ObjectsToEdit[0]))
33 Записывает в StandaloneDefaultLayout значение FTabManager::NewLayout("Standalone_TaggedAssetBrowserConfiguration") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->AddTab(HierarchyEditorTabId, ETabState::OpenedTab) ) )
```

<a id="sym-1144155"></a>

## UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::~FTaggedAssetBrowserConfigurationToolkit

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/TaggedAssetBrowserConfigurationToolkit.cpp, строка 45 · function

```
UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::~FTaggedAssetBrowserConfigurationToolkit()
```

AST · строки 45–49

```
47 Вызывает HierarchyViewModel->Finalize()
48 Вызывает HierarchyViewModel.Reset()
```

<a id="sym-1144156"></a>

## UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::RegisterTabSpawners

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/TaggedAssetBrowserConfigurationToolkit.cpp, строка 51 · function

```
void UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 51–61

```
53 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_TaggedAssetBrowserConfigurationEditor", "Tagged Filter Hierarchy Asset Editor"))
55 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
57 Вызывает InTabManager->RegisterTabSpawner(HierarchyEditorTabId, FOnSpawnTab::CreateSP(this, &FTaggedAssetBrowserConfigurationToolkit::SpawnHierarchyEditorTab)) .SetDisplayName(LOCTEXT("HierarchyEditorTab", "Hierarchy")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-1144157"></a>

## UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::UnregisterTabSpawners

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/TaggedAssetBrowserConfigurationToolkit.cpp, строка 63 · function

```
void UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 63–68

```
65 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
67 Вызывает InTabManager->UnregisterTabSpawner(HierarchyEditorTabId)
```

<a id="sym-1144158"></a>

## UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GetToolkitFName

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/TaggedAssetBrowserConfigurationToolkit.cpp, строка 70 · function

```
FName UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GetToolkitFName() const
```

AST · строки 70–73

```
72 Возвращает ToolkitFName
```

<a id="sym-1144159"></a>

## UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GetBaseToolkitName

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/TaggedAssetBrowserConfigurationToolkit.cpp, строка 75 · function

```
FText UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Tagged Asset Browser Configuration Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает LOCTEXT("AppLabel", "Tagged Asset Browser Configuration Editor")
```

<a id="sym-1144160"></a>

## UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GetToolkitToolTipText

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/TaggedAssetBrowserConfigurationToolkit.cpp, строка 80 · function

```
FText UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GetToolkitToolTipText() const
```

Возвращает результат FAssetEditorToolkit::GetToolkitToolTipText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает FAssetEditorToolkit::GetToolkitToolTipText()
```

<a id="sym-1144161"></a>

## UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GetWorldCentricTabPrefix

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/TaggedAssetBrowserConfigurationToolkit.cpp, строка 85 · function

```
FString UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 85–88

```
87 Возвращает LOCTEXT("WorldCentricTabPrefix", "Hierarchy").ToString()
```

<a id="sym-1144162"></a>

## UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GetWorldCentricTabColorScale

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/TaggedAssetBrowserConfigurationToolkit.cpp, строка 90 · function

```
FLinearColor UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.5, 0.5f, 0.8f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает FLinearColor(0.5, 0.5f, 0.8f)
```

<a id="sym-1144163"></a>

## UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::SpawnHierarchyEditorTab

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/TaggedAssetBrowserConfigurationToolkit.cpp, строка 95 · function

```
TSharedRef<SDockTab> UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::SpawnHierarchyEditorTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 95–106

```
97 Вызывает check(SpawnTabArgs.GetTabId() == HierarchyEditorTabId)
99 Возвращает SNew(SDockTab) .Label(LOCTEXT("HierarchyTabTitle", "Hierarchy")) .TabColorScale(GetTabColorScale()) [ SNew(SDataHierarchyEditor, HierarchyViewModel.Get()) .OnGenerateRowContentWidget_Static(&GenerateFilterRowContent) ]
```

<a id="sym-1144164"></a>

## UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GenerateFilterRowContent

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/TaggedAssetBrowserConfigurationToolkit.cpp, строка 108 · function

```
TSharedRef<SWidget> UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GenerateFilterRowContent(TSharedRef<FHierarchyElementViewModel> HierarchyElementViewModel)
```

AST · строки 108–144

```
110 Объявляет — UHierarchyElement* HierarchyElement = HierarchyElementViewModel->GetDataMutable();
111 Если (UTaggedAssetBrowserFilterBase* Filter = Cast<UTaggedAssetBrowserFilterBase>(HierarchyElement))
113   Объявляет — TSharedPtr<SHorizontalBox> ExtensionBox;
115   Объявляет — TSharedRef<SWidget> Widget = SNew(SHorizontalBox) .ToolTipText_UObject(Filter, &UTaggedAssetBrowserFilterBase::GetTooltip) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) .VAlign(VAlign_Center) [ SNew(SImage) .Image_UObject(Filter, &UTaggedAssetBrowserFilterBase::GetIconBrush) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SHierarchyElement, HierarchyElementViewModel) ] // The extension box takes up the rest of the space, so that users can determine left/right alignment + SHorizontalBox::Slot() .FillWidth(1.f) [ SAssignNew(ExtensionBox, SHorizontalBox) ];
138   Вызывает Filter->CreateAdditionalWidgets(ExtensionBox)
140   Возвращает Widget
143 Возвращает SNullWidget::NullWidget
```

<a id="sym-1144165"></a>

## UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::FTaggedAssetBrowserConfigurationToolkit

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/TaggedAssetBrowserConfigurationToolkit.h, строка 19 · prototype

```
UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::FTaggedAssetBrowserConfigurationToolkit(UAssetEditor * InOwningAssetBrowser)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144154)

<a id="sym-1144166"></a>

## UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::RegisterTabSpawners

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/TaggedAssetBrowserConfigurationToolkit.h, строка 22 · prototype

```
void UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144156)

<a id="sym-1144167"></a>

## UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::UnregisterTabSpawners

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/TaggedAssetBrowserConfigurationToolkit.h, строка 23 · prototype

```
void UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144157)

<a id="sym-1144168"></a>

## UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GetToolkitFName

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/TaggedAssetBrowserConfigurationToolkit.h, строка 25 · prototype

```
FName UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144158)

<a id="sym-1144169"></a>

## UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GetBaseToolkitName

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/TaggedAssetBrowserConfigurationToolkit.h, строка 26 · prototype

```
FText UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144159)

<a id="sym-1144170"></a>

## UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GetToolkitToolTipText

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/TaggedAssetBrowserConfigurationToolkit.h, строка 27 · prototype

```
FText UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144160)

<a id="sym-1144171"></a>

## UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GetWorldCentricTabPrefix

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/TaggedAssetBrowserConfigurationToolkit.h, строка 28 · prototype

```
FString UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144161)

<a id="sym-1144172"></a>

## UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GetWorldCentricTabColorScale

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/TaggedAssetBrowserConfigurationToolkit.h, строка 29 · prototype

```
FLinearColor UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144162)

<a id="sym-1144173"></a>

## UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::IsPrimaryEditor

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/TaggedAssetBrowserConfigurationToolkit.h, строка 30 · function

```
bool UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::IsPrimaryEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-1144174"></a>

## UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::SpawnHierarchyEditorTab

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/TaggedAssetBrowserConfigurationToolkit.h, строка 33 · prototype

```
TSharedRef<class SDockTab> UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::SpawnHierarchyEditorTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144163)

<a id="sym-1144175"></a>

## UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GenerateFilterRowContent

Source/Editor/UserAssetTagsEditor/Private/AssetEditors/TaggedAssetBrowserConfigurationToolkit.h, строка 37 · prototype

```
TSharedRef<SWidget> UE::UserAssetTags::AssetEditor::FTaggedAssetBrowserConfigurationToolkit::GenerateFilterRowContent(TSharedRef<FHierarchyElementViewModel> HierarchyElementViewModel)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144164)

<a id="sym-1144176"></a>

## UTaggedAssetBrowserConfigurationFactory::UTaggedAssetBrowserConfigurationFactory

Source/Editor/UserAssetTagsEditor/Private/AssetFactories/TaggedAssetBrowserConfigurationFactory.cpp, строка 6 · function

```
UTaggedAssetBrowserConfigurationFactory::UTaggedAssetBrowserConfigurationFactory()
```

AST · строки 6–11

```
8 Записывает в SupportedClass значение UTaggedAssetBrowserConfiguration::StaticClass()
9 Записывает в bEditAfterNew значение true
10 Записывает в bCreateNew значение true
```

<a id="sym-1144177"></a>

## UTaggedAssetBrowserConfigurationFactory::FactoryCreateNew

Source/Editor/UserAssetTagsEditor/Private/AssetFactories/TaggedAssetBrowserConfigurationFactory.cpp, строка 13 · function

```
UObject * UTaggedAssetBrowserConfigurationFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 13–17

```
15 Объявляет — UTaggedAssetBrowserConfiguration* NewAsset = NewObject<UTaggedAssetBrowserConfiguration>(InParent, InClass, InName, Flags | RF_Transactional);
16 Возвращает NewAsset
```

<a id="sym-1144178"></a>

## UAssetDefinition_TaggedAssetBrowserConfiguration::GetAssetDisplayName

Source/Editor/UserAssetTagsEditor/Private/Assets/AssetDefinition_TaggedAssetBrowserConfiguration.cpp, строка 12 · function

```
FText UAssetDefinition_TaggedAssetBrowserConfiguration::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "HierarchyAssetDisplayName", "Tagged Asset Browser Configuration". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает LOCTEXT("HierarchyAssetDisplayName", "Tagged Asset Browser Configuration")
```

<a id="sym-1144179"></a>

## UAssetDefinition_TaggedAssetBrowserConfiguration::GetAssetClass

Source/Editor/UserAssetTagsEditor/Private/Assets/AssetDefinition_TaggedAssetBrowserConfiguration.cpp, строка 17 · function

```
TSoftClassPtr<UObject> UAssetDefinition_TaggedAssetBrowserConfiguration::GetAssetClass() const
```

Возвращает результат UTaggedAssetBrowserConfiguration::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает UTaggedAssetBrowserConfiguration::StaticClass()
```

<a id="sym-1144180"></a>

## UAssetDefinition_TaggedAssetBrowserConfiguration::GetAssetColor

Source/Editor/UserAssetTagsEditor/Private/Assets/AssetDefinition_TaggedAssetBrowserConfiguration.cpp, строка 22 · function

```
FLinearColor UAssetDefinition_TaggedAssetBrowserConfiguration::GetAssetColor() const
```

Возвращает результат FLinearColor с аргументами 0.4f, 0.5f, 0.8f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает FLinearColor(0.4f, 0.5f, 0.8f)
```

<a id="sym-1144181"></a>

## UAssetDefinition_TaggedAssetBrowserConfiguration::OpenAssets

Source/Editor/UserAssetTagsEditor/Private/Assets/AssetDefinition_TaggedAssetBrowserConfiguration.cpp, строка 27 · function

```
EAssetCommandResult UAssetDefinition_TaggedAssetBrowserConfiguration::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 27–45

```
29 Объявляет — using namespace UE::UserAssetTags::AssetEditor;
31 Если (OpenArgs.OpenMethod == EAssetOpenMethod::Edit)
33   Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
35   Перебор — for (UTaggedAssetBrowserConfiguration* HierarchyAsset : OpenArgs.LoadObjects<UTaggedAssetBrowserConfiguration>())
37     Объявляет — UAssetEditor_TaggedAssetBrowserConfiguration* AssetEditor = NewObject<UAssetEditor_TaggedAssetBrowserConfiguration>(AssetEditorSubsystem, NAME_None, RF_Transient);
39     Вызывает AssetEditor->SetObjectToEdit(HierarchyAsset)
40     Вызывает AssetEditor->Initialize()
44 Возвращает EAssetCommandResult::Handled
```

<a id="sym-1144182"></a>

## UAssetDefinition_TaggedAssetBrowserConfiguration::GetAssetCategories

Source/Editor/UserAssetTagsEditor/Private/Assets/AssetDefinition_TaggedAssetBrowserConfiguration.cpp, строка 47 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_TaggedAssetBrowserConfiguration::GetAssetCategories() const
```

Возвращает результат Super::GetAssetCategories без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает Super::GetAssetCategories()
```

<a id="sym-1144183"></a>

## UAssetDefinition_TaggedAssetBrowserConfiguration::GetAssetDisplayName

Source/Editor/UserAssetTagsEditor/Private/Assets/AssetDefinition_TaggedAssetBrowserConfiguration.h, строка 19 · prototype

```
UE_API FText UAssetDefinition_TaggedAssetBrowserConfiguration::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144178)

<a id="sym-1144184"></a>

## UAssetDefinition_TaggedAssetBrowserConfiguration::GetAssetClass

Source/Editor/UserAssetTagsEditor/Private/Assets/AssetDefinition_TaggedAssetBrowserConfiguration.h, строка 20 · prototype

```
UE_API TSoftClassPtr<UObject> UAssetDefinition_TaggedAssetBrowserConfiguration::GetAssetClass() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144179)

<a id="sym-1144185"></a>

## UAssetDefinition_TaggedAssetBrowserConfiguration::GetAssetColor

Source/Editor/UserAssetTagsEditor/Private/Assets/AssetDefinition_TaggedAssetBrowserConfiguration.h, строка 21 · prototype

```
UE_API FLinearColor UAssetDefinition_TaggedAssetBrowserConfiguration::GetAssetColor() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144180)

<a id="sym-1144186"></a>

## UAssetDefinition_TaggedAssetBrowserConfiguration::OpenAssets

Source/Editor/UserAssetTagsEditor/Private/Assets/AssetDefinition_TaggedAssetBrowserConfiguration.h, строка 22 · prototype

```
UE_API EAssetCommandResult UAssetDefinition_TaggedAssetBrowserConfiguration::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144181)

<a id="sym-1144187"></a>

## UAssetDefinition_TaggedAssetBrowserConfiguration::GetAssetCategories

Source/Editor/UserAssetTagsEditor/Private/Assets/AssetDefinition_TaggedAssetBrowserConfiguration.h, строка 23 · prototype

```
UE_API TConstArrayView<FAssetCategoryPath> UAssetDefinition_TaggedAssetBrowserConfiguration::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144182)

<a id="sym-1144188"></a>

## UTaggedAssetBrowserConfiguration::UTaggedAssetBrowserConfiguration

Source/Editor/UserAssetTagsEditor/Private/Assets/TaggedAssetBrowserConfiguration.cpp, строка 13 · function

```
UTaggedAssetBrowserConfiguration::UTaggedAssetBrowserConfiguration()
```

AST · строки 13–30

```
15 Записывает в FilterRoot значение CreateDefaultSubobject<UTaggedAssetBrowserFilterRoot>("FilterRoot")
16 Записывает в StandaloneData.StandaloneFilterClasses значение { UTaggedAssetBrowserFilter_All::StaticClass(), UTaggedAssetBrowserFilter_UserAssetTag::StaticClass(), UTaggedAssetBrowserFilter_UserAssetTagCollection::StaticClass(), UTaggedAssetBrowserFilter_Recent::StaticClass(), UTaggedAssetBrowserFilter_Directories::StaticClass(), UTaggedAssetBrowserFilter_Class::StaticClass() }
24 Записывает в StandaloneData.ExtensionFilterClasses значение { UTaggedAssetBrowserFilter_UserAssetTag::StaticClass(), UTaggedAssetBrowserFilter_UserAssetTagCollection::StaticClass(), UTaggedAssetBrowserFilter_Directories::StaticClass(), UTaggedAssetBrowserFilter_Class::StaticClass() }
```

<a id="sym-1144189"></a>

## UTaggedAssetBrowserConfiguration::IsDataValid

Source/Editor/UserAssetTagsEditor/Private/Assets/TaggedAssetBrowserConfiguration.cpp, строка 32 · function

```
EDataValidationResult UTaggedAssetBrowserConfiguration::IsDataValid(class FDataValidationContext & Context) const
```

AST · строки 32–141

```
34 Если (ProfileName.IsValid() == false)
36   Вызывает Context.AddWarning(LOCTEXT("Validation_InvalidProfileName", "No profile name was specified."))
38 Иначе
38   Если (bIsExtension == false)
40     Объявляет — TArray<const UHierarchyElement*> AllElements;
41     Вызывает FilterRoot->GetChildrenOfType(AllElements, true)
43     Объявляет — bool bAnyErrors = false;
44     Перебор — for(const UHierarchyElement* Element : AllElements)
46       Если (StandaloneData.StandaloneFilterClasses.Contains(Element->GetClass()) == false)
48         Вызывает Context.AddError(FText::FormatOrdered(LOCTEXT("Validation_InvalidElementTypeInStandalone", "Hierarchy Element {0} with type {1} is not allowed according to the standalone configuration. You are advised to delete it or add the type to StandaloneFilterClasses."), FText::FromString(Element->ToString()), Element->GetClass()->GetDisplayNameText()))
49         Записывает в bAnyErrors значение true
53     Если (bAnyErrors)
55       Возвращает EDataValidationResult::Invalid
59   Иначе
59     Если (bIsExtension && ProfileName.IsValid())
61       Объявляет — TArray<FAssetData> StandaloneConfigurationAssets = UE::UserAssetTags::FindStandaloneConfigurationForExtension(this);
64       Если (StandaloneConfigurationAssets.Num() == 0)
66         Вызывает Context.AddWarning(FText::FormatOrdered(LOCTEXT("Validation_InvalidStandaloneConfigurationForExtension", "No standalone configuration asset with name {0} was found. The Profile Name might contain a typo."), FText::FromName(ProfileName)))
67         Возвращает EDataValidationResult::Invalid
70       Иначе
70         Если (StandaloneConfigurationAssets.Num() > 1)
73           Вызывает Context.AddWarning(FText::FormatOrdered(LOCTEXT("Validation_TooManyStandaloneConfigurationForExtension", "More than one standalone configuration asset with name {0} was found."), FText::FromName(ProfileName)))
76         Иначе
78           Объявляет — UTaggedAssetBrowserConfiguration* StandaloneConfiguration = Cast<UTaggedAssetBrowserConfiguration>(StandaloneConfigurationAssets[0].GetAsset());
80           Объявляет — TArray<const UHierarchyElement*> AllElements;
81           Вызывает FilterRoot->GetChildrenOfType(AllElements, true)
83           Перебор — for(const UHierarchyElement* Element : AllElements)
85             Если (StandaloneConfiguration->StandaloneData.ExtensionFilterClasses.Contains(Element->GetClass()) == false)
87               Вызывает Context.AddError(FText::FormatOrdered(LOCTEXT("Validation_InvalidFilterTypeInExtensionHierarchy", "Hierarchy Element {0} with type {1} is not allowed according to the standalone configuration. You are advised to delete it."), FText::FromString(Element->ToString()), Element->GetClass()->GetDisplayNameText()))
91           Перебор — for(const UHierarchySection* Section : FilterRoot->GetSectionData())
93             Объявляет — const UTaggedAssetBrowserSection* TaggedAssetBrowserSection = CastChecked<UTaggedAssetBrowserSection>(Section);
94             Перебор — for(const UTaggedAssetBrowserFilterBase* SectionFilter : TaggedAssetBrowserSection->Filters)
96               Если (SectionFilter != nullptr && StandaloneConfiguration->StandaloneData.ExtensionFilterClasses.Contains(SectionFilter->GetClass()) == false)
98                 Вызывает Context.AddError(FText::FormatOrdered(LOCTEXT("Validation_InvalidFilterTypeInExtensionSection", "Filter with type {0} in Section {1} is not allowed according to the standalone configuration. You are advised to delete it."), SectionFilter->GetClass()->GetDisplayNameText(), TaggedAssetBrowserSection->GetSectionNameAsText()))
105 Объявляет — TArray<const UTaggedAssetBrowserFilterBase*> AllFilters;
107 Перебор — for(const UHierarchySection* Section : FilterRoot->GetSectionData())
109   Объявляет — const UTaggedAssetBrowserSection* TaggedAssetBrowserSection = CastChecked<UTaggedAssetBrowserSection>(Section);
110   Перебор — for(const UTaggedAssetBrowserFilterBase* SectionFilter : TaggedAssetBrowserSection->Filters)
112     Если (SectionFilter == nullptr)
114       Вызывает Context.AddError(FText::FormatOrdered(LOCTEXT("Validation_NullptrSectionFilter", "A filter member in section {0} was not properly set. Delete or set properly."), TaggedAssetBrowserSection->GetSectionNameAsText()))
118   Вызывает AllFilters.Append(TaggedAssetBrowserSection->Filters)
121 Вызывает FilterRoot->GetChildrenOfType(AllFilters, true)
123 Перебор — for(const UTaggedAssetBrowserFilterBase* Filter : AllFilters)
125   Если (Filter && Filter->GetClass()->HasAnyClassFlags(CLASS_Deprecated))
127     Вызывает Context.AddWarning(FText::FormatOrdered(LOCTEXT("Validation_DeprecatedFilter", "Filter {0} is deprecated."), FText::FromString(Filter->ToString())))
131 Если (Context.GetNumErrors() > 0)
133   Возвращает EDataValidationResult::Invalid
135 Иначе
135   Если (Context.GetNumWarnings() > 0)
137     Возвращает EDataValidationResult::Valid
140 Возвращает EDataValidationResult::Valid
```

<a id="sym-1144190"></a>

## FUserAssetTagCommands::RegisterCommands

Source/Editor/UserAssetTagsEditor/Private/Commands/UserAssetTagCommands.cpp, строка 12 · function

```
void FUserAssetTagCommands::RegisterCommands()
```

AST · строки 12–15

```
14 Вызывает UI_COMMAND(ManageTags, "Manage Tags", "Open a window to manage tags for all selected assets", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::T))
```

<a id="sym-1144191"></a>

## FUserAssetTagCommands::FUserAssetTagCommands

Source/Editor/UserAssetTagsEditor/Private/Commands/UserAssetTagCommands.h, строка 19 · function

```
FUserAssetTagCommands::FUserAssetTagCommands()
```

AST · строки 19–22

```
20 Инициализирует — : TCommands<FUserAssetTagCommands>( TEXT("UserAssetTags"), NSLOCTEXT("Contexts", "UserAssetTags", "User Asset Tags"), NAME_None, FAppStyle::GetAppStyleSetName())
21 Пустое тело функции.
```

<a id="sym-1144192"></a>

## FUserAssetTagCommands::RegisterCommands

Source/Editor/UserAssetTagsEditor/Private/Commands/UserAssetTagCommands.h, строка 24 · prototype

```
void FUserAssetTagCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144190)

<a id="sym-1144193"></a>

## ULocalFavoriteUserAssetTagsConfig::Get

Source/Editor/UserAssetTagsEditor/Private/Config/LocalFavoriteUserAssetTagsConfig.cpp, строка 7 · function

```
ULocalFavoriteUserAssetTagsConfig * ULocalFavoriteUserAssetTagsConfig::Get()
```

AST · строки 7–16

```
9 Если (!Instance.IsValid())
11   Вызывает Instance.Reset(NewObject<ULocalFavoriteUserAssetTagsConfig>())
12   Вызывает Instance->LoadEditorConfig()
15 Возвращает Instance.Get()
```

<a id="sym-1144194"></a>

## ULocalFavoriteUserAssetTagsConfig::Shutdown

Source/Editor/UserAssetTagsEditor/Private/Config/LocalFavoriteUserAssetTagsConfig.cpp, строка 18 · function

```
void ULocalFavoriteUserAssetTagsConfig::Shutdown()
```

AST · строки 18–25

```
20 Если (Instance != nullptr)
22   Вызывает Instance->SaveEditorConfig()
23   Вызывает Instance.Reset()
```

<a id="sym-1144195"></a>

## ULocalFavoriteUserAssetTagsConfig::GetFavoriteUserAssetTagsForClass

Source/Editor/UserAssetTagsEditor/Private/Config/LocalFavoriteUserAssetTagsConfig.cpp, строка 27 · function

```
TSet<FName> ULocalFavoriteUserAssetTagsConfig::GetFavoriteUserAssetTagsForClass(const UClass * Class)
```

AST · строки 27–36

```
29 Объявляет — FSoftClassPath ClassPath(Class);
30 Если (FavoriteUserAssetTagsPerClass.Contains(ClassPath))
32   Возвращает FavoriteUserAssetTagsPerClass[ClassPath].FavoriteUserAssetTags
35 Возвращает {}
```

<a id="sym-1144196"></a>

## ULocalFavoriteUserAssetTagsConfig::ToggleFavoriteUserAssetTag

Source/Editor/UserAssetTagsEditor/Private/Config/LocalFavoriteUserAssetTagsConfig.cpp, строка 38 · function

```
void ULocalFavoriteUserAssetTagsConfig::ToggleFavoriteUserAssetTag(const UClass * Class,FName InUserAssetTag)
```

AST · строки 38–49

```
40 Объявляет — FSoftClassPath ClassPath(Class);
41 Если (FavoriteUserAssetTagsPerClass.Contains(ClassPath) && FavoriteUserAssetTagsPerClass[ClassPath].FavoriteUserAssetTags.Contains(InUserAssetTag))
43   Вызывает FavoriteUserAssetTagsPerClass[ClassPath].FavoriteUserAssetTags.Remove(InUserAssetTag)
45 Иначе
47   Вызывает FavoriteUserAssetTagsPerClass.FindOrAdd(ClassPath).FavoriteUserAssetTags.Add(InUserAssetTag)
```

<a id="sym-1144197"></a>

## UTaggedAssetBrowserConfig::Get

Source/Editor/UserAssetTagsEditor/Private/Config/TaggedAssetBrowserConfig.cpp, строка 9 · function

```
UTaggedAssetBrowserConfig * UTaggedAssetBrowserConfig::Get()
```

AST · строки 9–18

```
11 Если (!Instance)
13   Вызывает Instance.Reset(NewObject<UTaggedAssetBrowserConfig>())
14   Вызывает Instance->LoadEditorConfig()
17 Возвращает Instance.Get()
```

<a id="sym-1144198"></a>

## UTaggedAssetBrowserConfig::Shutdown

Source/Editor/UserAssetTagsEditor/Private/Config/TaggedAssetBrowserConfig.cpp, строка 20 · function

```
void UTaggedAssetBrowserConfig::Shutdown()
```

AST · строки 20–27

```
22 Если (Instance)
24   Вызывает Instance->SaveEditorConfig()
25   Вызывает Instance.Reset()
```

<a id="sym-1144199"></a>

## UTaggedAssetBrowserConfig::HasInstance

Source/Editor/UserAssetTagsEditor/Private/Config/TaggedAssetBrowserConfig.cpp, строка 29 · function

```
bool UTaggedAssetBrowserConfig::HasInstance()
```

Возвращает результат Instance.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает Instance.IsValid()
```

<a id="sym-1144200"></a>

## UTaggedAssetBrowserConfig::PostEditChangeProperty

Source/Editor/UserAssetTagsEditor/Private/Config/TaggedAssetBrowserConfig.cpp, строка 34 · function

```
void UTaggedAssetBrowserConfig::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 34–40

```
36 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
38 Вызывает OnPropertyChangedDelegate.Broadcast(PropertyChangedEvent)
39 Вызывает SaveEditorConfig()
```

<a id="sym-1144201"></a>

## UUserAssetTagsEditorConfig::ToggleSortByAlphabet

Source/Editor/UserAssetTagsEditor/Private/Config/UserAssetTagsEditorConfig.cpp, строка 8 · function

```
void UUserAssetTagsEditorConfig::ToggleSortByAlphabet()
```

AST · строки 8–13

```
10 Записывает в bSortByAlphabet значение !bSortByAlphabet
12 Вызывает SaveEditorConfig()
```

<a id="sym-1144202"></a>

## UUserAssetTagsEditorConfig::ShouldSortByAlphabet

Source/Editor/UserAssetTagsEditor/Private/Config/UserAssetTagsEditorConfig.cpp, строка 15 · function

```
bool UUserAssetTagsEditorConfig::ShouldSortByAlphabet() const
```

AST · строки 15–18

```
17 Возвращает bSortByAlphabet
```

<a id="sym-1144203"></a>

## UUserAssetTagsEditorConfig::IsProviderEnabled

Source/Editor/UserAssetTagsEditor/Private/Config/UserAssetTagsEditorConfig.cpp, строка 20 · function

```
bool UUserAssetTagsEditorConfig::IsProviderEnabled(const UClass * ProviderClass) const
```

AST · строки 20–28

```
22 Если (ProviderViewOptions.PerProviderViewOptions.Contains(ProviderClass->GetFName()))
24   Возвращает ProviderViewOptions.PerProviderViewOptions[ProviderClass->GetFName()].bEnabled
27 Возвращает ProviderClass->GetDefaultObject<UUserAssetTagProvider>()->IsEnabledByDefault()
```

<a id="sym-1144204"></a>

## UUserAssetTagsEditorConfig::ToggleProviderEnabled

Source/Editor/UserAssetTagsEditor/Private/Config/UserAssetTagsEditorConfig.cpp, строка 30 · function

```
void UUserAssetTagsEditorConfig::ToggleProviderEnabled(const UClass * ProviderClass)
```

AST · строки 30–43

```
32 Если (ProviderViewOptions.PerProviderViewOptions.Contains(ProviderClass->GetFName()))
34   Записывает в ProviderViewOptions.PerProviderViewOptions[ProviderClass->GetFName()].bEnabled значение !ProviderViewOptions.PerProviderViewOptions[ProviderClass->GetFName()].bEnabled
36 Иначе
38   Объявляет — bool& bEnabled = ProviderViewOptions.PerProviderViewOptions.Add(ProviderClass->GetFName()).bEnabled;
39   Записывает в bEnabled значение !ProviderClass->GetDefaultObject<UUserAssetTagProvider>()->IsEnabledByDefault()
42 Вызывает SaveEditorConfig()
```

<a id="sym-1144205"></a>

## UUserAssetTagsEditorConfig::GetProviderMenuType

Source/Editor/UserAssetTagsEditor/Private/Config/UserAssetTagsEditorConfig.cpp, строка 45 · function

```
EUserAssetTagProviderMenuType UUserAssetTagsEditorConfig::GetProviderMenuType(const UClass * ProviderClass) const
```

AST · строки 45–53

```
47 Если (ProviderViewOptions.PerProviderViewOptions.Contains(ProviderClass->GetFName()))
49   Возвращает ProviderViewOptions.PerProviderViewOptions[ProviderClass->GetFName()].MenuType
52 Возвращает ProviderClass->GetDefaultObject<UUserAssetTagProvider>()->GetMenuTypeByDefault()
```

<a id="sym-1144206"></a>

## UUserAssetTagsEditorConfig::SetProviderMenuType

Source/Editor/UserAssetTagsEditor/Private/Config/UserAssetTagsEditorConfig.cpp, строка 55 · function

```
void UUserAssetTagsEditorConfig::SetProviderMenuType(const UClass * ProviderClass,EUserAssetTagProviderMenuType InMenuType)
```

AST · строки 55–68

```
57 Если (ProviderViewOptions.PerProviderViewOptions.Contains(ProviderClass->GetFName()))
59   Записывает в ProviderViewOptions.PerProviderViewOptions[ProviderClass->GetFName()].MenuType значение InMenuType
61 Иначе
63   Объявляет — EUserAssetTagProviderMenuType& MenuType = ProviderViewOptions.PerProviderViewOptions.Add(ProviderClass->GetFName()).MenuType;
64   Записывает в MenuType значение InMenuType
67 Вызывает SaveEditorConfig()
```

<a id="sym-1144207"></a>

## UUserAssetTagsEditorConfig::Get

Source/Editor/UserAssetTagsEditor/Private/Config/UserAssetTagsEditorConfig.cpp, строка 70 · function

```
UUserAssetTagsEditorConfig * UUserAssetTagsEditorConfig::Get()
```

AST · строки 70–79

```
72 Если (Instance.IsValid() == false)
74   Вызывает Instance.Reset(NewObject<UUserAssetTagsEditorConfig>())
75   Вызывает Instance->LoadEditorConfig()
78 Возвращает Instance.Get()
```

<a id="sym-1144208"></a>

## UUserAssetTagsEditorConfig::Shutdown

Source/Editor/UserAssetTagsEditor/Private/Config/UserAssetTagsEditorConfig.cpp, строка 81 · function

```
void UUserAssetTagsEditorConfig::Shutdown()
```

AST · строки 81–88

```
83 Если (Instance != nullptr)
85   Вызывает Instance->SaveEditorConfig()
86   Вызывает Instance.Reset()
```

<a id="sym-1144209"></a>

## FTaggedAssetBrowserConfigurationCustomization::~FTaggedAssetBrowserConfigurationCustomization

Source/Editor/UserAssetTagsEditor/Private/Customizations/TaggedAssetBrowserConfigurationCustomization.cpp, строка 12 · function

```
FTaggedAssetBrowserConfigurationCustomization::~FTaggedAssetBrowserConfigurationCustomization()
```

Передаёт управление FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-1144210"></a>

## FTaggedAssetBrowserConfigurationCustomization::CustomizeDetails

Source/Editor/UserAssetTagsEditor/Private/Customizations/TaggedAssetBrowserConfigurationCustomization.cpp, строка 17 · function

```
void FTaggedAssetBrowserConfigurationCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 17–84

```
19 Объявляет — TArray<TWeakObjectPtr<UObject>> OutObjects;
20 Вызывает DetailBuilder.GetObjectsBeingCustomized(OutObjects)
22 Объявляет — UObject* EditedObject = OutObjects[0].Get();
23 Записывает в ConfigurationAsset значение Cast<UTaggedAssetBrowserConfiguration>(EditedObject)
25 Если (OnObjectPropertyChangeDelegateHandle.IsValid() == false)
27   Записывает в OnObjectPropertyChangeDelegateHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &FTaggedAssetBrowserConfigurationCustomization::OnObjectPropertyChanged)
31 Если (ConfigurationAsset->bIsExtension == false)
33   Завершает вызов без значения
36 Иначе
38   Записывает в ProfileNameHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UTaggedAssetBrowserConfiguration, ProfileName))
39   Вызывает ProfileNameHandle->SetOnPropertyResetToDefault(FSimpleDelegate::CreateSP(this, &FTaggedAssetBrowserConfigurationCustomization::OnProfileNameReset))
40   Объявляет — IDetailPropertyRow& Row = *DetailBuilder.EditDefaultProperty(ProfileNameHandle);
42   Объявляет — TSharedPtr<SWidget> DefaultNameWidget;
43   Объявляет — TSharedPtr<SWidget> DefaultValueWidget;
44   Вызывает Row.GetDefaultWidgets(DefaultNameWidget, DefaultValueWidget, false)
45   Вызывает Row.CustomWidget(false)
46   Операция — (*Row.CustomNameWidget()) [ DefaultNameWidget.ToSharedRef() ]
51   Вызывает Algo::Transform(GetProfileNameSuggestionsForExtension(), AvailableProfileNames, [](const FString& Name) { return MakeShared<FString>(Name); })
56   Объявляет — FString CurrentProfileName = GetCurrentProfileName().ToString();
57   Объявляет — TSharedPtr<FString>* ExistingCurrentProfileNamePtr = AvailableProfileNames.FindByPredicate([this, CurrentProfileName](TSharedPtr<FString> Candidate) { return Candidate->Equals(CurrentProfileName); });
63   Если (ExistingCurrentProfileNamePtr)
65     Записывает в InitialProfileName значение *ExistingCurrentProfileNamePtr
69   Иначе
71     Записывает в InitialProfileName значение MakeShared<FString>()
72     Записывает в *InitialProfileName значение CurrentProfileName
73     Вызывает AvailableProfileNames.Insert(InitialProfileName, 0)
76   Операция — (*Row.CustomValueWidget()) [ SNew(STextComboBox) .OptionsSource(&AvailableProfileNames) .InitiallySelectedItem(InitialProfileName) .OnSelectionChanged(STextComboBox::FOnTextSelectionChanged::CreateSP(this, &FTaggedAssetBrowserConfigurationCustomization::OnProfileNameSelectionChanged)) ]
```

<a id="sym-1144211"></a>

## FTaggedAssetBrowserConfigurationCustomization::CustomizeDetails::__anon80618ad60102

Source/Editor/UserAssetTagsEditor/Private/Customizations/TaggedAssetBrowserConfigurationCustomization.cpp, строка 52 · function

```
FTaggedAssetBrowserConfigurationCustomization::CustomizeDetails::__anon80618ad60102(const FString& Name)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — []
53 Возвращает MakeShared<FString>(Name)
```

<a id="sym-1144212"></a>

## FTaggedAssetBrowserConfigurationCustomization::CustomizeDetails::__anon80618ad60202

Source/Editor/UserAssetTagsEditor/Private/Customizations/TaggedAssetBrowserConfigurationCustomization.cpp, строка 58 · function

```
FTaggedAssetBrowserConfigurationCustomization::CustomizeDetails::__anon80618ad60202(TSharedPtr<FString> Candidate)
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — [this, CurrentProfileName]
59 Возвращает Candidate->Equals(CurrentProfileName)
```

<a id="sym-1144213"></a>

## FTaggedAssetBrowserConfigurationCustomization::CustomizeDetails

Source/Editor/UserAssetTagsEditor/Private/Customizations/TaggedAssetBrowserConfigurationCustomization.cpp, строка 86 · function

```
void FTaggedAssetBrowserConfigurationCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 86–90

```
88 Записывает в DetaillLayoutBuilderWeak значение DetailBuilder
89 Вызывает IDetailCustomization::CustomizeDetails(DetailBuilder)
```

<a id="sym-1144214"></a>

## FTaggedAssetBrowserConfigurationCustomization::GetProfileNameSuggestionsForExtension

Source/Editor/UserAssetTagsEditor/Private/Customizations/TaggedAssetBrowserConfigurationCustomization.cpp, строка 92 · function

```
TArray<FString> FTaggedAssetBrowserConfigurationCustomization::GetProfileNameSuggestionsForExtension() const
```

AST · строки 92–111

```
94 Если (ConfigurationAsset.IsValid() == false)
96   Возвращает {}
99 Если (ConfigurationAsset->bIsExtension)
101   Объявляет — TArray<FString> Result;
102   Вызывает Algo::Transform(UE::UserAssetTags::FindAllStandaloneConfigurationAssetProfileNames(), Result, [](const FName& Name) { return Name.ToString(); })
107   Возвращает Result
110 Возвращает {}
```

<a id="sym-1144215"></a>

## FTaggedAssetBrowserConfigurationCustomization::GetProfileNameSuggestionsForExtension::__anon80618ad60302

Source/Editor/UserAssetTagsEditor/Private/Customizations/TaggedAssetBrowserConfigurationCustomization.cpp, строка 103 · function

```
FTaggedAssetBrowserConfigurationCustomization::GetProfileNameSuggestionsForExtension::__anon80618ad60302(const FName& Name)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — []
104 Возвращает Name.ToString()
```

<a id="sym-1144216"></a>

## FTaggedAssetBrowserConfigurationCustomization::GetCurrentProfileName

Source/Editor/UserAssetTagsEditor/Private/Customizations/TaggedAssetBrowserConfigurationCustomization.cpp, строка 113 · function

```
FName FTaggedAssetBrowserConfigurationCustomization::GetCurrentProfileName() const
```

AST · строки 113–118

```
115 Объявляет — FName Value;
116 Вызывает ProfileNameHandle->GetValue(Value)
117 Возвращает Value
```

<a id="sym-1144217"></a>

## FTaggedAssetBrowserConfigurationCustomization::OnProfileNameSelectionChanged

Source/Editor/UserAssetTagsEditor/Private/Customizations/TaggedAssetBrowserConfigurationCustomization.cpp, строка 120 · function

```
void FTaggedAssetBrowserConfigurationCustomization::OnProfileNameSelectionChanged(TSharedPtr<FString> Text,ESelectInfo::Type SelectInfo) const
```

AST · строки 120–126

```
122 Если (Text.IsValid())
124   Вызывает ProfileNameHandle->SetValue(FName(*Text))
```

<a id="sym-1144218"></a>

## FTaggedAssetBrowserConfigurationCustomization::OnProfileNameReset

Source/Editor/UserAssetTagsEditor/Private/Customizations/TaggedAssetBrowserConfigurationCustomization.cpp, строка 128 · function

```
void FTaggedAssetBrowserConfigurationCustomization::OnProfileNameReset()
```

AST · строки 128–131

```
130 Вызывает DetaillLayoutBuilderWeak.Pin()->ForceRefreshDetails()
```

<a id="sym-1144219"></a>

## FTaggedAssetBrowserConfigurationCustomization::OnObjectPropertyChanged

Source/Editor/UserAssetTagsEditor/Private/Customizations/TaggedAssetBrowserConfigurationCustomization.cpp, строка 133 · function

```
void FTaggedAssetBrowserConfigurationCustomization::OnObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 133–142

```
135 Если (Object->IsA<UTaggedAssetBrowserConfiguration>())
137   Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UTaggedAssetBrowserConfiguration, bIsExtension))
139     Вызывает DetaillLayoutBuilderWeak.Pin()->ForceRefreshDetails()
```

<a id="sym-1144220"></a>

## FTaggedAssetBrowserConfigurationCustomization::FTaggedAssetBrowserConfigurationCustomization

Source/Editor/UserAssetTagsEditor/Private/Customizations/TaggedAssetBrowserConfigurationCustomization.h, строка 15 · prototype

```
FTaggedAssetBrowserConfigurationCustomization::FTaggedAssetBrowserConfigurationCustomization()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1144221"></a>

## FTaggedAssetBrowserConfigurationCustomization::MakeInstance

Source/Editor/UserAssetTagsEditor/Private/Customizations/TaggedAssetBrowserConfigurationCustomization.h, строка 18 · function

```
TSharedRef<IDetailCustomization> FTaggedAssetBrowserConfigurationCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShared<FTaggedAssetBrowserConfigurationCustomization>()
```

<a id="sym-1144222"></a>

## FTaggedAssetBrowserConfigurationCustomization::CustomizeDetails

Source/Editor/UserAssetTagsEditor/Private/Customizations/TaggedAssetBrowserConfigurationCustomization.h, строка 23 · prototype

```
void FTaggedAssetBrowserConfigurationCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144210)

<a id="sym-1144223"></a>

## FTaggedAssetBrowserConfigurationCustomization::CustomizeDetails

Source/Editor/UserAssetTagsEditor/Private/Customizations/TaggedAssetBrowserConfigurationCustomization.h, строка 24 · prototype

```
void FTaggedAssetBrowserConfigurationCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144213)

<a id="sym-1144224"></a>

## FTaggedAssetBrowserConfigurationCustomization::GetProfileNameSuggestionsForExtension

Source/Editor/UserAssetTagsEditor/Private/Customizations/TaggedAssetBrowserConfigurationCustomization.h, строка 27 · prototype

```
TArray<FString> FTaggedAssetBrowserConfigurationCustomization::GetProfileNameSuggestionsForExtension() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144214)

<a id="sym-1144225"></a>

## FTaggedAssetBrowserConfigurationCustomization::GetCurrentProfileName

Source/Editor/UserAssetTagsEditor/Private/Customizations/TaggedAssetBrowserConfigurationCustomization.h, строка 28 · prototype

```
FName FTaggedAssetBrowserConfigurationCustomization::GetCurrentProfileName() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144216)

<a id="sym-1144226"></a>

## FTaggedAssetBrowserConfigurationCustomization::OnProfileNameSelectionChanged

Source/Editor/UserAssetTagsEditor/Private/Customizations/TaggedAssetBrowserConfigurationCustomization.h, строка 30 · prototype

```
void FTaggedAssetBrowserConfigurationCustomization::OnProfileNameSelectionChanged(TSharedPtr<FString> Text,ESelectInfo::Type SelectInfo) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144217)

<a id="sym-1144227"></a>

## FTaggedAssetBrowserConfigurationCustomization::OnProfileNameReset

Source/Editor/UserAssetTagsEditor/Private/Customizations/TaggedAssetBrowserConfigurationCustomization.h, строка 31 · prototype

```
void FTaggedAssetBrowserConfigurationCustomization::OnProfileNameReset()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144218)

<a id="sym-1144228"></a>

## FTaggedAssetBrowserConfigurationCustomization::OnObjectPropertyChanged

Source/Editor/UserAssetTagsEditor/Private/Customizations/TaggedAssetBrowserConfigurationCustomization.h, строка 33 · prototype

```
void FTaggedAssetBrowserConfigurationCustomization::OnObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144219)

<a id="sym-1144229"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::Initialize

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 12 · function

```
void UTaggedAssetBrowserConfigurationHierarchyViewModel::Initialize(UTaggedAssetBrowserConfiguration & InAsset)
```

AST · строки 12–17

```
14 Записывает в ConfigurationAsset значение &InAsset
16 Вызывает Super::Initialize()
```

<a id="sym-1144230"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::InitializeInternal

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 19 · function

```
void UTaggedAssetBrowserConfigurationHierarchyViewModel::InitializeInternal()
```

Передаёт управление FCoreUObjectDelegates::OnObjectPropertyChanged.AddUObject с аргументами this, &UTaggedAssetBrowserConfigurationHierarchyViewModel::EmptyCache. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddUObject(this, &UTaggedAssetBrowserConfigurationHierarchyViewModel::EmptyCache)
```

<a id="sym-1144231"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::FinalizeInternal

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 24 · function

```
void UTaggedAssetBrowserConfigurationHierarchyViewModel::FinalizeInternal()
```

Передаёт управление FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-1144232"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::GetHierarchyRoot

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 29 · function

```
UHierarchyRoot * UTaggedAssetBrowserConfigurationHierarchyViewModel::GetHierarchyRoot() const
```

AST · строки 29–37

```
31 Если (ConfigurationAsset.IsValid())
33   Возвращает ConfigurationAsset->FilterRoot
36 Возвращает nullptr
```

<a id="sym-1144233"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::CreateCustomViewModelForElement

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 39 · function

```
TSharedPtr<FHierarchyElementViewModel> UTaggedAssetBrowserConfigurationHierarchyViewModel::CreateCustomViewModelForElement(UHierarchyElement * Element,TSharedPtr<FHierarchyElementViewModel> Parent)
```

AST · строки 39–49

```
41 Объявляет — FUserAssetTagsEditorModule& UserAssetTagsEditorModule = FUserAssetTagsEditorModule::Get();
42 Если (UserAssetTagsEditorModule.GetConfigurationHierarchyViewModelFactories().Contains(Element->GetClass()))
44   Возвращает UserAssetTagsEditorModule.GetConfigurationHierarchyViewModelFactories()[Element->GetClass()].Execute(Element, Parent, this)
47 Вызывает UE_LOGFMT(LogUserAssetTags, Display, "No custom view model was specified for hierarchy element type {0}. Falling back to default view model. Alternatively, you can register a view model using FUserAssetTagsEditorModule::RegisterConfigurationHierarchyElementViewModel.", Element->GetClass()->GetDisplayNameText().ToString())
48 Возвращает nullptr
```

<a id="sym-1144234"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::GetSectionDataClass

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 51 · function

```
TSubclassOf<UHierarchySection> UTaggedAssetBrowserConfigurationHierarchyViewModel::GetSectionDataClass() const
```

Возвращает результат UTaggedAssetBrowserSection::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает UTaggedAssetBrowserSection::StaticClass()
```

<a id="sym-1144235"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::GetAdditionalTypesToAddInUi

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 56 · function

```
TArray<TSubclassOf<UHierarchyElement>> UTaggedAssetBrowserConfigurationHierarchyViewModel::GetAdditionalTypesToAddInUi() const
```

AST · строки 56–81

```
58 Объявляет — TArray<TSubclassOf<UHierarchyElement>> Result;
60 Если (AdditionalTypesCache.IsSet() == false)
62   Если (ConfigurationAsset->bIsExtension)
64     Вызывает Algo::Transform(GetAdditionalTypesToAddInUi_Extension(), Result, [](TSubclassOf<UTaggedAssetBrowserFilterBase> Candidate) { return Candidate; })
69   Иначе
71     Вызывает Algo::Transform(GetAdditionalTypesToAddInUi_Standalone(), Result, [](TSubclassOf<UTaggedAssetBrowserFilterBase> Candidate) { return Candidate; })
77   Записывает в AdditionalTypesCache значение Result
80 Возвращает AdditionalTypesCache.GetValue()
```

<a id="sym-1144236"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::GetAdditionalTypesToAddInUi::__anonbb1fe1dc0102

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 65 · function

```
UTaggedAssetBrowserConfigurationHierarchyViewModel::GetAdditionalTypesToAddInUi::__anonbb1fe1dc0102(TSubclassOf<UTaggedAssetBrowserFilterBase> Candidate)
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — []
66 Возвращает Candidate
```

<a id="sym-1144237"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::GetAdditionalTypesToAddInUi::__anonbb1fe1dc0202

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 72 · function

```
UTaggedAssetBrowserConfigurationHierarchyViewModel::GetAdditionalTypesToAddInUi::__anonbb1fe1dc0202(TSubclassOf<UTaggedAssetBrowserFilterBase> Candidate)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — []
73 Возвращает Candidate
```

<a id="sym-1144238"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::GetAdditionalTypesToAddInUi_Standalone

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 83 · function

```
TArray<TSubclassOf<UTaggedAssetBrowserFilterBase>> UTaggedAssetBrowserConfigurationHierarchyViewModel::GetAdditionalTypesToAddInUi_Standalone() const
```

AST · строки 83–104

```
85 Объявляет — TArray<TSubclassOf<UTaggedAssetBrowserFilterBase>> Result = ConfigurationAsset->StandaloneData.StandaloneFilterClasses;
87 Вызывает Result.RemoveAll([](TSubclassOf<UTaggedAssetBrowserFilterBase> Candidate) { if(Candidate == nullptr) { return true; } if(Candidate->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated)) { UE_LOGFMT(LogUserAssetTags, Warning, "Abstract or deprecated class found in list of valid default filter classes in {Candidate}", Candidate->GetName()); return true; } return false; })
103 Возвращает Result
```

<a id="sym-1144239"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::GetAdditionalTypesToAddInUi_Standalone::__anonbb1fe1dc0302

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 88 · function

```
UTaggedAssetBrowserConfigurationHierarchyViewModel::GetAdditionalTypesToAddInUi_Standalone::__anonbb1fe1dc0302(TSubclassOf<UTaggedAssetBrowserFilterBase> Candidate)
```

Лямбда AST · строки 88–101

```
87 Захват лямбды — []
89 Если (Candidate == nullptr)
91   Возвращает true
94 Если (Candidate->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated))
96   Вызывает UE_LOGFMT(LogUserAssetTags, Warning, "Abstract or deprecated class found in list of valid default filter classes in {Candidate}", Candidate->GetName())
97   Возвращает true
100 Возвращает false
```

<a id="sym-1144240"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::GetAdditionalTypesToAddInUi_Extension

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 106 · function

```
TArray<TSubclassOf<UTaggedAssetBrowserFilterBase>> UTaggedAssetBrowserConfigurationHierarchyViewModel::GetAdditionalTypesToAddInUi_Extension() const
```

AST · строки 106–139

```
108 Объявляет — TArray<FAssetData> StandaloneConfigurationAssets = UE::UserAssetTags::FindStandaloneConfigurationForExtension(ConfigurationAsset.Get());
110 Если (StandaloneConfigurationAssets.Num() >= 1)
112   Если (StandaloneConfigurationAssets.Num() > 1)
114     Вызывает UE_LOGFMT(LogUserAssetTags, Warning, "Encountered multiple standalone configurations with profile name {0}. Selecting first one, which might be wrong.", ConfigurationAsset->ProfileName)
117   Объявляет — TArray<TSubclassOf<UTaggedAssetBrowserFilterBase>> Result = Cast<UTaggedAssetBrowserConfiguration>(StandaloneConfigurationAssets[0].GetAsset())->StandaloneData.ExtensionFilterClasses;
119   Вызывает Result.RemoveAll([](TSubclassOf<UTaggedAssetBrowserFilterBase> Candidate) { if(Candidate == nullptr) { return true; } if(Candidate->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated)) { UE_LOGFMT(LogUserAssetTags, Warning, "Abstract or deprecated class found in list of valid extension filter classes in {0}", Candidate->GetName()); return true; } return false; })
135   Возвращает Result
138 Возвращает {}
```

<a id="sym-1144241"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::GetAdditionalTypesToAddInUi_Extension::__anonbb1fe1dc0402

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 120 · function

```
UTaggedAssetBrowserConfigurationHierarchyViewModel::GetAdditionalTypesToAddInUi_Extension::__anonbb1fe1dc0402(TSubclassOf<UTaggedAssetBrowserFilterBase> Candidate)
```

Лямбда AST · строки 120–133

```
119 Захват лямбды — []
121 Если (Candidate == nullptr)
123   Возвращает true
126 Если (Candidate->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated))
128   Вызывает UE_LOGFMT(LogUserAssetTags, Warning, "Abstract or deprecated class found in list of valid extension filter classes in {0}", Candidate->GetName())
129   Возвращает true
132 Возвращает false
```

<a id="sym-1144242"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::EmptyCache

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 141 · function

```
void UTaggedAssetBrowserConfigurationHierarchyViewModel::EmptyCache(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 141–148

```
144 Если (Object->IsA<UTaggedAssetBrowserConfiguration>())
146   Вызывает AdditionalTypesCache.Reset()
```

<a id="sym-1144243"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_Root::CanDropOnInternal

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 152 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback UE::UserAssetTags::ViewModels::FFilterViewModel_Root::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel> DraggedElement,EItemDropZone ItemDropZone)
```

AST · строки 152–170

```
154 Объявляет — FResultWithUserFeedback Results(true);
157 Если (DraggedElement->GetData()->IsA<UHierarchySection>() && ItemDropZone == EItemDropZone::OntoItem)
159   Возвращает false
162 Объявляет — FDataHierarchyElementMetaData_SectionAssociation SectionAssociation = DraggedElement->GetData()->FindMetaDataOfTypeOrDefault<FDataHierarchyElementMetaData_SectionAssociation>();
163 Если (SectionAssociation.Section != HierarchyViewModel->GetActiveHierarchySectionViewModel()->GetSectionData())
165   Объявляет — FText BaseMessage = LOCTEXT("RootDrop_SectionChange", "The drop will change the section for element {0} to {1}");
166   Записывает в Results.UserFeedback значение FText::FormatOrdered(BaseMessage, DraggedElement->ToStringAsText(), HierarchyViewModel->GetActiveHierarchySectionViewModel()->GetSectionNameAsText())
169 Возвращает Results
```

<a id="sym-1144244"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_Root::GetObjectForEditing

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 172 · function

```
UObject * UE::UserAssetTags::ViewModels::FFilterViewModel_Root::GetObjectForEditing()
```

AST · строки 172–175

```
174 Возвращает Cast<UTaggedAssetBrowserConfigurationHierarchyViewModel>(GetHierarchyViewModel())->GetConfigurationAsset()
```

<a id="sym-1144245"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_All::FFilterViewModel_All

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 177 · function

```
UE::UserAssetTags::ViewModels::FFilterViewModel_All::FFilterViewModel_All(UTaggedAssetBrowserFilter_All * InFilter,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UDataHierarchyViewModelBase> InHierarchyViewModel)
```

AST · строки 177–180

```
178 Инициализирует — : FFilterViewModelBase(InFilter, InParent, InHierarchyViewModel)
179 Пустое тело функции.
```

<a id="sym-1144246"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_Section::FFilterViewModel_Section

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 182 · function

```
UE::UserAssetTags::ViewModels::FFilterViewModel_Section::FFilterViewModel_Section(UTaggedAssetBrowserSection * InSection,TSharedRef<FHierarchyRootViewModel> InParent,TWeakObjectPtr<UDataHierarchyViewModelBase> ViewModel)
```

AST · строки 182–185

```
183 Инициализирует — : FHierarchySectionViewModel(InSection, InParent, ViewModel)
184 Пустое тело функции.
```

<a id="sym-1144247"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_Section::GetSectionImageBrush

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 187 · function

```
const FSlateBrush * UE::UserAssetTags::ViewModels::FFilterViewModel_Section::GetSectionImageBrush() const
```

AST · строки 187–195

```
189 Если (const UTaggedAssetBrowserSection* Section = GetData<UTaggedAssetBrowserSection>())
191   Возвращает Section->IconData.GetImageBrush()
194 Возвращает FAppStyle::GetNoBrush()
```

<a id="sym-1144248"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_Section::CanContainInternal

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 197 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback UE::UserAssetTags::ViewModels::FFilterViewModel_Section::CanContainInternal(TSubclassOf<UHierarchyElement> InHierarchyElementType)
```

AST · строки 197–206

```
199 Если (InHierarchyElementType->IsChildOf<UHierarchySection>())
201   Возвращает false
205 Возвращает true
```

<a id="sym-1144249"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModelBase::FFilterViewModelBase

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 208 · function

```
UE::UserAssetTags::ViewModels::FFilterViewModelBase::FFilterViewModelBase(UTaggedAssetBrowserFilterBase * InFilter,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UDataHierarchyViewModelBase> InHierarchyViewModel)
```

AST · строки 208–211

```
209 Инициализирует — : FHierarchyItemViewModel(InFilter, InParent, InHierarchyViewModel)
210 Пустое тело функции.
```

<a id="sym-1144250"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTag::FFilterViewModel_UserAssetTag

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 213 · function

```
UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTag::FFilterViewModel_UserAssetTag(UTaggedAssetBrowserFilter_UserAssetTag * InFilter,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UDataHierarchyViewModelBase> InHierarchyViewModel)
```

AST · строки 213–216

```
214 Инициализирует — : FFilterViewModelBase(InFilter, InParent, InHierarchyViewModel)
215 Пустое тело функции.
```

<a id="sym-1144251"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTag::CanContainInternal

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 218 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTag::CanContainInternal(TSubclassOf<UHierarchyElement> InHierarchyElementType)
```

AST · строки 218–228

```
220 Если (InHierarchyElementType->IsChildOf<UTaggedAssetBrowserFilter_UserAssetTag>())
222   Возвращает true
225 Объявляет — FResultWithUserFeedback Results(false);
226 Записывает в Results.UserFeedback значение LOCTEXT("TagCanContain_Denied", "Asset Tags can only contain other Asset Tags.")
227 Возвращает Results
```

<a id="sym-1144252"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTag::RenameInternal

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 230 · function

```
void UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTag::RenameInternal(FName NewName)
```

AST · строки 230–233

```
232 Вызывает GetDataMutable<UTaggedAssetBrowserFilter_UserAssetTag>()->SetUserAssetTag(NewName)
```

<a id="sym-1144253"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTagCollection::FFilterViewModel_UserAssetTagCollection

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 235 · function

```
UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTagCollection::FFilterViewModel_UserAssetTagCollection(UTaggedAssetBrowserFilter_UserAssetTagCollection * InFilter,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UDataHierarchyViewModelBase> InHierarchyViewModel)
```

AST · строки 235–238

```
236 Инициализирует — : FFilterViewModelBase(InFilter, InParent, InHierarchyViewModel)
237 Пустое тело функции.
```

<a id="sym-1144254"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTagCollection::CanContainInternal

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 240 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTagCollection::CanContainInternal(TSubclassOf<UHierarchyElement> InHierarchyElementType)
```

AST · строки 240–250

```
242 Если (InHierarchyElementType->IsChildOf<UTaggedAssetBrowserFilter_UserAssetTag>())
244   Возвращает true
247 Объявляет — FResultWithUserFeedback Results(false);
248 Записывает в Results.UserFeedback значение LOCTEXT("TagCollectionCanContain_Denied", "Asset Tag Collections can only contain other Asset Tags.")
249 Возвращает Results
```

<a id="sym-1144255"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTagCollection::CanDropOnInternal

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 252 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTagCollection::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel> DraggedItem,EItemDropZone ItemDropZone)
```

AST · строки 252–260

```
254 Если (DraggedItem->GetData()->IsA<UTaggedAssetBrowserFilter_UserAssetTag>())
256   Объявляет — FResultWithUserFeedback Results(true);
257   Возвращает Results
259 Возвращает FHierarchyItemViewModel::CanDropOnInternal(DraggedItem, ItemDropZone)
```

<a id="sym-1144256"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTagCollection::RenameInternal

Source/Editor/UserAssetTagsEditor/Private/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.cpp, строка 262 · function

```
void UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTagCollection::RenameInternal(FName NewName)
```

AST · строки 262–265

```
264 Вызывает Cast<UTaggedAssetBrowserFilter_UserAssetTagCollection>(Element)->SetCollectionName(NewName)
```

<a id="sym-1144257"></a>

## UProjectUserAssetTagSettings::GetProjectUserAssetTagsForClass

Source/Editor/UserAssetTagsEditor/Private/Settings/ProjectUserAssetTagSettings.cpp, строка 5 · function

```
TSet<FName> UProjectUserAssetTagSettings::GetProjectUserAssetTagsForClass(const UClass * Class) const
```

AST · строки 5–14

```
7 Объявляет — FSoftClassPath ClassPath(Class);
8 Если (UserAssetTagsPerType.Contains(ClassPath))
10   Возвращает UserAssetTagsPerType[ClassPath].FavoriteUserAssetTags
13 Возвращает {}
```

<a id="sym-1144258"></a>

## UProjectUserAssetTagSettings::GetCategoryName

Source/Editor/UserAssetTagsEditor/Private/Settings/ProjectUserAssetTagSettings.cpp, строка 16 · function

```
FName UProjectUserAssetTagSettings::GetCategoryName() const
```

AST · строки 16–19

```
18 Возвращает NAME_Editor
```

<a id="sym-1144259"></a>

## UProjectUserAssetTagSettings::GetProjectUserAssetTagsForClass

Source/Editor/UserAssetTagsEditor/Private/Settings/ProjectUserAssetTagSettings.h, строка 22 · prototype

```
TSet<FName> UProjectUserAssetTagSettings::GetProjectUserAssetTagsForClass(const UClass * Class) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144257)

<a id="sym-1144260"></a>

## UProjectUserAssetTagSettings::GetCategoryName

Source/Editor/UserAssetTagsEditor/Private/Settings/ProjectUserAssetTagSettings.h, строка 24 · prototype

```
FName UProjectUserAssetTagSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144258)

<a id="sym-1144261"></a>

## FTaggedAssetBrowserEditorStyle::Register

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserEditorStyle.cpp, строка 17 · function

```
void FTaggedAssetBrowserEditorStyle::Register()
```

AST · строки 17–20

```
19 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-1144262"></a>

## FTaggedAssetBrowserEditorStyle::Unregister

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserEditorStyle.cpp, строка 22 · function

```
void FTaggedAssetBrowserEditorStyle::Unregister()
```

AST · строки 22–25

```
24 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-1144263"></a>

## FTaggedAssetBrowserEditorStyle::Shutdown

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserEditorStyle.cpp, строка 27 · function

```
void FTaggedAssetBrowserEditorStyle::Shutdown()
```

AST · строки 27–31

```
29 Вызывает Unregister()
30 Вызывает TaggedAssetBrowserEditorStyle.Reset()
```

<a id="sym-1144264"></a>

## FTaggedAssetBrowserEditorStyle::FTaggedAssetBrowserEditorStyle

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserEditorStyle.cpp, строка 33 · function

```
FTaggedAssetBrowserEditorStyle::FTaggedAssetBrowserEditorStyle()
```

AST · строки 33–38

```
33 Инициализирует — : FSlateStyleSet("TaggedAssetBrowserEditorStyle")
35 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
37 Вызывает InitStyle()
```

<a id="sym-1144265"></a>

## FTaggedAssetBrowserEditorStyle::InitStyle

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserEditorStyle.cpp, строка 40 · function

```
void FTaggedAssetBrowserEditorStyle::InitStyle()
```

AST · строки 40–63

```
42 Объявляет — const FTextBlockStyle NormalText = FAppStyle::GetWidgetStyle<FTextBlockStyle>("NormalText");
44 Вызывает Set("TaggedAssetBrowser.PropertySeparator", new FSlateColorBrush(FStyleColors::White25))
46 Объявляет — FTextBlockStyle AssetBrowserAssetTitleStyle = FAppStyle::GetWidgetStyle<FTextBlockStyle>("NormalText.Important");
47 Записывает в AssetBrowserAssetTitleStyle.Font.Size значение 12.f
48 Вызывает Set("TaggedAssetBrowser.AssetTitle", AssetBrowserAssetTitleStyle)
50 Объявляет — FTextBlockStyle AssetBrowserAssetTypeStyle = FAppStyle::GetWidgetStyle<FTextBlockStyle>("NormalText.Subdued");
51 Записывает в AssetBrowserAssetTypeStyle.Font.Size значение 10.f
52 Вызывает Set("TaggedAssetBrowser.AssetType", AssetBrowserAssetTypeStyle)
54 Вызывает Set("TaggedAssetBrowser.AssetTag.OuterBorder", new FSlateRoundedBoxBrush(FStyleColors::AccentGray, 6.f))
55 Вызывает Set("TaggedAssetBrowser.AssetTag.InnerBorder", new FSlateRoundedBoxBrush(FStyleColors::Black, 4.f))
57 Объявляет — FTextBlockStyle AssetTagText = NormalText;
59 Объявляет — FSlateFontInfo Font = FStyleFonts::Get().Normal;
60 Записывает в Font.Size значение 10.f
61 Вызывает AssetTagText.SetFont(Font)
62 Вызывает Set("TaggedAssetBrowser.AssetTag.Text", AssetTagText)
```

<a id="sym-1144266"></a>

## FTaggedAssetBrowserEditorStyle::ReloadTextures

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserEditorStyle.cpp, строка 65 · function

```
void FTaggedAssetBrowserEditorStyle::ReloadTextures()
```

AST · строки 65–68

```
67 Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-1144267"></a>

## FTaggedAssetBrowserEditorStyle::Get

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserEditorStyle.cpp, строка 70 · function

```
const FTaggedAssetBrowserEditorStyle & FTaggedAssetBrowserEditorStyle::Get()
```

Границы Ctags · строки 70–78

```
72 Если (!TaggedAssetBrowserEditorStyle.IsValid())
74   Записывает в TaggedAssetBrowserEditorStyle значение MakeShareable(new FTaggedAssetBrowserEditorStyle())
77 Возвращает *TaggedAssetBrowserEditorStyle
```

<a id="sym-1144268"></a>

## FTaggedAssetBrowserEditorStyle::ReinitializeStyle

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserEditorStyle.cpp, строка 80 · function

```
void FTaggedAssetBrowserEditorStyle::ReinitializeStyle()
```

AST · строки 80–85

```
82 Вызывает Unregister()
83 Вызывает TaggedAssetBrowserEditorStyle.Reset()
84 Вызывает Register()
```

<a id="sym-1144269"></a>

## FTaggedAssetBrowserSectionIconData::GetImageBrush

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 15 · function

```
const FSlateBrush * FTaggedAssetBrowserSectionIconData::GetImageBrush() const
```

AST · строки 15–46

```
17 Если (bUseTextureForIcon)
19   Если (TextureBrush.GetResourceObject() != Icon)
21     Вызывает Icon->WaitForStreaming()
22     Вызывает Icon->UpdateResource()
23     Вызывает TextureBrush.SetResourceObject(Icon)
26   Если (TextureBrush.GetResourceObject())
28     Возвращает &TextureBrush
31   Возвращает FAppStyle::GetNoBrush()
35 Если (StyleName.IsNone())
37   Возвращает FAppStyle::GetNoBrush()
40 Если (const FSlateBrush* Brush = FAppStyle::GetOptionalBrush(StyleName))
42   Возвращает Brush
45 Возвращает FAppStyle::GetNoBrush()
```

<a id="sym-1144270"></a>

## UTaggedAssetBrowserFilter_UserAssetTag::ToString

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 48 · function

```
FString UTaggedAssetBrowserFilter_UserAssetTag::ToString() const
```

Возвращает результат UserAssetTag.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает UserAssetTag.ToString()
```

<a id="sym-1144271"></a>

## UTaggedAssetBrowserFilter_UserAssetTag::GetIcon

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 53 · function

```
FSlateIcon UTaggedAssetBrowserFilter_UserAssetTag::GetIcon() const
```

AST · строки 53–56

```
55 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Tag")
```

<a id="sym-1144272"></a>

## UTaggedAssetBrowserFilter_UserAssetTag::DoesAssetHaveTag

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 58 · function

```
bool UTaggedAssetBrowserFilter_UserAssetTag::DoesAssetHaveTag(const FAssetData & AssetCandidate) const
```

Возвращает результат UE::UserAssetTags::HasUserAssetTag с аргументами AssetCandidate, UserAssetTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает UE::UserAssetTags::HasUserAssetTag(AssetCandidate, UserAssetTag)
```

<a id="sym-1144273"></a>

## UTaggedAssetBrowserFilter_UserAssetTag::ModifyARFilterInternal

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 63 · function

```
void UTaggedAssetBrowserFilter_UserAssetTag::ModifyARFilterInternal(FARFilter & Filter) const
```

AST · строки 63–68

```
67 Вызывает Filter.TagsAndValues.Add(FName(UE::UserAssetTags::GetUATPrefixedTag(UserAssetTag)), TOptional<FString>())
```

<a id="sym-1144274"></a>

## UTaggedAssetBrowserFilter_UserAssetTag::ShouldFilterAssetInternal

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 70 · function

```
bool UTaggedAssetBrowserFilter_UserAssetTag::ShouldFilterAssetInternal(const FAssetData & InAssetData) const
```

AST · строки 70–92

```
73 Объявляет — TArray<const UTaggedAssetBrowserFilter_UserAssetTag*> TagsToTest = { this };
75 Цикл — for(const UTaggedAssetBrowserFilter_UserAssetTag* Parent = this; Parent; Parent = Cast<UTaggedAssetBrowserFilter_UserAssetTag>(Parent->GetOuter()))
77   Вызывает TagsToTest.Add(Parent)
80 Перебор — for(const UTaggedAssetBrowserFilter_UserAssetTag* TagToTest : TagsToTest)
85   Если (TagToTest->DoesAssetHaveTag(InAssetData) == false)
87     Возвращает true
91 Возвращает false
```

<a id="sym-1144275"></a>

## UTaggedAssetBrowserFilter_UserAssetTag::SetUserAssetTag

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 94 · function

```
void UTaggedAssetBrowserFilter_UserAssetTag::SetUserAssetTag(FName InUserAssetTag)
```

Выполняет присваивание UserAssetTag из InUserAssetTag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–97

```
96 Записывает в UserAssetTag значение InUserAssetTag
```

<a id="sym-1144276"></a>

## UTaggedAssetBrowserFilter_UserAssetTagCollection::ToString

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 99 · function

```
FString UTaggedAssetBrowserFilter_UserAssetTagCollection::ToString() const
```

Возвращает результат Name.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает Name.ToString()
```

<a id="sym-1144277"></a>

## UTaggedAssetBrowserFilter_UserAssetTagCollection::GetTooltip

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 104 · function

```
FText UTaggedAssetBrowserFilter_UserAssetTagCollection::GetTooltip() const
```

AST · строки 104–107

```
106 Возвращает Description
```

<a id="sym-1144278"></a>

## UTaggedAssetBrowserFilter_UserAssetTagCollection::GetIcon

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 109 · function

```
FSlateIcon UTaggedAssetBrowserFilter_UserAssetTagCollection::GetIcon() const
```

AST · строки 109–112

```
111 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.TagCollection")
```

<a id="sym-1144279"></a>

## UTaggedAssetBrowserFilter_UserAssetTagCollection::CreateAdditionalWidgets

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 114 · function

```
void UTaggedAssetBrowserFilter_UserAssetTagCollection::CreateAdditionalWidgets(TSharedPtr<SHorizontalBox> ExtensionBox)
```

AST · строки 114–128

```
116 Операция — ExtensionBox->AddSlot() .AutoWidth() .Padding(2.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "HintText") .Text_UObject(this, &UTaggedAssetBrowserFilter_UserAssetTagCollection::GetContainedChildrenNumberText) .Visibility_UObject(this, &UTaggedAssetBrowserFilter_UserAssetTagCollection::GetContainedChildrenNumberTextVisibility) .ToolTipText_UObject(this, &UTaggedAssetBrowserFilter_UserAssetTagCollection::GetContainedChildrenNumberTooltip) ]
```

<a id="sym-1144280"></a>

## UTaggedAssetBrowserFilter_UserAssetTagCollection::ModifyARFilterInternal

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 130 · function

```
void UTaggedAssetBrowserFilter_UserAssetTagCollection::ModifyARFilterInternal(FARFilter & Filter) const
```

AST · строки 130–140

```
132 Объявляет — TArray<const UTaggedAssetBrowserFilter_UserAssetTag*> UserAssetTagChildren;
133 Вызывает GetChildrenOfType(UserAssetTagChildren, false)
136 Перебор — for(const UTaggedAssetBrowserFilter_UserAssetTag* UserAssetTagFilter : UserAssetTagChildren)
138   Вызывает UserAssetTagFilter->ModifyARFilter(Filter)
```

<a id="sym-1144281"></a>

## UTaggedAssetBrowserFilter_UserAssetTagCollection::ShouldFilterAssetInternal

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 142 · function

```
bool UTaggedAssetBrowserFilter_UserAssetTagCollection::ShouldFilterAssetInternal(const FAssetData & InAssetData) const
```

AST · строки 142–163

```
144 Объявляет — TArray<const UTaggedAssetBrowserFilter_UserAssetTag*> UserAssetTagChildren;
145 Вызывает GetChildrenOfType(UserAssetTagChildren, false)
147 Объявляет — bool bDoesAnyTagPass = false;
149 Перебор — for(const UTaggedAssetBrowserFilter_UserAssetTag* UserAssetTagFilter : UserAssetTagChildren)
151   Если (UserAssetTagFilter->ShouldFilterAsset(InAssetData) == false)
153     Записывает в bDoesAnyTagPass значение true
156   Если (bDoesAnyTagPass)
158     Возвращает false
162 Возвращает true
```

<a id="sym-1144282"></a>

## UTaggedAssetBrowserFilter_UserAssetTagCollection::GetContainedChildrenNumberText

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 165 · function

```
FText UTaggedAssetBrowserFilter_UserAssetTagCollection::GetContainedChildrenNumberText() const
```

AST · строки 165–169

```
167 Объявляет — FText BaseMessage = FText::AsCultureInvariant("(+{0})");
168 Возвращает FText::FormatOrdered(BaseMessage, FText::AsNumber(GetChildren().Num()))
```

<a id="sym-1144283"></a>

## UTaggedAssetBrowserFilter_UserAssetTagCollection::GetContainedChildrenNumberTextVisibility

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 171 · function

```
EVisibility UTaggedAssetBrowserFilter_UserAssetTagCollection::GetContainedChildrenNumberTextVisibility() const
```

AST · строки 171–174

```
173 Возвращает GetChildren().Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1144284"></a>

## UTaggedAssetBrowserFilter_UserAssetTagCollection::GetContainedChildrenNumberTooltip

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 176 · function

```
FText UTaggedAssetBrowserFilter_UserAssetTagCollection::GetContainedChildrenNumberTooltip() const
```

AST · строки 176–180

```
178 Объявляет — FText BaseMessage = LOCTEXT("UserAssetTagCollection_ChildrenHintTooltip", "This collection contains {0} {0}|plural(one=tag,other=tags).");
179 Возвращает FText::FormatOrdered(BaseMessage, FText::AsNumber(GetChildren().Num()))
```

<a id="sym-1144285"></a>

## UTaggedAssetBrowserFilter_UserAssetTagCollection::SetCollectionName

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 182 · function

```
void UTaggedAssetBrowserFilter_UserAssetTagCollection::SetCollectionName(FName InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–185

```
184 Записывает в Name значение InName
```

<a id="sym-1144286"></a>

## UTaggedAssetBrowserFilter_Recent::InitializeInternal

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 187 · function

```
void UTaggedAssetBrowserFilter_Recent::InitializeInternal(const FTaggedAssetBrowserContext & InContext)
```

AST · строки 187–194

```
189 Записывает в ListAttribute значение InContext.TaggedAssetBrowser.Pin()->GetFavoritesListAttribute()
190 Если (ListAttribute.Get(nullptr) == nullptr)
192   Вызывает UE_LOGFMT(LogUserAssetTags, Warning, "Filter could not be initialized. No favorites list specified.")
```

<a id="sym-1144287"></a>

## UTaggedAssetBrowserFilter_Recent::ShouldFilterAssetInternal

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 196 · function

```
bool UTaggedAssetBrowserFilter_Recent::ShouldFilterAssetInternal(const FAssetData & InAssetData) const
```

AST · строки 196–199

```
198 Возвращает !IsAssetRecent(InAssetData)
```

<a id="sym-1144288"></a>

## UTaggedAssetBrowserFilter_Recent::GetIcon

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 201 · function

```
FSlateIcon UTaggedAssetBrowserFilter_Recent::GetIcon() const
```

AST · строки 201–204

```
203 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Recent")
```

<a id="sym-1144289"></a>

## UTaggedAssetBrowserFilter_Recent::IsAssetRecent

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 206 · function

```
bool UTaggedAssetBrowserFilter_Recent::IsAssetRecent(const FAssetData & AssetCandidate) const
```

AST · строки 206–214

```
208 Если (ListAttribute.Get(nullptr) != nullptr)
210   Возвращает ListAttribute.Get()->FindMRUItemIdx(AssetCandidate.PackageName.ToString()) != INDEX_NONE
213 Возвращает false
```

<a id="sym-1144290"></a>

## UTaggedAssetBrowserFilter_Directories::ToString

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 216 · function

```
FString UTaggedAssetBrowserFilter_Directories::ToString() const
```

AST · строки 216–238

```
218 Если (!FilterName.IsNone())
220   Возвращает FilterName.ToString()
223 Если (!DirectoryPaths.IsEmpty())
225   Объявляет — const FDirectoryPath& FirstDirectoryPath = DirectoryPaths[0];
227   Объявляет — int32 LeafIndex = INDEX_NONE;
228   Если (FirstDirectoryPath.Path.FindLastChar(TEXT('/'), LeafIndex))
230     Если (LeafIndex != INDEX_NONE)
232       Возвращает FirstDirectoryPath.Path.RightChop(LeafIndex + 1)
237 Возвращает UTaggedAssetBrowserFilterBase::ToString()
```

<a id="sym-1144291"></a>

## UTaggedAssetBrowserFilter_Directories::ModifyARFilterInternal

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 240 · function

```
void UTaggedAssetBrowserFilter_Directories::ModifyARFilterInternal(FARFilter & Filter) const
```

AST · строки 240–255

```
245 Объявляет — UContentBrowserDataSubsystem* ContentBrowserDataSubsystem = IContentBrowserDataModule::Get().GetSubsystem();
246 Объявляет — TArray<FName> VirtualPackagePaths;
247 Вызывает Algo::Transform(DirectoryPaths, VirtualPackagePaths, [ContentBrowserDataSubsystem](const FDirectoryPath& DirectoryPath) { FName VirtualPath; ContentBrowserDataSubsystem->ConvertInternalPathToVirtual(DirectoryPath.Path, VirtualPath); return VirtualPath; })
254 Вызывает Filter.PackagePaths.Append(VirtualPackagePaths)
```

<a id="sym-1144292"></a>

## UTaggedAssetBrowserFilter_Directories::ModifyARFilterInternal::__anone6791f630102

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 248 · function

```
UTaggedAssetBrowserFilter_Directories::ModifyARFilterInternal::__anone6791f630102(const FDirectoryPath& DirectoryPath)
```

Лямбда AST · строки 248–252

```
247 Захват лямбды — [ContentBrowserDataSubsystem]
249 Объявляет — FName VirtualPath;
250 Вызывает ContentBrowserDataSubsystem->ConvertInternalPathToVirtual(DirectoryPath.Path, VirtualPath)
251 Возвращает VirtualPath
```

<a id="sym-1144293"></a>

## UTaggedAssetBrowserFilter_Directories::GetTooltip

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 257 · function

```
FText UTaggedAssetBrowserFilter_Directories::GetTooltip() const
```

AST · строки 257–273

```
259 Если (!DirectoryPaths.IsEmpty())
261   Объявляет — FText BaseTooltip = LOCTEXT("UTaggedAssetBrowserFilter_DirectoriesTooltip", "Directories: \n {0}.");
262   Объявляет — FTextBuilder TooltipListBuilder;
264   Перебор — for (const FDirectoryPath& DirectoryPath : DirectoryPaths)
266     Вызывает TooltipListBuilder.AppendLine(DirectoryPath.Path)
269   Возвращает FText::FormatOrdered(BaseTooltip, TooltipListBuilder.ToText())
272 Возвращает UTaggedAssetBrowserFilterBase::GetTooltip()
```

<a id="sym-1144294"></a>

## UTaggedAssetBrowserFilter_Directories::GetIcon

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 275 · function

```
FSlateIcon UTaggedAssetBrowserFilter_Directories::GetIcon() const
```

AST · строки 275–286

```
277 Если (ActiveContext.IsSet())
279   Если (IsSelectedFilter())
281     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FolderOpen")
285 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FolderClosed")
```

<a id="sym-1144295"></a>

## UTaggedAssetBrowserFilter_Class::ToString

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 288 · function

```
FString UTaggedAssetBrowserFilter_Class::ToString() const
```

AST · строки 288–305

```
290 Если (!FilterName.IsNone())
292   Возвращает FilterName.ToString()
295 Если (!Classes.IsEmpty())
297   Объявляет — const UClass* FirstClass = Classes[0];
298   Если (FirstClass)
300     Возвращает FirstClass->GetDisplayNameText().ToString()
304 Возвращает UTaggedAssetBrowserFilterBase::ToString()
```

<a id="sym-1144296"></a>

## UTaggedAssetBrowserFilter_Class::GetTooltip

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 307 · function

```
FText UTaggedAssetBrowserFilter_Class::GetTooltip() const
```

AST · строки 307–326

```
309 Если (!Classes.IsEmpty())
311   Объявляет — FText BaseTooltip = LOCTEXT("UTaggedAssetBrowserFilter_ClassTooltip", "Classes: \n {0}.");
312   Объявляет — FTextBuilder TooltipListBuilder;
314   Перебор — for (const UClass* Class : Classes)
316     Если (Class)
318       Вызывает TooltipListBuilder.AppendLine(Class->GetDisplayNameText().ToString())
322   Возвращает FText::FormatOrdered(BaseTooltip, TooltipListBuilder.ToText())
325 Возвращает UTaggedAssetBrowserFilterBase::GetTooltip()
```

<a id="sym-1144297"></a>

## UTaggedAssetBrowserFilter_Class::GetIcon

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 328 · function

```
FSlateIcon UTaggedAssetBrowserFilter_Class::GetIcon() const
```

AST · строки 328–340

```
330 Если (!Classes.IsEmpty())
332   Объявляет — const UClass* FirstClass = Classes[0];
333   Если (FirstClass)
335     Возвращает FSlateIconFinder::FindIconForClass(FirstClass)
339 Возвращает UTaggedAssetBrowserFilterBase::GetIcon()
```

<a id="sym-1144298"></a>

## UTaggedAssetBrowserFilter_Class::ModifyARFilterInternal

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.cpp, строка 342 · function

```
void UTaggedAssetBrowserFilter_Class::ModifyARFilterInternal(FARFilter & Filter) const
```

AST · строки 342–352

```
344 Перебор — for(UClass* Class : Classes)
346   Если (Class)
348     Вызывает Filter.ClassPaths.Add(Class->GetClassPathName())
351 Записывает в Filter.bRecursiveClasses значение bAllowChildClasses
```

<a id="sym-1144299"></a>

## UTaggedAssetBrowserFilterBase::GetIdentifier

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserMenuFilters.cpp, строка 9 · function

```
FName UTaggedAssetBrowserFilterBase::GetIdentifier() const
```

AST · строки 9–19

```
11 Объявляет — TOptional<FString> InstanceIdentifier = GetInstanceIdentifier();
13 Если (InstanceIdentifier.IsSet())
15   Возвращает FName(GetClass()->GetFName().ToString() + "_" + InstanceIdentifier.GetValue())
18 Возвращает GetClass()->GetFName()
```

<a id="sym-1144300"></a>

## UTaggedAssetBrowserFilterBase::IsSelectedFilter

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserMenuFilters.cpp, строка 21 · function

```
bool UTaggedAssetBrowserFilterBase::IsSelectedFilter() const
```

AST · строки 21–29

```
23 Если (ensure(ActiveContext.IsSet()))
25   Возвращает ActiveContext->OnGetSelectedFilters.Execute().Contains(this)
28 Возвращает false
```

<a id="sym-1144301"></a>

## UTaggedAssetBrowserFilterBase::ModifyARFilter

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserMenuFilters.cpp, строка 31 · function

```
void UTaggedAssetBrowserFilterBase::ModifyARFilter(FARFilter & Filter) const
```

Передаёт управление ModifyARFilterInternal с аргументами Filter. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает ModifyARFilterInternal(Filter)
```

<a id="sym-1144302"></a>

## UTaggedAssetBrowserFilterBase::ShouldFilterAsset

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserMenuFilters.cpp, строка 36 · function

```
bool UTaggedAssetBrowserFilterBase::ShouldFilterAsset(const FAssetData & InAssetData) const
```

Возвращает результат ShouldFilterAssetInternal с аргументами InAssetData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает ShouldFilterAssetInternal(InAssetData)
```

<a id="sym-1144303"></a>

## UTaggedAssetBrowserFilterBase::IsExtensionFilter

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserMenuFilters.cpp, строка 41 · function

```
bool UTaggedAssetBrowserFilterBase::IsExtensionFilter() const
```

AST · строки 41–49

```
43 Если (UTaggedAssetBrowserConfiguration* OwningConfig = GetTypedOuter<UTaggedAssetBrowserConfiguration>())
45   Возвращает OwningConfig->bIsExtension
48 Возвращает false
```

<a id="sym-1144304"></a>

## UTaggedAssetBrowserFilterBase::Initialize

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserMenuFilters.cpp, строка 51 · function

```
void UTaggedAssetBrowserFilterBase::Initialize(const FTaggedAssetBrowserContext & InContext)
```

AST · строки 51–56

```
53 Записывает в ActiveContext значение InContext
55 Вызывает InitializeInternal(InContext)
```

<a id="sym-1144305"></a>

## UTaggedAssetBrowserFilterBase::GetIcon

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserMenuFilters.cpp, строка 58 · function

```
FSlateIcon UTaggedAssetBrowserFilterBase::GetIcon() const
```

Возвращает результат FSlateIcon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает FSlateIcon()
```

<a id="sym-1144306"></a>

## UTaggedAssetBrowserFilterBase::GetIconBrush

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserMenuFilters.cpp, строка 63 · function

```
const FSlateBrush * UTaggedAssetBrowserFilterBase::GetIconBrush() const
```

AST · строки 63–66

```
65 Возвращает GetIcon().GetIcon()
```

<a id="sym-1144307"></a>

## UTaggedAssetBrowserFilterBase::DoesFilterMatchTextQuery

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserMenuFilters.cpp, строка 68 · function

```
bool UTaggedAssetBrowserFilterBase::DoesFilterMatchTextQuery(const FText & Text)
```

AST · строки 68–76

```
70 Если (ToString().Replace(TEXT(" "), TEXT("")).Contains(Text.ToString()))
72   Возвращает true
75 Возвращает false
```

<a id="sym-1144308"></a>

## GetTypeHash

Source/Editor/UserAssetTagsEditor/Private/TaggedAssetBrowserMenuFilters.cpp, строка 78 · function

```
uint32 GetTypeHash(const UTaggedAssetBrowserFilterBase & Filter)
```

AST · строки 78–81

```
80 Возвращает GetTypeHash(Filter.GetIdentifier())
```

<a id="sym-1144309"></a>

## UE::UserAssetTags::GetUserAssetTagsForAssetData

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagEditorUtilities.cpp, строка 20 · function

```
TArray<FName> UE::UserAssetTags::GetUserAssetTagsForAssetData(const FAssetData & InAssetData)
```

Границы Ctags · строки 20–42

```
22 Если (InAssetData.IsAssetLoaded())
24   Объявляет — UObject* Asset = InAssetData.GetAsset();
25   Возвращает GetUserAssetTagsForObject(Asset)
28 Объявляет — TArray<FName> Result;
30 Перебор — for(const auto& Pair : InAssetData.TagsAndValues)
32   Объявляет — FNameBuilder Builder(Pair.Key);
34   Если (Builder.ToView().StartsWith(UAT_METADATA_PREFIX))
36     Вызывает Builder.RemoveAt(0, UAT_METADATA_PREFIX.Len())
37     Вызывает Result.Add(FName(Builder))
41 Возвращает Result
```

<a id="sym-1144310"></a>

## UE::UserAssetTags::GetUserAssetTagsForObject

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagEditorUtilities.cpp, строка 46 · function

```
TArray<FName> UE::UserAssetTags::GetUserAssetTagsForObject(const UObject * InObject,bool bWithPrefix)
```

Границы Ctags · строки 46–55

```
48 Объявляет — TArray<FName> Result;
50 Вызывает check(InObject)
51 Объявляет — UPackage* Package = InObject->GetPackage();
52 Вызывает check(Package)
53 Объявляет — FMetaData& Metadata = Package->GetMetaData();
54 Возвращает GetUserAssetTagsFromMetaData(Metadata, bWithPrefix)
```

<a id="sym-1144311"></a>

## UE::UserAssetTags::GetUserAssetTagsFromMetaData

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagEditorUtilities.cpp, строка 57 · function

```
TArray<FName> UE::UserAssetTags::GetUserAssetTagsFromMetaData(const FMetaData & MetaData,bool bWithPrefix)
```

Границы Ctags · строки 57–77

```
59 Объявляет — TArray<FName> Result;
61 Перебор — for(const auto& Pair : MetaData.RootMetaDataMap)
63   Объявляет — FNameBuilder Builder(Pair.Key);
65   Если (Builder.ToView().StartsWith(UAT_METADATA_PREFIX))
67     Если (bWithPrefix == false)
69       Вызывает Builder.RemoveAt(0, UAT_METADATA_PREFIX.Len())
72     Вызывает Result.Add(FName(Builder))
76 Возвращает Result
```

<a id="sym-1144312"></a>

## UE::UserAssetTags::HasUserAssetTag

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagEditorUtilities.cpp, строка 79 · function

```
bool UE::UserAssetTags::HasUserAssetTag(const FAssetData & InAssetData,FName UserAssetTag)
```

Границы Ctags · строки 79–89

```
81 Записывает в UserAssetTag значение GetUATPrefixedTag(UserAssetTag)
83 Если (InAssetData.IsAssetLoaded())
85   Возвращает UE::UserAssetTags::HasUserAssetTag(InAssetData.GetAsset(), UserAssetTag)
88 Возвращает InAssetData.TagsAndValues.FindTag(UserAssetTag).IsSet()
```

<a id="sym-1144313"></a>

## UE::UserAssetTags::HasUserAssetTag

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagEditorUtilities.cpp, строка 91 · function

```
bool UE::UserAssetTags::HasUserAssetTag(UObject * Object,FName UserAssetTag)
```

Границы Ctags · строки 91–100

```
93 Записывает в UserAssetTag значение GetUATPrefixedTag(UserAssetTag)
95 Объявляет — UPackage* Package = Object->GetPackage();
96 Вызывает check(Package)
97 Объявляет — const FMetaData& Metadata = Package->GetMetaData();
99 Возвращает Metadata.RootMetaDataMap.Contains(UserAssetTag)
```

<a id="sym-1144314"></a>

## UE::UserAssetTags::AddUserAssetTag

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagEditorUtilities.cpp, строка 102 · function

```
void UE::UserAssetTags::AddUserAssetTag(UObject * Object,FName UserAssetTag)
```

Границы Ctags · строки 102–113

```
104 Записывает в UserAssetTag значение GetUATPrefixedTag(UserAssetTag)
106 Если (HasUserAssetTag(Object, UserAssetTag) == false)
108   Объявляет — UPackage* Package = Object->GetPackage();
109   Вызывает check(Package)
110   Объявляет — FMetaData& Metadata = Package->GetMetaData();
111   Вызывает Metadata.RootMetaDataMap.Add(UserAssetTag)
```

<a id="sym-1144315"></a>

## UE::UserAssetTags::RemoveUserAssetTag

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagEditorUtilities.cpp, строка 115 · function

```
bool UE::UserAssetTags::RemoveUserAssetTag(UObject * Object,FName UserAssetTag)
```

Границы Ctags · строки 115–124

```
117 Записывает в UserAssetTag значение GetUATPrefixedTag(UserAssetTag)
119 Объявляет — UPackage* Package = Object->GetPackage();
120 Вызывает check(Package)
121 Объявляет — FMetaData& Metadata = Package->GetMetaData();
123 Возвращает Metadata.RootMetaDataMap.Remove(UserAssetTag) != 0
```

<a id="sym-1144316"></a>

## UE::UserAssetTags::GetUATPrefixedTag

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagEditorUtilities.cpp, строка 126 · function

```
FName UE::UserAssetTags::GetUATPrefixedTag(FName InUserAssetTag)
```

Границы Ctags · строки 126–136

```
128 Объявляет — FNameBuilder Builder(InUserAssetTag);
129 Если (Builder.ToView().StartsWith(UAT_METADATA_PREFIX) == false)
131   Вызывает Builder.Prepend(UAT_METADATA_PREFIX)
132   Возвращает Builder.ToString()
135 Возвращает InUserAssetTag
```

<a id="sym-1144317"></a>

## UE::UserAssetTags::GetUATWithoutPrefix

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagEditorUtilities.cpp, строка 138 · function

```
FName UE::UserAssetTags::GetUATWithoutPrefix(FName InUserAssetTag)
```

Границы Ctags · строки 138–147

```
140 Объявляет — FNameBuilder Builder(InUserAssetTag);
141 Если (Builder.ToView().StartsWith(UAT_METADATA_PREFIX))
143   Вызывает Builder.RemoveAt(0, UAT_METADATA_PREFIX.Len())
146 Возвращает InUserAssetTag
```

<a id="sym-1144318"></a>

## UE::UserAssetTags::SummonUserAssetTagsEditor

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagEditorUtilities.cpp, строка 149 · function

```
void UE::UserAssetTags::SummonUserAssetTagsEditor()
```

Границы Ctags · строки 149–154

```
151 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
152 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
153 Вызывает LevelEditorTabManager->TryInvokeTab(FUserAssetTagsEditorModule::ManageTagsTabId)
```

<a id="sym-1144319"></a>

## UE::UserAssetTags::FindStandaloneConfigurationForExtension

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagEditorUtilities.cpp, строка 156 · function

```
TArray<FAssetData> UE::UserAssetTags::FindStandaloneConfigurationForExtension(const UTaggedAssetBrowserConfiguration * InExtensionAsset)
```

Границы Ctags · строки 156–190

```
158 Если (!ensure(InExtensionAsset && InExtensionAsset->bIsExtension == true))
160   Возвращает {}
163 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
165 Объявляет — FARFilter ExtensionFilter;
166 Вызывает ExtensionFilter.ClassPaths.Add(UTaggedAssetBrowserConfiguration::StaticClass()->GetClassPathName())
167 Вызывает ExtensionFilter.TagsAndValues.Add(FName("bIsExtension"), FString("False"))
168 Записывает в ExtensionFilter.bIncludeOnlyOnDiskAssets значение false
170 Объявляет — TArray<FAssetData> ExtensionAssets;
171 Вызывает AssetRegistryModule.Get().GetAssets(ExtensionFilter, ExtensionAssets)
173 Объявляет — FARFilter ProfileNameFilter;
174 Вызывает ProfileNameFilter.ClassPaths.Add(UTaggedAssetBrowserConfiguration::StaticClass()->GetClassPathName())
175 Вызывает ProfileNameFilter.TagsAndValues.Add(FName("ProfileName"), InExtensionAsset->ProfileName.ToString())
176 Записывает в ProfileNameFilter.bIncludeOnlyOnDiskAssets значение false
178 Объявляет — TArray<FAssetData> MatchingProfileNameAssets;
179 Вызывает AssetRegistryModule.Get().GetAssets(ProfileNameFilter, MatchingProfileNameAssets)
181 Объявляет — TSet<FAssetData> ExtensionSet;
182 Вызывает ExtensionSet.Append(ExtensionAssets)
184 Объявляет — TSet<FAssetData> MatchingProfileSet;
185 Вызывает MatchingProfileSet.Append(MatchingProfileNameAssets)
187 Объявляет — TSet<FAssetData> Result = ExtensionSet.Intersect(MatchingProfileSet);
189 Возвращает Result.Array()
```

<a id="sym-1144320"></a>

## UE::UserAssetTags::FindAllStandaloneConfigurationAssetProfileNames

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagEditorUtilities.cpp, строка 192 · function

```
TArray<FName> UE::UserAssetTags::FindAllStandaloneConfigurationAssetProfileNames()
```

Границы Ctags · строки 192–215

```
194 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
196 Объявляет — FARFilter StandaloneFilter;
197 Вызывает StandaloneFilter.ClassPaths.Add(UTaggedAssetBrowserConfiguration::StaticClass()->GetClassPathName())
198 Вызывает StandaloneFilter.TagsAndValues.Add(GET_MEMBER_NAME_CHECKED(UTaggedAssetBrowserConfiguration, bIsExtension), FString("False"))
199 Записывает в StandaloneFilter.bIncludeOnlyOnDiskAssets значение false
201 Объявляет — TArray<FAssetData> AssetData;
202 Вызывает AssetRegistryModule.Get().GetAssets(StandaloneFilter, AssetData)
204 Объявляет — TArray<FName> Result;
205 Вызывает Algo::TransformIf(AssetData, Result, [](const FAssetData& AssetData) { return AssetData.FindTag(GET_MEMBER_NAME_CHECKED(UTaggedAssetBrowserConfiguration, ProfileName)); }, [](const FAssetData& AssetData) { return AssetData.GetTagValueRef<FName>(GET_MEMBER_NAME_CHECKED(UTaggedAssetBrowserConfiguration, ProfileName)); })
214 Возвращает Result
```

<a id="sym-1144321"></a>

## UE::UserAssetTags::FindAllStandaloneConfigurationAssetProfileNames::__anon387f49380102

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagEditorUtilities.cpp, строка 206 · function

```
UE::UserAssetTags::FindAllStandaloneConfigurationAssetProfileNames::__anon387f49380102(const FAssetData& AssetData)
```

Лямбда AST · строки 206–208

```
205 Захват лямбды — []
207 Возвращает AssetData.FindTag(GET_MEMBER_NAME_CHECKED(UTaggedAssetBrowserConfiguration, ProfileName))
```

<a id="sym-1144322"></a>

## UE::UserAssetTags::FindAllStandaloneConfigurationAssetProfileNames::__anon387f49380202

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagEditorUtilities.cpp, строка 210 · function

```
UE::UserAssetTags::FindAllStandaloneConfigurationAssetProfileNames::__anon387f49380202(const FAssetData& AssetData)
```

Лямбда AST · строки 210–212

```
209 Захват лямбды — []
211 Возвращает AssetData.GetTagValueRef<FName>(GET_MEMBER_NAME_CHECKED(UTaggedAssetBrowserConfiguration, ProfileName))
```

<a id="sym-1144323"></a>

## UE::UserAssetTags::Menus::RegisterMenusAndProfiles

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagMenuHelpers.cpp, строка 20 · function

```
void UE::UserAssetTags::Menus::RegisterMenusAndProfiles()
```

Границы Ctags · строки 20–27

```
22 Вызывает UToolMenus::Get()->RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { RegisterDefaultTaggedAssetBrowserViewOptionsProfile(); ExtendContentBrowserAssetContextMenu(); }))
```

<a id="sym-1144324"></a>

## UE::UserAssetTags::Menus::RegisterMenusAndProfiles::__anon008417fd0102

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagMenuHelpers.cpp, строка 23 · function

```
UE::UserAssetTags::Menus::RegisterMenusAndProfiles::__anon008417fd0102()
```

Лямбда AST · строки 23–26

```
22 Захват лямбды — []
24 Вызывает RegisterDefaultTaggedAssetBrowserViewOptionsProfile()
25 Вызывает ExtendContentBrowserAssetContextMenu()
```

<a id="sym-1144325"></a>

## UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagMenuHelpers.cpp, строка 29 · function

```
void UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile()
```

Границы Ctags · строки 29–127

```
31 Вызывает UToolMenus::Get()->RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { const FName MenuName("ContentBrowser.AssetViewOptions"); const FName ProfileName("TaggedAssetBrowser"); FToolMenuProfile* NiagaraAssetBrowserProfile = UToolMenus::Get()->AddRuntimeMenuProfile(MenuName, ProfileName); if(FCustomizedToolMenuSection* Section = NiagaraAssetBrowserProfile->AddSection("View")) { Section->Visibility = ECustomizedToolMenuVisibility::Hidden; } UToolMenu* AssetPickerAssetViewOptionsMenu = UToolMenus::Get()->ExtendMenu(MenuName); AssetPickerAssetViewOptionsMenu->AddDynamicSection("TaggedAssetBrowserDynamicSection", FNewSectionConstructChoice(FNewToolMenuDelegate::CreateLambda([](UToolMenu* ToolMenu) { // We only want to modify the menu if we are in a TaggedAssetBrowser profile if(UToolMenuProfileContext* ToolMenuProfileContext = ToolMenu->FindContext<UToolMenuProfileContext>()) { if(ToolMenuProfileContext->ActiveProfiles.Contains("TaggedAssetBrowser") == false) { return; } } else { return; } FToolMenuSection& TaggedAssetBrowserSection = ToolMenu->AddSection("TaggedAssetBrowser", LOCTEXT("TaggedAssetBrowser", "Tagged Asset Browser")); // Hidden { auto GetShowHiddenAssetsCheckState = []() -> ECheckBoxState { return UTaggedAssetBrowserConfig::Get()->bShowHiddenAssets ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }; auto OnShowHiddenAssetsToggled = []() -> void { UTaggedAssetBrowserConfig::Get()->bShowHiddenAssets = !UTaggedAssetBrowserConfig::Get()->bShowHiddenAssets; UTaggedAssetBrowserConfig::Get()->PostEditChange(); }; FToolUIAction Action; Action.ExecuteAction = FToolMenuExecuteAction::CreateLambda([&GetShowHiddenAssetsCheckState, &OnShowHiddenAssetsToggled](const FToolMenuContext& Context) { OnShowHiddenAssetsToggled(); }); Action.GetActionCheckState = FToolMenuGetActionCheckState::CreateLambda([&GetShowHiddenAssetsCheckState](const FToolMenuContext& Context) { return GetShowHiddenAssetsCheckState(); }); FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( FName("NiagaraShowHidden"), LOCTEXT("ShowHiddenLabel", "Show Hidden"), LOCTEXT("ShowHiddenTooltip", "Show assets that were tagged as Hidden"), FSlateIcon(), FToolUIActionChoice(Action), EUserInterfaceActionType::ToggleButton); TaggedAssetBrowserSection.AddEntry(Entry); } // Deprecation { auto GetShowDeprecatedAssetsCheckState = []() -> ECheckBoxState { return UTaggedAssetBrowserConfig::Get()->bShowDeprecatedAssets ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }; auto OnShowDeprecatedAssetsToggled = []() -> void { UTaggedAssetBrowserConfig::Get()->bShowDeprecatedAssets = !UTaggedAssetBrowserConfig::Get()->bShowDeprecatedAssets; UTaggedAssetBrowserConfig::Get()->PostEditChange(); }; FToolUIAction Action; Action.ExecuteAction = FToolMenuExecuteAction::CreateLambda([&GetShowDeprecatedAssetsCheckState, &OnShowDeprecatedAssetsToggled](const FToolMenuContext& Context) { OnShowDeprecatedAssetsToggled(); }); Action.GetActionCheckState = FToolMenuGetActionCheckState::CreateLambda([&GetShowDeprecatedAssetsCheckState](const FToolMenuContext& Context) { return GetShowDeprecatedAssetsCheckState(); }); FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( FName("ShowDeprecated"), LOCTEXT("ShowDeprecatedLabel", "Show Deprecated"), LOCTEXT("ShowDeprecatedTooltip", "Show assets that were tagged as Deprecated"), FSlateIcon(), FToolUIActionChoice(Action), EUserInterfaceActionType::ToggleButton); TaggedAssetBrowserSection.AddEntry(Entry); } }))); }))
```

<a id="sym-1144326"></a>

## UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile::__anon008417fd0202

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagMenuHelpers.cpp, строка 32 · function

```
UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile::__anon008417fd0202()
```

Лямбда AST · строки 32–126

```
31 Захват лямбды — []
33 Объявляет — const FName MenuName("ContentBrowser.AssetViewOptions");
34 Объявляет — const FName ProfileName("TaggedAssetBrowser");
36 Объявляет — FToolMenuProfile* NiagaraAssetBrowserProfile = UToolMenus::Get()->AddRuntimeMenuProfile(MenuName, ProfileName);
37 Если (FCustomizedToolMenuSection* Section = NiagaraAssetBrowserProfile->AddSection("View"))
39   Записывает в Section->Visibility значение ECustomizedToolMenuVisibility::Hidden
42 Объявляет — UToolMenu* AssetPickerAssetViewOptionsMenu = UToolMenus::Get()->ExtendMenu(MenuName);
43 Вызывает AssetPickerAssetViewOptionsMenu->AddDynamicSection("TaggedAssetBrowserDynamicSection", FNewSectionConstructChoice(FNewToolMenuDelegate::CreateLambda([](UToolMenu* ToolMenu) { // We only want to modify the menu if we are in a TaggedAssetBrowser profile if(UToolMenuProfileContext* ToolMenuProfileContext = ToolMenu->FindContext<UToolMenuProfileContext>()) { if(ToolMenuProfileContext->ActiveProfiles.Contains("TaggedAssetBrowser") == false) { return; } } else { return; } FToolMenuSection& TaggedAssetBrowserSection = ToolMenu->AddSection("TaggedAssetBrowser", LOCTEXT("TaggedAssetBrowser", "Tagged Asset Browser")); // Hidden { auto GetShowHiddenAssetsCheckState = []() -> ECheckBoxState { return UTaggedAssetBrowserConfig::Get()->bShowHiddenAssets ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }; auto OnShowHiddenAssetsToggled = []() -> void { UTaggedAssetBrowserConfig::Get()->bShowHiddenAssets = !UTaggedAssetBrowserConfig::Get()->bShowHiddenAssets; UTaggedAssetBrowserConfig::Get()->PostEditChange(); }; FToolUIAction Action; Action.ExecuteAction = FToolMenuExecuteAction::CreateLambda([&GetShowHiddenAssetsCheckState, &OnShowHiddenAssetsToggled](const FToolMenuContext& Context) { OnShowHiddenAssetsToggled(); }); Action.GetActionCheckState = FToolMenuGetActionCheckState::CreateLambda([&GetShowHiddenAssetsCheckState](const FToolMenuContext& Context) { return GetShowHiddenAssetsCheckState(); }); FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( FName("NiagaraShowHidden"), LOCTEXT("ShowHiddenLabel", "Show Hidden"), LOCTEXT("ShowHiddenTooltip", "Show assets that were tagged as Hidden"), FSlateIcon(), FToolUIActionChoice(Action), EUserInterfaceActionType::ToggleButton); TaggedAssetBrowserSection.AddEntry(Entry); } // Deprecation { auto GetShowDeprecatedAssetsCheckState = []() -> ECheckBoxState { return UTaggedAssetBrowserConfig::Get()->bShowDeprecatedAssets ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }; auto OnShowDeprecatedAssetsToggled = []() -> void { UTaggedAssetBrowserConfig::Get()->bShowDeprecatedAssets = !UTaggedAssetBrowserConfig::Get()->bShowDeprecatedAssets; UTaggedAssetBrowserConfig::Get()->PostEditChange(); }; FToolUIAction Action; Action.ExecuteAction = FToolMenuExecuteAction::CreateLambda([&GetShowDeprecatedAssetsCheckState, &OnShowDeprecatedAssetsToggled](const FToolMenuContext& Context) { OnShowDeprecatedAssetsToggled(); }); Action.GetActionCheckState = FToolMenuGetActionCheckState::CreateLambda([&GetShowDeprecatedAssetsCheckState](const FToolMenuContext& Context) { return GetShowDeprecatedAssetsCheckState(); }); FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( FName("ShowDeprecated"), LOCTEXT("ShowDeprecatedLabel", "Show Deprecated"), LOCTEXT("ShowDeprecatedTooltip", "Show assets that were tagged as Deprecated"), FSlateIcon(), FToolUIActionChoice(Action), EUserInterfaceActionType::ToggleButton); TaggedAssetBrowserSection.AddEntry(Entry); } })))
```

<a id="sym-1144327"></a>

## UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile::__anon008417fd0202::__anon008417fd0302

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagMenuHelpers.cpp, строка 44 · function

```
UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile::__anon008417fd0202::__anon008417fd0302(UToolMenu* ToolMenu)
```

Лямбда AST · строки 44–125

```
43 Захват лямбды — []
46 Если (UToolMenuProfileContext* ToolMenuProfileContext = ToolMenu->FindContext<UToolMenuProfileContext>())
48   Если (ToolMenuProfileContext->ActiveProfiles.Contains("TaggedAssetBrowser") == false)
50     Завершает вызов без значения
53 Иначе
55   Завершает вызов без значения
58 Объявляет — FToolMenuSection& TaggedAssetBrowserSection = ToolMenu->AddSection("TaggedAssetBrowser", LOCTEXT("TaggedAssetBrowser", "Tagged Asset Browser"));
62 Объявляет — auto GetShowHiddenAssetsCheckState = []() -> ECheckBoxState { return UTaggedAssetBrowserConfig::Get()->bShowHiddenAssets ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; };
67 Объявляет — auto OnShowHiddenAssetsToggled = []() -> void { UTaggedAssetBrowserConfig::Get()->bShowHiddenAssets = !UTaggedAssetBrowserConfig::Get()->bShowHiddenAssets; UTaggedAssetBrowserConfig::Get()->PostEditChange(); };
73 Объявляет — FToolUIAction Action;
74 Записывает в Action.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([&GetShowHiddenAssetsCheckState, &OnShowHiddenAssetsToggled](const FToolMenuContext& Context) { OnShowHiddenAssetsToggled(); })
78 Записывает в Action.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda([&GetShowHiddenAssetsCheckState](const FToolMenuContext& Context) { return GetShowHiddenAssetsCheckState(); })
83 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( FName("NiagaraShowHidden"), LOCTEXT("ShowHiddenLabel", "Show Hidden"), LOCTEXT("ShowHiddenTooltip", "Show assets that were tagged as Hidden"), FSlateIcon(), FToolUIActionChoice(Action), EUserInterfaceActionType::ToggleButton);
90 Вызывает TaggedAssetBrowserSection.AddEntry(Entry)
95 Объявляет — auto GetShowDeprecatedAssetsCheckState = []() -> ECheckBoxState { return UTaggedAssetBrowserConfig::Get()->bShowDeprecatedAssets ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; };
100 Объявляет — auto OnShowDeprecatedAssetsToggled = []() -> void { UTaggedAssetBrowserConfig::Get()->bShowDeprecatedAssets = !UTaggedAssetBrowserConfig::Get()->bShowDeprecatedAssets; UTaggedAssetBrowserConfig::Get()->PostEditChange(); };
106 Объявляет — FToolUIAction Action;
107 Записывает в Action.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([&GetShowDeprecatedAssetsCheckState, &OnShowDeprecatedAssetsToggled](const FToolMenuContext& Context) { OnShowDeprecatedAssetsToggled(); })
111 Записывает в Action.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda([&GetShowDeprecatedAssetsCheckState](const FToolMenuContext& Context) { return GetShowDeprecatedAssetsCheckState(); })
116 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( FName("ShowDeprecated"), LOCTEXT("ShowDeprecatedLabel", "Show Deprecated"), LOCTEXT("ShowDeprecatedTooltip", "Show assets that were tagged as Deprecated"), FSlateIcon(), FToolUIActionChoice(Action), EUserInterfaceActionType::ToggleButton);
123 Вызывает TaggedAssetBrowserSection.AddEntry(Entry)
```

<a id="sym-1144328"></a>

## UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile::__anon008417fd0202::__anon008417fd0302::__anon008417fd0402

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagMenuHelpers.cpp, строка 63 · function

```
ECheckBoxState UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile::__anon008417fd0202::__anon008417fd0302::__anon008417fd0402()
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — []
64 Возвращает UTaggedAssetBrowserConfig::Get()->bShowHiddenAssets ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1144329"></a>

## UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile::__anon008417fd0202::__anon008417fd0302::__anon008417fd0502

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagMenuHelpers.cpp, строка 68 · function

```
void UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile::__anon008417fd0202::__anon008417fd0302::__anon008417fd0502()
```

Лямбда AST · строки 68–71

```
67 Захват лямбды — []
69 Записывает в UTaggedAssetBrowserConfig::Get()->bShowHiddenAssets значение !UTaggedAssetBrowserConfig::Get()->bShowHiddenAssets
70 Вызывает UTaggedAssetBrowserConfig::Get()->PostEditChange()
```

<a id="sym-1144330"></a>

## UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile::__anon008417fd0202::__anon008417fd0302::__anon008417fd0602

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagMenuHelpers.cpp, строка 75 · function

```
UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile::__anon008417fd0202::__anon008417fd0302::__anon008417fd0602(const FToolMenuContext& Context)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [&GetShowHiddenAssetsCheckState, &OnShowHiddenAssetsToggled]
76 Вызывает OnShowHiddenAssetsToggled()
```

<a id="sym-1144331"></a>

## UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile::__anon008417fd0202::__anon008417fd0302::__anon008417fd0702

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagMenuHelpers.cpp, строка 79 · function

```
UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile::__anon008417fd0202::__anon008417fd0302::__anon008417fd0702(const FToolMenuContext& Context)
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [&GetShowHiddenAssetsCheckState]
80 Возвращает GetShowHiddenAssetsCheckState()
```

<a id="sym-1144332"></a>

## UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile::__anon008417fd0202::__anon008417fd0302::__anon008417fd0802

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagMenuHelpers.cpp, строка 96 · function

```
ECheckBoxState UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile::__anon008417fd0202::__anon008417fd0302::__anon008417fd0802()
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — []
97 Возвращает UTaggedAssetBrowserConfig::Get()->bShowDeprecatedAssets ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1144333"></a>

## UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile::__anon008417fd0202::__anon008417fd0302::__anon008417fd0902

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagMenuHelpers.cpp, строка 101 · function

```
void UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile::__anon008417fd0202::__anon008417fd0302::__anon008417fd0902()
```

Лямбда AST · строки 101–104

```
100 Захват лямбды — []
102 Записывает в UTaggedAssetBrowserConfig::Get()->bShowDeprecatedAssets значение !UTaggedAssetBrowserConfig::Get()->bShowDeprecatedAssets
103 Вызывает UTaggedAssetBrowserConfig::Get()->PostEditChange()
```

<a id="sym-1144334"></a>

## UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile::__anon008417fd0202::__anon008417fd0302::__anon008417fd0a02

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagMenuHelpers.cpp, строка 108 · function

```
UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile::__anon008417fd0202::__anon008417fd0302::__anon008417fd0a02(const FToolMenuContext& Context)
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — [&GetShowDeprecatedAssetsCheckState, &OnShowDeprecatedAssetsToggled]
109 Вызывает OnShowDeprecatedAssetsToggled()
```

<a id="sym-1144335"></a>

## UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile::__anon008417fd0202::__anon008417fd0302::__anon008417fd0b02

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagMenuHelpers.cpp, строка 112 · function

```
UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile::__anon008417fd0202::__anon008417fd0302::__anon008417fd0b02(const FToolMenuContext& Context)
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [&GetShowDeprecatedAssetsCheckState]
113 Возвращает GetShowDeprecatedAssetsCheckState()
```

<a id="sym-1144336"></a>

## UE::UserAssetTags::Menus::ExtendContentBrowserAssetContextMenu

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagMenuHelpers.cpp, строка 129 · function

```
void UE::UserAssetTags::Menus::ExtendContentBrowserAssetContextMenu()
```

Границы Ctags · строки 129–140

```
131 Объявляет — using namespace UE::UserAssetTags;
133 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
135 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu");
138 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry(FUserAssetTagCommands::Get().ManageTags, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Tag"));
139 Вызывает Menu->AddMenuEntry("CommonAssetActions", Entry)
```

<a id="sym-1144337"></a>

## UE::UserAssetTags::Menus::GatherInfoAboutTags

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagMenuHelpers.cpp, строка 142 · function

```
UE::UserAssetTags::Menus::FMultipleAssetsTagInfo UE::UserAssetTags::Menus::GatherInfoAboutTags(const TArray<FAssetData> & Assets)
```

Границы Ctags · строки 142–155

```
144 Объявляет — FMultipleAssetsTagInfo Result;
146 Перебор — for(const FAssetData& AssetData : Assets)
148   Перебор — for(const FName& Tag : UE::UserAssetTags::GetUserAssetTagsForAssetData(AssetData))
150     Вызывает Result.TagInfos.FindOrAdd(Tag).AssetsOwningThisTag.Add(AssetData)
154 Возвращает Result
```

<a id="sym-1144338"></a>

## UE::UserAssetTags::Menus::DetermineInfoText

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagMenuHelpers.cpp, строка 157 · function

```
TOptional<FText> UE::UserAssetTags::Menus::DetermineInfoText(const FMultipleAssetsTagSingleTagInfo & SingleTagInfo,const FMultipleAssetsTagInfo & TotalInfo)
```

Границы Ctags · строки 157–166

```
160 Если (SingleTagInfo.AssetsOwningThisTag.Num() != TotalInfo.TagInfos.Num())
162   Возвращает FText::FromString("Only partial")
165 Возвращает TOptional<FText>()
```

<a id="sym-1144339"></a>

## UE::UserAssetTags::Menus::AddTagsToAssets

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagMenuHelpers.cpp, строка 168 · function

```
void UE::UserAssetTags::Menus::AddTagsToAssets(FName InUserAssetTag,const TArray<FAssetData> & InAssetData)
```

Границы Ctags · строки 168–191

```
170 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("Transaction_AddedUserAssetTags", "Added User Asset Tags"));
171 Объявляет — bool bShouldTransact = false;
173 Перебор — for(FAssetData AssetData : InAssetData)
175   Объявляет — UObject* Asset = AssetData.GetAsset();
177   Если (UE::UserAssetTags::HasUserAssetTag(Asset, InUserAssetTag) == false)
179     Записывает в bShouldTransact значение true
181     Вызывает Asset->GetPackage()->SetFlags(RF_Transactional)
182     Вызывает Asset->GetPackage()->Modify()
183     Вызывает UE::UserAssetTags::AddUserAssetTag(Asset, InUserAssetTag)
187 Если (bShouldTransact == false)
189   Вызывает ScopedTransaction.Cancel()
```

<a id="sym-1144340"></a>

## UE::UserAssetTags::Menus::RemoveTagsFromAssets

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagMenuHelpers.cpp, строка 193 · function

```
void UE::UserAssetTags::Menus::RemoveTagsFromAssets(FName InUserAssetTag,const TArray<FAssetData> & InAssetData)
```

Границы Ctags · строки 193–216

```
195 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("Transaction_RemovedUserAssetTags", "Removed User Asset Tags"));
196 Объявляет — bool bShouldTransact = false;
198 Перебор — for(FAssetData AssetData : InAssetData)
200   Объявляет — UObject* Asset = AssetData.GetAsset();
202   Если (UE::UserAssetTags::HasUserAssetTag(Asset, InUserAssetTag))
204     Записывает в bShouldTransact значение true
206     Вызывает Asset->GetPackage()->SetFlags(RF_Transactional)
207     Вызывает Asset->GetPackage()->Modify()
208     Вызывает UE::UserAssetTags::RemoveUserAssetTag(Asset, InUserAssetTag)
212 Если (bShouldTransact == false)
214   Вызывает ScopedTransaction.Cancel()
```

<a id="sym-1144341"></a>

## UE::UserAssetTags::Menus::DetermineTagUIStatus

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagMenuHelpers.cpp, строка 218 · function

```
ECheckBoxState UE::UserAssetTags::Menus::DetermineTagUIStatus(FName InUserAssetTag,const TArray<FAssetData> & InAssetData)
```

Границы Ctags · строки 218–240

```
220 Объявляет — int32 NumAssetsOwningTag = 0;
221 Перебор — for(FAssetData AssetData : InAssetData)
223   Если (UE::UserAssetTags::HasUserAssetTag(AssetData, InUserAssetTag))
225     Операция — NumAssetsOwningTag++
229 Если (NumAssetsOwningTag == 0)
231   Возвращает ECheckBoxState::Unchecked
234 Если (NumAssetsOwningTag == InAssetData.Num())
236   Возвращает ECheckBoxState::Checked
239 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1144342"></a>

## UUserAssetTagProvider::GetDisplayNameText

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProvider.cpp, строка 5 · function

```
FText UUserAssetTagProvider::GetDisplayNameText(const UUserAssetTagEditorContext * Context) const
```

AST · строки 5–8

```
7 Возвращает GetClass()->GetDisplayNameText()
```

<a id="sym-1144343"></a>

## UUserAssetTagProvider::GetToolTipText

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProvider.cpp, строка 10 · function

```
FText UUserAssetTagProvider::GetToolTipText(const UUserAssetTagEditorContext * Context) const
```

AST · строки 10–13

```
12 Возвращает GetClass()->GetToolTipText()
```

<a id="sym-1144344"></a>

## UUserAssetTagProvider_LocalAssetTypeFavorites::UUserAssetTagProvider_LocalAssetTypeFavorites

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_LocalAssetTypeFavorites.cpp, строка 15 · function

```
UUserAssetTagProvider_LocalAssetTypeFavorites::UUserAssetTagProvider_LocalAssetTypeFavorites()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-1144345"></a>

## UUserAssetTagProvider_LocalAssetTypeFavorites::GetDisplayNameText

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_LocalAssetTypeFavorites.cpp, строка 19 · function

```
FText UUserAssetTagProvider_LocalAssetTypeFavorites::GetDisplayNameText(const UUserAssetTagEditorContext * Context) const
```

Возвращает результат LOCTEXT с аргументами "FavoritesDisplayName", "Local Asset Type Favorites". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("FavoritesDisplayName", "Local Asset Type Favorites")
```

<a id="sym-1144346"></a>

## UUserAssetTagProvider_LocalAssetTypeFavorites::GetSuggestedUserAssetTags

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_LocalAssetTypeFavorites.cpp, строка 24 · function

```
TSet<FName> UUserAssetTagProvider_LocalAssetTypeFavorites::GetSuggestedUserAssetTags(const UUserAssetTagEditorContext * Context) const
```

AST · строки 24–38

```
26 Объявляет — TSharedPtr<SUserAssetTagsEditor> UserAssetTagsEditor = Context->UserAssetTagsEditor.Pin();
27 Если (UserAssetTagsEditor->GetSelectedAssets().Num() > 0)
30   Объявляет — const FAssetData& SelectedAsset = UserAssetTagsEditor->GetSelectedAssets()[0];
31   Если (ULocalFavoriteUserAssetTagsConfig::Get()->GetFavoriteUserAssetTags().Contains(FSoftClassPath(SelectedAsset.GetClass())))
33     Возвращает ULocalFavoriteUserAssetTagsConfig::Get()->GetFavoriteUserAssetTags()[FSoftClassPath(SelectedAsset.GetClass())].FavoriteUserAssetTags
37 Возвращает {}
```

<a id="sym-1144347"></a>

## UUserAssetTagProvider_LocalAssetTypeFavorites::IsValid

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_LocalAssetTypeFavorites.cpp, строка 40 · function

```
UUserAssetTagProvider::FResultWithUserFeedback UUserAssetTagProvider_LocalAssetTypeFavorites::IsValid(const UUserAssetTagEditorContext * Context) const
```

AST · строки 40–56

```
42 Объявляет — TSet<UClass*> Classes;
44 Вызывает Algo::Transform(Context->UserAssetTagsEditor.Pin()->GetSelectedAssets(), Classes, [](const FAssetData& AssetData) { return AssetData.GetClass(); })
49 Объявляет — FResultWithUserFeedback Result(Classes.Num() == 1);
50 Если (Result == false)
52   Записывает в Result.UserFeedback значение LOCTEXT("LocalFavoriteProviderInvalid_MultipleTypes", "This provider is only valid when there is a single type of asset in the selection")
55 Возвращает Result
```

<a id="sym-1144348"></a>

## UUserAssetTagProvider_LocalAssetTypeFavorites::IsValid::__anon4b722aa70102

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_LocalAssetTypeFavorites.cpp, строка 45 · function

```
UUserAssetTagProvider_LocalAssetTypeFavorites::IsValid::__anon4b722aa70102(const FAssetData& AssetData)
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — []
46 Возвращает AssetData.GetClass()
```

<a id="sym-1144349"></a>

## UUserAssetTagProvider_LocalAssetTypeFavorites::AddAdditionalSuggestedWidgets

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_LocalAssetTypeFavorites.cpp, строка 58 · function

```
TSharedPtr<SWidget> UUserAssetTagProvider_LocalAssetTypeFavorites::AddAdditionalSuggestedWidgets(FName UserAssetTag,const UUserAssetTagEditorContext * Context) const
```

AST · строки 58–117

```
60 Возвращает SNew(SButton) .ToolTipText_Lambda([UserAssetTag, Context]() { if(Context->UserAssetTagsEditor.Pin()->GetSelectedAssets().Num() > 0) { UClass* Class = Context->UserAssetTagsEditor.Pin()->GetSelectedAssets()[0].GetClass(); TSet<FName> FavoriteUserAssetTags = ULocalFavoriteUserAssetTagsConfig::Get()->GetFavoriteUserAssetTagsForClass(Class); if(FavoriteUserAssetTags.Contains(UserAssetTag)) { return FText::FormatOrdered(LOCTEXT("LocalAssetTypeFavorites_RemoveFromFavoritesTooltip", "Remove from {0} favorites"), Class->GetDisplayNameText()); } else { return FText::FormatOrdered(LOCTEXT("LocalAssetTypeFavorites_AddToFavoritesTooltip", "Add to {0} favorites"), Class->GetDisplayNameText()); } } return FText::GetEmpty(); }) .ButtonStyle(&FAppStyle::GetWidgetStyle<FButtonStyle>("HoverHintOnly")) .OnClicked_Lambda([UserAssetTag, Context]() { if(Context->UserAssetTagsEditor.Pin()->GetSelectedAssets().Num() > 0) { UClass* Class = Context->UserAssetTagsEditor.Pin()->GetSelectedAssets()[0].GetClass(); ULocalFavoriteUserAssetTagsConfig::Get()->ToggleFavoriteUserAssetTag(Class, UserAssetTag); Context->UserAssetTagsEditor.Pin()->RefreshDataAndMenus(); } return FReply::Handled(); }) [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) [ SNew(SImage) .Image_Lambda([UserAssetTag, Context]() { if(Context->UserAssetTagsEditor.Pin()->GetSelectedAssets().Num() > 0) { UClass* Class = Context->UserAssetTagsEditor.Pin()->GetSelectedAssets()[0].GetClass(); TSet<FName> FavoriteUserAssetTags = ULocalFavoriteUserAssetTagsConfig::Get()->GetFavoriteUserAssetTagsForClass(Class); if(FavoriteUserAssetTags.Contains(UserAssetTag)) { return FAppStyle::GetBrush("Icons.Star"); } else { return FAppStyle::GetBrush("Icons.Star.Outline"); } } return FAppStyle::GetNoBrush(); }) ] ]
```

<a id="sym-1144350"></a>

## UUserAssetTagProvider_LocalAssetTypeFavorites::AddAdditionalSuggestedWidgets::__anon4b722aa70202

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_LocalAssetTypeFavorites.cpp, строка 62 · function

```
UUserAssetTagProvider_LocalAssetTypeFavorites::AddAdditionalSuggestedWidgets::__anon4b722aa70202()
```

Лямбда AST · строки 62–78

```
61 Захват лямбды — [UserAssetTag, Context]
63 Если (Context->UserAssetTagsEditor.Pin()->GetSelectedAssets().Num() > 0)
65   Объявляет — UClass* Class = Context->UserAssetTagsEditor.Pin()->GetSelectedAssets()[0].GetClass();
66   Объявляет — TSet<FName> FavoriteUserAssetTags = ULocalFavoriteUserAssetTagsConfig::Get()->GetFavoriteUserAssetTagsForClass(Class);
67   Если (FavoriteUserAssetTags.Contains(UserAssetTag))
69     Возвращает FText::FormatOrdered(LOCTEXT("LocalAssetTypeFavorites_RemoveFromFavoritesTooltip", "Remove from {0} favorites"), Class->GetDisplayNameText())
71   Иначе
73     Возвращает FText::FormatOrdered(LOCTEXT("LocalAssetTypeFavorites_AddToFavoritesTooltip", "Add to {0} favorites"), Class->GetDisplayNameText())
77 Возвращает FText::GetEmpty()
```

<a id="sym-1144351"></a>

## UUserAssetTagProvider_LocalAssetTypeFavorites::AddAdditionalSuggestedWidgets::__anon4b722aa70302

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_LocalAssetTypeFavorites.cpp, строка 81 · function

```
UUserAssetTagProvider_LocalAssetTypeFavorites::AddAdditionalSuggestedWidgets::__anon4b722aa70302()
```

Лямбда AST · строки 81–90

```
80 Захват лямбды — [UserAssetTag, Context]
82 Если (Context->UserAssetTagsEditor.Pin()->GetSelectedAssets().Num() > 0)
84   Объявляет — UClass* Class = Context->UserAssetTagsEditor.Pin()->GetSelectedAssets()[0].GetClass();
85   Вызывает ULocalFavoriteUserAssetTagsConfig::Get()->ToggleFavoriteUserAssetTag(Class, UserAssetTag)
86   Вызывает Context->UserAssetTagsEditor.Pin()->RefreshDataAndMenus()
89 Возвращает FReply::Handled()
```

<a id="sym-1144352"></a>

## UUserAssetTagProvider_LocalAssetTypeFavorites::AddAdditionalSuggestedWidgets::__anon4b722aa70402

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_LocalAssetTypeFavorites.cpp, строка 98 · function

```
UUserAssetTagProvider_LocalAssetTypeFavorites::AddAdditionalSuggestedWidgets::__anon4b722aa70402()
```

Лямбда AST · строки 98–114

```
97 Захват лямбды — [UserAssetTag, Context]
99 Если (Context->UserAssetTagsEditor.Pin()->GetSelectedAssets().Num() > 0)
101   Объявляет — UClass* Class = Context->UserAssetTagsEditor.Pin()->GetSelectedAssets()[0].GetClass();
102   Объявляет — TSet<FName> FavoriteUserAssetTags = ULocalFavoriteUserAssetTagsConfig::Get()->GetFavoriteUserAssetTagsForClass(Class);
103   Если (FavoriteUserAssetTags.Contains(UserAssetTag))
105     Возвращает FAppStyle::GetBrush("Icons.Star")
107   Иначе
109     Возвращает FAppStyle::GetBrush("Icons.Star.Outline")
113 Возвращает FAppStyle::GetNoBrush()
```

<a id="sym-1144353"></a>

## UUserAssetTagProvider_LocalAssetTypeFavorites::AddAdditionalOwnedTagWidgets

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_LocalAssetTypeFavorites.cpp, строка 119 · function

```
TSharedPtr<SWidget> UUserAssetTagProvider_LocalAssetTypeFavorites::AddAdditionalOwnedTagWidgets(FName UserAssetTag,const UUserAssetTagEditorContext * Context) const
```

Возвращает результат AddAdditionalSuggestedWidgets с аргументами UserAssetTag, Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает AddAdditionalSuggestedWidgets(UserAssetTag, Context)
```

<a id="sym-1144354"></a>

## UUserAssetTagProvider_LocalAssetTypeFavorites::UUserAssetTagProvider_LocalAssetTypeFavorites

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_LocalAssetTypeFavorites.h, строка 23 · prototype

```
UE_API UUserAssetTagProvider_LocalAssetTypeFavorites::UUserAssetTagProvider_LocalAssetTypeFavorites()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144344)

<a id="sym-1144355"></a>

## UUserAssetTagProvider_LocalAssetTypeFavorites::GetDisplayNameText

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_LocalAssetTypeFavorites.h, строка 25 · prototype

```
UE_API FText UUserAssetTagProvider_LocalAssetTypeFavorites::GetDisplayNameText(const UUserAssetTagEditorContext * Context) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144345)

<a id="sym-1144356"></a>

## UUserAssetTagProvider_LocalAssetTypeFavorites::GetSuggestedUserAssetTags

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_LocalAssetTypeFavorites.h, строка 26 · prototype

```
UE_API TSet<FName> UUserAssetTagProvider_LocalAssetTypeFavorites::GetSuggestedUserAssetTags(const UUserAssetTagEditorContext * Context) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144346)

<a id="sym-1144357"></a>

## UUserAssetTagProvider_LocalAssetTypeFavorites::IsValid

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_LocalAssetTypeFavorites.h, строка 29 · prototype

```
UE_API FResultWithUserFeedback UUserAssetTagProvider_LocalAssetTypeFavorites::IsValid(const UUserAssetTagEditorContext * Context) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144347)

Комментарий исходника

```
Favorites are per asset type, so we disable this provider if we encounter multiple asset types.
```

<a id="sym-1144358"></a>

## UUserAssetTagProvider_LocalAssetTypeFavorites::AddAdditionalSuggestedWidgets

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_LocalAssetTypeFavorites.h, строка 31 · prototype

```
UE_API TSharedPtr<SWidget> UUserAssetTagProvider_LocalAssetTypeFavorites::AddAdditionalSuggestedWidgets(FName UserAssetTag,const UUserAssetTagEditorContext * Context) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144349)

<a id="sym-1144359"></a>

## UUserAssetTagProvider_LocalAssetTypeFavorites::AddAdditionalOwnedTagWidgets

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_LocalAssetTypeFavorites.h, строка 32 · prototype

```
UE_API TSharedPtr<SWidget> UUserAssetTagProvider_LocalAssetTypeFavorites::AddAdditionalOwnedTagWidgets(FName UserAssetTag,const UUserAssetTagEditorContext * Context) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144353)

<a id="sym-1144360"></a>

## UUserAssetTagProvider_Project::GetDisplayNameText

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_Project.cpp, строка 16 · function

```
FText UUserAssetTagProvider_Project::GetDisplayNameText(const UUserAssetTagEditorContext * Context) const
```

AST · строки 16–26

```
18 Объявляет — TSharedPtr<SUserAssetTagsEditor> UserAssetTagsEditor = Context->UserAssetTagsEditor.Pin();
19 Если (UserAssetTagsEditor->GetSelectedAssets().Num() > 0)
21   Объявляет — const FAssetData& SelectedAsset = UserAssetTagsEditor->GetSelectedAssets()[0];
22   Возвращает FText::FormatOrdered(INVTEXT("{0} {1}"), SelectedAsset.GetClass()->GetDisplayNameText(), LOCTEXT("ProjectProviderDisplayName", "Project Tags"))
25 Возвращает Super::GetDisplayNameText(Context)
```

<a id="sym-1144361"></a>

## UUserAssetTagProvider_Project::GetSuggestedUserAssetTags

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_Project.cpp, строка 28 · function

```
TSet<FName> UUserAssetTagProvider_Project::GetSuggestedUserAssetTags(const UUserAssetTagEditorContext * Context) const
```

AST · строки 28–39

```
30 Объявляет — TSharedPtr<SUserAssetTagsEditor> UserAssetTagsEditor = Context->UserAssetTagsEditor.Pin();
31 Если (UserAssetTagsEditor->GetSelectedAssets().Num() > 0)
34   Объявляет — const FAssetData& SelectedAsset = UserAssetTagsEditor->GetSelectedAssets()[0];
35   Возвращает GetDefault<UProjectUserAssetTagSettings>()->GetProjectUserAssetTagsForClass(SelectedAsset.GetClass())
38 Возвращает {}
```

<a id="sym-1144362"></a>

## UUserAssetTagProvider_Project::IsValid

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_Project.cpp, строка 41 · function

```
UUserAssetTagProvider::FResultWithUserFeedback UUserAssetTagProvider_Project::IsValid(const UUserAssetTagEditorContext * Context) const
```

AST · строки 41–57

```
43 Объявляет — TSet<UClass*> Classes;
45 Вызывает Algo::Transform(Context->UserAssetTagsEditor.Pin()->GetSelectedAssets(), Classes, [](const FAssetData& AssetData) { return AssetData.GetClass(); })
50 Объявляет — FResultWithUserFeedback Result(Classes.Num() == 1);
51 Если (Result == false)
53   Записывает в Result.UserFeedback значение LOCTEXT("ProjectTagProviderInvalid_MultipleTypes", "This provider is only valid when there is a single type of asset in the selection")
56 Возвращает Result
```

<a id="sym-1144363"></a>

## UUserAssetTagProvider_Project::IsValid::__anonb828e8de0102

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_Project.cpp, строка 46 · function

```
UUserAssetTagProvider_Project::IsValid::__anonb828e8de0102(const FAssetData& AssetData)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — []
47 Возвращает AssetData.GetClass()
```

<a id="sym-1144364"></a>

## UUserAssetTagProvider_Project::NavigateToProjectTags

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_Project.cpp, строка 59 · function

```
void UUserAssetTagProvider_Project::NavigateToProjectTags()
```

AST · строки 59–66

```
61 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
63   Объявляет — const UProjectUserAssetTagSettings* Settings = GetDefault<UProjectUserAssetTagSettings>();
64   Вызывает SettingsModule->ShowViewer(Settings->GetContainerName(), Settings->GetCategoryName(), Settings->GetSectionName())
```

<a id="sym-1144365"></a>

## UUserAssetTagProvider_Project::AddToolbarMenuEntries

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_Project.cpp, строка 68 · function

```
void UUserAssetTagProvider_Project::AddToolbarMenuEntries(UToolMenu * DynamicMenu,const UUserAssetTagEditorContext * Context) const
```

AST · строки 68–85

```
70 Объявляет — TSharedPtr<SButton> Button = SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("NavigateToProjectTagsTooltip", "Summons the Project Tags window to edit tags per type.")) .OnClicked_Lambda([this]() { NavigateToProjectTags(); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("ProjectSettings.TabIcon")) ];
83 Объявляет — FToolMenuEntry MenuEntry = FToolMenuEntry::InitWidget("NavigateToProjectTags", Button.ToSharedRef(), LOCTEXT("ProjectTagsButtonLabel", "Project Tags"), true);
84 Вызывает DynamicMenu->AddMenuEntry(NAME_None, MenuEntry)
```

<a id="sym-1144366"></a>

## UUserAssetTagProvider_Project::AddToolbarMenuEntries::__anonb828e8de0202

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_Project.cpp, строка 74 · function

```
UUserAssetTagProvider_Project::AddToolbarMenuEntries::__anonb828e8de0202()
```

Лямбда AST · строки 74–77

```
73 Захват лямбды — [this]
75 Вызывает NavigateToProjectTags()
76 Возвращает FReply::Handled()
```

<a id="sym-1144367"></a>

## UUserAssetTagProvider_Project::GetDisplayNameText

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_Project.h, строка 20 · prototype

```
UE_API FText UUserAssetTagProvider_Project::GetDisplayNameText(const UUserAssetTagEditorContext * Context) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144360)

<a id="sym-1144368"></a>

## UUserAssetTagProvider_Project::GetSuggestedUserAssetTags

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_Project.h, строка 21 · prototype

```
UE_API TSet<FName> UUserAssetTagProvider_Project::GetSuggestedUserAssetTags(const UUserAssetTagEditorContext * Context) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144361)

<a id="sym-1144369"></a>

## UUserAssetTagProvider_Project::IsValid

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_Project.h, строка 22 · prototype

```
UE_API FResultWithUserFeedback UUserAssetTagProvider_Project::IsValid(const UUserAssetTagEditorContext * Context) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144362)

<a id="sym-1144370"></a>

## UUserAssetTagProvider_Project::NavigateToProjectTags

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_Project.h, строка 24 · prototype

```
UE_API void UUserAssetTagProvider_Project::NavigateToProjectTags()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144364)

<a id="sym-1144371"></a>

## UUserAssetTagProvider_Project::AddToolbarMenuEntries

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagProviders/UserAssetTagProvider_Project.h, строка 26 · prototype

```
UE_API void UUserAssetTagProvider_Project::AddToolbarMenuEntries(class UToolMenu * DynamicMenu,const UUserAssetTagEditorContext * Context) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144365)

<a id="sym-1144372"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagsEditorModule.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY(LogUserAssetTags)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1144373"></a>

## FUserAssetTagsEditorModule::FUserAssetTagsEditorModule

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagsEditorModule.cpp, строка 27 · function

```
FUserAssetTagsEditorModule::FUserAssetTagsEditorModule()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1144374"></a>

## FUserAssetTagsEditorModule::~FUserAssetTagsEditorModule

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagsEditorModule.cpp, строка 31 · function

```
FUserAssetTagsEditorModule::~FUserAssetTagsEditorModule()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-1144375"></a>

## FUserAssetTagsEditorModule::StartupModule

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagsEditorModule.cpp, строка 35 · function

```
void FUserAssetTagsEditorModule::StartupModule()
```

AST · строки 35–71

```
37 Записывает в CommandList значение MakeShared<FUICommandList>()
39 Вызывает FTaggedAssetBrowserEditorStyle::Register()
40 Вызывает FUserAssetTagCommands::Register()
43 Вызывает UE::UserAssetTags::Menus::RegisterMenusAndProfiles()
45 Вызывает RegisterDefaultConfigurationHierarchyElementViewModels()
46 Вызывает RegisterDetailsCustomizations()
47 Вызывает CommandList->MapAction(FUserAssetTagCommands::Get().ManageTags, FExecuteAction::CreateStatic(&UE::UserAssetTags::SummonUserAssetTagsEditor))
49 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
50 Вызывает LevelEditorModule.OnRegisterTabs().AddLambda([](TSharedPtr<FTabManager> TabManager) { FTabSpawnerEntry& TabSpawnerEntry = TabManager->RegisterTabSpawner(ManageTagsTabId, FOnSpawnTab::CreateStatic(&FUserAssetTagsEditorModule::SpawnUserAssetTagsEditorNomadTab)); TabSpawnerEntry.SetMenuType(ETabSpawnerMenuType::Hidden); TabSpawnerEntry.SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Tag")); })
57 Вызывает FTabManager::RegisterDefaultTabWindowSize(ManageTagsTabId, FVector2D(600.f, 650.f))
60 Вызывает FEditorDelegates::OnEditorPreExit.AddLambda([]() { UUserAssetTagsEditorConfig::Shutdown(); ULocalFavoriteUserAssetTagsConfig::Shutdown(); UTaggedAssetBrowserConfig::Shutdown(); })
67 Вызывает FInputBindingManager::Get().OnRegisterCommandList.AddRaw(this, &FUserAssetTagsEditorModule::OnRegisterCommandList)
69 Записывает в GetAssetRegistryTagsFromUserAssetTagsDelegateHandle значение UObject::FAssetRegistryTag::OnGetExtraObjectTagsWithContext.AddStatic(&GetAssetRegistryTagsFromUserAssetTags)
70 Записывает в TransferUserAssetTagsFromOldPackageToNewPackageDelegateHandle значение UPackage::OnMetaDataTransferRequestedDelegate.AddStatic(&TransferUserAssetTagsFromOldPackageToNewPackage)
```

<a id="sym-1144376"></a>

## FUserAssetTagsEditorModule::StartupModule::__anon3c387bf50102

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagsEditorModule.cpp, строка 51 · function

```
FUserAssetTagsEditorModule::StartupModule::__anon3c387bf50102(TSharedPtr<FTabManager> TabManager)
```

Лямбда AST · строки 51–55

```
50 Захват лямбды — []
52 Объявляет — FTabSpawnerEntry& TabSpawnerEntry = TabManager->RegisterTabSpawner(ManageTagsTabId, FOnSpawnTab::CreateStatic(&FUserAssetTagsEditorModule::SpawnUserAssetTagsEditorNomadTab));
53 Вызывает TabSpawnerEntry.SetMenuType(ETabSpawnerMenuType::Hidden)
54 Вызывает TabSpawnerEntry.SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Tag"))
```

<a id="sym-1144377"></a>

## FUserAssetTagsEditorModule::StartupModule::__anon3c387bf50202

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagsEditorModule.cpp, строка 61 · function

```
FUserAssetTagsEditorModule::StartupModule::__anon3c387bf50202()
```

Лямбда AST · строки 61–65

```
60 Захват лямбды — []
62 Вызывает UUserAssetTagsEditorConfig::Shutdown()
63 Вызывает ULocalFavoriteUserAssetTagsConfig::Shutdown()
64 Вызывает UTaggedAssetBrowserConfig::Shutdown()
```

<a id="sym-1144378"></a>

## FUserAssetTagsEditorModule::ShutdownModule

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagsEditorModule.cpp, строка 73 · function

```
void FUserAssetTagsEditorModule::ShutdownModule()
```

AST · строки 73–95

```
75 Вызывает UObject::FAssetRegistryTag::OnGetExtraObjectTagsWithContext.Remove(GetAssetRegistryTagsFromUserAssetTagsDelegateHandle)
76 Вызывает UPackage::OnMetaDataTransferRequestedDelegate.Remove(TransferUserAssetTagsFromOldPackageToNewPackageDelegateHandle)
78 Вызывает FInputBindingManager::Get().OnRegisterCommandList.RemoveAll(this)
79 Вызывает CommandList.Reset()
80 Вызывает FUserAssetTagCommands::Unregister()
82 Вызывает FTaggedAssetBrowserEditorStyle::Unregister()
84 Если (FLevelEditorModule* LevelEditorModule = FModuleManager::Get().GetModulePtr<FLevelEditorModule>("LevelEditor"))
86   Вызывает LevelEditorModule->OnRegisterTabs().RemoveAll(this)
88   Если (TSharedPtr<FTabManager> TabManager = LevelEditorModule->GetLevelEditorTabManager())
90     Вызывает TabManager->UnregisterTabSpawner(ManageTagsTabId)
94 Вызывает ConfigurationHierarchyViewModelFactories.Empty()
```

<a id="sym-1144379"></a>

## FUserAssetTagsEditorModule::Get

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagsEditorModule.cpp, строка 97 · function

```
FUserAssetTagsEditorModule & FUserAssetTagsEditorModule::Get()
```

Границы Ctags · строки 97–100

```
99 Возвращает FModuleManager::LoadModuleChecked<FUserAssetTagsEditorModule>("UserAssetTagsEditor")
```

<a id="sym-1144380"></a>

## FUserAssetTagsEditorModule::RegisterConfigurationHierarchyElementViewModel

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagsEditorModule.cpp, строка 102 · function

```
void FUserAssetTagsEditorModule::RegisterConfigurationHierarchyElementViewModel(TSubclassOf<UHierarchyElement> FilterType,FOnGetViewModelFactory InFactory)
```

AST · строки 102–106

```
104 Вызывает ensureMsgf(ConfigurationHierarchyViewModelFactories.Contains(FilterType) == false, TEXT("Tried adding a factory for the same type twice!"))
105 Вызывает ConfigurationHierarchyViewModelFactories.Add(FilterType, InFactory)
```

<a id="sym-1144381"></a>

## FUserAssetTagsEditorModule::UnregisterConfigurationHierarchyElementViewModel

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagsEditorModule.cpp, строка 108 · function

```
void FUserAssetTagsEditorModule::UnregisterConfigurationHierarchyElementViewModel(TSubclassOf<UHierarchyElement> FilterType)
```

AST · строки 108–114

```
110 Если (ensureMsgf(ConfigurationHierarchyViewModelFactories.Contains(FilterType) == true, TEXT("Tried deleting a factory despite not being registered!!")))
112   Вызывает ConfigurationHierarchyViewModelFactories.Remove(FilterType)
```

<a id="sym-1144382"></a>

## FUserAssetTagsEditorModule::RegisterDefaultConfigurationHierarchyElementViewModels

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagsEditorModule.cpp, строка 116 · function

```
void FUserAssetTagsEditorModule::RegisterDefaultConfigurationHierarchyElementViewModels()
```

AST · строки 116–147

```
118 Вызывает RegisterConfigurationHierarchyElementViewModel(UTaggedAssetBrowserFilter_All::StaticClass(), FOnGetViewModelFactory::CreateLambda([](UHierarchyElement* Element, TSharedPtr<FHierarchyElementViewModel> InParent, TWeakObjectPtr<UDataHierarchyViewModelBase> InViewModel) { return MakeShared<UE::UserAssetTags::ViewModels::FFilterViewModel_All>(Cast<UTaggedAssetBrowserFilter_All>(Element), InParent.ToSharedRef(), InViewModel); }))
123 Вызывает RegisterConfigurationHierarchyElementViewModel(UTaggedAssetBrowserSection::StaticClass(), FOnGetViewModelFactory::CreateLambda([](UHierarchyElement* Element, TSharedPtr<FHierarchyElementViewModel> InParent, TWeakObjectPtr<UDataHierarchyViewModelBase> InViewModel) { return MakeShared<UE::UserAssetTags::ViewModels::FFilterViewModel_Section>(Cast<UTaggedAssetBrowserSection>(Element), StaticCastSharedRef<FHierarchyRootViewModel>(InParent.ToSharedRef()), InViewModel); }))
128 Вызывает RegisterConfigurationHierarchyElementViewModel(UTaggedAssetBrowserFilter_Recent::StaticClass(), FOnGetViewModelFactory::CreateLambda([](UHierarchyElement* Element, TSharedPtr<FHierarchyElementViewModel> InParent, TWeakObjectPtr<UDataHierarchyViewModelBase> InViewModel) { return MakeShared<FHierarchyItemViewModel>(Cast<UTaggedAssetBrowserFilter_Recent>(Element), InParent.ToSharedRef(), InViewModel); }))
133 Вызывает RegisterConfigurationHierarchyElementViewModel(UTaggedAssetBrowserFilter_UserAssetTag::StaticClass(), FOnGetViewModelFactory::CreateLambda([](UHierarchyElement* Element, TSharedPtr<FHierarchyElementViewModel> InParent, TWeakObjectPtr<UDataHierarchyViewModelBase> InViewModel) { return MakeShared<UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTag>(Cast<UTaggedAssetBrowserFilter_UserAssetTag>(Element), InParent.ToSharedRef(), InViewModel); }))
138 Вызывает RegisterConfigurationHierarchyElementViewModel(UTaggedAssetBrowserFilter_UserAssetTagCollection::StaticClass(), FOnGetViewModelFactory::CreateLambda([](UHierarchyElement* Element, TSharedPtr<FHierarchyElementViewModel> InParent, TWeakObjectPtr<UDataHierarchyViewModelBase> InViewModel) { return MakeShared<UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTagCollection>(Cast<UTaggedAssetBrowserFilter_UserAssetTagCollection>(Element), InParent.ToSharedRef(), InViewModel); }))
143 Вызывает RegisterConfigurationHierarchyElementViewModel(UTaggedAssetBrowserFilterRoot::StaticClass(), FOnGetViewModelFactory::CreateLambda([](UHierarchyElement* Element, TSharedPtr<FHierarchyElementViewModel> InParent, TWeakObjectPtr<UDataHierarchyViewModelBase> InViewModel) { return MakeShared<UE::UserAssetTags::ViewModels::FFilterViewModel_Root>(Cast<UTaggedAssetBrowserFilterRoot>(Element), InViewModel, true); }))
```

<a id="sym-1144383"></a>

## FUserAssetTagsEditorModule::RegisterDefaultConfigurationHierarchyElementViewModels::__anon3c387bf50302

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagsEditorModule.cpp, строка 119 · function

```
FUserAssetTagsEditorModule::RegisterDefaultConfigurationHierarchyElementViewModels::__anon3c387bf50302(UHierarchyElement* Element, TSharedPtr<FHierarchyElementViewModel> InParent, TWeakObjectPtr<UDataHierarchyViewModelBase> InViewModel)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — []
120 Возвращает MakeShared<UE::UserAssetTags::ViewModels::FFilterViewModel_All>(Cast<UTaggedAssetBrowserFilter_All>(Element), InParent.ToSharedRef(), InViewModel)
```

<a id="sym-1144384"></a>

## FUserAssetTagsEditorModule::RegisterDefaultConfigurationHierarchyElementViewModels::__anon3c387bf50402

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagsEditorModule.cpp, строка 124 · function

```
FUserAssetTagsEditorModule::RegisterDefaultConfigurationHierarchyElementViewModels::__anon3c387bf50402(UHierarchyElement* Element, TSharedPtr<FHierarchyElementViewModel> InParent, TWeakObjectPtr<UDataHierarchyViewModelBase> InViewModel)
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — []
125 Возвращает MakeShared<UE::UserAssetTags::ViewModels::FFilterViewModel_Section>(Cast<UTaggedAssetBrowserSection>(Element), StaticCastSharedRef<FHierarchyRootViewModel>(InParent.ToSharedRef()), InViewModel)
```

<a id="sym-1144385"></a>

## FUserAssetTagsEditorModule::RegisterDefaultConfigurationHierarchyElementViewModels::__anon3c387bf50502

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagsEditorModule.cpp, строка 129 · function

```
FUserAssetTagsEditorModule::RegisterDefaultConfigurationHierarchyElementViewModels::__anon3c387bf50502(UHierarchyElement* Element, TSharedPtr<FHierarchyElementViewModel> InParent, TWeakObjectPtr<UDataHierarchyViewModelBase> InViewModel)
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — []
130 Возвращает MakeShared<FHierarchyItemViewModel>(Cast<UTaggedAssetBrowserFilter_Recent>(Element), InParent.ToSharedRef(), InViewModel)
```

<a id="sym-1144386"></a>

## FUserAssetTagsEditorModule::RegisterDefaultConfigurationHierarchyElementViewModels::__anon3c387bf50602

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagsEditorModule.cpp, строка 134 · function

```
FUserAssetTagsEditorModule::RegisterDefaultConfigurationHierarchyElementViewModels::__anon3c387bf50602(UHierarchyElement* Element, TSharedPtr<FHierarchyElementViewModel> InParent, TWeakObjectPtr<UDataHierarchyViewModelBase> InViewModel)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — []
135 Возвращает MakeShared<UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTag>(Cast<UTaggedAssetBrowserFilter_UserAssetTag>(Element), InParent.ToSharedRef(), InViewModel)
```

<a id="sym-1144387"></a>

## FUserAssetTagsEditorModule::RegisterDefaultConfigurationHierarchyElementViewModels::__anon3c387bf50702

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagsEditorModule.cpp, строка 139 · function

```
FUserAssetTagsEditorModule::RegisterDefaultConfigurationHierarchyElementViewModels::__anon3c387bf50702(UHierarchyElement* Element, TSharedPtr<FHierarchyElementViewModel> InParent, TWeakObjectPtr<UDataHierarchyViewModelBase> InViewModel)
```

Лямбда AST · строки 139–141

```
138 Захват лямбды — []
140 Возвращает MakeShared<UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTagCollection>(Cast<UTaggedAssetBrowserFilter_UserAssetTagCollection>(Element), InParent.ToSharedRef(), InViewModel)
```

<a id="sym-1144388"></a>

## FUserAssetTagsEditorModule::RegisterDefaultConfigurationHierarchyElementViewModels::__anon3c387bf50802

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagsEditorModule.cpp, строка 144 · function

```
FUserAssetTagsEditorModule::RegisterDefaultConfigurationHierarchyElementViewModels::__anon3c387bf50802(UHierarchyElement* Element, TSharedPtr<FHierarchyElementViewModel> InParent, TWeakObjectPtr<UDataHierarchyViewModelBase> InViewModel)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — []
145 Возвращает MakeShared<UE::UserAssetTags::ViewModels::FFilterViewModel_Root>(Cast<UTaggedAssetBrowserFilterRoot>(Element), InViewModel, true)
```

<a id="sym-1144389"></a>

## FUserAssetTagsEditorModule::RegisterDetailsCustomizations

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagsEditorModule.cpp, строка 149 · function

```
void FUserAssetTagsEditorModule::RegisterDetailsCustomizations()
```

AST · строки 149–156

```
151 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
153 Вызывает PropertyEditorModule.RegisterCustomClassLayout( UTaggedAssetBrowserConfiguration::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FTaggedAssetBrowserConfigurationCustomization::MakeInstance))
```

<a id="sym-1144390"></a>

## FUserAssetTagsEditorModule::OnRegisterCommandList

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagsEditorModule.cpp, строка 158 · function

```
void FUserAssetTagsEditorModule::OnRegisterCommandList(FName ContextName,TSharedRef<FUICommandList> InCommandList)
```

AST · строки 158–166

```
160 Если (ContextName != "ContentBrowser")
162   Завершает вызов без значения
165 Вызывает InCommandList->Append(CommandList.ToSharedRef())
```

<a id="sym-1144391"></a>

## FUserAssetTagsEditorModule::SpawnUserAssetTagsEditorNomadTab

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagsEditorModule.cpp, строка 168 · function

```
TSharedRef<SDockTab> FUserAssetTagsEditorModule::SpawnUserAssetTagsEditorNomadTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 168–179

```
170 Вызывает check(SpawnTabArgs.GetTabId() == ManageTagsTabId)
172 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("ManageTagsTabLabel", "Manage Tags")) [ SNew(SUserAssetTagsEditor) ];
178 Возвращает DockTab
```

<a id="sym-1144392"></a>

## FUserAssetTagsEditorModule::GetAssetRegistryTagsFromUserAssetTags

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagsEditorModule.cpp, строка 181 · function

```
void FUserAssetTagsEditorModule::GetAssetRegistryTagsFromUserAssetTags(FAssetRegistryTagsContext AssetRegistryTagsContext)
```

AST · строки 181–193

```
183 Объявляет — const UObject* Object = AssetRegistryTagsContext.GetObject();
184 Если ((Object != nullptr) && (Object->GetClass() != nullptr) && Object->IsAsset())
187   Перебор — for(const FName& UserAssetTag : UE::UserAssetTags::GetUserAssetTagsForObject(Object, true))
190     Вызывает AssetRegistryTagsContext.AddTag(UObject::FAssetRegistryTag(UserAssetTag, TEXT("  "), UObject::FAssetRegistryTag::TT_Alphabetical))
```

<a id="sym-1144393"></a>

## FUserAssetTagsEditorModule::TransferUserAssetTagsFromOldPackageToNewPackage

Source/Editor/UserAssetTagsEditor/Private/UserAssetTagsEditorModule.cpp, строка 195 · function

```
void FUserAssetTagsEditorModule::TransferUserAssetTagsFromOldPackageToNewPackage(const FMetaData & OldMetaData,FMetaData & NewMetaData,const UPackage * OldPackage,UPackage * NewPackage)
```

AST · строки 195–204

```
197 Объявляет — TArray<FName> UserAssetTags = UE::UserAssetTags::GetUserAssetTagsFromMetaData(OldMetaData, true);
198 Вызывает NewMetaData.RootMetaDataMap.Reserve(NewMetaData.RootMetaDataMap.Num() + UserAssetTags.Num())
200 Перебор — for(const FName& UserAssetTag : UserAssetTags)
202   Вызывает NewMetaData.RootMetaDataMap.Add(UserAssetTag)
```

<a id="sym-1144394"></a>

## STaggedAssetBrowser::Construct

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 27 · function

```
void STaggedAssetBrowser::Construct(const FArguments & InArgs,const UTaggedAssetBrowserConfiguration & InTaggedAssetBrowserConfiguration)
```

AST · строки 27–112

```
29 Записывает в Configuration значение &InTaggedAssetBrowserConfiguration
30 Записывает в TaggedBrowserProfileName значение Configuration->ProfileName
32 Вызывает ThisContext.Reset(NewObject<UTaggedAssetBrowserMenuContext>())
33 Записывает в ThisContext->TaggedAssetBrowser значение SharedThis(this).ToWeakPtr()
36 Вызывает FilterHierarchyRoot.Reset(Cast<UTaggedAssetBrowserFilterRoot>(StaticDuplicateObject(Configuration->FilterRoot, GetTransientPackage())))
38 Вызывает ApplyFilterExtensions()
40 Записывает в AvailableClasses значение InArgs._AvailableClasses
41 Записывает в DefaultDetailsTabConfiguration значение InArgs._DefaultDetailsTabConfiguration
42 Записывает в CustomTabInfos значение InArgs._CustomTabInfos
43 Записывает в RecentAndFavoritesList значение InArgs._RecentAndFavoritesList
44 Записывает в AssetSelectionMode значение InArgs._AssetSelectionMode
45 Записывает в OnAssetSelectedDelegate значение InArgs._OnAssetSelected
46 Записывает в OnAssetsActivatedDelegate значение InArgs._OnAssetsActivated
47 Записывает в OnGetExtraFrontendFiltersDelegate значение InArgs._OnGetExtraFrontendFilters
48 Записывает в OnExtendAddFilterMenuDelegate значение InArgs._OnExtendAddFilterMenu
49 Записывает в OnOverrideAssetPickerConfigDelegate значение InArgs._OnOverrideAssetPickerConfig
50 Записывает в OnActiveSectionChangedDelegate значение InArgs._OnActiveSectionChanged
51 Записывает в OnPrimaryFilterSelectionChangedDelegate значение InArgs._OnPrimaryFilterSelectionChanged
52 Записывает в InterfaceOverrideProfiles значение InArgs._InterfaceOverrideProfiles
53 Записывает в OnGenerateAssetTooltipWidgetDelegate значение InArgs._OnGenerateAssetTooltipWidget
54 Записывает в OnIsAssetValidForCustomToolTipDelegate значение InArgs._OnIsAssetValidForCustomToolTip
55 Записывает в PropertyHandle значение InArgs._PropertyHandle
56 Записывает в AdditionalReferencingAssets значение InArgs._AdditionalReferencingAssets
58 Вызывает CheckValidSetup()
60 Вызывает InitializeValues()
62 Операция — ChildSlot [ SNew(SBorder) .Padding(0.f) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().Expose(SectionsSlot) .AutoWidth() + SHorizontalBox::Slot().Expose(AssetBrowserAreaSplitterSlot) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(2.f) ] + SVerticalBox::Slot() .AutoHeight() .Expose(AdditionalWidgetSlot) ] ]
90 Записывает в bSuppressSaveAndLoad значение true
91 Вызывает PopulateAssetBrowserSplitterSlot()
92 Вызывает PopulateAssetBrowserContentSlot()
93 Вызывает PopulateSectionsSlot()
94 Вызывает PopulatePrimaryFiltersSlot()
96 Если (NeedsCustomTabArea())
98   Вызывает PopulateCustomTabsSlot()
101 Если (InArgs._AdditionalBottomWidget.IsValid())
103   Вызывает AdditionalWidgetSlot->AttachWidget(InArgs._AdditionalBottomWidget.ToSharedRef())
106 Записывает в bSuppressSaveAndLoad значение false
107 Вызывает LoadSettings()
109 Вызывает InitAssetContextMenu()
111 Вызывает UTaggedAssetBrowserConfig::Get()->OnPropertyChanged().AddSP(this, &STaggedAssetBrowser::OnAssetBrowserConfigPropertyChanged)
```

<a id="sym-1144395"></a>

## STaggedAssetBrowser::STaggedAssetBrowser

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 114 · function

```
STaggedAssetBrowser::STaggedAssetBrowser()
```

AST · строки 114–116

```
115 Пустое тело функции.
```

<a id="sym-1144396"></a>

## STaggedAssetBrowser::~STaggedAssetBrowser

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 118 · function

```
STaggedAssetBrowser::~STaggedAssetBrowser()
```

AST · строки 118–125

```
120 Вызывает SaveSettings()
121 Если (UTaggedAssetBrowserConfig::HasInstance())
123   Вызывает UTaggedAssetBrowserConfig::Get()->OnPropertyChanged().RemoveAll(this)
```

<a id="sym-1144397"></a>

## STaggedAssetBrowser::GetDisplayedAssetTypes

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 127 · function

```
TArray<UClass * > STaggedAssetBrowser::GetDisplayedAssetTypes() const
```

AST · строки 127–130

```
129 Возвращает AvailableClasses
```

<a id="sym-1144398"></a>

## STaggedAssetBrowser::GetFavoritesListAttribute

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 132 · function

```
TAttribute<const FMainMRUFavoritesList * > STaggedAssetBrowser::GetFavoritesListAttribute() const
```

AST · строки 132–135

```
134 Возвращает RecentAndFavoritesList
```

<a id="sym-1144399"></a>

## STaggedAssetBrowser::GetAssetPicker

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 137 · function

```
TSharedPtr<SAssetPicker> STaggedAssetBrowser::GetAssetPicker() const
```

AST · строки 137–140

```
139 Возвращает AssetBrowserContent.IsValid() ? AssetBrowserContent->GetAssetPicker() : nullptr
```

<a id="sym-1144400"></a>

## STaggedAssetBrowser::InitializeValues

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 142 · function

```
void STaggedAssetBrowser::InitializeValues()
```

AST · строки 142–157

```
144 Записывает в PrimaryFiltersSlotValues.DefaultMinSize значение 50.f
145 Записывает в PrimaryFiltersSlotValues.DefaultSizeValue значение 0.15f
150 Если (OnIsAssetValidForCustomToolTipDelegate.IsBound() == false)
152   Записывает в OnIsAssetValidForCustomToolTipDelegate значение FOnIsAssetValidForCustomToolTip::CreateLambda([](FAssetData& AssetData) { return false; })
```

<a id="sym-1144401"></a>

## STaggedAssetBrowser::InitializeValues::__anonfc4f5ce30102

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 153 · function

```
STaggedAssetBrowser::InitializeValues::__anonfc4f5ce30102(FAssetData& AssetData)
```

Лямбда AST · строки 153–155

```
152 Захват лямбды — []
154 Возвращает false
```

<a id="sym-1144402"></a>

## STaggedAssetBrowser::RefreshPrimaryFilterRootItems

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 159 · function

```
void STaggedAssetBrowser::RefreshPrimaryFilterRootItems(bool bRefreshWidget)
```

AST · строки 159–192

```
161 Вызывает PrimaryFilterRootItems.Empty()
163 Объявляет — TArray<TObjectPtr<UHierarchyElement>> Children(FilterHierarchyRoot->GetChildren());
165 Если (SectionsSlotWidget.IsValid() && SectionsSlotWidget->GetActiveSection() != nullptr)
167   Вызывает Children.RemoveAll([this](UHierarchyElement* Candidate) { FDataHierarchyElementMetaData_SectionAssociation SectionAssociation = Candidate->FindMetaDataOfTypeOrDefault<FDataHierarchyElementMetaData_SectionAssociation>(); return SectionAssociation.Section != SectionsSlotWidget->GetActiveSection(); })
174 Вызывает PrimaryFilterRootItems.Append(Children)
176 Если (bRefreshWidget && PrimaryFilterSelector.IsValid())
178   Вызывает PrimaryFilterSelector->SetTreeItemsSource(&PrimaryFilterRootItems)
179   Вызывает PrimaryFilterSelector->RequestTreeRefresh()
181   Если (PrimaryFilterRootItems.Num() == 0)
183     Вызывает PrimaryFiltersSlot->AttachWidget(SNullWidget::NullWidget)
184     Вызывает PrimaryFiltersSlot->SetResizable(false)
186   Иначе
188     Вызывает PrimaryFiltersSlot->AttachWidget(PrimaryFiltersSlotWidget.ToSharedRef())
189     Вызывает PrimaryFiltersSlot->SetResizable(true)
```

<a id="sym-1144403"></a>

## STaggedAssetBrowser::RefreshPrimaryFilterRootItems::__anonfc4f5ce30202

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 168 · function

```
STaggedAssetBrowser::RefreshPrimaryFilterRootItems::__anonfc4f5ce30202(UHierarchyElement* Candidate)
```

Лямбда AST · строки 168–171

```
167 Захват лямбды — [this]
169 Объявляет — FDataHierarchyElementMetaData_SectionAssociation SectionAssociation = Candidate->FindMetaDataOfTypeOrDefault<FDataHierarchyElementMetaData_SectionAssociation>();
170 Возвращает SectionAssociation.Section != SectionsSlotWidget->GetActiveSection()
```

<a id="sym-1144404"></a>

## STaggedAssetBrowser::ApplyFilterExtensions

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 194 · function

```
void STaggedAssetBrowser::ApplyFilterExtensions()
```

AST · строки 194–318

```
196 Если (TaggedBrowserProfileName.IsSet() && TaggedBrowserProfileName->IsValid())
198   Объявляет — TMap<FName, const UHierarchySection*> MergeAllowedSectionMap;
199   Объявляет — TMap<FName, const UHierarchySection*> MergeDisabledSectionMap;
202   Объявляет — TStrongObjectPtr<const UTaggedAssetBrowserConfiguration> Config = Configuration.Pin();
203   Объявляет — bool bMergeExtensions = Config && Config->StandaloneData.bMergeExtensionsPerSection;
204   Если (bMergeExtensions)
206     Перебор — for (const UHierarchySection* ExistingSection : FilterHierarchyRoot->GetSectionData())
208       Объявляет — const UTaggedAssetBrowserSection* TaggedAssetBrowserSection = Cast<UTaggedAssetBrowserSection>(ExistingSection);
209       Если (TaggedAssetBrowserSection && TaggedAssetBrowserSection->bAllowSectionMerge)
211         Вызывает MergeAllowedSectionMap.Add(ExistingSection->GetSectionName(), ExistingSection)
213       Иначе
215         Вызывает MergeDisabledSectionMap.Add(ExistingSection->GetSectionName(), ExistingSection)
220   Перебор — for(const UTaggedAssetBrowserConfiguration* ExtensionConfigurationAsset : GetExtensionAssets())
222     Перебор — for(const UHierarchySection* Section : ExtensionConfigurationAsset->FilterRoot->GetSectionData())
224       Объявляет — const FName SectionName = Section->GetSectionName();
225       Если (!MergeAllowedSectionMap.Contains(SectionName) || !bMergeExtensions)
228         Объявляет — UHierarchySection* CopiedSection = Cast<UHierarchySection>(StaticDuplicateObject(Section, FilterHierarchyRoot.Get()));
229         Вызывает FilterHierarchyRoot->GetSectionDataMutable().Add(CopiedSection)
231         Объявляет — const UTaggedAssetBrowserSection* TaggedAssetBrowserSection = Cast<UTaggedAssetBrowserSection>(CopiedSection);
232         Если (TaggedAssetBrowserSection && TaggedAssetBrowserSection->bAllowSectionMerge)
234           Вызывает MergeAllowedSectionMap.Add(CopiedSection->GetSectionName(), CopiedSection)
236         Иначе
238           Вызывает MergeDisabledSectionMap.Add(CopiedSection->GetSectionName(), CopiedSection)
241       Иначе
248     Перебор — for(const UHierarchyElement* Element : ExtensionConfigurationAsset->FilterRoot->GetChildren())
251       Объявляет — UHierarchyElement* NewChild = Cast<UHierarchyElement>(StaticDuplicateObject(Element, FilterHierarchyRoot.Get()));
252       Если (NewChild->GetPersistentIdentity() != Element->GetPersistentIdentity())
254         Вызывает check(false)
257       Объявляет — bool bFilterInserted = false;
258       Если (const UTaggedAssetBrowserFilterBase* Filter = Cast<UTaggedAssetBrowserFilterBase>(Element))
260         Объявляет — auto IsInsertTargetFilter = [FilterName = Filter->ExtensionData.InsertFilterName](const UHierarchyElement* ExistingElement) { if (const UTaggedAssetBrowserFilterBase* ExistingFilter = Cast<UTaggedAssetBrowserFilterBase>(ExistingElement)) { return ExistingFilter->ToString() == FilterName.ToString(); } return false; };
270         Если (bMergeExtensions && Filter->ExtensionData.MergeBehavior == ETaggedAssetBrowserFilterMergeBehavior::Insert && !Filter->ExtensionData.InsertFilterName.IsNone())
274           Объявляет — int32 InsertIndex = FilterHierarchyRoot->GetChildrenMutable().IndexOfByPredicate(IsInsertTargetFilter);
276           Если (InsertIndex != INDEX_NONE)
278             Если (Filter->ExtensionData.InsertBehavior == ETaggedAssetBrowserFilterInsertBehavior::After)
280               Операция — InsertIndex++
283           Иначе
285             Записывает в InsertIndex значение FilterHierarchyRoot->GetChildrenMutable().Num()
288           Вызывает FilterHierarchyRoot->GetChildrenMutable().Insert(NewChild, InsertIndex)
289           Записывает в bFilterInserted значение true
293       Если (!bFilterInserted)
295         Вызывает FilterHierarchyRoot->GetChildrenMutable().Add(NewChild)
299       Объявляет — FDataHierarchyElementMetaData_SectionAssociation* SectionAssociation = NewChild->FindMetaDataOfType<FDataHierarchyElementMetaData_SectionAssociation>();
300       Если (SectionAssociation && SectionAssociation->Section.IsValid())
302         Если (MergeAllowedSectionMap.Contains(SectionAssociation->Section->GetSectionName()))
304           Записывает в SectionAssociation->Section значение MergeAllowedSectionMap[SectionAssociation->Section->GetSectionName()]
306         Иначе
306           Если (MergeDisabledSectionMap.Contains(SectionAssociation->Section->GetSectionName()))
308             Записывает в SectionAssociation->Section значение MergeDisabledSectionMap[SectionAssociation->Section->GetSectionName()]
310           Иначе
312             Вызывает UE_LOGFMT(LogUserAssetTags, Warning, "While fixing up the section linkage, no section with name {0} was found among the new copied sections. Filter won't work with sections correctly.", SectionAssociation->Section->GetSectionName())
```

<a id="sym-1144405"></a>

## STaggedAssetBrowser::ApplyFilterExtensions::__anonfc4f5ce30302

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 261 · function

```
STaggedAssetBrowser::ApplyFilterExtensions::__anonfc4f5ce30302(const UHierarchyElement* ExistingElement)
```

Лямбда AST · строки 261–268

```
260 Захват лямбды — [FilterName = Filter->ExtensionData.InsertFilterName]
262 Если (const UTaggedAssetBrowserFilterBase* ExistingFilter = Cast<UTaggedAssetBrowserFilterBase>(ExistingElement))
264   Возвращает ExistingFilter->ToString() == FilterName.ToString()
267 Возвращает false
```

<a id="sym-1144406"></a>

## STaggedAssetBrowser::InitAssetContextMenu

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 320 · function

```
void STaggedAssetBrowser::InitAssetContextMenu()
```

AST · строки 320–373

```
322 Объявляет — FName AssetContextMenuName = GetAssetContextMenuName();
323 Если (UToolMenus::Get()->IsMenuRegistered(AssetContextMenuName) == false)
325   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(AssetContextMenuName);
326   Объявляет — FToolMenuSection& DefaultSection = Menu->AddSection("Default");
328   Объявляет — FToolUIAction ToolUIAction;
329   Объявляет — FToolMenuExecuteAction BrowseToAssetAction = FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& Context) { if(UContentBrowserAssetContextMenuContext* ContentBrowserContext = Context.FindContext<UContentBrowserAssetContextMenuContext>()) { if(GEditor) { GEditor->SyncBrowserToObjects(ContentBrowserContext->SelectedAssets); } } });
340   Объявляет — FToolMenuCanExecuteAction CanBrowseToAssetAction = FToolMenuCanExecuteAction::CreateLambda([](const FToolMenuContext& Context) { UTaggedAssetBrowserMenuContext* TaggedAssetBrowserMenuContext = Context.FindContext<UTaggedAssetBrowserMenuContext>(); if (TaggedAssetBrowserMenuContext == nullptr || !TaggedAssetBrowserMenuContext->TaggedAssetBrowser.IsValid()) { return false; } TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(TaggedAssetBrowserMenuContext->TaggedAssetBrowser.Pin().ToSharedRef()); if(Window && Window->IsModalWindow()) { return false; } if(UContentBrowserAssetContextMenuContext* ContentBrowserContext = Context.FindContext<UContentBrowserAssetContextMenuContext>()) { return ContentBrowserContext->SelectedAssets.Num() == 1; } return false; });
362   Объявляет — FToolMenuIsActionButtonVisible IsBrowseToAssetVisible = FToolMenuIsActionButtonVisible::CreateLambda([CanBrowseToAssetAction](const FToolMenuContext& Context) { return CanBrowseToAssetAction.Execute(Context); });
367   Записывает в ToolUIAction.ExecuteAction значение BrowseToAssetAction
368   Записывает в ToolUIAction.CanExecuteAction значение CanBrowseToAssetAction
369   Записывает в ToolUIAction.IsActionVisibleDelegate значение IsBrowseToAssetVisible
371   Вызывает DefaultSection.AddEntry(FToolMenuEntry::InitMenuEntry("NavigateTo", LOCTEXT("NavigateTo", "Find in Content Browser"), FText::GetEmpty(), FSlateIcon(), ToolUIAction))
```

<a id="sym-1144407"></a>

## STaggedAssetBrowser::InitAssetContextMenu::__anonfc4f5ce30402

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 330 · function

```
STaggedAssetBrowser::InitAssetContextMenu::__anonfc4f5ce30402(const FToolMenuContext& Context)
```

Лямбда AST · строки 330–338

```
329 Захват лямбды — []
331 Если (UContentBrowserAssetContextMenuContext* ContentBrowserContext = Context.FindContext<UContentBrowserAssetContextMenuContext>())
333   Если (GEditor)
335     Вызывает GEditor->SyncBrowserToObjects(ContentBrowserContext->SelectedAssets)
```

<a id="sym-1144408"></a>

## STaggedAssetBrowser::InitAssetContextMenu::__anonfc4f5ce30502

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 341 · function

```
STaggedAssetBrowser::InitAssetContextMenu::__anonfc4f5ce30502(const FToolMenuContext& Context)
```

Лямбда AST · строки 341–360

```
340 Захват лямбды — []
342 Объявляет — UTaggedAssetBrowserMenuContext* TaggedAssetBrowserMenuContext = Context.FindContext<UTaggedAssetBrowserMenuContext>();
343 Если (TaggedAssetBrowserMenuContext == nullptr || !TaggedAssetBrowserMenuContext->TaggedAssetBrowser.IsValid())
345   Возвращает false
348 Объявляет — TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(TaggedAssetBrowserMenuContext->TaggedAssetBrowser.Pin().ToSharedRef());
349 Если (Window && Window->IsModalWindow())
351   Возвращает false
354 Если (UContentBrowserAssetContextMenuContext* ContentBrowserContext = Context.FindContext<UContentBrowserAssetContextMenuContext>())
356   Возвращает ContentBrowserContext->SelectedAssets.Num() == 1
359 Возвращает false
```

<a id="sym-1144409"></a>

## STaggedAssetBrowser::InitAssetContextMenu::__anonfc4f5ce30602

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 363 · function

```
STaggedAssetBrowser::InitAssetContextMenu::__anonfc4f5ce30602(const FToolMenuContext& Context)
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — [CanBrowseToAssetAction]
364 Возвращает CanBrowseToAssetAction.Execute(Context)
```

<a id="sym-1144410"></a>

## STaggedAssetBrowser::CheckValidSetup

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 375 · function

```
void STaggedAssetBrowser::CheckValidSetup() const
```

AST · строки 375–394

```
377 Если (OnIsAssetValidForCustomToolTipDelegate.IsBound())
379   Вызывает ensureMsgf(OnGenerateAssetTooltipWidgetDelegate.IsBound(), TEXT("If IsAssetValidForCustomToolTip is bound, you also have to bind OnGenerateAssetTooltipWidget."))
382 Если (OnGenerateAssetTooltipWidgetDelegate.IsBound())
384   Вызывает ensureMsgf(OnIsAssetValidForCustomToolTipDelegate.IsBound(), TEXT("If you want to use a custom tooltip, you also need to supply OnIsAssetValidForCustomToolTip. Falling back to Content Browser default tooltips."))
387 Если (DefaultDetailsTabConfiguration.bUseDefaultDetailsTab)
389   Перебор — for(UClass* Class : GetDisplayedAssetTypes())
391     Вызывает ensureMsgf(FTaggedAssetBrowserDetailsDisplayDatabase::Data.Contains(Class), TEXT("If you use the default details tab, make sure to register class %s in the FUserAssetDetailsDatabase."), *(Class->GetFName().ToString()))
```

<a id="sym-1144411"></a>

## STaggedAssetBrowser::CreateCurrentBackendFilter

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 396 · function

```
FARFilter STaggedAssetBrowser::CreateCurrentBackendFilter() const
```

AST · строки 396–443

```
398 Объявляет — FARFilter Filter;
399 Записывает в Filter.bRecursivePaths значение true
401 Если (FilterHierarchyRoot.IsValid())
404   Если (SectionsSlotWidget.IsValid() && SectionsSlotWidget->GetActiveSection() != nullptr)
406     Объявляет — FARFilter SectionARFilter;
408     Перебор — for(const TObjectPtr<UTaggedAssetBrowserFilterBase>& SectionFilter : SectionsSlotWidget->GetActiveSection()->Filters)
410       Если (SectionFilter != nullptr)
412         Вызывает SectionFilter->ModifyARFilter(SectionARFilter)
416     Вызывает Filter.Append(SectionARFilter)
419   Если (PrimaryFilterSelector.IsValid())
421     Объявляет — FARFilter PrimaryFilterARFilter;
423     Перебор — for(const TObjectPtr<UHierarchyElement>& PrimaryFilter : PrimaryFilterSelector->GetSelectedItems())
425       Вызывает CastChecked<UTaggedAssetBrowserFilterBase>(PrimaryFilter)->ModifyARFilter(PrimaryFilterARFilter)
428     Вызывает Filter.Append(PrimaryFilterARFilter)
434 Если (Filter.ClassPaths.IsEmpty())
436   Перебор — for(UClass* AvailableClass : AvailableClasses)
438     Вызывает Filter.ClassPaths.Add(AvailableClass->GetClassPathName())
442 Возвращает Filter
```

<a id="sym-1144412"></a>

## STaggedAssetBrowser::ShouldFilterAsset

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 445 · function

```
bool STaggedAssetBrowser::ShouldFilterAsset(const FAssetData & AssetData) const
```

AST · строки 445–494

```
447 Если (OnAdditionalShouldFilterAssetDelegate.IsBound())
449   Если (OnAdditionalShouldFilterAssetDelegate.Execute(AssetData))
451     Возвращает true
455 Если (UTaggedAssetBrowserConfig::Get()->bShowHiddenAssets == false && UE::UserAssetTags::HasUserAssetTag(AssetData, "Hidden"))
457   Возвращает true
460 Если (UTaggedAssetBrowserConfig::Get()->bShowDeprecatedAssets == false && UE::UserAssetTags::HasUserAssetTag(AssetData, "Deprecated"))
462   Возвращает true
465 Если (FilterHierarchyRoot.IsValid())
467   Если (SectionsSlotWidget.IsValid() && SectionsSlotWidget->GetActiveSection() != nullptr)
469     Перебор — for(const TObjectPtr<UTaggedAssetBrowserFilterBase>& SectionFilter : SectionsSlotWidget->GetActiveSection()->Filters)
471       Если (SectionFilter != nullptr)
473         Если (SectionFilter->ShouldFilterAsset(AssetData))
475           Возвращает true
481   Если (PrimaryFilterSelector.IsValid())
483     Перебор — for(const TObjectPtr<UHierarchyElement>& Filter : PrimaryFilterSelector->GetSelectedItems())
485       Если (Cast<UTaggedAssetBrowserFilterBase>(Filter)->ShouldFilterAsset(AssetData))
487         Возвращает true
493 Возвращает false
```

<a id="sym-1144413"></a>

## STaggedAssetBrowser::NeedsCustomTabArea

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 496 · function

```
bool STaggedAssetBrowser::NeedsCustomTabArea() const
```

AST · строки 496–499

```
498 Возвращает DefaultDetailsTabConfiguration.bUseDefaultDetailsTab || !CustomTabInfos.IsEmpty()
```

<a id="sym-1144414"></a>

## STaggedAssetBrowser::RefreshBackendFilter

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 501 · function

```
void STaggedAssetBrowser::RefreshBackendFilter() const
```

AST · строки 501–504

```
503 Вызывает AssetBrowserContent->SetARFilter(CreateCurrentBackendFilter())
```

<a id="sym-1144415"></a>

## STaggedAssetBrowser::PopulateSectionsSlot

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 506 · function

```
void STaggedAssetBrowser::PopulateSectionsSlot()
```

AST · строки 506–525

```
508 Если (FilterHierarchyRoot.IsValid() == false || FilterHierarchyRoot->GetSectionData().Num() == 0)
510   Вызывает SectionsSlot->SetMinWidth(0.f)
512 Иначе
514   Вызывает SectionsSlot->SetAutoWidth()
515   Вызывает SectionsSlot->SetMinWidth(64.f)
518 Если (FilterHierarchyRoot->GetSectionData().Num() >= 1)
520   Записывает в SectionsSlotWidget значение SNew(STaggedAssetBrowserSections, *FilterHierarchyRoot.Get()) .OnSectionSelected(this, &STaggedAssetBrowser::OnSectionSelected) .InitiallyActiveSection(CastChecked<UTaggedAssetBrowserSection>(FilterHierarchyRoot->GetSectionData()[0]))
523   Вызывает SectionsSlot->AttachWidget(SectionsSlotWidget.ToSharedRef())
```

<a id="sym-1144416"></a>

## STaggedAssetBrowser::PopulatePrimaryFiltersSlot

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 527 · function

```
void STaggedAssetBrowser::PopulatePrimaryFiltersSlot()
```

AST · строки 527–581

```
529 Если (FilterHierarchyRoot.IsValid() == false)
531   Вызывает PrimaryFiltersSlot->SetMinSize(0.f)
532   Вызывает PrimaryFiltersSlot->SetResizable(false)
533   Вызывает PrimaryFiltersSlot->SetSizeValue(0.f)
534   Завершает вызов без значения
537 Вызывает InitializeFilters()
539 Вызывает RefreshPrimaryFilterRootItems(false)
541 Вызывает SAssignNew(PrimaryFilterSelector, STreeView<TObjectPtr<UHierarchyElement>>) .TreeItemsSource(&PrimaryFilterRootItems) .OnSelectionChanged(this, &STaggedAssetBrowser::OnPrimaryFilterSelected) .OnGenerateRow(this, &STaggedAssetBrowser::GenerateWidgetRowForPrimaryFilter) .OnGetChildren(this, &STaggedAssetBrowser::OnGetChildFiltersForFilter) .SelectionMode(ESelectionMode::Single)
549 Объявляет — TArray<UTaggedAssetBrowserFilter_All*> FoundAllFilters;
550 Вызывает FilterHierarchyRoot->GetChildrenOfType(FoundAllFilters)
552 Если (FoundAllFilters.Num() > 0)
554   Вызывает PrimaryFilterSelector->SetSelection(FoundAllFilters[0])
555   Вызывает PrimaryFilterSelector->SetItemExpansion(FoundAllFilters[0], true)
558 Объявляет — TSharedRef<SSearchBox> SearchBox = SNew(SSearchBox) .OnTextChanged(this, &STaggedAssetBrowser::OnFilterSearchTextChanged) .OnTextCommitted(this, &STaggedAssetBrowser::OnFilterSearchTextCommitted) .OnSearch(SSearchBox::FOnSearch::CreateSP(this, &STaggedAssetBrowser::OnSearchButtonClicked)) .SearchResultData(this, &STaggedAssetBrowser::GetSearchResultData) .DelayChangeNotificationsWhileTyping(true);
565 Записывает в PrimaryFiltersSlotWidget значение SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.f) [ SearchBox ] + SVerticalBox::Slot() .Padding(1.f, 2.f) [ PrimaryFilterSelector.ToSharedRef() ]
578 Вызывает PrimaryFiltersSlotWidget->EnableToolTipForceField(true)
580 Вызывает PrimaryFiltersSlot->AttachWidget(PrimaryFiltersSlotWidget.ToSharedRef())
```

<a id="sym-1144417"></a>

## STaggedAssetBrowser::PopulateAssetBrowserSplitterSlot

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 583 · function

```
void STaggedAssetBrowser::PopulateAssetBrowserSplitterSlot()
```

AST · строки 583–615

```
588 Если (NeedsCustomTabArea())
590   Вызывает AssetBrowserAreaSplitterSlot->AttachWidget(SNew(SSplitter) .Orientation(Orient_Horizontal) .PhysicalSplitterHandleSize(2.f) + SSplitter::Slot().Expose(PrimaryFiltersSlot) .Value(this, &STaggedAssetBrowser::OnGetPrimaryFiltersSlotSizeValue) .MinSize(this, &STaggedAssetBrowser::OnGetPrimaryFiltersSlotMinSize) .OnSlotResized(this, &STaggedAssetBrowser::OnPrimaryFiltersSlotResized) + SSplitter::Slot().Expose(AssetBrowserContentSlot) .Value(0.6f) + SSplitter::Slot().Expose(CustomTabsSlot) .Value(0.25f) .MinSize(100.f))
603 Иначе
605   Вызывает AssetBrowserAreaSplitterSlot->AttachWidget(SNew(SSplitter) .Orientation(Orient_Horizontal) .PhysicalSplitterHandleSize(2.f) + SSplitter::Slot().Expose(PrimaryFiltersSlot) .Value(this, &STaggedAssetBrowser::OnGetPrimaryFiltersSlotSizeValue) .MinSize(this, &STaggedAssetBrowser::OnGetPrimaryFiltersSlotMinSize) .OnSlotResized(this, &STaggedAssetBrowser::OnPrimaryFiltersSlotResized) + SSplitter::Slot().Expose(AssetBrowserContentSlot) .Value(0.85f))
```

<a id="sym-1144418"></a>

## STaggedAssetBrowser::PopulateAssetBrowserContentSlot

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 617 · function

```
void STaggedAssetBrowser::PopulateAssetBrowserContentSlot()
```

AST · строки 617–655

```
619 Объявляет — FAssetPickerConfig Config;
620 Записывает в Config.Filter значение CreateCurrentBackendFilter()
621 Записывает в Config.bCanShowClasses значение false
622 Записывает в Config.bCanShowFolders значение false
623 Записывает в Config.bAddFilterUI значение true
624 Записывает в Config.DefaultFilterMenuExpansion значение InterfaceOverrideProfiles.DefaultFilterMenuExpansion.IsSet() ? InterfaceOverrideProfiles.DefaultFilterMenuExpansion.GetValue() : EAssetTypeCategories::Basic
625 Записывает в Config.ExtraFrontendFilters значение OnGetExtraFrontendFilters()
626 Записывает в Config.OnExtendAddFilterMenu значение OnExtendAddFilterMenuDelegate
627 Записывает в Config.bUseSectionsForCustomFilterCategories значение true
628 Записывает в Config.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateSP(this, &STaggedAssetBrowser::ShouldFilterAsset)
629 Записывает в Config.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &STaggedAssetBrowser::OnAssetSelected)
630 Записывает в Config.OnAssetsActivated значение FOnAssetsActivated::CreateSP(this, &STaggedAssetBrowser::OnAssetsActivated)
631 Записывает в Config.OnGetCustomAssetToolTip значение FOnGetCustomAssetToolTip::CreateSP(this, &STaggedAssetBrowser::OnGetCustomAssetTooltip)
632 Записывает в Config.OnIsAssetValidForCustomToolTip значение OnIsAssetValidForCustomToolTipDelegate
633 Записывает в Config.bForceShowEngineContent значение true
634 Записывает в Config.bForceShowPluginContent значение true
635 Записывает в Config.SelectionMode значение AssetSelectionMode
636 Записывает в Config.bAllowDragging значение false
637 Записывает в Config.AssetViewOptionsProfile значение InterfaceOverrideProfiles.AssetViewOptionsProfileName.IsSet() ? InterfaceOverrideProfiles.AssetViewOptionsProfileName.GetValue() : TaggedBrowserProfileName
638 Записывает в Config.OnGetAssetContextMenu значение FOnGetAssetContextMenu::CreateSP(this, &STaggedAssetBrowser::OnGetAssetContextMenu)
639 Записывает в Config.PropertyHandle значение PropertyHandle
640 Записывает в Config.AdditionalReferencingAssets значение AdditionalReferencingAssets
642 Если (TaggedBrowserProfileName.IsSet())
644   Записывает в Config.SaveSettingsName значение TaggedBrowserProfileName.GetValue().ToString()
647 Записывает в Config.FilterBarSaveSettingsNameOverride значение InterfaceOverrideProfiles.FilterBarSaveName.IsSet() ? InterfaceOverrideProfiles.FilterBarSaveName.GetValue().ToString() : TOptional<FString>()
649 Вызывает OnOverrideAssetPickerConfigDelegate.ExecuteIfBound(Config)
651 Вызывает SAssignNew(AssetBrowserContent, STaggedAssetBrowserContent) .InitialConfig(Config)
654 Вызывает AssetBrowserContentSlot->AttachWidget(AssetBrowserContent.ToSharedRef())
```

<a id="sym-1144419"></a>

## STaggedAssetBrowser::PopulateCustomTabsSlot

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 657 · function

```
void STaggedAssetBrowser::PopulateCustomTabsSlot()
```

AST · строки 657–762

```
659 Объявляет — TSharedRef<SWidgetSwitcher> TabSwitcher = SNew(SWidgetSwitcher);
662 Если (DefaultDetailsTabConfiguration.bUseDefaultDetailsTab)
664   Записывает в DefaultDetailsTabMembers значение MakeShared<FDefaultDetailsTabMembers>()
666   Объявляет — FTaggedAssetBrowserCustomTabInfo DefaultTabInfo;
667   Записывает в DefaultTabInfo.Title значение LOCTEXT("DetailsTab", "Details")
668   Записывает в DefaultTabInfo.Icon значение FAppStyle::GetBrush("Icons.Details")
670   Записывает в DefaultTabInfo.OnGetTabContent значение FOnGetContent::CreateLambda([this]() -> TSharedRef<SWidget> { SAssignNew(DefaultDetailsTabMembers->DefaultDetailsSwitcher, SWidgetSwitcher) + SWidgetSwitcher::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(30.f, 60.f) [ SNew(STextBlock) .Text(DefaultDetailsTabConfiguration.EmptySelectionMessage.Get(FText::GetEmpty())) .AutoWrapText(true) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>("NormalText.Subdued")) ] + SWidgetSwitcher::Slot() .Expose(DefaultDetailsTabMembers->AssetBrowserDefaultDetailsSlot); return DefaultDetailsTabMembers->DefaultDetailsSwitcher.ToSharedRef(); })
689   Записывает в DefaultTabInfo.OnAssetSelected значение FOnAssetSelected::CreateLambda([this](const FAssetData& AssetData) -> void { if(AssetData.IsValid()) { TSharedPtr<SWidget> DetailsWidget = nullptr; // We construct the default asset details widget based on the DisplayDatabase. It also allows for the override of just the thumbnail. if(FTaggedAssetBrowserDetailsDisplayDatabase::Data.Contains(AssetData.GetClass())) { DetailsWidget = SNew(SUserAssetTagBrowserSelectedAssetDetails, AssetData) .ShowThumbnailSlotWidget(TAttribute<EVisibility>::CreateSP(DefaultDetailsTabMembers.Get(), &FDefaultDetailsTabMembers::OnGetThumbnailVisibility)) .OnGenerateThumbnailReplacementWidget(DefaultDetailsTabConfiguration.OnGenerateAssetThumbnailOverrideWidgetDelegate); } else { ensureMsgf(false, TEXT("This should never happen. Register display information for your class in FTaggedAssetBrowserDetailsDisplayDatabase.")); DetailsWidget = SNullWidget::NullWidget; } DefaultDetailsTabMembers->AssetBrowserDefaultDetailsSlot->AttachWidget(DetailsWidget.ToSharedRef()); DefaultDetailsTabMembers->DefaultDetailsSwitcher->SetActiveWidgetIndex(1); } else { // We remove the previously constructed details widget for good measure, and then switch to the empty message DefaultDetailsTabMembers->AssetBrowserDefaultDetailsSlot->AttachWidget(SNullWidget::NullWidget); DefaultDetailsTabMembers->DefaultDetailsSwitcher->SetActiveWidgetIndex(0); } })
719   Вызывает CustomTabInfos.Insert(DefaultTabInfo, 0)
722 Перебор — for(const FTaggedAssetBrowserCustomTabInfo& TabInfo : CustomTabInfos)
724   Операция — TabSwitcher->AddSlot() [ TabInfo.OnGetTabContent.Execute() ]
730 Объявляет — TSharedRef<SSegmentedControl<int32>> TabSwitchControls = SNew(SSegmentedControl<int32>) .Visibility(CustomTabInfos.Num() > 1 ? EVisibility::Visible : EVisibility::Collapsed) .Value(0) .OnValueChanged_Lambda([Switcher = TabSwitcher](int32 NewValue) { Switcher->SetActiveWidgetIndex(NewValue); });
738 Цикл — for(auto It = CustomTabInfos.CreateConstIterator(); It; ++It)
740   Вызывает TabSwitchControls->AddSlot(It.GetIndex()) .Text(It->Title) .Icon(It->Icon)
745 Объявляет — TSharedRef<SVerticalBox> Widget = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ TabSwitchControls ] + SVerticalBox::Slot() .FillHeight(1.f) .HAlign(HAlign_Fill) [ TabSwitcher ];
758 Если (!CustomTabInfos.IsEmpty())
760   Вызывает CustomTabsSlot->AttachWidget(Widget)
```

<a id="sym-1144420"></a>

## STaggedAssetBrowser::PopulateCustomTabsSlot::__anonfc4f5ce30702

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 671 · function

```
TSharedRef<SWidget> STaggedAssetBrowser::PopulateCustomTabsSlot::__anonfc4f5ce30702()
```

Лямбда AST · строки 671–687

```
670 Захват лямбды — [this]
672 Операция — SAssignNew(DefaultDetailsTabMembers->DefaultDetailsSwitcher, SWidgetSwitcher) + SWidgetSwitcher::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(30.f, 60.f) [ SNew(STextBlock) .Text(DefaultDetailsTabConfiguration.EmptySelectionMessage.Get(FText::GetEmpty())) .AutoWrapText(true) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>("NormalText.Subdued")) ] + SWidgetSwitcher::Slot() .Expose(DefaultDetailsTabMembers->AssetBrowserDefaultDetailsSlot)
686 Возвращает DefaultDetailsTabMembers->DefaultDetailsSwitcher.ToSharedRef()
```

<a id="sym-1144421"></a>

## STaggedAssetBrowser::PopulateCustomTabsSlot::__anonfc4f5ce30802

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 690 · function

```
void STaggedAssetBrowser::PopulateCustomTabsSlot::__anonfc4f5ce30802(const FAssetData& AssetData)
```

Лямбда AST · строки 690–717

```
689 Захват лямбды — [this]
691 Если (AssetData.IsValid())
693   Объявляет — TSharedPtr<SWidget> DetailsWidget = nullptr;
696   Если (FTaggedAssetBrowserDetailsDisplayDatabase::Data.Contains(AssetData.GetClass()))
698     Записывает в DetailsWidget значение SNew(SUserAssetTagBrowserSelectedAssetDetails, AssetData) .ShowThumbnailSlotWidget(TAttribute<EVisibility>::CreateSP(DefaultDetailsTabMembers.Get(), &FDefaultDetailsTabMembers::OnGetThumbnailVisibility)) .OnGenerateThumbnailReplacementWidget(DefaultDetailsTabConfiguration.OnGenerateAssetThumbnailOverrideWidgetDelegate)
702   Иначе
704     Вызывает ensureMsgf(false, TEXT("This should never happen. Register display information for your class in FTaggedAssetBrowserDetailsDisplayDatabase."))
705     Записывает в DetailsWidget значение SNullWidget::NullWidget
708   Вызывает DefaultDetailsTabMembers->AssetBrowserDefaultDetailsSlot->AttachWidget(DetailsWidget.ToSharedRef())
709   Вызывает DefaultDetailsTabMembers->DefaultDetailsSwitcher->SetActiveWidgetIndex(1)
711 Иначе
714   Вызывает DefaultDetailsTabMembers->AssetBrowserDefaultDetailsSlot->AttachWidget(SNullWidget::NullWidget)
715   Вызывает DefaultDetailsTabMembers->DefaultDetailsSwitcher->SetActiveWidgetIndex(0)
```

<a id="sym-1144422"></a>

## STaggedAssetBrowser::PopulateCustomTabsSlot::__anonfc4f5ce30902

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 734 · function

```
STaggedAssetBrowser::PopulateCustomTabsSlot::__anonfc4f5ce30902(int32 NewValue)
```

Лямбда AST · строки 734–736

```
733 Захват лямбды — [Switcher = TabSwitcher]
735 Вызывает Switcher->SetActiveWidgetIndex(NewValue)
```

<a id="sym-1144423"></a>

## STaggedAssetBrowser::OnPrimaryFiltersSlotResized

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 764 · function

```
void STaggedAssetBrowser::OnPrimaryFiltersSlotResized(float InSize)
```

Выполняет присваивание PrimaryFiltersSlotValues.CurrentSizeValue из InSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 764–767

```
766 Записывает в PrimaryFiltersSlotValues.CurrentSizeValue значение InSize
```

<a id="sym-1144424"></a>

## STaggedAssetBrowser::OnGetPrimaryFiltersSlotMinSize

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 769 · function

```
float STaggedAssetBrowser::OnGetPrimaryFiltersSlotMinSize() const
```

AST · строки 769–777

```
771 Если (PrimaryFilterRootItems.Num() == 0)
773   Возвращает 0.f
776 Возвращает PrimaryFiltersSlotValues.DefaultMinSize
```

<a id="sym-1144425"></a>

## STaggedAssetBrowser::OnGetPrimaryFiltersSlotSizeValue

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 779 · function

```
float STaggedAssetBrowser::OnGetPrimaryFiltersSlotSizeValue() const
```

AST · строки 779–787

```
781 Если (PrimaryFilterRootItems.Num() == 0)
783   Возвращает 0.f
786 Возвращает PrimaryFiltersSlotValues.CurrentSizeValue
```

<a id="sym-1144426"></a>

## STaggedAssetBrowser::InitializeFilters

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 789 · function

```
void STaggedAssetBrowser::InitializeFilters()
```

AST · строки 789–818

```
791 Объявляет — using namespace UE::UserAssetTags;
793 Объявляет — FTaggedAssetBrowserContext FilterContext;
794 Записывает в FilterContext.TaggedAssetBrowser значение SharedThis(this)
795 Записывает в FilterContext.OnGetActiveSectionDelegate значение FTaggedAssetBrowserContext::FOnGetActiveSection::CreateSP(this, &STaggedAssetBrowser::GetActiveSection)
796 Записывает в FilterContext.OnGetSelectedFilters значение FTaggedAssetBrowserContext::FOnGetSelectedFilters::CreateSP(this, &STaggedAssetBrowser::GetSelectedPrimaryFilters)
798 Объявляет — TArray<UTaggedAssetBrowserFilterBase*> AllFilters;
799 Вызывает FilterHierarchyRoot->GetChildrenOfType(AllFilters, true)
801 Перебор — for(UTaggedAssetBrowserFilterBase* Filter : AllFilters)
803   Вызывает Filter->Initialize(FilterContext)
806 Перебор — for(UHierarchySection* Section : FilterHierarchyRoot->GetSectionDataMutable())
808   Объявляет — UTaggedAssetBrowserSection* TaggedAssetBrowserSection = CastChecked<UTaggedAssetBrowserSection>(Section);
809   Перебор — for(UTaggedAssetBrowserFilterBase* Filter : TaggedAssetBrowserSection->Filters)
812     Если (Filter)
814       Вызывает Filter->Initialize(FilterContext)
```

<a id="sym-1144427"></a>

## STaggedAssetBrowser::OnFilterChanged

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 820 · function

```
void STaggedAssetBrowser::OnFilterChanged() const
```

Передаёт управление RefreshBackendFilter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 820–823

```
822 Вызывает RefreshBackendFilter()
```

<a id="sym-1144428"></a>

## STaggedAssetBrowser::ExpandPrimaryFilterSearchResults

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 825 · function

```
void STaggedAssetBrowser::ExpandPrimaryFilterSearchResults()
```

AST · строки 825–836

```
827 Вызывает PrimaryFilterSelector->ClearExpandedItems()
829 Перебор — for(const FFilterPath& SearchResult : SourceSearchResults)
831   Перебор — for(const TWeakObjectPtr<UHierarchyElement>& EntryInPath : SearchResult.Path)
833     Вызывает PrimaryFilterSelector->SetItemExpansion(EntryInPath.Get(), true)
```

<a id="sym-1144429"></a>

## STaggedAssetBrowser::SelectNextPrimaryFilterSearchResult

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 838 · function

```
void STaggedAssetBrowser::SelectNextPrimaryFilterSearchResult()
```

AST · строки 838–865

```
840 Если (SourceSearchResults.IsEmpty())
842   Завершает вызов без значения
845 Если (!FocusedSearchResult.IsSet())
847   Записывает в FocusedSearchResult значение SourceSearchResults[0]
849 Иначе
851   Объявляет — int32 CurrentSearchResultIndex = SourceSearchResults.Find(FocusedSearchResult.GetValue());
852   Если (SourceSearchResults.IsValidIndex(CurrentSearchResultIndex+1))
854     Записывает в FocusedSearchResult значение SourceSearchResults[CurrentSearchResultIndex+1]
856   Иначе
858     Записывает в FocusedSearchResult значение SourceSearchResults[0]
862 Вызывает PrimaryFilterSelector->ClearSelection()
863 Вызывает PrimaryFilterSelector->RequestScrollIntoView(FocusedSearchResult.GetValue().GetEntry().Get())
864 Вызывает PrimaryFilterSelector->SetItemSelection(FocusedSearchResult.GetValue().GetEntry().Get(), true)
```

<a id="sym-1144430"></a>

## STaggedAssetBrowser::SelectPreviousPrimaryFilterSearchResult

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 867 · function

```
void STaggedAssetBrowser::SelectPreviousPrimaryFilterSearchResult()
```

AST · строки 867–894

```
869 Если (SourceSearchResults.IsEmpty())
871   Завершает вызов без значения
874 Если (!FocusedSearchResult.IsSet())
876   Записывает в FocusedSearchResult значение SourceSearchResults[0]
878 Иначе
880   Объявляет — int32 CurrentSearchResultIndex = SourceSearchResults.Find(FocusedSearchResult.GetValue());
881   Если (SourceSearchResults.IsValidIndex(CurrentSearchResultIndex-1))
883     Записывает в FocusedSearchResult значение SourceSearchResults[CurrentSearchResultIndex-1]
885   Иначе
887     Записывает в FocusedSearchResult значение SourceSearchResults[SourceSearchResults.Num()-1]
891 Вызывает PrimaryFilterSelector->ClearSelection()
892 Вызывает PrimaryFilterSelector->RequestScrollIntoView(FocusedSearchResult.GetValue().GetEntry().Get())
893 Вызывает PrimaryFilterSelector->SetItemSelection(FocusedSearchResult.GetValue().GetEntry().Get(), true)
```

<a id="sym-1144431"></a>

## STaggedAssetBrowser::OnSectionSelected

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 896 · function

```
void STaggedAssetBrowser::OnSectionSelected(const UTaggedAssetBrowserSection * InTaggedAssetBrowserSection)
```

AST · строки 896–907

```
899 Если (PrimaryFilterSelector.IsValid())
901   Вызывает PrimaryFilterSelector->ClearSelection()
904 Вызывает RefreshPrimaryFilterRootItems(true)
905 Вызывает RefreshBackendFilter()
906 Вызывает OnActiveSectionChangedDelegate.ExecuteIfBound(InTaggedAssetBrowserSection)
```

<a id="sym-1144432"></a>

## STaggedAssetBrowser::GetActiveSection

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 909 · function

```
const UTaggedAssetBrowserSection * STaggedAssetBrowser::GetActiveSection() const
```

AST · строки 909–917

```
911 Если (SectionsSlotWidget.IsValid())
913   Возвращает SectionsSlotWidget->GetActiveSection()
916 Возвращает nullptr
```

<a id="sym-1144433"></a>

## STaggedAssetBrowser::GetSelectedPrimaryFilters

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 919 · function

```
TArray<const UTaggedAssetBrowserFilterBase * > STaggedAssetBrowser::GetSelectedPrimaryFilters() const
```

AST · строки 919–937

```
921 Объявляет — TArray<const UTaggedAssetBrowserFilterBase*> Result;
923 Если (PrimaryFilterSelector.IsValid())
925   Объявляет — TArray<UHierarchyElement*> SelectedItems = PrimaryFilterSelector->GetSelectedItems();
926   Вызывает Algo::TransformIf(SelectedItems, Result, [](const UHierarchyElement* Element) -> bool { return Element->IsA<UTaggedAssetBrowserFilterBase>(); }, [](const UHierarchyElement* Element) -> const UTaggedAssetBrowserFilterBase* { return CastChecked<UTaggedAssetBrowserFilterBase>(Element); })
936 Возвращает Result
```

<a id="sym-1144434"></a>

## STaggedAssetBrowser::GetSelectedPrimaryFilters::__anonfc4f5ce30a02

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 927 · function

```
bool STaggedAssetBrowser::GetSelectedPrimaryFilters::__anonfc4f5ce30a02(const UHierarchyElement* Element)
```

Лямбда AST · строки 927–929

```
926 Захват лямбды — []
928 Возвращает Element->IsA<UTaggedAssetBrowserFilterBase>()
```

<a id="sym-1144435"></a>

## STaggedAssetBrowser::GetSelectedPrimaryFilters::__anonfc4f5ce30b02

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 931 · function

```
const UTaggedAssetBrowserFilterBase * STaggedAssetBrowser::GetSelectedPrimaryFilters::__anonfc4f5ce30b02(const UHierarchyElement* Element)
```

Лямбда AST · строки 931–933

```
930 Захват лямбды — []
932 Возвращает CastChecked<UTaggedAssetBrowserFilterBase>(Element)
```

<a id="sym-1144436"></a>

## STaggedAssetBrowser::GetAllPrimaryFilters

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 939 · function

```
TArray<const UTaggedAssetBrowserFilterBase * > STaggedAssetBrowser::GetAllPrimaryFilters() const
```

AST · строки 939–952

```
941 Объявляет — TArray<UTaggedAssetBrowserFilterBase*> AllFilters;
942 Вызывает FilterHierarchyRoot->GetChildrenOfType(AllFilters, true)
945 Объявляет — TArray<const UTaggedAssetBrowserFilterBase*> Result;
946 Вызывает Result.Reserve(AllFilters.Num())
947 Перебор — for (UTaggedAssetBrowserFilterBase* Filter : AllFilters)
949   Вызывает Result.Add(Filter)
951 Возвращает Result
```

<a id="sym-1144437"></a>

## STaggedAssetBrowser::GenerateSearchItems

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 954 · function

```
void STaggedAssetBrowser::GenerateSearchItems(TWeakObjectPtr<UHierarchyElement> Root,TArray<TWeakObjectPtr<UHierarchyElement>> ParentChain,TArray<FFilterPath> & OutSearchItems) const
```

AST · строки 954–964

```
956 Объявляет — TConstArrayView<TObjectPtr<UHierarchyElement>> FilteredChildren = Root->GetChildren();
958 Вызывает ParentChain.Add(Root)
959 Вызывает OutSearchItems.Add(FFilterPath{ParentChain})
960 Перебор — for(TWeakObjectPtr<UHierarchyElement> Child : FilteredChildren)
962   Вызывает GenerateSearchItems(Child, ParentChain, OutSearchItems)
```

<a id="sym-1144438"></a>

## STaggedAssetBrowser::OnFilterSearchTextChanged

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 966 · function

```
void STaggedAssetBrowser::OnFilterSearchTextChanged(const FText & Text)
```

AST · строки 966–999

```
968 Вызывает SourceSearchResults.Empty()
969 Вызывает FocusedSearchResult.Reset()
970 Вызывает PrimaryFilterSelector->ClearSelection()
972 Если (!Text.IsEmpty())
974   Объявляет — FText NoWhitespaceText = FText::FromString(Text.ToString().Replace(TEXT(" "), TEXT("")));
976   Объявляет — TArray<UTaggedAssetBrowserFilterBase*> Filters;
977   Вызывает FilterHierarchyRoot->GetChildrenOfType(Filters)
978   Перебор — for(const TWeakObjectPtr<UTaggedAssetBrowserFilterBase> Filter : Filters)
980     Объявляет — TArray<FFilterPath> SearchItems;
981     Вызывает GenerateSearchItems(Filter, {}, SearchItems)
983     Перебор — for(const FFilterPath& SearchItem : SearchItems)
985       Если (Cast<UTaggedAssetBrowserFilterBase>(SearchItem.GetEntry())->DoesFilterMatchTextQuery(NoWhitespaceText))
987         Вызывает SourceSearchResults.Add(SearchItem)
992   Вызывает ExpandPrimaryFilterSearchResults()
993   Вызывает SelectNextPrimaryFilterSearchResult()
995 Иначе
997   Вызывает PrimaryFilterSelector->ClearExpandedItems()
```

<a id="sym-1144439"></a>

## STaggedAssetBrowser::OnSearchButtonClicked

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1001 · function

```
void STaggedAssetBrowser::OnSearchButtonClicked(SSearchBox::SearchDirection SearchDirection)
```

AST · строки 1001–1011

```
1003 Если (SearchDirection == SSearchBox::Next)
1005   Вызывает SelectNextPrimaryFilterSearchResult()
1007 Иначе
1009   Вызывает SelectPreviousPrimaryFilterSearchResult()
```

<a id="sym-1144440"></a>

## STaggedAssetBrowser::OnFilterSearchTextCommitted

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1013 · function

```
void STaggedAssetBrowser::OnFilterSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 1013–1027

```
1015 Объявляет — bool bIsShiftDown = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
1016 Если (CommitType == ETextCommit::OnEnter)
1018   Если (bIsShiftDown == false)
1020     Вызывает SelectNextPrimaryFilterSearchResult()
1022   Иначе
1024     Вызывает SelectPreviousPrimaryFilterSearchResult()
```

<a id="sym-1144441"></a>

## STaggedAssetBrowser::GetSearchResultData

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1029 · function

```
TOptional<SSearchBox::FSearchResultData> STaggedAssetBrowser::GetSearchResultData() const
```

AST · строки 1029–1050

```
1031 Если (SourceSearchResults.Num() > 0)
1033   Объявляет — SSearchBox::FSearchResultData SearchResultData;
1034   Записывает в SearchResultData.NumSearchResults значение SourceSearchResults.Num()
1036   Если (FocusedSearchResult.IsSet())
1039     Записывает в SearchResultData.CurrentSearchResultIndex значение SourceSearchResults.Find(FocusedSearchResult.GetValue()) + 1
1041   Иначе
1043     Записывает в SearchResultData.CurrentSearchResultIndex значение INDEX_NONE
1046   Возвращает SearchResultData
1049 Возвращает TOptional<SSearchBox::FSearchResultData>()
```

<a id="sym-1144442"></a>

## STaggedAssetBrowser::OnGetChildFiltersForFilter

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1052 · function

```
void STaggedAssetBrowser::OnGetChildFiltersForFilter(TObjectPtr<UHierarchyElement> Filter,TArray<TObjectPtr<UHierarchyElement>> & OutChildren) const
```

AST · строки 1052–1055

```
1054 Вызывает OutChildren.Append(Filter->GetChildren())
```

<a id="sym-1144443"></a>

## STaggedAssetBrowser::OnCompareFiltersForEquality

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1057 · function

```
bool STaggedAssetBrowser::OnCompareFiltersForEquality(const UTaggedAssetBrowserFilterBase & FilterA,const UTaggedAssetBrowserFilterBase & FilterB) const
```

AST · строки 1057–1060

```
1059 Возвращает &FilterA == &FilterB
```

<a id="sym-1144444"></a>

## STaggedAssetBrowser::GenerateWidgetRowForPrimaryFilter

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1062 · function

```
TSharedRef<ITableRow> STaggedAssetBrowser::GenerateWidgetRowForPrimaryFilter(TObjectPtr<UHierarchyElement> PrimaryFilter,const TSharedRef<STableViewBase> & OwningTable) const
```

AST · строки 1062–1106

```
1065 Если (UTaggedAssetBrowserFilterBase* Filter = Cast<UTaggedAssetBrowserFilterBase>(PrimaryFilter))
1067   Объявляет — TSharedPtr<SHorizontalBox> ExtensionBox;
1069   Объявляет — TSharedRef<SWidget> Widget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SImage) .Image_UObject(Filter, &UTaggedAssetBrowserFilterBase::GetIconBrush) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(STextBlock) .Text(Filter->ToText()) ] // The extension box takes up the rest of the space, so that users can determine left/right alignment + SHorizontalBox::Slot() .FillWidth(1.f) [ SAssignNew(ExtensionBox, SHorizontalBox) ];
1091   Вызывает Widget->SetToolTipText(Filter->GetTooltip())
1093   Вызывает Filter->CreateAdditionalWidgets(ExtensionBox)
1095   Возвращает SNew(STableRow<TObjectPtr<UTaggedAssetBrowserFilterBase>>, OwningTable) [ Widget ]
1101 Возвращает SNew(STableRow<TObjectPtr<UTaggedAssetBrowserFilterBase>>, OwningTable) .Visibility(EVisibility::Collapsed) [ SNullWidget::NullWidget ]
```

<a id="sym-1144445"></a>

## STaggedAssetBrowser::GetSelectedAssets

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1108 · function

```
TArray<FAssetData> STaggedAssetBrowser::GetSelectedAssets() const
```

Возвращает результат AssetBrowserContent->GetCurrentSelection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1108–1111

```
1110 Возвращает AssetBrowserContent->GetCurrentSelection()
```

<a id="sym-1144446"></a>

## STaggedAssetBrowser::OnAssetSelected

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1113 · function

```
void STaggedAssetBrowser::OnAssetSelected(const FAssetData & AssetData)
```

AST · строки 1113–1121

```
1115 Перебор — for(FTaggedAssetBrowserCustomTabInfo& TabInfo : CustomTabInfos)
1117   Вызывает TabInfo.OnAssetSelected.ExecuteIfBound(AssetData)
1120 Вызывает OnAssetSelectedDelegate.ExecuteIfBound(AssetData)
```

<a id="sym-1144447"></a>

## STaggedAssetBrowser::OnAssetsActivated

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1123 · function

```
void STaggedAssetBrowser::OnAssetsActivated(const TArray<FAssetData> & AssetData,EAssetTypeActivationMethod::Type ActivationType) const
```

Передаёт управление OnAssetsActivatedDelegate.ExecuteIfBound с аргументами AssetData, ActivationType. Сам вызов записан как отдельная инструкция.

AST · строки 1123–1126

```
1125 Вызывает OnAssetsActivatedDelegate.ExecuteIfBound(AssetData, ActivationType)
```

<a id="sym-1144448"></a>

## STaggedAssetBrowser::OnGetAssetContextMenu

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1128 · function

```
TSharedPtr<SWidget> STaggedAssetBrowser::OnGetAssetContextMenu(const TArray<FAssetData> & AssetData) const
```

AST · строки 1128–1142

```
1130 Если (AssetData.Num() == 1)
1132   Объявляет — UContentBrowserAssetContextMenuContext* ContentBrowserContext = NewObject<UContentBrowserAssetContextMenuContext>();
1133   Записывает в ContentBrowserContext->SelectedAssets значение AssetData
1135   Объявляет — FToolMenuContext Context;
1136   Вызывает Context.AddObject(ContentBrowserContext)
1137   Вызывает Context.AddObject(ThisContext.Get())
1138   Возвращает UToolMenus::Get()->GenerateWidget(GetAssetContextMenuName(), Context)
1141 Возвращает nullptr
```

<a id="sym-1144449"></a>

## STaggedAssetBrowser::OnGetCustomAssetTooltip

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1144 · function

```
TSharedRef<SToolTip> STaggedAssetBrowser::OnGetCustomAssetTooltip(FAssetData & AssetData)
```

AST · строки 1144–1166

```
1146 Объявляет — TSharedPtr<SWidget> TooltipContentWidget = nullptr;
1148 Если (OnGenerateAssetTooltipWidgetDelegate.IsBound())
1150   Записывает в TooltipContentWidget значение OnGenerateAssetTooltipWidgetDelegate.Execute(AssetData)
1152 Иначе
1152   Если (FTaggedAssetBrowserDetailsDisplayDatabase::Data.Contains(AssetData.GetClass()))
1154     Записывает в TooltipContentWidget значение SNew(SUserAssetTagBrowserSelectedAssetDetails, AssetData).ShowThumbnailSlotWidget(EVisibility::Collapsed)
1156   Иначе
1158     Вызывает ensureMsgf(false, TEXT("This should never happen. Either supply an OnGenerateAssetTooltipWidget binding, bind OnIsAssetValidForCustomTooltip and return false, or register information for your class in FTaggedAssetBrowserDetailsDisplayDatabase."))
1159     Записывает в TooltipContentWidget значение SNullWidget::NullWidget
1162 Возвращает SNew(SToolTip) [ TooltipContentWidget.ToSharedRef() ]
```

<a id="sym-1144450"></a>

## STaggedAssetBrowser::OnPrimaryFilterSelected

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1168 · function

```
void STaggedAssetBrowser::OnPrimaryFilterSelected(TObjectPtr<UHierarchyElement> Filter,ESelectInfo::Type Arg)
```

AST · строки 1168–1179

```
1170 Вызывает OnFilterChanged()
1172 Если (Filter)
1174   Записывает в LastSelectedPrimaryFilterIdentifierFallback значение Cast<UTaggedAssetBrowserFilterBase>(Filter)->GetIdentifier()
1177 Вызывает SaveSettings()
1178 Вызывает OnPrimaryFilterSelectionChangedDelegate.ExecuteIfBound()
```

<a id="sym-1144451"></a>

## STaggedAssetBrowser::OnGetExtraFrontendFilters

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1181 · function

```
TArray<TSharedRef<FFrontendFilter>> STaggedAssetBrowser::OnGetExtraFrontendFilters() const
```

AST · строки 1181–1191

```
1183 Объявляет — TArray<TSharedRef<FFrontendFilter>> Result;
1185 Если (OnGetExtraFrontendFiltersDelegate.IsBound())
1187   Вызывает Result.Append(OnGetExtraFrontendFiltersDelegate.Execute())
1190 Возвращает Result
```

<a id="sym-1144452"></a>

## STaggedAssetBrowser::OnAssetBrowserConfigPropertyChanged

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1193 · function

```
void STaggedAssetBrowser::OnAssetBrowserConfigPropertyChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление OnFilterChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1193–1196

```
1195 Вызывает OnFilterChanged()
```

<a id="sym-1144453"></a>

## STaggedAssetBrowser::SaveSettings

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1198 · function

```
void STaggedAssetBrowser::SaveSettings() const
```

AST · строки 1198–1219

```
1200 Если (TaggedBrowserProfileName.IsSet() && bSuppressSaveAndLoad == false && !IsEngineExitRequested())
1202   Объявляет — FPerTaggedAssetBrowserSavedState& Config = UTaggedAssetBrowserConfig::Get()->PerTaggedAssetBrowserSettings.Add(TaggedBrowserProfileName.GetValue());
1204   Если (FilterHierarchyRoot.IsValid())
1206     Перебор — for(const TObjectPtr<UHierarchyElement>& SelectedPrimaryFilter : PrimaryFilterSelector->GetSelectedItems())
1208       Вызывает Config.PrimaryFilterSelection.Add(Cast<UTaggedAssetBrowserFilterBase>(SelectedPrimaryFilter)->GetIdentifier())
1211     Если (Config.PrimaryFilterSelection.Num() == 0 && LastSelectedPrimaryFilterIdentifierFallback != NAME_None)
1213       Вызывает Config.PrimaryFilterSelection.Add(LastSelectedPrimaryFilterIdentifierFallback)
1217   Вызывает UTaggedAssetBrowserConfig::Get()->SaveEditorConfig()
```

<a id="sym-1144454"></a>

## STaggedAssetBrowser::LoadSettings

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1221 · function

```
void STaggedAssetBrowser::LoadSettings()
```

AST · строки 1221–1266

```
1223 Если (TaggedBrowserProfileName.IsSet() && bSuppressSaveAndLoad == false)
1225   Вызывает UTaggedAssetBrowserConfig::Get()->LoadEditorConfig()
1227   Если (UTaggedAssetBrowserConfig::Get()->PerTaggedAssetBrowserSettings.Contains(FName(TaggedBrowserProfileName.GetValue())))
1229     Объявляет — FPerTaggedAssetBrowserSavedState Config = UTaggedAssetBrowserConfig::Get()->PerTaggedAssetBrowserSettings[FName(TaggedBrowserProfileName.GetValue())];
1231     Если (FilterHierarchyRoot.IsValid())
1233       Объявляет — TArray<UTaggedAssetBrowserFilterBase*> AllFilters;
1234       Вызывает FilterHierarchyRoot->GetChildrenOfType(AllFilters, true)
1236       Объявляет — UTaggedAssetBrowserFilterBase** FoundFilter = nullptr;
1237       Если (Config.PrimaryFilterSelection.Num() > 0)
1239         Записывает в FoundFilter значение AllFilters.FindByPredicate([&Config](const UTaggedAssetBrowserFilterBase* PrimaryFilterCandidate) { return Config.PrimaryFilterSelection[0] == PrimaryFilterCandidate->GetIdentifier(); })
1245       Если (Config.PrimaryFilterSelection.Num() == 1)
1247         Записывает в LastSelectedPrimaryFilterIdentifierFallback значение Config.PrimaryFilterSelection[0]
1250       Если (FoundFilter)
1252         Объявляет — TArray<const TObjectPtr<UHierarchyElement>> Parents = (*FoundFilter)->GetParentElements();
1254         Цикл — for(int32 ReverseIndex = Parents.Num() - 1; ReverseIndex >= 0; --ReverseIndex)
1256           Вызывает PrimaryFilterSelector->SetItemExpansion(Parents[ReverseIndex], true)
1260         Вызывает PrimaryFilterSelector->SetSelection(*FoundFilter)
1261         Вызывает PrimaryFilterSelector->RequestScrollIntoView(*FoundFilter)
```

<a id="sym-1144455"></a>

## STaggedAssetBrowser::LoadSettings::__anonfc4f5ce30c02

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1240 · function

```
STaggedAssetBrowser::LoadSettings::__anonfc4f5ce30c02(const UTaggedAssetBrowserFilterBase* PrimaryFilterCandidate)
```

Лямбда AST · строки 1240–1242

```
1239 Захват лямбды — [&Config]
1241 Возвращает Config.PrimaryFilterSelection[0] == PrimaryFilterCandidate->GetIdentifier()
```

<a id="sym-1144456"></a>

## STaggedAssetBrowser::GetExtensionAssets

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1268 · function

```
TArray<UTaggedAssetBrowserConfiguration * > STaggedAssetBrowser::GetExtensionAssets() const
```

AST · строки 1268–1307

```
1270 Объявляет — TArray<UTaggedAssetBrowserConfiguration*> Result;
1272 Если (TaggedBrowserProfileName.IsSet() && TaggedBrowserProfileName->IsValid())
1274   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1277   Объявляет — FARFilter Filter;
1278   Вызывает Filter.ClassPaths.Add(UTaggedAssetBrowserConfiguration::StaticClass()->GetClassPathName())
1279   Вызывает Filter.TagsAndValues.Add(FName("bIsExtension"), FString("True"))
1280   Вызывает Filter.TagsAndValues.Add(FName("ProfileName"), TaggedBrowserProfileName.GetValue().ToString())
1281   Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
1283   Объявляет — TArray<FAssetData> ExtensionAssets;
1284   Вызывает AssetRegistryModule.Get().GetAssets(Filter, ExtensionAssets)
1286   Перебор — for(const FAssetData& ExtensionConfigurationAssetData : ExtensionAssets)
1289     Если (IAssetTools::Get().IsAssetVisible(ExtensionConfigurationAssetData, true) == false)
1291       Переходит к следующей итерации — continue;
1294     Объявляет — UTaggedAssetBrowserConfiguration* ExtensionConfigurationAsset = Cast<UTaggedAssetBrowserConfiguration>(ExtensionConfigurationAssetData.GetAsset());
1297     Если (ExtensionConfigurationAsset->bIsExtension == false || ExtensionConfigurationAsset->ProfileName != TaggedBrowserProfileName)
1299       Переходит к следующей итерации — continue;
1302     Вызывает Result.Add(ExtensionConfigurationAsset)
1306 Возвращает Result
```

<a id="sym-1144457"></a>

## STaggedAssetBrowser::GetAssetContextMenuName

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1309 · function

```
FName STaggedAssetBrowser::GetAssetContextMenuName() const
```

AST · строки 1309–1315

```
1311 Объявляет — static FName MenuName("TaggedAssetBrowser.AssetContextMenu.");
1312 Объявляет — FName InstanceMenuName = FName(MenuName.ToString() + (InterfaceOverrideProfiles.AssetViewContextMenuName.IsSet() ? InterfaceOverrideProfiles.AssetViewContextMenuName.GetValue() : TaggedBrowserProfileName.GetValue()).ToString());
1314 Возвращает InstanceMenuName
```

<a id="sym-1144458"></a>

## STaggedAssetBrowser::FDefaultDetailsTabMembers::OnGetThumbnailVisibility

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1317 · function

```
EVisibility STaggedAssetBrowser::FDefaultDetailsTabMembers::OnGetThumbnailVisibility() const
```

Границы Ctags · строки 1317–1320

```
1319 Возвращает EVisibility::Visible
```

<a id="sym-1144459"></a>

## STaggedAssetBrowserWindow::Construct

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1322 · function

```
void STaggedAssetBrowserWindow::Construct(const FArguments & InArgs,const UTaggedAssetBrowserConfiguration & Configuration)
```

AST · строки 1322–1345

```
1324 Вызывает SWindow::Construct(InArgs._WindowArgs)
1326 Вызывает SAssignNew(AssetBrowser, STaggedAssetBrowser, Configuration) .AvailableClasses(InArgs._AssetBrowserArgs._AvailableClasses) .DefaultDetailsTabConfiguration(InArgs._AssetBrowserArgs._DefaultDetailsTabConfiguration) .CustomTabInfos(InArgs._AssetBrowserArgs._CustomTabInfos) .InterfaceOverrideProfiles(InArgs._AssetBrowserArgs._InterfaceOverrideProfiles) .RecentAndFavoritesList(InArgs._AssetBrowserArgs._RecentAndFavoritesList) .OnGetExtraFrontendFilters(InArgs._AssetBrowserArgs._OnGetExtraFrontendFilters) .OnExtendAddFilterMenu(InArgs._AssetBrowserArgs._OnExtendAddFilterMenu) .OnAdditionalShouldFilterAsset(InArgs._AssetBrowserArgs._OnAdditionalShouldFilterAsset) .AssetSelectionMode(InArgs._AssetBrowserArgs._AssetSelectionMode) .OnAssetSelected(InArgs._AssetBrowserArgs._OnAssetSelected) .OnAssetsActivated(InArgs._AssetBrowserArgs._OnAssetsActivated) .OnGenerateAssetTooltipWidget(InArgs._AssetBrowserArgs._OnGenerateAssetTooltipWidget) .OnIsAssetValidForCustomToolTip(InArgs._AssetBrowserArgs._OnIsAssetValidForCustomToolTip) .AdditionalBottomWidget(InArgs._AssetBrowserArgs._AdditionalBottomWidget) .PropertyHandle(InArgs._AssetBrowserArgs._PropertyHandle) .AdditionalReferencingAssets(InArgs._AssetBrowserArgs._AdditionalReferencingAssets)
1344 Вызывает SetContent(AssetBrowser.ToSharedRef())
```

<a id="sym-1144460"></a>

## STaggedAssetBrowserWindow::HasSelectedAssets

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1347 · function

```
bool STaggedAssetBrowserWindow::HasSelectedAssets() const
```

AST · строки 1347–1350

```
1349 Возвращает GetSelectedAssets().Num() > 0
```

<a id="sym-1144461"></a>

## STaggedAssetBrowserWindow::GetSelectedAssets

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1352 · function

```
TArray<FAssetData> STaggedAssetBrowserWindow::GetSelectedAssets() const
```

Возвращает результат AssetBrowser->GetSelectedAssets без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1352–1355

```
1354 Возвращает AssetBrowser->GetSelectedAssets()
```

<a id="sym-1144462"></a>

## STaggedAssetBrowserWindow::OnKeyDown

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowser.cpp, строка 1357 · function

```
FReply STaggedAssetBrowserWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1357–1367

```
1359 Объявляет — FReply Reply = SWindow::OnKeyDown(MyGeometry, InKeyEvent);
1361 Если (InKeyEvent.GetKey() == EKeys::Escape)
1363   Вызывает RequestDestroyWindow()
1366 Возвращает Reply
```

<a id="sym-1144463"></a>

## STaggedAssetBrowserAssetFactoryWindow::Construct

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserAssetFactoryWindow.cpp, строка 11 · function

```
void STaggedAssetBrowserAssetFactoryWindow::Construct(const FArguments & InArgs,const UTaggedAssetBrowserConfiguration & Configuration,UClass & InCreatedClass)
```

AST · строки 11–119

```
13 Записывает в CreatedClass значение &InCreatedClass
15 Если (!CheckValidArguments(InArgs))
17   Объявляет — SWindow::FArguments WindowArguments;
18   Вызывает SWindow::Construct(WindowArguments)
19   Завершает вызов без значения
22 Если (InArgs._bUseAssetDefinition)
24   Записывает в AssetDefinition значение UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(CreatedClass.Get())
27 Вызывает FSlateApplication::Get().OnFocusChanging().AddSP(this, &STaggedAssetBrowserAssetFactoryWindow::CloseIfOtherWindowFocused)
29 Записывает в AsyncFactoryArguments значение InArgs._AsyncFactoryArguments
30 Записывает в AdditionalFactorySettingsClass значение InArgs._AdditionalFactorySettingsClass
31 Записывает в bAllowEmptyAssetCreation значение InArgs._bAllowEmptyAssetCreation
33 Объявляет — FArguments Args = InArgs;
35 Объявляет — TSharedRef<SWidget> CreateAssetControls = SNew(SBox) .Padding(16.f, 16.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 1.f) .HAlign(HAlign_Left) [ SNew(SButton) .OnClicked(this, &STaggedAssetBrowserAssetFactoryWindow::Proceed) .Visibility(bAllowEmptyAssetCreation ? EVisibility::Visible : EVisibility::Hidden) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SImage) .Image(FSlateIconFinder::FindIconForClass(CreatedClass.Get()).GetIcon()) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(STextBlock).Text(FText::FormatOrdered(LOCTEXT("CreateEmptyAssetButtonLabel", "Create Empty {0}"), GetAssetTypeName())) ] ] ] + SHorizontalBox::Slot() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 1.f) [ SNew(SButton) .ContentPadding(FMargin(50.f, 4.f, 50.f, 1.f)) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("PrimaryButton")) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("PrimaryButtonText")) .HAlign(HAlign_Center) .Text(LOCTEXT("CreatePrimaryButtonLabel", "Create")) .OnClicked(this, &STaggedAssetBrowserAssetFactoryWindow::Proceed) .IsEnabled(this, &STaggedAssetBrowserAssetFactoryWindow::HasSelectedAssets) .ToolTipText(this, &STaggedAssetBrowserAssetFactoryWindow::GetCreateButtonTooltip) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 1.f) [ SNew(SButton) .ContentPadding(FMargin(50.f, 4.f, 50.f, 1.f)) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("PrimaryButtonText")) .HAlign(HAlign_Center) .Text(LOCTEXT("CancelButtonLabel", "Cancel")) .OnClicked(this, &STaggedAssetBrowserAssetFactoryWindow::Cancel) ] ];
95 Если (AdditionalFactorySettingsClass.IsValid())
97   Объявляет — FTaggedAssetBrowserCustomTabInfo FactoryTabInfo;
98   Записывает в FactoryTabInfo.Title значение LOCTEXT("FactoryTabTitle", "Settings")
99   Записывает в FactoryTabInfo.Icon значение FAppStyle::GetBrush("Icons.Settings")
100   Записывает в FactoryTabInfo.OnGetTabContent значение FOnGetContent::CreateSP(this, &STaggedAssetBrowserAssetFactoryWindow::CreateFactorySettingsTab)
102   Записывает в Args._AssetBrowserWindowArgs._AssetBrowserArgs._CustomTabInfos значение { FactoryTabInfo }
105 Записывает в Args._AssetBrowserWindowArgs._AssetBrowserArgs._AdditionalBottomWidget значение CreateAssetControls
106 Записывает в Args._AssetBrowserWindowArgs._AssetBrowserArgs._OnAssetsActivated значение FOnAssetsActivated::CreateSP(this, &STaggedAssetBrowserAssetFactoryWindow::OnAssetsActivated)
109 Если (Args._AssetBrowserWindowArgs._AssetBrowserArgs._AdditionalReferencingAssets.Num() == 0)
111   Объявляет — FString PackagePath = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::NEW_ASSET);
112   Объявляет — FString AssetName = "TmpAsset";
113   Объявляет — FName PackageName = FName(PackagePath + "/" + AssetName);
114   Объявляет — FAssetData PseudoReferencingAsset(PackageName, FName(PackagePath), FName(AssetName), UObject::StaticClass()->GetClassPathName());
115   Записывает в Args._AssetBrowserWindowArgs._AssetBrowserArgs._AdditionalReferencingAssets значение { PseudoReferencingAsset }
118 Вызывает STaggedAssetBrowserWindow::Construct(Args._AssetBrowserWindowArgs, Configuration)
```

<a id="sym-1144464"></a>

## STaggedAssetBrowserAssetFactoryWindow::~STaggedAssetBrowserAssetFactoryWindow

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserAssetFactoryWindow.cpp, строка 121 · function

```
STaggedAssetBrowserAssetFactoryWindow::~STaggedAssetBrowserAssetFactoryWindow()
```

AST · строки 121–124

```
123 Вызывает FSlateApplication::Get().OnFocusChanging().RemoveAll(this)
```

<a id="sym-1144465"></a>

## STaggedAssetBrowserAssetFactoryWindow::CheckValidArguments

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserAssetFactoryWindow.cpp, строка 126 · function

```
bool STaggedAssetBrowserAssetFactoryWindow::CheckValidArguments(const FArguments & InArgs) const
```

AST · строки 126–142

```
128 Если (!ensureMsgf(!InArgs._AssetBrowserWindowArgs._AssetBrowserArgs._OnAssetsActivated.IsBound(), TEXT("OnAssetsActivated should not be bound.")))
130   Возвращает false
133 Если (InArgs._bUseAssetDefinition)
135   Если (!ensureMsgf(UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(CreatedClass.Get()) != nullptr, TEXT("AssetDefinition should be valid if bUseAssetDefinition is true.")))
137     Возвращает false
141 Возвращает true
```

<a id="sym-1144466"></a>

## STaggedAssetBrowserAssetFactoryWindow::OnAssetsActivated

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserAssetFactoryWindow.cpp, строка 144 · function

```
void STaggedAssetBrowserAssetFactoryWindow::OnAssetsActivated(const TArray<FAssetData> & AssetData,EAssetTypeActivationMethod::Type ActivationMethod)
```

AST · строки 144–159

```
149 Записывает в bProceedWithAction значение true
152 Если (AsyncFactoryArguments.IsSet())
154   Вызывает AsyncFactoryArguments->OnAssetsActivated.ExecuteIfBound(AssetData, ActivationMethod)
155   Вызывает AsyncFactoryArguments->OnFactoryConfigurePropertiesComplete.ExecuteIfBound(AsyncFactoryArguments->Factory.Get())
158 Вызывает RequestDestroyWindow()
```

<a id="sym-1144467"></a>

## STaggedAssetBrowserAssetFactoryWindow::Proceed

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserAssetFactoryWindow.cpp, строка 161 · function

```
FReply STaggedAssetBrowserAssetFactoryWindow::Proceed()
```

AST · строки 161–165

```
163 Вызывает OnAssetsActivated(GetSelectedAssets(), EAssetTypeActivationMethod::Opened)
164 Возвращает FReply::Handled()
```

<a id="sym-1144468"></a>

## STaggedAssetBrowserAssetFactoryWindow::Cancel

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserAssetFactoryWindow.cpp, строка 167 · function

```
FReply STaggedAssetBrowserAssetFactoryWindow::Cancel()
```

AST · строки 167–178

```
169 Записывает в bProceedWithAction значение false
171 Если (AsyncFactoryArguments.IsSet())
173   Вызывает AsyncFactoryArguments->OnFactoryConfigurePropertiesCancelled.ExecuteIfBound(AsyncFactoryArguments->Factory.Get())
176 Вызывает RequestDestroyWindow()
177 Возвращает FReply::Handled()
```

<a id="sym-1144469"></a>

## STaggedAssetBrowserAssetFactoryWindow::GetAssetTypeName

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserAssetFactoryWindow.cpp, строка 180 · function

```
FText STaggedAssetBrowserAssetFactoryWindow::GetAssetTypeName() const
```

AST · строки 180–183

```
182 Возвращает AssetDefinition.IsValid() ? AssetDefinition->GetAssetDisplayName() : CreatedClass->GetDisplayNameText()
```

<a id="sym-1144470"></a>

## STaggedAssetBrowserAssetFactoryWindow::GetCreateButtonTooltip

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserAssetFactoryWindow.cpp, строка 185 · function

```
FText STaggedAssetBrowserAssetFactoryWindow::GetCreateButtonTooltip() const
```

AST · строки 185–190

```
187 Возвращает HasSelectedAssets() ? FText::FormatOrdered(LOCTEXT("CreateAssetButtonTooltip_Enabled", "Create a new {0} with selected asset {1}"), GetAssetTypeName(), FText::FromName(GetSelectedAssets()[0].AssetName)) : FText::FormatOrdered(LOCTEXT("CreateAssetButtonTooltip_Disabled", "Please select an asset as a base for your new effect.{0}"), bAllowEmptyAssetCreation ? LOCTEXT("CreateAssetButtonTooltip_Disabled_AllowsEmptyCreation", " Alternatively, create an empty asset.") : FText::GetEmpty())
```

<a id="sym-1144471"></a>

## STaggedAssetBrowserAssetFactoryWindow::CreateFactorySettingsTab

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserAssetFactoryWindow.cpp, строка 192 · function

```
TSharedRef<SWidget> STaggedAssetBrowserAssetFactoryWindow::CreateFactorySettingsTab()
```

AST · строки 192–210

```
194 Если (AdditionalFactorySettingsClass.IsValid())
196   Записывает в FactorySettingsObject значение NewObject<UObject>(GetTransientPackage(), AdditionalFactorySettingsClass.Get(), NAME_None, RF_Transient)
197   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
199   Объявляет — FDetailsViewArgs Args;
200   Записывает в Args.bShowObjectLabel значение false
201   Записывает в Args.NameAreaSettings значение FDetailsViewArgs::HideNameArea
203   Записывает в FactorySettingsWidget значение PropertyEditorModule.CreateDetailView(Args)
204   Вызывает FactorySettingsWidget->SetObject(FactorySettingsObject)
206   Возвращает FactorySettingsWidget.ToSharedRef()
209 Возвращает SNullWidget::NullWidget
```

<a id="sym-1144472"></a>

## STaggedAssetBrowserAssetFactoryWindow::GetReferencerName

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserAssetFactoryWindow.cpp, строка 212 · function

```
FString STaggedAssetBrowserAssetFactoryWindow::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "STaggedAssetBrowserCreateAsset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает TEXT("STaggedAssetBrowserCreateAsset")
```

<a id="sym-1144473"></a>

## STaggedAssetBrowserAssetFactoryWindow::AddReferencedObjects

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserAssetFactoryWindow.cpp, строка 217 · function

```
void STaggedAssetBrowserAssetFactoryWindow::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 217–225

```
219 Вызывает FSlateInvalidationRoot::AddReferencedObjects(Collector)
221 Если (FactorySettingsObject)
223   Вызывает Collector.AddReferencedObject(FactorySettingsObject)
```

<a id="sym-1144474"></a>

## STaggedAssetBrowserAssetFactoryWindow::CloseIfOtherWindowFocused

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserAssetFactoryWindow.cpp, строка 227 · function

```
void STaggedAssetBrowserAssetFactoryWindow::CloseIfOtherWindowFocused(const FFocusEvent & FocusEvent,const FWeakWidgetPath & OldWidgetPath,const TSharedPtr<SWidget> & OldFocusedWidget,const FWidgetPath & NewWidgetPath,const TSharedPtr<SWidget> & NewFocusedWidget)
```

AST · строки 227–234

```
230 Если (!NewWidgetPath.ContainsWidget(this))
232   Вызывает Cancel()
```

<a id="sym-1144475"></a>

## STaggedAssetBrowserContent::Construct

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserContent.cpp, строка 15 · function

```
void STaggedAssetBrowserContent::Construct(const FArguments & InArgs)
```

AST · строки 15–40

```
17 Объявляет — FAssetPickerConfig Config = InArgs._InitialConfig;
18 Вызывает Config.GetCurrentSelectionDelegates.Add(&GetCurrentSelectionDelegate)
19 Вызывает Config.RefreshAssetViewDelegates.Add(&RefreshAssetViewDelegate)
20 Вызывает Config.SyncToAssetsDelegates.Add(&SyncToAssetsDelegate)
21 Вызывает Config.SetFilterDelegates.Add(&SetNewFilterDelegate)
22 Записывает в Config.bCanShowRealTimeThumbnails значение true
24 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
25 Объявляет — TSharedRef<SWidget> AssetPickerWidget = ContentBrowserModule.Get().CreateAssetPicker(Config);
27 Если (AssetPickerWidget->GetType() == FName(TEXT("SAssetPicker")))
29   Записывает в AssetPickerPtr значение StaticCastSharedRef<SAssetPicker>(AssetPickerWidget)
31 Иначе
33   Записывает в AssetPickerPtr значение nullptr
36 Операция — ChildSlot [ AssetPickerWidget ]
```

<a id="sym-1144476"></a>

## STaggedAssetBrowserContent::GetAssetPicker

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserContent.cpp, строка 42 · function

```
TSharedPtr<SAssetPicker> STaggedAssetBrowserContent::GetAssetPicker() const
```

AST · строки 42–45

```
44 Возвращает AssetPickerPtr
```

<a id="sym-1144477"></a>

## STaggedAssetBrowserContent::SetARFilter

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserContent.cpp, строка 47 · function

```
void STaggedAssetBrowserContent::SetARFilter(FARFilter InFilter)
```

Передаёт управление SetNewFilterDelegate.Execute с аргументами InFilter. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает SetNewFilterDelegate.Execute(InFilter)
```

<a id="sym-1144478"></a>

## STaggedAssetBrowserContent::GetCurrentSelection

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserContent.cpp, строка 52 · function

```
TArray<FAssetData> STaggedAssetBrowserContent::GetCurrentSelection() const
```

Возвращает результат GetCurrentSelectionDelegate.Execute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает GetCurrentSelectionDelegate.Execute()
```

<a id="sym-1144479"></a>

## STaggedAssetBrowserSection::Construct

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserSections.cpp, строка 10 · function

```
void STaggedAssetBrowserSection::Construct(const FArguments & InArgs,const UTaggedAssetBrowserSection & InSection)
```

AST · строки 10–87

```
12 Записывает в Section значение &InSection
14 Записывает в OnCheckStateChangedDelegate значение InArgs._OnCheckStateChanged
15 Записывает в IsCheckedAttribute значение InArgs._IsChecked
16 Записывает в OnGetMenuContentDelegate значение InArgs._OnGetMenuContent
18 Объявляет — const FToolBarStyle& ToolBarStyle = FAppStyle::GetWidgetStyle<FToolBarStyle>("VerticalToolBar");
20 Объявляет — const FMargin IconPadding = GetLabelVisibility() == EVisibility::Visible ? ToolBarStyle.IconPaddingWithVisibleLabel : ToolBarStyle.IconPadding;
23 Объявляет — TAttribute<FMargin> IconPaddingAttribute = TAttribute<FMargin>::Create( TAttribute<FMargin>::FGetter::CreateLambda( [this, InitialPadding = IconPadding]() -> FMargin { FMargin IconPaddingValue = InitialPadding; // Icon Padding may use a bottom value appropriate for label separation, rather than for the button bounds, // so if the label is empty, we instead use the top padding which will be more appropriate for the button bounds. if (GetLabelText().IsEmpty()) { IconPaddingValue.Bottom = InitialPadding.Top; } return IconPaddingValue; }));
39 Операция — ChildSlot [ SNew(SCheckBox) // Use the tool bar style for this check box .Style(&ToolBarStyle.ToggleButton) .CheckBoxContentUsesAutoWidth(true) .IsFocusable(false) .ToolTipText(Section->GetTooltip()) .OnCheckStateChanged(this, &STaggedAssetBrowserSection::OnCheckStateChanged) .IsChecked(this, &STaggedAssetBrowserSection::GetCheckState) .OnGetMenuContent(this, &STaggedAssetBrowserSection::OnGetMenuContent) .IsEnabled(this, &STaggedAssetBrowserSection::IsEnabled) [ SNew(SBox) .WidthOverride(36.f) .MinDesiredHeight(46.f) [ SNew(SVerticalBox) // Icon image + SVerticalBox::Slot() .AutoHeight() .Padding(IconPaddingAttribute) .HAlign(HAlign_Center) // Center the icon horizontally, so that large labels don't stretch out the artwork [ SNew(SLayeredImage) .ColorAndOpacity(this, &STaggedAssetBrowserSection::GetIconForegroundColor) .Visibility(EVisibility::HitTestInvisible) .Image(this, &STaggedAssetBrowserSection::GetIconBrush) ] // Label text + SVerticalBox::Slot() .AutoHeight() .Padding(ToolBarStyle.LabelPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility(this, &STaggedAssetBrowserSection::GetLabelVisibility) .Text(this, &STaggedAssetBrowserSection::GetLabelText) .TextStyle(&ToolBarStyle.LabelStyle) .Justification(ETextJustify::Center) .AutoWrapText(true) .WrappingPolicy(ETextWrappingPolicy::DefaultWrapping) .Margin(FMargin(0.f, 4.f)) ] ] ] ]
```

<a id="sym-1144480"></a>

## STaggedAssetBrowserSection::Construct::__anone9e5eb4b0102

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserSections.cpp, строка 26 · function

```
FMargin STaggedAssetBrowserSection::Construct::__anone9e5eb4b0102()
```

Лямбда AST · строки 26–37

```
25 Захват лямбды — [this, InitialPadding = IconPadding]
27 Объявляет — FMargin IconPaddingValue = InitialPadding;
31 Если (GetLabelText().IsEmpty())
33   Записывает в IconPaddingValue.Bottom значение InitialPadding.Top
36 Возвращает IconPaddingValue
```

<a id="sym-1144481"></a>

## STaggedAssetBrowserSection::OnCheckStateChanged

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserSections.cpp, строка 89 · function

```
void STaggedAssetBrowserSection::OnCheckStateChanged(ECheckBoxState CheckBoxState)
```

Передаёт управление OnCheckStateChangedDelegate.Execute с аргументами CheckBoxState. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает OnCheckStateChangedDelegate.Execute(CheckBoxState)
```

<a id="sym-1144482"></a>

## STaggedAssetBrowserSection::GetCheckState

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserSections.cpp, строка 94 · function

```
ECheckBoxState STaggedAssetBrowserSection::GetCheckState() const
```

Возвращает результат IsCheckedAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает IsCheckedAttribute.Get()
```

<a id="sym-1144483"></a>

## STaggedAssetBrowserSection::OnGetMenuContent

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserSections.cpp, строка 99 · function

```
TSharedRef<SWidget> STaggedAssetBrowserSection::OnGetMenuContent()
```

AST · строки 99–107

```
101 Если (OnGetMenuContentDelegate.IsBound())
103   Возвращает OnGetMenuContentDelegate.Execute()
106 Возвращает SNullWidget::NullWidget
```

<a id="sym-1144484"></a>

## STaggedAssetBrowserSection::GetIconForegroundColor

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserSections.cpp, строка 109 · function

```
FSlateColor STaggedAssetBrowserSection::GetIconForegroundColor() const
```

AST · строки 109–119

```
112 Объявляет — const FSlateBrush* Brush = GetIconBrush();
113 Если (Brush && Brush->TintColor != FLinearColor::White)
115   Возвращает FLinearColor::White
118 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1144485"></a>

## STaggedAssetBrowserSection::GetIconBrush

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserSections.cpp, строка 121 · function

```
const FSlateBrush * STaggedAssetBrowserSection::GetIconBrush() const
```

Возвращает результат Section->IconData.GetImageBrush без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает Section->IconData.GetImageBrush()
```

<a id="sym-1144486"></a>

## STaggedAssetBrowserSection::GetLabelVisibility

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserSections.cpp, строка 126 · function

```
EVisibility STaggedAssetBrowserSection::GetLabelVisibility() const
```

AST · строки 126–129

```
128 Возвращает Section->GetSectionName().IsNone() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-1144487"></a>

## STaggedAssetBrowserSection::GetLabelText

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserSections.cpp, строка 131 · function

```
FText STaggedAssetBrowserSection::GetLabelText() const
```

Возвращает результат Section->GetSectionNameAsText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает Section->GetSectionNameAsText()
```

<a id="sym-1144488"></a>

## STaggedAssetBrowserSections::Construct

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserSections.cpp, строка 136 · function

```
void STaggedAssetBrowserSections::Construct(const FArguments & InArgs,const UTaggedAssetBrowserFilterRoot & InFilterRoot)
```

AST · строки 136–155

```
138 Записывает в FilterRoot значение &InFilterRoot
139 Записывает в ActiveSection значение InArgs._InitiallyActiveSection
140 Записывает в OnSectionSelectedDelegate значение InArgs._OnSectionSelected
142 Записывает в ScrollBox значение SNew(SScrollBox)
144 Операция — ChildSlot [ ScrollBox.ToSharedRef() ]
149 Вызывает RebuildWidget()
151 Если (ActiveSection.IsValid())
153   Вызывает OnSectionSelected(ECheckBoxState::Checked, ActiveSection.Get())
```

<a id="sym-1144489"></a>

## STaggedAssetBrowserSections::RebuildWidget

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserSections.cpp, строка 157 · function

```
void STaggedAssetBrowserSections::RebuildWidget()
```

AST · строки 157–172

```
159 Вызывает ScrollBox->ClearChildren()
161 Перебор — for(const UHierarchySection* Section : FilterRoot->GetSectionData())
163   Объявляет — const UTaggedAssetBrowserSection* TaggedAssetBrowserSection = CastChecked<UTaggedAssetBrowserSection>(Section);
165   Операция — ScrollBox->AddSlot() [ SNew(STaggedAssetBrowserSection, *TaggedAssetBrowserSection) .OnCheckStateChanged(this, &STaggedAssetBrowserSections::OnSectionSelected, TaggedAssetBrowserSection) .IsChecked(this, &STaggedAssetBrowserSections::IsSectionActive, TaggedAssetBrowserSection) ]
```

<a id="sym-1144490"></a>

## STaggedAssetBrowserSections::OnSectionSelected

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserSections.cpp, строка 174 · function

```
void STaggedAssetBrowserSections::OnSectionSelected(ECheckBoxState CheckBoxState,const UTaggedAssetBrowserSection * InSection)
```

AST · строки 174–179

```
177 Записывает в ActiveSection значение InSection
178 Вызывает OnSectionSelectedDelegate.ExecuteIfBound(ActiveSection.Get())
```

<a id="sym-1144491"></a>

## STaggedAssetBrowserSections::IsSectionActive

Source/Editor/UserAssetTagsEditor/Private/Widgets/STaggedAssetBrowserSections.cpp, строка 181 · function

```
ECheckBoxState STaggedAssetBrowserSections::IsSectionActive(const UTaggedAssetBrowserSection * InSection) const
```

AST · строки 181–184

```
183 Возвращает ActiveSection == InSection ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1144492"></a>

## FTaggedAssetBrowserDetailsDisplayDatabase::RegisterClass

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagBrowserSelectedAssetDetails.cpp, строка 27 · function

```
void FTaggedAssetBrowserDetailsDisplayDatabase::RegisterClass(UClass * Class,FAssetDetailsDisplayInfo ClassInfo)
```

Передаёт управление Data.Add с аргументами Class, ClassInfo. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Data.Add(Class, ClassInfo)
```

<a id="sym-1144493"></a>

## SUserAssetTag::Construct

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagBrowserSelectedAssetDetails.cpp, строка 32 · function

```
void SUserAssetTag::Construct(const FArguments & InArgs,const FName & InUserAssetTag)
```

AST · строки 32–88

```
34 Записывает в UserAssetTag значение InUserAssetTag
35 Записывает в OnAssetTagActivated значение InArgs._OnAssetTagActivated
36 Записывает в OnAssetTagActivatedTooltip значение InArgs._OnAssetTagActivatedTooltip
38 Объявляет — TOptional<FText> Description;
39 Объявляет — TOptional<FLinearColor> Color;
41 Если (OnAssetTagActivated.IsBound() && OnAssetTagActivatedTooltip.IsSet())
43   Объявляет — FText TooltipText = FText::FormatOrdered(FText::AsCultureInvariant("{0}{1}"), Description.Get(FText::GetEmpty()), OnAssetTagActivatedTooltip.GetValue());
46   Вызывает SetToolTipText(TooltipText)
48 Иначе
50   Вызывает SetToolTipText(Description.Get(FText::GetEmpty()))
53 Объявляет — TSharedPtr<SWidget> ContentWidget = nullptr;
55 Объявляет — TSharedRef<STextBlock> DisplayNameWidget = SNew(STextBlock) .Text(FText::FromName(UserAssetTag)) .TextStyle(&FTaggedAssetBrowserEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("TaggedAssetBrowser.AssetTag.Text"));
59 Если (OnAssetTagActivated.IsBound())
61   Записывает в ContentWidget значение SNew(SButton) .ButtonStyle(&FAppStyle::GetWidgetStyle<FButtonStyle>("HoverHintOnly")) .OnClicked(this, &SUserAssetTag::OnClicked) [ DisplayNameWidget ]
68 Иначе
70   Записывает в ContentWidget значение DisplayNameWidget
73 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FTaggedAssetBrowserEditorStyle::Get().GetBrush("TaggedAssetBrowser.AssetTag.OuterBorder")) .BorderBackgroundColor(Color.Get(FLinearColor::Gray)) .Padding(1.f) [ SNew(SBorder) .BorderImage(FTaggedAssetBrowserEditorStyle::Get().GetBrush("TaggedAssetBrowser.AssetTag.InnerBorder")) .Padding(8.f, 2.f) [ ContentWidget.ToSharedRef() ] ] ]
```

<a id="sym-1144494"></a>

## SUserAssetTag::OnClicked

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagBrowserSelectedAssetDetails.cpp, строка 90 · function

```
FReply SUserAssetTag::OnClicked() const
```

AST · строки 90–94

```
92 Вызывает OnAssetTagActivated.ExecuteIfBound(UserAssetTag)
93 Возвращает FReply::Handled()
```

<a id="sym-1144495"></a>

## SUserAssetTagRow::Construct

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagBrowserSelectedAssetDetails.cpp, строка 96 · function

```
void SUserAssetTagRow::Construct(const FArguments & InArgs,const FAssetData & Asset)
```

AST · строки 96–119

```
98 Объявляет — using namespace UE::UserAssetTags;
100 Объявляет — TSharedRef<SWrapBox> AssetTagRow = SNew(SWrapBox).UseAllottedSize(true);
102 Перебор — for(const FName& UserAssetTag : UE::UserAssetTags::GetUserAssetTagsForAssetData(Asset))
104   Операция — AssetTagRow->AddSlot() .Padding(2.f) [ SNew(SUserAssetTag, UserAssetTag) .OnAssetTagActivated(InArgs._OnAssetTagActivated) .OnAssetTagActivatedTooltip(InArgs._OnAssetTagActivatedTooltip) ]
113 Вызывает SetVisibility(AssetTagRow->GetChildren()->Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed)
115 Операция — ChildSlot [ AssetTagRow ]
```

<a id="sym-1144496"></a>

## SUserAssetTagBrowserSelectedAssetDetails::Construct

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagBrowserSelectedAssetDetails.cpp, строка 121 · function

```
void SUserAssetTagBrowserSelectedAssetDetails::Construct(const FArguments & InArgs,const FAssetData & Asset)
```

AST · строки 121–197

```
123 Записывает в AssetData значение Asset
125 Записывает в ShowThumbnailSlot значение InArgs._ShowThumbnailSlotWidget
126 Записывает в OnGenerateThumbnailReplacementWidgetDelegate значение InArgs._OnGenerateThumbnailReplacementWidget
127 Записывает в OnAssetTagActivated значение InArgs._OnAssetTagActivated
128 Записывает в OnAssetTagActivatedTooltip значение InArgs._OnAssetTagActivatedTooltip
130 Операция — ChildSlot [ SNew(SBox) .MinDesiredWidth(200.f) .MaxDesiredWidth(450.f) .Padding(11.5f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(0.f, 0.f, 0.f, 22.f) [ SNew(SBox) .WidthOverride(256.f) .HeightOverride(192.f) .Visibility(ShowThumbnailSlot) [ OnGenerateThumbnailReplacementWidgetDelegate.IsBound() ? OnGenerateThumbnailReplacementWidgetDelegate.Execute(Asset) : CreateAssetThumbnailWidget() ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f) [ CreateTitleWidget() ] + SVerticalBox::Slot() .AutoHeight() .MaxHeight(150.f) .Padding(0.f, 6.f) [ SNew(SScrollBox) + SScrollBox::Slot() [ SNew(SBox) .MaxDesiredWidth(InArgs._MaxDesiredDescriptionWidth) [ CreateDescriptionWidget() ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 6.f) [ SNew(SBox) .MaxDesiredWidth(InArgs._MaxDesiredPropertiesWidth) [ CreateOptionalPropertiesList() ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 6.f) [ CreatePathWidget() ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 6.f) [ CreateAssetTagRow() ] ] ]
```

<a id="sym-1144497"></a>

## SUserAssetTagBrowserSelectedAssetDetails::CopyAssetPathToClipboard

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagBrowserSelectedAssetDetails.cpp, строка 199 · function

```
FReply SUserAssetTagBrowserSelectedAssetDetails::CopyAssetPathToClipboard() const
```

AST · строки 199–203

```
201 Вызывает FPlatformApplicationMisc::ClipboardCopy(*AssetData.PackagePath.ToString())
202 Возвращает FReply::Handled()
```

<a id="sym-1144498"></a>

## SUserAssetTagBrowserSelectedAssetDetails::CreateAssetThumbnailWidget

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagBrowserSelectedAssetDetails.cpp, строка 205 · function

```
TSharedRef<SWidget> SUserAssetTagBrowserSelectedAssetDetails::CreateAssetThumbnailWidget()
```

AST · строки 205–216

```
207 Записывает в CurrentAssetThumbnail значение MakeShared<FAssetThumbnail>(AssetData, 256.f, 256.f, UThumbnailManager::Get().GetSharedThumbnailPool())
208 Объявляет — FAssetThumbnailConfig Config;
209 Записывает в Config.bAllowRealTimeOnHovered значение false
211 Возвращает SNew(SScaleBox) .Stretch(EStretch::ScaleToFill) [ CurrentAssetThumbnail->MakeThumbnailWidget(Config) ]
```

<a id="sym-1144499"></a>

## SUserAssetTagBrowserSelectedAssetDetails::CreateTitleWidget

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagBrowserSelectedAssetDetails.cpp, строка 218 · function

```
TSharedRef<SWidget> SUserAssetTagBrowserSelectedAssetDetails::CreateTitleWidget()
```

AST · строки 218–237

```
220 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(2.f) [ SNew(STextBlock) .Text(FText::FromName(AssetData.AssetName)) .TextStyle(&FTaggedAssetBrowserEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("TaggedAssetBrowser.AssetTitle")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(2.f) [ CreateTypeWidget() ]
```

<a id="sym-1144500"></a>

## SUserAssetTagBrowserSelectedAssetDetails::CreateTypeWidget

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagBrowserSelectedAssetDetails.cpp, строка 239 · function

```
TSharedRef<SWidget> SUserAssetTagBrowserSelectedAssetDetails::CreateTypeWidget()
```

AST · строки 239–256

```
241 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SImage) .Image(FSlateIconFinder::FindIconForClass(AssetData.GetClass()).GetIcon()) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(AssetData.GetClass()->GetDisplayNameText()) .TextStyle(&FTaggedAssetBrowserEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("TaggedAssetBrowser.AssetType")) ]
```

<a id="sym-1144501"></a>

## SUserAssetTagBrowserSelectedAssetDetails::CreatePathWidget

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagBrowserSelectedAssetDetails.cpp, строка 258 · function

```
TSharedRef<SWidget> SUserAssetTagBrowserSelectedAssetDetails::CreatePathWidget()
```

AST · строки 258–281

```
260 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("Path", "Path")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) ] + SHorizontalBox::Slot() .Padding(5.f, 0.f) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::FromName(AssetData.PackagePath)) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) .AutoWrapText(true) ]
```

<a id="sym-1144502"></a>

## SUserAssetTagBrowserSelectedAssetDetails::CreateDescriptionWidget

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagBrowserSelectedAssetDetails.cpp, строка 283 · function

```
TSharedRef<SWidget> SUserAssetTagBrowserSelectedAssetDetails::CreateDescriptionWidget()
```

AST · строки 283–295

```
285 Если (FTaggedAssetBrowserDetailsDisplayDatabase::Data.Contains(AssetData.GetClass()) && FTaggedAssetBrowserDetailsDisplayDatabase::Data[AssetData.GetClass()].GetDescriptionDelegate.IsBound())
287   Объявляет — FText Description = FTaggedAssetBrowserDetailsDisplayDatabase::Data[AssetData.GetClass()].GetDescriptionDelegate.Execute(AssetData);
288   Возвращает SNew(STextBlock) .AutoWrapText(true) .Text(Description) .Visibility(Description.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible)
294 Возвращает SNew(SBox).Visibility(EVisibility::Collapsed)
```

<a id="sym-1144503"></a>

## SUserAssetTagBrowserSelectedAssetDetails::CreateOptionalPropertiesList

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagBrowserSelectedAssetDetails.cpp, строка 297 · function

```
TSharedRef<SWidget> SUserAssetTagBrowserSelectedAssetDetails::CreateOptionalPropertiesList()
```

AST · строки 297–362

```
299 Если (FTaggedAssetBrowserDetailsDisplayDatabase::Data.Contains(AssetData.GetClass()))
301   Объявляет — TSharedRef<SVerticalBox> Result = SNew(SVerticalBox);
303   Перебор — for(const FDisplayedPropertyData& DisplayedProperty : FTaggedAssetBrowserDetailsDisplayDatabase::Data[AssetData.GetClass()].DisplayedProperties)
305     Если (DisplayedProperty.ShouldDisplayPropertyDelegate.IsBound())
307       Если (DisplayedProperty.ShouldDisplayPropertyDelegate.Execute(AssetData) == false)
309         Переходит к следующей итерации — continue;
313     Объявляет — TSharedRef<SHorizontalBox> DisplayedPropertyBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ DisplayedProperty.NameWidgetDelegate.Execute(AssetData) ] + SHorizontalBox::Slot() [ SNew(SBox) .MinDesiredWidth(20.f) [ SNew(SSpacer) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .FillContentWidth(2.f) [ DisplayedProperty.ValueWidgetDelegate.Execute(AssetData) ];
335     Операция — Result->AddSlot() .AutoHeight() .Padding(10.f, 3.f) [ DisplayedPropertyBox ]
342     Операция — Result->AddSlot() .AutoHeight() .Padding(10.f, 3.f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) .SeparatorImage(FTaggedAssetBrowserEditorStyle::Get().GetBrush("TaggedAssetBrowser.PropertySeparator")) .Thickness(1.f) ]
353   Если (Result->NumSlots() == 0)
355     Возвращает SNew(SBox).Visibility(EVisibility::Collapsed)
358   Возвращает Result
361 Возвращает SNew(SBox).Visibility(EVisibility::Collapsed)
```

<a id="sym-1144504"></a>

## SUserAssetTagBrowserSelectedAssetDetails::CreateAssetTagRow

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagBrowserSelectedAssetDetails.cpp, строка 364 · function

```
TSharedRef<SWidget> SUserAssetTagBrowserSelectedAssetDetails::CreateAssetTagRow()
```

AST · строки 364–369

```
366 Возвращает SNew(SUserAssetTagRow, AssetData) .OnAssetTagActivated(OnAssetTagActivated) .OnAssetTagActivatedTooltip(OnAssetTagActivatedTooltip)
```

<a id="sym-1144505"></a>

## SUserAssetTagsEditor::Construct

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 24 · function

```
void SUserAssetTagsEditor::Construct(const FArguments & InArgs)
```

AST · строки 24–128

```
26 Вызывает ThisContext.Reset(NewObject<UUserAssetTagEditorContext>())
28 Записывает в ThisContext->UserAssetTagsEditor значение SharedThis(this)
29 Записывает в SelectedAssetList значение CreateSelectedAssetList()
30 Записывает в TagSuggestionList значение CreateSuggestedTagList()
31 Записывает в OwnedTagsList значение CreateOwnedTagsList()
32 Записывает в ToolbarWidget значение CreateToolbar()
34 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
36 Вызывает ContentBrowserModule.GetOnAssetSelectionChanged().AddSP(this, &SUserAssetTagsEditor::HandleAssetSelectionChanged)
38 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(15.f, 10.f, 15.f, 4.f) .HAlign(HAlign_Right) [ ToolbarWidget.ToSharedRef() ] + SVerticalBox::Slot() [ SNew(SSplitter) .PhysicalSplitterHandleSize(2.f) .Orientation(Orient_Horizontal) + SSplitter::Slot() .Value(.35f) [ SNew(SSplitter) .PhysicalSplitterHandleSize(2.f) .Orientation(Orient_Vertical) + SSplitter::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(FStyleColors::Recessed) [ SelectedAssetList.ToSharedRef() ] ] + SSplitter::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(FStyleColors::Recessed) [ OwnedTagsList.ToSharedRef() ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .Padding(5.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SAssignNew(AddTagTextBox, SEditableTextBox) .HintText(LOCTEXT("AddNewTagHintText", "Add new tag")) .OnTextCommitted(this, &SUserAssetTagsEditor::OnCommitNewTag) .ClearKeyboardFocusOnCommit(false) .SelectAllTextOnCommit(true) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f) [ SNew(SPositiveActionButton) .Text(LOCTEXT("AddNewTagButtonLabel", "Add")) .OnClicked(this, &SUserAssetTagsEditor::OnAddTagButtonClicked) .IsEnabled(this, &SUserAssetTagsEditor::IsAddTagButtonEnabled) ] ] ] ] ] + SSplitter::Slot() .Value(.65f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(FStyleColors::Recessed) [ TagSuggestionList.ToSharedRef() ] ] ] ]
121 Вызывает RefreshDataAndMenus()
123 Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda([this](double CurrentTime, float DeltaTime) { FSlateApplication::Get().SetKeyboardFocus(AddTagTextBox, EFocusCause::SetDirectly); return EActiveTimerReturnType::Stop; }))
```

<a id="sym-1144506"></a>

## SUserAssetTagsEditor::Construct::__anonf9ae78680102

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 124 · function

```
SUserAssetTagsEditor::Construct::__anonf9ae78680102(double CurrentTime, float DeltaTime)
```

Лямбда AST · строки 124–127

```
123 Захват лямбды — [this]
125 Вызывает FSlateApplication::Get().SetKeyboardFocus(AddTagTextBox, EFocusCause::SetDirectly)
126 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1144507"></a>

## SUserAssetTagsEditor::~SUserAssetTagsEditor

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 130 · function

```
SUserAssetTagsEditor::~SUserAssetTagsEditor()
```

AST · строки 130–136

```
132 Если (FContentBrowserModule* ContentBrowserModule = FModuleManager::GetModulePtr<FContentBrowserModule>("ContentBrowser"))
134   Вызывает ContentBrowserModule->GetOnAssetSelectionChanged().RemoveAll(this)
```

<a id="sym-1144508"></a>

## SUserAssetTagsEditor::CreateSelectedAssetList

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 138 · function

```
TSharedPtr<SWidget> SUserAssetTagsEditor::CreateSelectedAssetList()
```

AST · строки 138–174

```
140 Объявляет — using namespace UE::UserAssetTags::Menus;
142 Объявляет — static FName MenuName = "UserAssetTags.Editor.SelectedAssets";
143 Если (UToolMenus::Get()->IsMenuRegistered(MenuName) == false)
145   Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->RegisterMenu(MenuName);
146   Вызывает ToolMenu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* DynamicMenu) { UUserAssetTagEditorContext* ContextObject = DynamicMenu->Context.FindContext<UUserAssetTagEditorContext>(); if(!ensure(ContextObject)) { return; } FToolMenuSection& OwnedTagsSection = DynamicMenu->FindOrAddSection(FName(TEXT("SelectedAssets")), LOCTEXT("SelectedAssetsLabel", "Selected Assets")); FMultipleAssetsTagInfo TagInfo = GatherInfoAboutTags(ContextObject->UserAssetTagsEditor.Pin()->GetSelectedAssets()); for(const FAssetData& SelectedAsset : ContextObject->UserAssetTagsEditor.Pin()->GetSelectedAssets()) { FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry(SelectedAsset.AssetName, FToolUIActionChoice(), ContextObject->UserAssetTagsEditor.Pin()->GenerateRowContent_SelectedAsset(SelectedAsset, ContextObject)); Entry.UserInterfaceActionType = EUserInterfaceActionType::None; OwnedTagsSection.AddEntry(Entry); } // If we have no actual content, we still add an empty entry to make sure the section shows up if(OwnedTagsSection.Blocks.Num() == 0) { OwnedTagsSection.AddEntry(FToolMenuEntry::InitWidget("EmptyEntry", SNullWidget::NullWidget, FText::GetEmpty(), false, false)); } }))
173 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, FToolMenuContext(ThisContext.Get()))
```

<a id="sym-1144509"></a>

## SUserAssetTagsEditor::CreateSelectedAssetList::__anonf9ae78680202

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 147 · function

```
SUserAssetTagsEditor::CreateSelectedAssetList::__anonf9ae78680202(UToolMenu* DynamicMenu)
```

Лямбда AST · строки 147–170

```
146 Захват лямбды — []
148 Объявляет — UUserAssetTagEditorContext* ContextObject = DynamicMenu->Context.FindContext<UUserAssetTagEditorContext>();
149 Если (!ensure(ContextObject))
151   Завершает вызов без значения
154 Объявляет — FToolMenuSection& OwnedTagsSection = DynamicMenu->FindOrAddSection(FName(TEXT("SelectedAssets")), LOCTEXT("SelectedAssetsLabel", "Selected Assets"));
156 Объявляет — FMultipleAssetsTagInfo TagInfo = GatherInfoAboutTags(ContextObject->UserAssetTagsEditor.Pin()->GetSelectedAssets());
158 Перебор — for(const FAssetData& SelectedAsset : ContextObject->UserAssetTagsEditor.Pin()->GetSelectedAssets())
160   Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry(SelectedAsset.AssetName, FToolUIActionChoice(), ContextObject->UserAssetTagsEditor.Pin()->GenerateRowContent_SelectedAsset(SelectedAsset, ContextObject));
161   Записывает в Entry.UserInterfaceActionType значение EUserInterfaceActionType::None
162   Вызывает OwnedTagsSection.AddEntry(Entry)
166 Если (OwnedTagsSection.Blocks.Num() == 0)
168   Вызывает OwnedTagsSection.AddEntry(FToolMenuEntry::InitWidget("EmptyEntry", SNullWidget::NullWidget, FText::GetEmpty(), false, false))
```

<a id="sym-1144510"></a>

## SUserAssetTagsEditor::CreateSuggestedTagList

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 176 · function

```
TSharedPtr<SWidget> SUserAssetTagsEditor::CreateSuggestedTagList()
```

AST · строки 176–273

```
178 Объявляет — using namespace UE::UserAssetTags::Menus;
180 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
182 Объявляет — static FName MenuName = "UserAssetTags.Editor.SuggestedTags";
183 Если (UToolMenus::Get()->IsMenuRegistered(MenuName) == false)
185   Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->RegisterMenu(MenuName);
186   Вызывает ToolMenu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* DynamicMenu) { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UUserAssetTagEditorContext* ContextObject = DynamicMenu->Context.FindContext<UUserAssetTagEditorContext>(); if(!ensure(ContextObject)) { return; } TMap<FName, FUserAssetTagInfo> AllSuggestedUserAssetTags; TMap<const UUserAssetTagProvider*, TSet<FName>> ProviderTagMap; for(const UUserAssetTagProvider* UserAssetTagProvider : ContextObject->UserAssetTagsEditor.Pin()->GetEnabledProviderCDOs(ContextObject)) { TSet<FName> TagsFromProvider = UserAssetTagProvider->GetSuggestedUserAssetTags(ContextObject); ProviderTagMap.Add(UserAssetTagProvider, TagsFromProvider); for(const FName& UserAssetTag : TagsFromProvider) { FUserAssetTagInfo& TagInfo = AllSuggestedUserAssetTags.FindOrAdd(UserAssetTag); TagInfo.Sources.Add(UserAssetTagProvider); } } for(const auto& ProviderTagsPair : ProviderTagMap) { EUserAssetTagProviderMenuType MenuType = GetViewOptions_ProviderClassMenuType(ProviderTagsPair.Key->GetClass()); FName ProviderClassName = ProviderTagsPair.Key->GetClass()->GetFName(); FText ProviderDisplayNameText = ProviderTagsPair.Key->GetDisplayNameText(ContextObject); FText ProviderClassTooltip = ProviderTagsPair.Key->GetToolTipText(ContextObject); if(MenuType == EUserAssetTagProviderMenuType::SubMenu) { if(ProviderTagsPair.Value.Num() > 0) { TArray<FName> SuggestedUserAssetTagsCopy = ProviderTagsPair.Value.Array(); if(UUserAssetTagsEditorConfig::Get()->ShouldSortByAlphabet()) { SuggestedUserAssetTagsCopy.Sort(FNameLexicalLess()); } FNewToolMenuDelegate NewSubMenuDelegate = FNewToolMenuDelegate::CreateLambda([ContextObject, UserAssetTags = SuggestedUserAssetTagsCopy](UToolMenu* SubMenu) { for(const FName& UserAssetTag : UserAssetTags) { FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry(UserAssetTag, CreateToggleTagCheckboxAction_SuggestedTag(UserAssetTag), ContextObject->UserAssetTagsEditor.Pin()->GenerateRowContent_SuggestedTag(UserAssetTag, ContextObject)); Entry.UserInterfaceActionType = EUserInterfaceActionType::ToggleButton; SubMenu->AddMenuEntry(NAME_None, Entry); } }); FToolMenuEntry ProviderSubMenuEntry = FToolMenuEntry::InitSubMenu(ProviderClassName, ProviderDisplayNameText, FText::GetEmpty(), NewSubMenuDelegate); DynamicMenu->AddMenuEntry(NAME_None, ProviderSubMenuEntry); } } else if(MenuType == EUserAssetTagProviderMenuType::Section) { if(ProviderTagsPair.Value.Num() > 0) { FToolMenuSection& Section = DynamicMenu->FindOrAddSection(ProviderClassName, ProviderDisplayNameText); TArray<FName> SuggestedUserAssetTagsCopy = ProviderTagsPair.Value.Array(); if(UUserAssetTagsEditorConfig::Get()->ShouldSortByAlphabet()) { SuggestedUserAssetTagsCopy.Sort(FNameLexicalLess()); } for(const FName& UserAssetTag : SuggestedUserAssetTagsCopy) { FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry(UserAssetTag, CreateToggleTagCheckboxAction_SuggestedTag(UserAssetTag), ContextObject->UserAssetTagsEditor.Pin()->GenerateRowContent_SuggestedTag(UserAssetTag, ContextObject)); Entry.UserInterfaceActionType = EUserInterfaceActionType::ToggleButton; Section.AddEntry(Entry); } } } } // If there is no section, that means we have no valid provider; we add an empty "Suggested Tags" section to let the user know what is supposed to show up if(DynamicMenu->Sections.Num() == 0) { FToolMenuSection& Section = DynamicMenu->AddSection(NAME_None, LOCTEXT("SuggestedTagsEmptyLabel", "Suggested Tags")); Section.AddEntry(FToolMenuEntry::InitWidget("EmptyEntry", SNullWidget::NullWidget, FText::GetEmpty(), false, false)); } }))
272 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, FToolMenuContext(ThisContext.Get()))
```

<a id="sym-1144511"></a>

## SUserAssetTagsEditor::CreateSuggestedTagList::__anonf9ae78680302

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 187 · function

```
SUserAssetTagsEditor::CreateSuggestedTagList::__anonf9ae78680302(UToolMenu* DynamicMenu)
```

Лямбда AST · строки 187–269

```
186 Захват лямбды — []
188 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
190 Объявляет — UUserAssetTagEditorContext* ContextObject = DynamicMenu->Context.FindContext<UUserAssetTagEditorContext>();
191 Если (!ensure(ContextObject))
193   Завершает вызов без значения
196 Объявляет — TMap<FName, FUserAssetTagInfo> AllSuggestedUserAssetTags;
197 Объявляет — TMap<const UUserAssetTagProvider*, TSet<FName>> ProviderTagMap;
198 Перебор — for(const UUserAssetTagProvider* UserAssetTagProvider : ContextObject->UserAssetTagsEditor.Pin()->GetEnabledProviderCDOs(ContextObject))
200   Объявляет — TSet<FName> TagsFromProvider = UserAssetTagProvider->GetSuggestedUserAssetTags(ContextObject);
201   Вызывает ProviderTagMap.Add(UserAssetTagProvider, TagsFromProvider)
203   Перебор — for(const FName& UserAssetTag : TagsFromProvider)
205     Объявляет — FUserAssetTagInfo& TagInfo = AllSuggestedUserAssetTags.FindOrAdd(UserAssetTag);
206     Вызывает TagInfo.Sources.Add(UserAssetTagProvider)
210 Перебор — for(const auto& ProviderTagsPair : ProviderTagMap)
212   Объявляет — EUserAssetTagProviderMenuType MenuType = GetViewOptions_ProviderClassMenuType(ProviderTagsPair.Key->GetClass());
214   Объявляет — FName ProviderClassName = ProviderTagsPair.Key->GetClass()->GetFName();
215   Объявляет — FText ProviderDisplayNameText = ProviderTagsPair.Key->GetDisplayNameText(ContextObject);
216   Объявляет — FText ProviderClassTooltip = ProviderTagsPair.Key->GetToolTipText(ContextObject);
218   Если (MenuType == EUserAssetTagProviderMenuType::SubMenu)
220     Если (ProviderTagsPair.Value.Num() > 0)
222       Объявляет — TArray<FName> SuggestedUserAssetTagsCopy = ProviderTagsPair.Value.Array();
223       Если (UUserAssetTagsEditorConfig::Get()->ShouldSortByAlphabet())
225         Вызывает SuggestedUserAssetTagsCopy.Sort(FNameLexicalLess())
228       Объявляет — FNewToolMenuDelegate NewSubMenuDelegate = FNewToolMenuDelegate::CreateLambda([ContextObject, UserAssetTags = SuggestedUserAssetTagsCopy](UToolMenu* SubMenu) { for(const FName& UserAssetTag : UserAssetTags) { FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry(UserAssetTag, CreateToggleTagCheckboxAction_SuggestedTag(UserAssetTag), ContextObject->UserAssetTagsEditor.Pin()->GenerateRowContent_SuggestedTag(UserAssetTag, ContextObject)); Entry.UserInterfaceActionType = EUserInterfaceActionType::ToggleButton; SubMenu->AddMenuEntry(NAME_None, Entry); } });
237       Объявляет — FToolMenuEntry ProviderSubMenuEntry = FToolMenuEntry::InitSubMenu(ProviderClassName, ProviderDisplayNameText, FText::GetEmpty(), NewSubMenuDelegate);
238       Вызывает DynamicMenu->AddMenuEntry(NAME_None, ProviderSubMenuEntry)
241   Иначе
241     Если (MenuType == EUserAssetTagProviderMenuType::Section)
243       Если (ProviderTagsPair.Value.Num() > 0)
245         Объявляет — FToolMenuSection& Section = DynamicMenu->FindOrAddSection(ProviderClassName, ProviderDisplayNameText);
247         Объявляет — TArray<FName> SuggestedUserAssetTagsCopy = ProviderTagsPair.Value.Array();
248         Если (UUserAssetTagsEditorConfig::Get()->ShouldSortByAlphabet())
250           Вызывает SuggestedUserAssetTagsCopy.Sort(FNameLexicalLess())
253         Перебор — for(const FName& UserAssetTag : SuggestedUserAssetTagsCopy)
255           Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry(UserAssetTag, CreateToggleTagCheckboxAction_SuggestedTag(UserAssetTag), ContextObject->UserAssetTagsEditor.Pin()->GenerateRowContent_SuggestedTag(UserAssetTag, ContextObject));
256           Записывает в Entry.UserInterfaceActionType значение EUserInterfaceActionType::ToggleButton
257           Вызывает Section.AddEntry(Entry)
264 Если (DynamicMenu->Sections.Num() == 0)
266   Объявляет — FToolMenuSection& Section = DynamicMenu->AddSection(NAME_None, LOCTEXT("SuggestedTagsEmptyLabel", "Suggested Tags"));
267   Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("EmptyEntry", SNullWidget::NullWidget, FText::GetEmpty(), false, false))
```

<a id="sym-1144512"></a>

## SUserAssetTagsEditor::CreateSuggestedTagList::__anonf9ae78680302::__anonf9ae78680402

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 229 · function

```
SUserAssetTagsEditor::CreateSuggestedTagList::__anonf9ae78680302::__anonf9ae78680402(UToolMenu* SubMenu)
```

Лямбда AST · строки 229–236

```
228 Захват лямбды — [ContextObject, UserAssetTags = SuggestedUserAssetTagsCopy]
230 Перебор — for(const FName& UserAssetTag : UserAssetTags)
232   Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry(UserAssetTag, CreateToggleTagCheckboxAction_SuggestedTag(UserAssetTag), ContextObject->UserAssetTagsEditor.Pin()->GenerateRowContent_SuggestedTag(UserAssetTag, ContextObject));
233   Записывает в Entry.UserInterfaceActionType значение EUserInterfaceActionType::ToggleButton
234   Вызывает SubMenu->AddMenuEntry(NAME_None, Entry)
```

<a id="sym-1144513"></a>

## SUserAssetTagsEditor::CreateOwnedTagsList

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 275 · function

```
TSharedPtr<SWidget> SUserAssetTagsEditor::CreateOwnedTagsList()
```

AST · строки 275–324

```
277 Объявляет — using namespace UE::UserAssetTags::Menus;
279 Объявляет — static FName MenuName = "UserAssetTags.Editor.OwnedTags";
280 Если (UToolMenus::Get()->IsMenuRegistered(MenuName) == false)
282   Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->RegisterMenu(MenuName);
283   Вызывает ToolMenu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* DynamicMenu) { UUserAssetTagEditorContext* ContextObject = DynamicMenu->Context.FindContext<UUserAssetTagEditorContext>(); if(!ensure(ContextObject)) { return; } FToolMenuSection& OwnedTagsSection = DynamicMenu->FindOrAddSection(FName(TEXT("OwnedTags")), LOCTEXT("OwnedTagsLabel", "Owned Tags")); FMultipleAssetsTagInfo TagInfo = GatherInfoAboutTags(ContextObject->UserAssetTagsEditor.Pin()->GetSelectedAssets()); for(const auto& TagPairInfo : TagInfo.TagInfos) { FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry(TagPairInfo.Key, CreateToggleTagCheckboxAction_OwnedTag(TagPairInfo.Key), ContextObject->UserAssetTagsEditor.Pin()->GenerateRowContent_OwnedTag(TagPairInfo.Key, ContextObject)); ECheckBoxState CheckBoxState = DetermineTagUIStatus(TagPairInfo.Key, ContextObject->UserAssetTagsEditor.Pin()->GetSelectedAssets()); // We only want the checkbox to show up when there the tag status is undetermined (aka some selected assets have the tag, some don't).
				// The main interface to delete tags is the delete button, but to offer consistent UI with the suggested tags we also make use of a checkbox
				// This way you can either 'fix' the tag status by clicking on the checkbox (tagging all assets), or click on the delete button to delete the tags specifically
				if(CheckBoxState == ECheckBoxState::Undetermined)
				{
					Entry.ToolTip = LOCTEXT("UndeterminedTagStatusTooltip", "Not all assets have this tag. Clicking this will apply the tag to all assets.");
					Entry.UserInterfaceActionType = EUserInterfaceActionType::ToggleButton;
				}
				// If we don't display the checkbox, remove the indent and make the row click itself do nothing else { Entry.UserInterfaceActionType = EUserInterfaceActionType::None; Entry.WidgetData.bNoIndent = true; } OwnedTagsSection.AddEntry(Entry); } if(OwnedTagsSection.Blocks.Num() == 0) { OwnedTagsSection.AddEntry(FToolMenuEntry::InitWidget("EmptyEntry", SNullWidget::NullWidget, FText::GetEmpty(), false, false)); } }))
323 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, FToolMenuContext(ThisContext.Get()))
```

<a id="sym-1144514"></a>

## SUserAssetTagsEditor::CreateOwnedTagsList::__anonf9ae78680502

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 284 · function

```
SUserAssetTagsEditor::CreateOwnedTagsList::__anonf9ae78680502(UToolMenu* DynamicMenu)
```

Лямбда AST · строки 284–320

```
283 Захват лямбды — []
285 Объявляет — UUserAssetTagEditorContext* ContextObject = DynamicMenu->Context.FindContext<UUserAssetTagEditorContext>();
286 Если (!ensure(ContextObject))
288   Завершает вызов без значения
291 Объявляет — FToolMenuSection& OwnedTagsSection = DynamicMenu->FindOrAddSection(FName(TEXT("OwnedTags")), LOCTEXT("OwnedTagsLabel", "Owned Tags"));
293 Объявляет — FMultipleAssetsTagInfo TagInfo = GatherInfoAboutTags(ContextObject->UserAssetTagsEditor.Pin()->GetSelectedAssets());
295 Перебор — for(const auto& TagPairInfo : TagInfo.TagInfos)
297   Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry(TagPairInfo.Key, CreateToggleTagCheckboxAction_OwnedTag(TagPairInfo.Key), ContextObject->UserAssetTagsEditor.Pin()->GenerateRowContent_OwnedTag(TagPairInfo.Key, ContextObject));
298   Объявляет — ECheckBoxState CheckBoxState = DetermineTagUIStatus(TagPairInfo.Key, ContextObject->UserAssetTagsEditor.Pin()->GetSelectedAssets());
302   Если (CheckBoxState == ECheckBoxState::Undetermined)
304     Записывает в Entry.ToolTip значение LOCTEXT("UndeterminedTagStatusTooltip", "Not all assets have this tag. Clicking this will apply the tag to all assets.")
305     Записывает в Entry.UserInterfaceActionType значение EUserInterfaceActionType::ToggleButton
308   Иначе
310     Записывает в Entry.UserInterfaceActionType значение EUserInterfaceActionType::None
311     Записывает в Entry.WidgetData.bNoIndent значение true
313   Вызывает OwnedTagsSection.AddEntry(Entry)
316 Если (OwnedTagsSection.Blocks.Num() == 0)
318   Вызывает OwnedTagsSection.AddEntry(FToolMenuEntry::InitWidget("EmptyEntry", SNullWidget::NullWidget, FText::GetEmpty(), false, false))
```

<a id="sym-1144515"></a>

## SUserAssetTagsEditor::CreateToolbar

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 326 · function

```
TSharedPtr<SWidget> SUserAssetTagsEditor::CreateToolbar()
```

AST · строки 326–392

```
328 Объявляет — using namespace UE::UserAssetTags::Menus;
330 Объявляет — static FName MenuName = "UserAssetTags.Editor.Toolbar";
331 Если (UToolMenus::Get()->IsMenuRegistered(MenuName) == false)
333   Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->RegisterMenu(MenuName);
334   Записывает в ToolMenu->MenuType значение EMultiBoxType::ToolBar
336   Вызывает ToolMenu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* DynamicMenu) { UUserAssetTagEditorContext* ContextObject = DynamicMenu->Context.FindContext<UUserAssetTagEditorContext>(); if(!ensure(ContextObject)) { return; } // Extensions for(const UUserAssetTagProvider* UserAssetTagProvider : ContextObject->UserAssetTagsEditor.Pin()->GetEnabledProviderCDOs(ContextObject)) { UserAssetTagProvider->AddToolbarMenuEntries(DynamicMenu, ContextObject); } DynamicMenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitSeparator("Separator")); // Documentation { TSharedRef<SWidget> DocumentationWidget = SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(GetDocumentationButtonTooltipText()) .OnClicked_Static(&SUserAssetTagsEditor::OnDocumentationRequested) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Documentation")) ]; // @TODO (ME): Readd documentation when we have a link // FToolMenuEntry DocumentationMenuEntry = FToolMenuEntry::InitWidget("Documentation", DocumentationWidget, FText::GetEmpty(), true); // DynamicMenu->AddMenuEntry(NAME_None, DocumentationMenuEntry); } // View Options { TSharedPtr<SLayeredImage> FilterImage = SNew(SLayeredImage) .Image(FAppStyle::Get().GetBrush("DetailsView.ViewOptions")) .ColorAndOpacity(FSlateColor::UseForeground()); FilterImage->AddLayer(TAttribute<const FSlateBrush*>(ContextObject->UserAssetTagsEditor.Pin().ToSharedRef(), &SUserAssetTagsEditor::GetViewOptionsBadgeIcon)); TSharedRef<SWidget> ViewOptionsWidget = SNew(SComboButton) .HasDownArrow(true) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnGetMenuContent(ContextObject->UserAssetTagsEditor.Pin().ToSharedRef(), &SUserAssetTagsEditor::OnGetViewOptions) .ButtonContent() [ FilterImage.ToSharedRef() ]; FToolMenuEntry ViewOptionsMenuEntry = FToolMenuEntry::InitWidget("ViewOptions", ViewOptionsWidget, FText::GetEmpty(), true); DynamicMenu->AddMenuEntry(NAME_None, ViewOptionsMenuEntry); } }))
391 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, FToolMenuContext(ThisContext.Get()))
```

<a id="sym-1144516"></a>

## SUserAssetTagsEditor::CreateToolbar::__anonf9ae78680602

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 337 · function

```
SUserAssetTagsEditor::CreateToolbar::__anonf9ae78680602(UToolMenu* DynamicMenu)
```

Лямбда AST · строки 337–388

```
336 Захват лямбды — []
338 Объявляет — UUserAssetTagEditorContext* ContextObject = DynamicMenu->Context.FindContext<UUserAssetTagEditorContext>();
339 Если (!ensure(ContextObject))
341   Завершает вызов без значения
345 Перебор — for(const UUserAssetTagProvider* UserAssetTagProvider : ContextObject->UserAssetTagsEditor.Pin()->GetEnabledProviderCDOs(ContextObject))
347   Вызывает UserAssetTagProvider->AddToolbarMenuEntries(DynamicMenu, ContextObject)
350 Вызывает DynamicMenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitSeparator("Separator"))
354 Объявляет — TSharedRef<SWidget> DocumentationWidget = SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(GetDocumentationButtonTooltipText()) .OnClicked_Static(&SUserAssetTagsEditor::OnDocumentationRequested) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Documentation")) ];
370 Объявляет — TSharedPtr<SLayeredImage> FilterImage = SNew(SLayeredImage) .Image(FAppStyle::Get().GetBrush("DetailsView.ViewOptions")) .ColorAndOpacity(FSlateColor::UseForeground());
374 Вызывает FilterImage->AddLayer(TAttribute<const FSlateBrush*>(ContextObject->UserAssetTagsEditor.Pin().ToSharedRef(), &SUserAssetTagsEditor::GetViewOptionsBadgeIcon))
376 Объявляет — TSharedRef<SWidget> ViewOptionsWidget = SNew(SComboButton) .HasDownArrow(true) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnGetMenuContent(ContextObject->UserAssetTagsEditor.Pin().ToSharedRef(), &SUserAssetTagsEditor::OnGetViewOptions) .ButtonContent() [ FilterImage.ToSharedRef() ];
385 Объявляет — FToolMenuEntry ViewOptionsMenuEntry = FToolMenuEntry::InitWidget("ViewOptions", ViewOptionsWidget, FText::GetEmpty(), true);
386 Вызывает DynamicMenu->AddMenuEntry(NAME_None, ViewOptionsMenuEntry)
```

<a id="sym-1144517"></a>

## SUserAssetTagsEditor::GetCurrentContentBrowserAssetSelection

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 394 · function

```
TArray<FAssetData> SUserAssetTagsEditor::GetCurrentContentBrowserAssetSelection()
```

AST · строки 394–402

```
396 Объявляет — TArray<FAssetData> TmpSelectedAssets;
398 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
399 Вызывает ContentBrowserModule.Get().GetSelectedAssets(TmpSelectedAssets)
401 Возвращает TmpSelectedAssets
```

<a id="sym-1144518"></a>

## SUserAssetTagsEditor::RefreshDataAndMenus

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 404 · function

```
void SUserAssetTagsEditor::RefreshDataAndMenus()
```

AST · строки 404–409

```
406 Вызывает SelectedAssets.Empty()
407 Записывает в SelectedAssets значение GetCurrentContentBrowserAssetSelection()
408 Вызывает RefreshMenus()
```

<a id="sym-1144519"></a>

## SUserAssetTagsEditor::RefreshMenus

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 411 · function

```
void SUserAssetTagsEditor::RefreshMenus()
```

AST · строки 411–417

```
413 Вызывает RefreshSelectedAssetsMenu()
414 Вызывает RefreshSuggestedTagMenus()
415 Вызывает RefreshOwnedTagMenus()
416 Вызывает RefreshProviderExtensionToolbarMenu()
```

<a id="sym-1144520"></a>

## SUserAssetTagsEditor::RefreshSelectedAssetsMenu

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 419 · function

```
void SUserAssetTagsEditor::RefreshSelectedAssetsMenu()
```

AST · строки 419–422

```
421 Вызывает UToolMenus::Get()->RefreshMenuWidget("UserAssetTags.Editor.SelectedAssets")
```

<a id="sym-1144521"></a>

## SUserAssetTagsEditor::RefreshSuggestedTagMenus

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 424 · function

```
void SUserAssetTagsEditor::RefreshSuggestedTagMenus()
```

AST · строки 424–427

```
426 Вызывает UToolMenus::Get()->RefreshMenuWidget("UserAssetTags.Editor.SuggestedTags")
```

<a id="sym-1144522"></a>

## SUserAssetTagsEditor::RefreshOwnedTagMenus

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 429 · function

```
void SUserAssetTagsEditor::RefreshOwnedTagMenus()
```

AST · строки 429–432

```
431 Вызывает UToolMenus::Get()->RefreshMenuWidget("UserAssetTags.Editor.OwnedTags")
```

<a id="sym-1144523"></a>

## SUserAssetTagsEditor::RefreshProviderExtensionToolbarMenu

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 434 · function

```
void SUserAssetTagsEditor::RefreshProviderExtensionToolbarMenu()
```

AST · строки 434–437

```
436 Вызывает UToolMenus::Get()->RefreshMenuWidget("UserAssetTags.Editor.Toolbar")
```

<a id="sym-1144524"></a>

## SUserAssetTagsEditor::OnCommitNewTag

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 439 · function

```
void SUserAssetTagsEditor::OnCommitNewTag(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 439–447

```
441 Если (CommitType == ETextCommit::Type::OnEnter && Text.IsEmptyOrWhitespace() == false)
443   Вызывает UE::UserAssetTags::Menus::AddTagsToAssets(FName(Text.ToString()), SelectedAssets)
445   Вызывает RefreshDataAndMenus()
```

<a id="sym-1144525"></a>

## SUserAssetTagsEditor::OnAddTagButtonClicked

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 449 · function

```
FReply SUserAssetTagsEditor::OnAddTagButtonClicked()
```

AST · строки 449–459

```
451 Если (AddTagTextBox->GetText().IsEmptyOrWhitespace())
453   Возвращает FReply::Handled()
456 Вызывает UE::UserAssetTags::Menus::AddTagsToAssets(FName(AddTagTextBox->GetText().ToString()), SelectedAssets)
457 Вызывает RefreshDataAndMenus()
458 Возвращает FReply::Handled()
```

<a id="sym-1144526"></a>

## SUserAssetTagsEditor::IsAddTagButtonEnabled

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 461 · function

```
bool SUserAssetTagsEditor::IsAddTagButtonEnabled() const
```

AST · строки 461–464

```
463 Возвращает AddTagTextBox->GetText().IsEmptyOrWhitespace() == false && AddTagTextBox->GetText().ToString().Contains("\\") == false
```

<a id="sym-1144527"></a>

## SUserAssetTagsEditor::GetViewOptionsBadgeIcon

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 466 · function

```
const FSlateBrush * SUserAssetTagsEditor::GetViewOptionsBadgeIcon() const
```

AST · строки 466–471

```
469 Объявляет — bool bHasBadge = GetAllValidDefaultEnabledProviderCDOs(ThisContext.Get()) != GetEnabledProviderCDOs(ThisContext.Get());
470 Возвращает bHasBadge ? FAppStyle::Get().GetBrush("Icons.BadgeModified") : nullptr
```

<a id="sym-1144528"></a>

## SUserAssetTagsEditor::GenerateRowContent_SelectedAsset

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 473 · function

```
TSharedRef<SWidget> SUserAssetTagsEditor::GenerateRowContent_SelectedAsset(const FAssetData & AssetData,const UUserAssetTagEditorContext * Context)
```

AST · строки 473–495

```
475 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(0.f, 2.f, 2.f, 2.f) [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) [ SNew(SImage) .Image(FClassIconFinder::FindThumbnailForClass(AssetData.GetClass())) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.f, 2.f) [ SNew(STextBlock).Text(FText::FromName(AssetData.AssetName)) ]
```

<a id="sym-1144529"></a>

## SUserAssetTagsEditor::GenerateRowContent_SuggestedTag

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 497 · function

```
TSharedRef<SWidget> SUserAssetTagsEditor::GenerateRowContent_SuggestedTag(FName InUserAssetTag,const UUserAssetTagEditorContext * Context)
```

AST · строки 497–535

```
499 Объявляет — using namespace UE::UserAssetTags::Menus;
501 Объявляет — TSharedPtr<SHorizontalBox> ExtensionBox;
503 Объявляет — TSharedRef<SWidget> TagWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromName(InUserAssetTag)) ] + SHorizontalBox::Slot() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ SAssignNew(ExtensionBox, SHorizontalBox) ];
522 Перебор — for(const UUserAssetTagProvider* ProviderCDO : GetEnabledProviderCDOs(Context))
524   Если (TSharedPtr<SWidget> Widget = ProviderCDO->AddAdditionalSuggestedWidgets(InUserAssetTag, Context); Widget.IsValid())
526     Операция — ExtensionBox->AddSlot() .AutoWidth() [ Widget.ToSharedRef() ]
534 Возвращает TagWidget
```

<a id="sym-1144530"></a>

## SUserAssetTagsEditor::GenerateRowContent_OwnedTag

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 537 · function

```
TSharedRef<SWidget> SUserAssetTagsEditor::GenerateRowContent_OwnedTag(FName InUserAssetTag,const UUserAssetTagEditorContext * Context)
```

AST · строки 537–591

```
539 Объявляет — using namespace UE::UserAssetTags::Menus;
541 Объявляет — TSharedPtr<SHorizontalBox> ExtensionBox;
543 Объявляет — TSharedRef<SWidget> TagWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f, 3.f) [ SNew(SButton) .ButtonStyle(&FAppStyle::GetWidgetStyle<FButtonStyle>("HoverHintOnly")) .OnClicked_Static(&SUserAssetTagsEditor::OnDeleteTagClicked, InUserAssetTag, Context) .ToolTipText(LOCTEXT("DeleteTagButtonTooltip", "Delete this tag from all selected assets")) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f, 3.f) [ SNew(STextBlock) .Text(FText::FromName(InUserAssetTag)) ] + SHorizontalBox::Slot() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ SAssignNew(ExtensionBox, SHorizontalBox) ];
577 Перебор — for(const UUserAssetTagProvider* ProviderCDO : GetEnabledProviderCDOs(Context))
579   Если (TSharedPtr<SWidget> Widget = ProviderCDO->AddAdditionalOwnedTagWidgets(InUserAssetTag, Context); Widget.IsValid())
581     Операция — ExtensionBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ Widget.ToSharedRef() ]
590 Возвращает TagWidget
```

<a id="sym-1144531"></a>

## SUserAssetTagsEditor::CreateMenuControlWidget

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 593 · function

```
TSharedRef<SWidget> SUserAssetTagsEditor::CreateMenuControlWidget(const FToolMenuContext & ToolMenuContext,const FToolMenuCustomWidgetContext & ToolMenuCustomWidgetContext,const UClass * Class)
```

AST · строки 593–621

```
595 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(STextBlock).Text(Class->GetDefaultObject<UUserAssetTagProvider>()->GetDisplayNameText(ToolMenuContext.FindContext<UUserAssetTagEditorContext>())) ] + SHorizontalBox::Slot() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SSegmentedControl<EUserAssetTagProviderMenuType>) .Value_Static(&SUserAssetTagsEditor::GetViewOptions_ProviderClassMenuType, Class) .OnValueChanged_Static(&SUserAssetTagsEditor::SetViewOption_ProviderClassMenuType, Class) + SSegmentedControl<EUserAssetTagProviderMenuType>::Slot(EUserAssetTagProviderMenuType::Section) .Text(INVTEXT("Section")) + SSegmentedControl<EUserAssetTagProviderMenuType>::Slot(EUserAssetTagProviderMenuType::SubMenu) .Text(INVTEXT("Menu")) ]
```

<a id="sym-1144532"></a>

## SUserAssetTagsEditor::OnGetViewOptions

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 623 · function

```
TSharedRef<SWidget> SUserAssetTagsEditor::OnGetViewOptions()
```

AST · строки 623–700

```
625 Объявляет — using namespace UE::UserAssetTags::Menus;
627 Объявляет — static FName MenuName = "UserAssetTags.Editor.SuggestedTags.ViewOptions";
628 Если (UToolMenus::Get()->IsMenuRegistered(MenuName) == false)
630   Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->RegisterMenu(MenuName);
631   Вызывает ToolMenu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* DynamicMenu) { UUserAssetTagEditorContext* ContextObject = DynamicMenu->Context.FindContext<UUserAssetTagEditorContext>(); if(!ensure(ContextObject)) { return; } FToolMenuSection& OptionsSection = DynamicMenu->AddSection(FName("Options"), LOCTEXT("OptionsSectionName", "Options")); FToolUIAction SortByAlphabetAction; SortByAlphabetAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&SUserAssetTagsEditor::ToggleSortByAlphabet); SortByAlphabetAction.GetActionCheckState = FToolMenuGetActionCheckState::CreateStatic(&SUserAssetTagsEditor::GetShouldSortByAlphabet); FToolMenuEntry SortByAlphabetMenuEntry = FToolMenuEntry::InitMenuEntry( "SortByAlphabet", LOCTEXT("ViewOptionsLabel", "Sort by Alphabet"), FText::GetEmpty(), FSlateIcon(), SortByAlphabetAction, EUserInterfaceActionType::ToggleButton); OptionsSection.AddEntry(SortByAlphabetMenuEntry); FToolMenuSection& ProvidersSection = DynamicMenu->AddSection(FName("Providers"), LOCTEXT("TagProvidersLabel", "Providers")); for(const UUserAssetTagProvider* ProviderCDO : ContextObject->UserAssetTagsEditor.Pin()->GetAllProviderCDOs()) { UUserAssetTagProvider::FResultWithUserFeedback Result = ProviderCDO->IsValid(ContextObject); const UClass* Class = ProviderCDO->GetClass(); FText Tooltip; if(Result.UserFeedback.IsSet()) { Tooltip = FText::FormatOrdered(INVTEXT("{0}\n\n{1}"), ProviderCDO->GetToolTipText(ContextObject), Result.UserFeedback.GetValue()); } else { Tooltip = ProviderCDO->GetToolTipText(ContextObject); } if(Result.bResult) { FToolUIAction Action; Action.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&SUserAssetTagsEditor::ToggleViewOption_ProviderClass, Class); Action.GetActionCheckState = FToolMenuGetActionCheckState::CreateStatic(&SUserAssetTagsEditor::GetViewOptions_IsProviderClassEnabled, Class); FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry(ProviderCDO->GetFName(), Class->GetDisplayNameText(), Tooltip, FSlateIcon(), Action, EUserInterfaceActionType::ToggleButton); Entry.MakeCustomWidget = FNewToolMenuCustomWidget::CreateStatic(&SUserAssetTagsEditor::CreateMenuControlWidget, Class); ProvidersSection.AddEntry(Entry); } else { FToolUIAction Action; Action.GetActionCheckState = FToolMenuGetActionCheckState::CreateLambda([](const FToolMenuContext&) { return ECheckBoxState::Unchecked; }); Action.CanExecuteAction = FToolMenuCanExecuteAction::CreateLambda([](const FToolMenuContext&) { return false; }); FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry(ProviderCDO->GetFName(), Class->GetDisplayNameText(), Tooltip, FSlateIcon(), Action, EUserInterfaceActionType::ToggleButton); ProvidersSection.AddEntry(Entry); } } }))
699 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, FToolMenuContext(ThisContext.Get()))
```

<a id="sym-1144533"></a>

## SUserAssetTagsEditor::OnGetViewOptions::__anonf9ae78680702

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 632 · function

```
SUserAssetTagsEditor::OnGetViewOptions::__anonf9ae78680702(UToolMenu* DynamicMenu)
```

Лямбда AST · строки 632–696

```
631 Захват лямбды — []
633 Объявляет — UUserAssetTagEditorContext* ContextObject = DynamicMenu->Context.FindContext<UUserAssetTagEditorContext>();
634 Если (!ensure(ContextObject))
636   Завершает вызов без значения
639 Объявляет — FToolMenuSection& OptionsSection = DynamicMenu->AddSection(FName("Options"), LOCTEXT("OptionsSectionName", "Options"));
641 Объявляет — FToolUIAction SortByAlphabetAction;
642 Записывает в SortByAlphabetAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&SUserAssetTagsEditor::ToggleSortByAlphabet)
643 Записывает в SortByAlphabetAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateStatic(&SUserAssetTagsEditor::GetShouldSortByAlphabet)
644 Объявляет — FToolMenuEntry SortByAlphabetMenuEntry = FToolMenuEntry::InitMenuEntry( "SortByAlphabet", LOCTEXT("ViewOptionsLabel", "Sort by Alphabet"), FText::GetEmpty(), FSlateIcon(), SortByAlphabetAction, EUserInterfaceActionType::ToggleButton);
651 Вызывает OptionsSection.AddEntry(SortByAlphabetMenuEntry)
653 Объявляет — FToolMenuSection& ProvidersSection = DynamicMenu->AddSection(FName("Providers"), LOCTEXT("TagProvidersLabel", "Providers"));
655 Перебор — for(const UUserAssetTagProvider* ProviderCDO : ContextObject->UserAssetTagsEditor.Pin()->GetAllProviderCDOs())
657   Объявляет — UUserAssetTagProvider::FResultWithUserFeedback Result = ProviderCDO->IsValid(ContextObject);
658   Объявляет — const UClass* Class = ProviderCDO->GetClass();
660   Объявляет — FText Tooltip;
662   Если (Result.UserFeedback.IsSet())
664     Записывает в Tooltip значение FText::FormatOrdered(INVTEXT("{0}\n\n{1}"), ProviderCDO->GetToolTipText(ContextObject), Result.UserFeedback.GetValue())
666   Иначе
668     Записывает в Tooltip значение ProviderCDO->GetToolTipText(ContextObject)
671   Если (Result.bResult)
673     Объявляет — FToolUIAction Action;
674     Записывает в Action.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&SUserAssetTagsEditor::ToggleViewOption_ProviderClass, Class)
675     Записывает в Action.GetActionCheckState значение FToolMenuGetActionCheckState::CreateStatic(&SUserAssetTagsEditor::GetViewOptions_IsProviderClassEnabled, Class)
676     Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry(ProviderCDO->GetFName(), Class->GetDisplayNameText(), Tooltip, FSlateIcon(), Action, EUserInterfaceActionType::ToggleButton);
677     Записывает в Entry.MakeCustomWidget значение FNewToolMenuCustomWidget::CreateStatic(&SUserAssetTagsEditor::CreateMenuControlWidget, Class)
678     Вызывает ProvidersSection.AddEntry(Entry)
680   Иначе
682     Объявляет — FToolUIAction Action;
683     Записывает в Action.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda([](const FToolMenuContext&) { return ECheckBoxState::Unchecked; })
687     Записывает в Action.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda([](const FToolMenuContext&) { return false; })
692     Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry(ProviderCDO->GetFName(), Class->GetDisplayNameText(), Tooltip, FSlateIcon(), Action, EUserInterfaceActionType::ToggleButton);
693     Вызывает ProvidersSection.AddEntry(Entry)
```

<a id="sym-1144534"></a>

## SUserAssetTagsEditor::OnGetViewOptions::__anonf9ae78680702::__anonf9ae78680802

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 684 · function

```
SUserAssetTagsEditor::OnGetViewOptions::__anonf9ae78680702::__anonf9ae78680802(const FToolMenuContext&)
```

Лямбда AST · строки 684–686

```
683 Захват лямбды — []
685 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1144535"></a>

## SUserAssetTagsEditor::OnGetViewOptions::__anonf9ae78680702::__anonf9ae78680902

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 688 · function

```
SUserAssetTagsEditor::OnGetViewOptions::__anonf9ae78680702::__anonf9ae78680902(const FToolMenuContext&)
```

Лямбда AST · строки 688–690

```
687 Захват лямбды — []
689 Возвращает false
```

<a id="sym-1144536"></a>

## SUserAssetTagsEditor::ToggleSortByAlphabet

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 702 · function

```
void SUserAssetTagsEditor::ToggleSortByAlphabet(const FToolMenuContext & ToolMenuContext)
```

AST · строки 702–706

```
704 Вызывает UUserAssetTagsEditorConfig::Get()->ToggleSortByAlphabet()
705 Вызывает RefreshMenus()
```

<a id="sym-1144537"></a>

## SUserAssetTagsEditor::GetShouldSortByAlphabet

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 708 · function

```
ECheckBoxState SUserAssetTagsEditor::GetShouldSortByAlphabet(const FToolMenuContext & ToolMenuContext)
```

AST · строки 708–711

```
710 Возвращает UUserAssetTagsEditorConfig::Get()->ShouldSortByAlphabet() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1144538"></a>

## SUserAssetTagsEditor::ToggleViewOption_ProviderClass

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 713 · function

```
void SUserAssetTagsEditor::ToggleViewOption_ProviderClass(const FToolMenuContext & ToolMenuContext,const UClass * ProviderClass)
```

AST · строки 713–717

```
715 Вызывает UUserAssetTagsEditorConfig::Get()->ToggleProviderEnabled(ProviderClass)
716 Вызывает RefreshMenus()
```

<a id="sym-1144539"></a>

## SUserAssetTagsEditor::GetViewOptions_IsProviderClassEnabled

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 719 · function

```
ECheckBoxState SUserAssetTagsEditor::GetViewOptions_IsProviderClassEnabled(const FToolMenuContext & ToolMenuContext,const UClass * ProviderClass)
```

AST · строки 719–722

```
721 Возвращает UUserAssetTagsEditorConfig::Get()->IsProviderEnabled(ProviderClass) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1144540"></a>

## SUserAssetTagsEditor::SetViewOption_ProviderClassMenuType

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 724 · function

```
void SUserAssetTagsEditor::SetViewOption_ProviderClassMenuType(EUserAssetTagProviderMenuType InMenuType,const UClass * ProviderClass)
```

AST · строки 724–728

```
726 Вызывает UUserAssetTagsEditorConfig::Get()->SetProviderMenuType(ProviderClass, InMenuType)
727 Вызывает RefreshMenus()
```

<a id="sym-1144541"></a>

## SUserAssetTagsEditor::GetViewOptions_ProviderClassMenuType

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 730 · function

```
EUserAssetTagProviderMenuType SUserAssetTagsEditor::GetViewOptions_ProviderClassMenuType(const UClass * ProviderClass)
```

AST · строки 730–733

```
732 Возвращает UUserAssetTagsEditorConfig::Get()->GetProviderMenuType(ProviderClass)
```

<a id="sym-1144542"></a>

## SUserAssetTagsEditor::GetAllProviderCDOs

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 735 · function

```
const TArray<const UUserAssetTagProvider * > & SUserAssetTagsEditor::GetAllProviderCDOs()
```

Границы Ctags · строки 735–760

```
738 Если (CachedProviderCDOs.IsEmpty())
740   Объявляет — TArray<UClass*> ProviderClasses;
741   Вызывает GetDerivedClasses(UUserAssetTagProvider::StaticClass(), ProviderClasses)
743   Вызывает ProviderClasses.RemoveAll([](const UClass* Candidate) { if(Candidate->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated)) { return true; } return false; })
753   Вызывает Algo::Transform(ProviderClasses, CachedProviderCDOs, [](const UClass* Candidate) { return Candidate->GetDefaultObject<UUserAssetTagProvider>(); })
759 Возвращает CachedProviderCDOs
```

<a id="sym-1144543"></a>

## SUserAssetTagsEditor::GetAllProviderCDOs::__anonf9ae78680a02

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 744 · function

```
SUserAssetTagsEditor::GetAllProviderCDOs::__anonf9ae78680a02(const UClass* Candidate)
```

Лямбда AST · строки 744–751

```
743 Захват лямбды — []
745 Если (Candidate->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated))
747   Возвращает true
750 Возвращает false
```

<a id="sym-1144544"></a>

## SUserAssetTagsEditor::GetAllProviderCDOs::__anonf9ae78680b02

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 754 · function

```
SUserAssetTagsEditor::GetAllProviderCDOs::__anonf9ae78680b02(const UClass* Candidate)
```

Лямбда AST · строки 754–756

```
753 Захват лямбды — []
755 Возвращает Candidate->GetDefaultObject<UUserAssetTagProvider>()
```

<a id="sym-1144545"></a>

## SUserAssetTagsEditor::GetAllValidDefaultEnabledProviderCDOs

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 762 · function

```
TArray<const UUserAssetTagProvider * > SUserAssetTagsEditor::GetAllValidDefaultEnabledProviderCDOs(const UUserAssetTagEditorContext * Context)
```

AST · строки 762–772

```
764 Объявляет — TArray<const UUserAssetTagProvider*> Result = GetAllProviderCDOs();
766 Вызывает Result.RemoveAll([Context](const UUserAssetTagProvider* Provider) { return Provider->IsEnabledByDefault() == false || Provider->IsValid(Context).bResult == false; })
771 Возвращает Result
```

<a id="sym-1144546"></a>

## SUserAssetTagsEditor::GetAllValidDefaultEnabledProviderCDOs::__anonf9ae78680c02

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 767 · function

```
SUserAssetTagsEditor::GetAllValidDefaultEnabledProviderCDOs::__anonf9ae78680c02(const UUserAssetTagProvider* Provider)
```

Лямбда AST · строки 767–769

```
766 Захват лямбды — [Context]
768 Возвращает Provider->IsEnabledByDefault() == false || Provider->IsValid(Context).bResult == false
```

<a id="sym-1144547"></a>

## SUserAssetTagsEditor::GetValidProviderCDOs

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 774 · function

```
TArray<const UUserAssetTagProvider * > SUserAssetTagsEditor::GetValidProviderCDOs(const UUserAssetTagEditorContext * Context)
```

AST · строки 774–784

```
776 Объявляет — TArray<const UUserAssetTagProvider*> Result = GetAllProviderCDOs();
778 Вызывает Result.RemoveAll([Context](const UUserAssetTagProvider* Candidate) { return Candidate->IsValid(Context) == false; })
783 Возвращает Result
```

<a id="sym-1144548"></a>

## SUserAssetTagsEditor::GetValidProviderCDOs::__anonf9ae78680d02

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 779 · function

```
SUserAssetTagsEditor::GetValidProviderCDOs::__anonf9ae78680d02(const UUserAssetTagProvider* Candidate)
```

Лямбда AST · строки 779–781

```
778 Захват лямбды — [Context]
780 Возвращает Candidate->IsValid(Context) == false
```

<a id="sym-1144549"></a>

## SUserAssetTagsEditor::GetEnabledProviderCDOs

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 786 · function

```
TArray<const UUserAssetTagProvider * > SUserAssetTagsEditor::GetEnabledProviderCDOs(const UUserAssetTagEditorContext * Context)
```

AST · строки 786–801

```
788 Объявляет — TArray<const UUserAssetTagProvider*> Result = GetValidProviderCDOs(Context);
790 Вызывает Result.RemoveAll([](const UUserAssetTagProvider* Candidate) { if(UUserAssetTagsEditorConfig::Get()->IsProviderEnabled(Candidate->GetClass())) { return false; } return true; })
800 Возвращает Result
```

<a id="sym-1144550"></a>

## SUserAssetTagsEditor::GetEnabledProviderCDOs::__anonf9ae78680e02

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 791 · function

```
SUserAssetTagsEditor::GetEnabledProviderCDOs::__anonf9ae78680e02(const UUserAssetTagProvider* Candidate)
```

Лямбда AST · строки 791–798

```
790 Захват лямбды — []
792 Если (UUserAssetTagsEditorConfig::Get()->IsProviderEnabled(Candidate->GetClass()))
794   Возвращает false
797 Возвращает true
```

<a id="sym-1144551"></a>

## SUserAssetTagsEditor::CreateToggleTagCheckboxAction_SuggestedTag

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 803 · function

```
FToolUIAction SUserAssetTagsEditor::CreateToggleTagCheckboxAction_SuggestedTag(const FName & InUserAssetTag)
```

AST · строки 803–836

```
805 Объявляет — using namespace UE::UserAssetTags::Menus;
807 Объявляет — FToolUIAction Action;
808 Записывает в Action.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda([InUserAssetTag](const FToolMenuContext& Context) { UUserAssetTagEditorContext* ContextObject = Context.FindContext<UUserAssetTagEditorContext>(); return DetermineTagUIStatus(InUserAssetTag, ContextObject->UserAssetTagsEditor.Pin()->GetSelectedAssets()); })
813 Записывает в Action.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([InUserAssetTag](const FToolMenuContext& Context) { UUserAssetTagEditorContext* ContextObject = Context.FindContext<UUserAssetTagEditorContext>(); const TArray<FAssetData>& Assets = ContextObject->UserAssetTagsEditor.Pin()->GetSelectedAssets(); ECheckBoxState CurrentState = DetermineTagUIStatus(InUserAssetTag, Assets); if(CurrentState == ECheckBoxState::Checked) { RemoveTagsFromAssets(InUserAssetTag, Assets); } else if(CurrentState == ECheckBoxState::Unchecked) { AddTagsToAssets(InUserAssetTag, Assets); } else if(CurrentState == ECheckBoxState::Undetermined) { AddTagsToAssets(InUserAssetTag, Assets); } ContextObject->UserAssetTagsEditor.Pin()->RefreshDataAndMenus(); })
835 Возвращает Action
```

<a id="sym-1144552"></a>

## SUserAssetTagsEditor::CreateToggleTagCheckboxAction_SuggestedTag::__anonf9ae78680f02

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 809 · function

```
SUserAssetTagsEditor::CreateToggleTagCheckboxAction_SuggestedTag::__anonf9ae78680f02(const FToolMenuContext& Context)
```

Лямбда AST · строки 809–812

```
808 Захват лямбды — [InUserAssetTag]
810 Объявляет — UUserAssetTagEditorContext* ContextObject = Context.FindContext<UUserAssetTagEditorContext>();
811 Возвращает DetermineTagUIStatus(InUserAssetTag, ContextObject->UserAssetTagsEditor.Pin()->GetSelectedAssets())
```

<a id="sym-1144553"></a>

## SUserAssetTagsEditor::CreateToggleTagCheckboxAction_SuggestedTag::__anonf9ae78681002

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 814 · function

```
SUserAssetTagsEditor::CreateToggleTagCheckboxAction_SuggestedTag::__anonf9ae78681002(const FToolMenuContext& Context)
```

Лямбда AST · строки 814–833

```
813 Захват лямбды — [InUserAssetTag]
815 Объявляет — UUserAssetTagEditorContext* ContextObject = Context.FindContext<UUserAssetTagEditorContext>();
816 Объявляет — const TArray<FAssetData>& Assets = ContextObject->UserAssetTagsEditor.Pin()->GetSelectedAssets();
818 Объявляет — ECheckBoxState CurrentState = DetermineTagUIStatus(InUserAssetTag, Assets);
819 Если (CurrentState == ECheckBoxState::Checked)
821   Вызывает RemoveTagsFromAssets(InUserAssetTag, Assets)
823 Иначе
823   Если (CurrentState == ECheckBoxState::Unchecked)
825     Вызывает AddTagsToAssets(InUserAssetTag, Assets)
827   Иначе
827     Если (CurrentState == ECheckBoxState::Undetermined)
829       Вызывает AddTagsToAssets(InUserAssetTag, Assets)
832 Вызывает ContextObject->UserAssetTagsEditor.Pin()->RefreshDataAndMenus()
```

<a id="sym-1144554"></a>

## SUserAssetTagsEditor::CreateToggleTagCheckboxAction_OwnedTag

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 838 · function

```
FToolUIAction SUserAssetTagsEditor::CreateToggleTagCheckboxAction_OwnedTag(const FName & InUserAssetTag)
```

AST · строки 838–871

```
840 Объявляет — using namespace UE::UserAssetTags::Menus;
842 Объявляет — FToolUIAction Action;
843 Записывает в Action.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda([InUserAssetTag](const FToolMenuContext& Context) { UUserAssetTagEditorContext* ContextObject = Context.FindContext<UUserAssetTagEditorContext>(); return DetermineTagUIStatus(InUserAssetTag, ContextObject->UserAssetTagsEditor.Pin()->GetSelectedAssets()); })
848 Записывает в Action.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([InUserAssetTag](const FToolMenuContext& Context) { UUserAssetTagEditorContext* ContextObject = Context.FindContext<UUserAssetTagEditorContext>(); const TArray<FAssetData>& Assets = ContextObject->UserAssetTagsEditor.Pin()->GetSelectedAssets(); ECheckBoxState CurrentState = DetermineTagUIStatus(InUserAssetTag, Assets); if(CurrentState == ECheckBoxState::Checked) { RemoveTagsFromAssets(InUserAssetTag, Assets); } else if(CurrentState == ECheckBoxState::Unchecked) { AddTagsToAssets(InUserAssetTag, Assets); } else if(CurrentState == ECheckBoxState::Undetermined) { AddTagsToAssets(InUserAssetTag, Assets); } ContextObject->UserAssetTagsEditor.Pin()->RefreshDataAndMenus(); })
870 Возвращает Action
```

<a id="sym-1144555"></a>

## SUserAssetTagsEditor::CreateToggleTagCheckboxAction_OwnedTag::__anonf9ae78681102

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 844 · function

```
SUserAssetTagsEditor::CreateToggleTagCheckboxAction_OwnedTag::__anonf9ae78681102(const FToolMenuContext& Context)
```

Лямбда AST · строки 844–847

```
843 Захват лямбды — [InUserAssetTag]
845 Объявляет — UUserAssetTagEditorContext* ContextObject = Context.FindContext<UUserAssetTagEditorContext>();
846 Возвращает DetermineTagUIStatus(InUserAssetTag, ContextObject->UserAssetTagsEditor.Pin()->GetSelectedAssets())
```

<a id="sym-1144556"></a>

## SUserAssetTagsEditor::CreateToggleTagCheckboxAction_OwnedTag::__anonf9ae78681202

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 849 · function

```
SUserAssetTagsEditor::CreateToggleTagCheckboxAction_OwnedTag::__anonf9ae78681202(const FToolMenuContext& Context)
```

Лямбда AST · строки 849–868

```
848 Захват лямбды — [InUserAssetTag]
850 Объявляет — UUserAssetTagEditorContext* ContextObject = Context.FindContext<UUserAssetTagEditorContext>();
851 Объявляет — const TArray<FAssetData>& Assets = ContextObject->UserAssetTagsEditor.Pin()->GetSelectedAssets();
853 Объявляет — ECheckBoxState CurrentState = DetermineTagUIStatus(InUserAssetTag, Assets);
854 Если (CurrentState == ECheckBoxState::Checked)
856   Вызывает RemoveTagsFromAssets(InUserAssetTag, Assets)
858 Иначе
858   Если (CurrentState == ECheckBoxState::Unchecked)
860     Вызывает AddTagsToAssets(InUserAssetTag, Assets)
862   Иначе
862     Если (CurrentState == ECheckBoxState::Undetermined)
864       Вызывает AddTagsToAssets(InUserAssetTag, Assets)
867 Вызывает ContextObject->UserAssetTagsEditor.Pin()->RefreshDataAndMenus()
```

<a id="sym-1144557"></a>

## SUserAssetTagsEditor::OnKeyDown

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 873 · function

```
FReply SUserAssetTagsEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 873–885

```
875 Если (InKeyEvent.GetKey() == EKeys::Escape)
877   Если (TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(AsShared()))
879     Вызывает Window->RequestDestroyWindow()
880     Возвращает FReply::Handled()
884 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1144558"></a>

## SUserAssetTagsEditor::OnDocumentationRequested

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 887 · function

```
FReply SUserAssetTagsEditor::OnDocumentationRequested()
```

AST · строки 887–891

```
889 Вызывает FPlatformProcess::LaunchURL(TEXT("https://dev.epicgames.com/community/learning/tutorials/RJbm/unreal-engine-niagara-data-channels-intro"), nullptr, nullptr)
890 Возвращает FReply::Handled()
```

<a id="sym-1144559"></a>

## SUserAssetTagsEditor::GetDocumentationButtonTooltipText

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 893 · function

```
FText SUserAssetTagsEditor::GetDocumentationButtonTooltipText()
```

Возвращает результат LOCTEXT с аргументами "DocumentationButtonTooltipText", "Click on the button to open the documentation and learn more.\n\nUser Asset Tags allow you to add arbitrary tags to your assets.\n\nTags can be used to search for assets, present assets in an organized manner in asset wizards, or used at runtime via Asset Registry tags.\n\nOwned Tags are the tags currently present on your selected assets.\nSuggested Tags are tags you might want to tag your assets with, but you can add any tag you want.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 893–896

```
895 Возвращает LOCTEXT("DocumentationButtonTooltipText", "Click on the button to open the documentation and learn more.\n\nUser Asset Tags allow you to add arbitrary tags to your assets.\n\nTags can be used to search for assets, present assets in an organized manner in asset wizards, or used at runtime via Asset Registry tags.\n\nOwned Tags are the tags currently present on your selected assets.\nSuggested Tags are tags you might want to tag your assets with, but you can add any tag you want.")
```

<a id="sym-1144560"></a>

## SUserAssetTagsEditor::OnDeleteTagClicked

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 898 · function

```
FReply SUserAssetTagsEditor::OnDeleteTagClicked(FName InUserAssetTag,const UUserAssetTagEditorContext * Context)
```

AST · строки 898–905

```
900 Объявляет — using namespace UE::UserAssetTags::Menus;
901 Объявляет — const TArray<FAssetData>& Assets = Context->UserAssetTagsEditor.Pin()->GetSelectedAssets();
902 Вызывает RemoveTagsFromAssets(InUserAssetTag, Assets)
903 Вызывает RefreshMenus()
904 Возвращает FReply::Handled()
```

<a id="sym-1144561"></a>

## SUserAssetTagsEditor::HandleAssetSelectionChanged

Source/Editor/UserAssetTagsEditor/Private/Widgets/SUserAssetTagsEditor.cpp, строка 907 · function

```
void SUserAssetTagsEditor::HandleAssetSelectionChanged(const TArray<FAssetData> & AssetData,bool bIsPrimaryBrowser)
```

Передаёт управление RefreshDataAndMenus без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 907–910

```
909 Вызывает RefreshDataAndMenus()
```

<a id="sym-1144562"></a>

## UTaggedAssetBrowserConfigurationFactory::UTaggedAssetBrowserConfigurationFactory

Source/Editor/UserAssetTagsEditor/Public/AssetFactories/TaggedAssetBrowserConfigurationFactory.h, строка 16 · prototype

```
UE_API UTaggedAssetBrowserConfigurationFactory::UTaggedAssetBrowserConfigurationFactory()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144176)

<a id="sym-1144563"></a>

## UTaggedAssetBrowserConfigurationFactory::FactoryCreateNew

Source/Editor/UserAssetTagsEditor/Public/AssetFactories/TaggedAssetBrowserConfigurationFactory.h, строка 18 · prototype

```
UE_API UObject * UTaggedAssetBrowserConfigurationFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144177)

<a id="sym-1144564"></a>

## UTaggedAssetBrowserConfiguration::UTaggedAssetBrowserConfiguration

Source/Editor/UserAssetTagsEditor/Public/Assets/TaggedAssetBrowserConfiguration.h, строка 56 · prototype

```
UE_API UTaggedAssetBrowserConfiguration::UTaggedAssetBrowserConfiguration()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144188)

<a id="sym-1144565"></a>

## UTaggedAssetBrowserConfiguration::IsDataValid

Source/Editor/UserAssetTagsEditor/Public/Assets/TaggedAssetBrowserConfiguration.h, строка 77 · prototype

```
UE_API EDataValidationResult UTaggedAssetBrowserConfiguration::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144189)

<a id="sym-1144566"></a>

## ULocalFavoriteUserAssetTagsConfig::Get

Source/Editor/UserAssetTagsEditor/Public/Config/LocalFavoriteUserAssetTagsConfig.h, строка 28 · prototype

```
UE_API ULocalFavoriteUserAssetTagsConfig * ULocalFavoriteUserAssetTagsConfig::Get()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144193)

<a id="sym-1144567"></a>

## ULocalFavoriteUserAssetTagsConfig::Shutdown

Source/Editor/UserAssetTagsEditor/Public/Config/LocalFavoriteUserAssetTagsConfig.h, строка 29 · prototype

```
UE_API void ULocalFavoriteUserAssetTagsConfig::Shutdown()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144194)

<a id="sym-1144568"></a>

## ULocalFavoriteUserAssetTagsConfig::GetFavoriteUserAssetTagsMutable

Source/Editor/UserAssetTagsEditor/Public/Config/LocalFavoriteUserAssetTagsConfig.h, строка 31 · function

```
TMap<FSoftClassPath,FPerTypeFavoriteUserAssetTags> & ULocalFavoriteUserAssetTagsConfig::GetFavoriteUserAssetTagsMutable()
```

Границы Ctags · строки 31–31

```
31 Возвращает FavoriteUserAssetTagsPerClass
```

<a id="sym-1144569"></a>

## ULocalFavoriteUserAssetTagsConfig::GetFavoriteUserAssetTags

Source/Editor/UserAssetTagsEditor/Public/Config/LocalFavoriteUserAssetTagsConfig.h, строка 33 · function

```
const TMap<FSoftClassPath,FPerTypeFavoriteUserAssetTags> & ULocalFavoriteUserAssetTagsConfig::GetFavoriteUserAssetTags() const
```

Границы Ctags · строки 33–33

```
33 Возвращает FavoriteUserAssetTagsPerClass
```

<a id="sym-1144570"></a>

## ULocalFavoriteUserAssetTagsConfig::GetFavoriteUserAssetTagsForClass

Source/Editor/UserAssetTagsEditor/Public/Config/LocalFavoriteUserAssetTagsConfig.h, строка 35 · prototype

```
UE_API TSet<FName> ULocalFavoriteUserAssetTagsConfig::GetFavoriteUserAssetTagsForClass(const UClass * Class)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144195)

<a id="sym-1144571"></a>

## ULocalFavoriteUserAssetTagsConfig::ToggleFavoriteUserAssetTag

Source/Editor/UserAssetTagsEditor/Public/Config/LocalFavoriteUserAssetTagsConfig.h, строка 36 · prototype

```
UE_API void ULocalFavoriteUserAssetTagsConfig::ToggleFavoriteUserAssetTag(const UClass * Class,FName InUserAssetTag)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144196)

<a id="sym-1144572"></a>

## UTaggedAssetBrowserConfig::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UserAssetTagsEditor/Public/Config/TaggedAssetBrowserConfig.h, строка 24 · prototype

```
UTaggedAssetBrowserConfig::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPropertyChanged,const FPropertyChangedEvent &)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPropertyChanged,const FPropertyChangedEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1144573"></a>

## UTaggedAssetBrowserConfig::Get

Source/Editor/UserAssetTagsEditor/Public/Config/TaggedAssetBrowserConfig.h, строка 26 · prototype

```
UE_API UTaggedAssetBrowserConfig * UTaggedAssetBrowserConfig::Get()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144197)

<a id="sym-1144574"></a>

## UTaggedAssetBrowserConfig::Shutdown

Source/Editor/UserAssetTagsEditor/Public/Config/TaggedAssetBrowserConfig.h, строка 27 · prototype

```
UE_API void UTaggedAssetBrowserConfig::Shutdown()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144198)

<a id="sym-1144575"></a>

## UTaggedAssetBrowserConfig::HasInstance

Source/Editor/UserAssetTagsEditor/Public/Config/TaggedAssetBrowserConfig.h, строка 28 · prototype

```
UE_API bool UTaggedAssetBrowserConfig::HasInstance()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144199)

<a id="sym-1144576"></a>

## UTaggedAssetBrowserConfig::OnPropertyChanged

Source/Editor/UserAssetTagsEditor/Public/Config/TaggedAssetBrowserConfig.h, строка 30 · function

```
FOnPropertyChanged & UTaggedAssetBrowserConfig::OnPropertyChanged()
```

Границы Ctags · строки 30–30

```
30 Возвращает OnPropertyChangedDelegate
```

<a id="sym-1144577"></a>

## UTaggedAssetBrowserConfig::PostEditChangeProperty

Source/Editor/UserAssetTagsEditor/Public/Config/TaggedAssetBrowserConfig.h, строка 41 · prototype

```
UE_API void UTaggedAssetBrowserConfig::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144200)

<a id="sym-1144578"></a>

## UUserAssetTagsEditorConfig::ToggleSortByAlphabet

Source/Editor/UserAssetTagsEditor/Public/Config/UserAssetTagsEditorConfig.h, строка 43 · prototype

```
UE_API void UUserAssetTagsEditorConfig::ToggleSortByAlphabet()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144201)

<a id="sym-1144579"></a>

## UUserAssetTagsEditorConfig::ShouldSortByAlphabet

Source/Editor/UserAssetTagsEditor/Public/Config/UserAssetTagsEditorConfig.h, строка 44 · prototype

```
UE_API bool UUserAssetTagsEditorConfig::ShouldSortByAlphabet() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144202)

<a id="sym-1144580"></a>

## UUserAssetTagsEditorConfig::IsProviderEnabled

Source/Editor/UserAssetTagsEditor/Public/Config/UserAssetTagsEditorConfig.h, строка 46 · prototype

```
UE_API bool UUserAssetTagsEditorConfig::IsProviderEnabled(const UClass * ProviderClass) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144203)

<a id="sym-1144581"></a>

## UUserAssetTagsEditorConfig::ToggleProviderEnabled

Source/Editor/UserAssetTagsEditor/Public/Config/UserAssetTagsEditorConfig.h, строка 47 · prototype

```
UE_API void UUserAssetTagsEditorConfig::ToggleProviderEnabled(const UClass * ProviderClass)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144204)

<a id="sym-1144582"></a>

## UUserAssetTagsEditorConfig::GetProviderMenuType

Source/Editor/UserAssetTagsEditor/Public/Config/UserAssetTagsEditorConfig.h, строка 49 · prototype

```
UE_API EUserAssetTagProviderMenuType UUserAssetTagsEditorConfig::GetProviderMenuType(const UClass * ProviderClass) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144205)

<a id="sym-1144583"></a>

## UUserAssetTagsEditorConfig::SetProviderMenuType

Source/Editor/UserAssetTagsEditor/Public/Config/UserAssetTagsEditorConfig.h, строка 50 · prototype

```
UE_API void UUserAssetTagsEditorConfig::SetProviderMenuType(const UClass * ProviderClass,EUserAssetTagProviderMenuType InMenuType)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144206)

<a id="sym-1144584"></a>

## UUserAssetTagsEditorConfig::Get

Source/Editor/UserAssetTagsEditor/Public/Config/UserAssetTagsEditorConfig.h, строка 52 · prototype

```
UE_API UUserAssetTagsEditorConfig * UUserAssetTagsEditorConfig::Get()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144207)

<a id="sym-1144585"></a>

## UUserAssetTagsEditorConfig::Shutdown

Source/Editor/UserAssetTagsEditor/Public/Config/UserAssetTagsEditorConfig.h, строка 53 · prototype

```
UE_API void UUserAssetTagsEditorConfig::Shutdown()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144208)

<a id="sym-1144586"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::Initialize

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 27 · prototype

```
UE_API void UTaggedAssetBrowserConfigurationHierarchyViewModel::Initialize(UTaggedAssetBrowserConfiguration & InAsset)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144229)

<a id="sym-1144587"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::GetConfigurationAsset

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 28 · function

```
UTaggedAssetBrowserConfiguration * UTaggedAssetBrowserConfigurationHierarchyViewModel::GetConfigurationAsset() const
```

Возвращает результат ConfigurationAsset.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает ConfigurationAsset.Get()
```

<a id="sym-1144588"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::GetHierarchyRoot

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 30 · prototype

```
UE_API UHierarchyRoot * UTaggedAssetBrowserConfigurationHierarchyViewModel::GetHierarchyRoot() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144232)

<a id="sym-1144589"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::CreateCustomViewModelForElement

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 31 · prototype

```
UE_API TSharedPtr<FHierarchyElementViewModel> UTaggedAssetBrowserConfigurationHierarchyViewModel::CreateCustomViewModelForElement(UHierarchyElement * Element,TSharedPtr<FHierarchyElementViewModel> Parent)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144233)

<a id="sym-1144590"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::SupportsSourcePanel

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 34 · function

```
bool UTaggedAssetBrowserConfigurationHierarchyViewModel::SupportsSourcePanel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-1144591"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::GetSectionDataClass

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 37 · prototype

```
UE_API TSubclassOf<UHierarchySection> UTaggedAssetBrowserConfigurationHierarchyViewModel::GetSectionDataClass() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144234)

Комментарий исходника

```
We specify our custom section class
```

<a id="sym-1144592"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::GetCategoryDataClass

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 40 · function

```
TSubclassOf<UHierarchyCategory> UTaggedAssetBrowserConfigurationHierarchyViewModel::GetCategoryDataClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 40–40

```
40 Возвращает nullptr
```

<a id="sym-1144593"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::GetAdditionalTypesToAddInUi

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 43 · prototype

```
UE_API TArray<TSubclassOf<UHierarchyElement>> UTaggedAssetBrowserConfigurationHierarchyViewModel::GetAdditionalTypesToAddInUi() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144235)

Комментарий исходника

```
The types to add in the UI are specified here. We differentiate between standalone and extension elements.
```

<a id="sym-1144594"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::SelectRootInsteadOfNone

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 46 · function

```
bool UTaggedAssetBrowserConfigurationHierarchyViewModel::SelectRootInsteadOfNone() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-1144595"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::GetAdditionalTypesToAddInUi_Standalone

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 48 · prototype

```
UE_API TArray<TSubclassOf<UTaggedAssetBrowserFilterBase>> UTaggedAssetBrowserConfigurationHierarchyViewModel::GetAdditionalTypesToAddInUi_Standalone() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144238)

<a id="sym-1144596"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::GetAdditionalTypesToAddInUi_Extension

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 49 · prototype

```
UE_API TArray<TSubclassOf<UTaggedAssetBrowserFilterBase>> UTaggedAssetBrowserConfigurationHierarchyViewModel::GetAdditionalTypesToAddInUi_Extension() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144240)

<a id="sym-1144597"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::EmptyCache

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 51 · prototype

```
UE_API void UTaggedAssetBrowserConfigurationHierarchyViewModel::EmptyCache(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144242)

<a id="sym-1144598"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::InitializeInternal

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 54 · prototype

```
UE_API void UTaggedAssetBrowserConfigurationHierarchyViewModel::InitializeInternal()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144230)

<a id="sym-1144599"></a>

## UTaggedAssetBrowserConfigurationHierarchyViewModel::FinalizeInternal

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 55 · prototype

```
UE_API void UTaggedAssetBrowserConfigurationHierarchyViewModel::FinalizeInternal()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144231)

<a id="sym-1144600"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_Root::FFilterViewModel_Root

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 65 · function

```
UE::UserAssetTags::ViewModels::FFilterViewModel_Root::FFilterViewModel_Root(UHierarchyRoot * Root,TWeakObjectPtr<UDataHierarchyViewModelBase> ViewModel,bool bInIsForHierarchy)
```

AST · строки 65–66

```
66 Инициализирует — : FHierarchyRootViewModel(Root, ViewModel, bInIsForHierarchy)
66 Пустое тело функции.
```

<a id="sym-1144601"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_Root::CanDropOnInternal

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 70 · prototype

```
FResultWithUserFeedback UE::UserAssetTags::ViewModels::FFilterViewModel_Root::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel> DraggedElement,EItemDropZone ItemDropZone)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144243)

Комментарий исходника

```
Unlike the default implementation, our root can accept items even when another section is active.
```

<a id="sym-1144602"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_Root::GetObjectForEditing

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 72 · prototype

```
UObject * UE::UserAssetTags::ViewModels::FFilterViewModel_Root::GetObjectForEditing()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144244)

Комментарий исходника

```
If the root gets selected, we select the actual asset instead since it houses properties we want to be able to edit.
```

<a id="sym-1144603"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_Section::FFilterViewModel_Section

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 78 · prototype

```
UE::UserAssetTags::ViewModels::FFilterViewModel_Section::FFilterViewModel_Section(UTaggedAssetBrowserSection * InSection,TSharedRef<FHierarchyRootViewModel> InParent,TWeakObjectPtr<UDataHierarchyViewModelBase> ViewModel)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144246)

<a id="sym-1144604"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_Section::GetSectionImageBrush

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 80 · prototype

```
const FSlateBrush * UE::UserAssetTags::ViewModels::FFilterViewModel_Section::GetSectionImageBrush() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144247)

<a id="sym-1144605"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_Section::CanContainInternal

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 81 · prototype

```
FResultWithUserFeedback UE::UserAssetTags::ViewModels::FFilterViewModel_Section::CanContainInternal(TSubclassOf<UHierarchyElement> InHierarchyElementType)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144248)

<a id="sym-1144606"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModelBase::FFilterViewModelBase

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 87 · prototype

```
UE::UserAssetTags::ViewModels::FFilterViewModelBase::FFilterViewModelBase(UTaggedAssetBrowserFilterBase * InFilter,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UDataHierarchyViewModelBase> InHierarchyViewModel)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144249)

<a id="sym-1144607"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_All::FFilterViewModel_All

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 92 · prototype

```
UE::UserAssetTags::ViewModels::FFilterViewModel_All::FFilterViewModel_All(UTaggedAssetBrowserFilter_All * InFilter,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UDataHierarchyViewModelBase> InHierarchyViewModel)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144245)

<a id="sym-1144608"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_All::CanHaveChildren

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 94 · function

```
FResultWithUserFeedback UE::UserAssetTags::ViewModels::FFilterViewModel_All::CanHaveChildren() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–94

```
94 Возвращает true
```

<a id="sym-1144609"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTag::FFilterViewModel_UserAssetTag

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 99 · prototype

```
UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTag::FFilterViewModel_UserAssetTag(UTaggedAssetBrowserFilter_UserAssetTag * InFilter,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UDataHierarchyViewModelBase> InHierarchyViewModel)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144250)

<a id="sym-1144610"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTag::CanHaveChildren

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 101 · function

```
FResultWithUserFeedback UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTag::CanHaveChildren() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–101

```
101 Возвращает true
```

<a id="sym-1144611"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTag::CanContainInternal

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 102 · prototype

```
FResultWithUserFeedback UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTag::CanContainInternal(TSubclassOf<UHierarchyElement> InHierarchyElementType)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144251)

<a id="sym-1144612"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTag::CanRenameInternal

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 103 · function

```
bool UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTag::CanRenameInternal()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–103

```
103 Возвращает true
```

<a id="sym-1144613"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTag::RenameInternal

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 104 · prototype

```
void UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTag::RenameInternal(FName NewName)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144252)

<a id="sym-1144614"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTagCollection::FFilterViewModel_UserAssetTagCollection

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 109 · prototype

```
UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTagCollection::FFilterViewModel_UserAssetTagCollection(UTaggedAssetBrowserFilter_UserAssetTagCollection * InFilter,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UDataHierarchyViewModelBase> InHierarchyViewModel)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144253)

<a id="sym-1144615"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTagCollection::CanHaveChildren

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 111 · function

```
FResultWithUserFeedback UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTagCollection::CanHaveChildren() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 111–111

```
111 Возвращает true
```

<a id="sym-1144616"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTagCollection::CanContainInternal

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 112 · prototype

```
FResultWithUserFeedback UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTagCollection::CanContainInternal(TSubclassOf<UHierarchyElement> InHierarchyElementType)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144254)

<a id="sym-1144617"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTagCollection::CanDropOnInternal

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 113 · prototype

```
FResultWithUserFeedback UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTagCollection::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel>,EItemDropZone ItemDropZone)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144255)

<a id="sym-1144618"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTagCollection::CanRenameInternal

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 115 · function

```
bool UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTagCollection::CanRenameInternal()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 115–115

```
115 Возвращает true
```

<a id="sym-1144619"></a>

## UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTagCollection::RenameInternal

Source/Editor/UserAssetTagsEditor/Public/DataHierarchyEditor/TaggedAssetBrowserConfigurationHierarchyViewModel.h, строка 116 · prototype

```
void UE::UserAssetTags::ViewModels::FFilterViewModel_UserAssetTagCollection::RenameInternal(FName NewName)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144256)

<a id="sym-1144620"></a>

## FTaggedAssetBrowserEditorStyle::Register

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserEditorStyle.h, строка 11 · prototype

```
void FTaggedAssetBrowserEditorStyle::Register()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144261)

<a id="sym-1144621"></a>

## FTaggedAssetBrowserEditorStyle::Unregister

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserEditorStyle.h, строка 12 · prototype

```
void FTaggedAssetBrowserEditorStyle::Unregister()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144262)

<a id="sym-1144622"></a>

## FTaggedAssetBrowserEditorStyle::Shutdown

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserEditorStyle.h, строка 13 · prototype

```
void FTaggedAssetBrowserEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144263)

<a id="sym-1144623"></a>

## FTaggedAssetBrowserEditorStyle::ReloadTextures

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserEditorStyle.h, строка 16 · prototype

```
void FTaggedAssetBrowserEditorStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144266)

Комментарий исходника

```
reloads textures used by slate renderer
```

<a id="sym-1144624"></a>

## FTaggedAssetBrowserEditorStyle::Get

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserEditorStyle.h, строка 19 · prototype

```
const FTaggedAssetBrowserEditorStyle & FTaggedAssetBrowserEditorStyle::Get()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144267)

Комментарий исходника

```
@return The Slate style set for niagara editor widgets
```

<a id="sym-1144625"></a>

## FTaggedAssetBrowserEditorStyle::ReinitializeStyle

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserEditorStyle.h, строка 21 · prototype

```
void FTaggedAssetBrowserEditorStyle::ReinitializeStyle()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144268)

<a id="sym-1144626"></a>

## FTaggedAssetBrowserEditorStyle::FTaggedAssetBrowserEditorStyle

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserEditorStyle.h, строка 24 · prototype

```
FTaggedAssetBrowserEditorStyle::FTaggedAssetBrowserEditorStyle()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144264)

<a id="sym-1144627"></a>

## FTaggedAssetBrowserEditorStyle::InitStyle

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserEditorStyle.h, строка 26 · prototype

```
void FTaggedAssetBrowserEditorStyle::InitStyle()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144265)

<a id="sym-1144628"></a>

## FTaggedAssetBrowserSectionIconData::GetImageBrush

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 38 · prototype

```
const FSlateBrush * FTaggedAssetBrowserSectionIconData::GetImageBrush() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144269)

<a id="sym-1144629"></a>

## UTaggedAssetBrowserSection::UTaggedAssetBrowserSection

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 50 · prototype

```
UTaggedAssetBrowserSection::UTaggedAssetBrowserSection()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1144630"></a>

## UTaggedAssetBrowserFilter_UserAssetTag::ToString

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 77 · prototype

```
UE_API FString UTaggedAssetBrowserFilter_UserAssetTag::ToString() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144270)

<a id="sym-1144631"></a>

## UTaggedAssetBrowserFilter_UserAssetTag::GetInstanceIdentifier

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 78 · function

```
TOptional<FString> UTaggedAssetBrowserFilter_UserAssetTag::GetInstanceIdentifier() const
```

Возвращает результат ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает ToString()
```

<a id="sym-1144632"></a>

## UTaggedAssetBrowserFilter_UserAssetTag::GetIcon

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 79 · prototype

```
UE_API FSlateIcon UTaggedAssetBrowserFilter_UserAssetTag::GetIcon() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144271)

<a id="sym-1144633"></a>

## UTaggedAssetBrowserFilter_UserAssetTag::ModifyARFilterInternal

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 80 · prototype

```
UE_API void UTaggedAssetBrowserFilter_UserAssetTag::ModifyARFilterInternal(FARFilter & Filter) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144273)

<a id="sym-1144634"></a>

## UTaggedAssetBrowserFilter_UserAssetTag::ShouldFilterAssetInternal

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 81 · prototype

```
UE_API bool UTaggedAssetBrowserFilter_UserAssetTag::ShouldFilterAssetInternal(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144274)

<a id="sym-1144635"></a>

## UTaggedAssetBrowserFilter_UserAssetTag::SetUserAssetTag

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 83 · prototype

```
UE_API void UTaggedAssetBrowserFilter_UserAssetTag::SetUserAssetTag(FName InUserAssetTag)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144275)

<a id="sym-1144636"></a>

## UTaggedAssetBrowserFilter_UserAssetTag::DoesAssetHaveTag

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 84 · prototype

```
UE_API bool UTaggedAssetBrowserFilter_UserAssetTag::DoesAssetHaveTag(const FAssetData & AssetCandidate) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144272)

<a id="sym-1144637"></a>

## UTaggedAssetBrowserFilter_UserAssetTagCollection::ToString

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 99 · prototype

```
UE_API FString UTaggedAssetBrowserFilter_UserAssetTagCollection::ToString() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144276)

<a id="sym-1144638"></a>

## UTaggedAssetBrowserFilter_UserAssetTagCollection::GetInstanceIdentifier

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 100 · function

```
TOptional<FString> UTaggedAssetBrowserFilter_UserAssetTagCollection::GetInstanceIdentifier() const
```

Возвращает результат ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает ToString()
```

<a id="sym-1144639"></a>

## UTaggedAssetBrowserFilter_UserAssetTagCollection::GetTooltip

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 101 · prototype

```
UE_API FText UTaggedAssetBrowserFilter_UserAssetTagCollection::GetTooltip() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144277)

<a id="sym-1144640"></a>

## UTaggedAssetBrowserFilter_UserAssetTagCollection::GetIcon

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 102 · prototype

```
UE_API FSlateIcon UTaggedAssetBrowserFilter_UserAssetTagCollection::GetIcon() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144278)

<a id="sym-1144641"></a>

## UTaggedAssetBrowserFilter_UserAssetTagCollection::CreateAdditionalWidgets

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 103 · prototype

```
UE_API void UTaggedAssetBrowserFilter_UserAssetTagCollection::CreateAdditionalWidgets(TSharedPtr<SHorizontalBox> ExtensionBox)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144279)

<a id="sym-1144642"></a>

## UTaggedAssetBrowserFilter_UserAssetTagCollection::ModifyARFilterInternal

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 105 · prototype

```
UE_API void UTaggedAssetBrowserFilter_UserAssetTagCollection::ModifyARFilterInternal(FARFilter & Filter) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144280)

<a id="sym-1144643"></a>

## UTaggedAssetBrowserFilter_UserAssetTagCollection::ShouldFilterAssetInternal

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 106 · prototype

```
UE_API bool UTaggedAssetBrowserFilter_UserAssetTagCollection::ShouldFilterAssetInternal(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144281)

<a id="sym-1144644"></a>

## UTaggedAssetBrowserFilter_UserAssetTagCollection::SetCollectionName

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 108 · prototype

```
UE_API void UTaggedAssetBrowserFilter_UserAssetTagCollection::SetCollectionName(FName InName)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144285)

<a id="sym-1144645"></a>

## UTaggedAssetBrowserFilter_UserAssetTagCollection::GetContainedChildrenNumberText

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 118 · prototype

```
UE_API FText UTaggedAssetBrowserFilter_UserAssetTagCollection::GetContainedChildrenNumberText() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144282)

<a id="sym-1144646"></a>

## UTaggedAssetBrowserFilter_UserAssetTagCollection::GetContainedChildrenNumberTextVisibility

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 119 · prototype

```
UE_API EVisibility UTaggedAssetBrowserFilter_UserAssetTagCollection::GetContainedChildrenNumberTextVisibility() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144283)

<a id="sym-1144647"></a>

## UTaggedAssetBrowserFilter_UserAssetTagCollection::GetContainedChildrenNumberTooltip

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 120 · prototype

```
UE_API FText UTaggedAssetBrowserFilter_UserAssetTagCollection::GetContainedChildrenNumberTooltip() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144284)

<a id="sym-1144648"></a>

## UTaggedAssetBrowserFilter_Recent::InitializeInternal

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 131 · prototype

```
UE_API void UTaggedAssetBrowserFilter_Recent::InitializeInternal(const FTaggedAssetBrowserContext & InContext)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144286)

<a id="sym-1144649"></a>

## UTaggedAssetBrowserFilter_Recent::ShouldFilterAssetInternal

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 132 · prototype

```
UE_API bool UTaggedAssetBrowserFilter_Recent::ShouldFilterAssetInternal(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144287)

<a id="sym-1144650"></a>

## UTaggedAssetBrowserFilter_Recent::GetIcon

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 133 · prototype

```
UE_API FSlateIcon UTaggedAssetBrowserFilter_Recent::GetIcon() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144288)

<a id="sym-1144651"></a>

## UTaggedAssetBrowserFilter_Recent::IsAssetRecent

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 135 · prototype

```
UE_API bool UTaggedAssetBrowserFilter_Recent::IsAssetRecent(const FAssetData & AssetCandidate) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144289)

<a id="sym-1144652"></a>

## UTaggedAssetBrowserFilter_Directories::ToString

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 148 · prototype

```
UE_API FString UTaggedAssetBrowserFilter_Directories::ToString() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144290)

<a id="sym-1144653"></a>

## UTaggedAssetBrowserFilter_Directories::GetInstanceIdentifier

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 149 · function

```
TOptional<FString> UTaggedAssetBrowserFilter_Directories::GetInstanceIdentifier() const
```

Возвращает результат ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает ToString()
```

<a id="sym-1144654"></a>

## UTaggedAssetBrowserFilter_Directories::ModifyARFilterInternal

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 150 · prototype

```
UE_API void UTaggedAssetBrowserFilter_Directories::ModifyARFilterInternal(FARFilter & Filter) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144291)

<a id="sym-1144655"></a>

## UTaggedAssetBrowserFilter_Directories::GetTooltip

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 151 · prototype

```
UE_API FText UTaggedAssetBrowserFilter_Directories::GetTooltip() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144293)

<a id="sym-1144656"></a>

## UTaggedAssetBrowserFilter_Directories::GetIcon

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 152 · prototype

```
UE_API FSlateIcon UTaggedAssetBrowserFilter_Directories::GetIcon() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144294)

<a id="sym-1144657"></a>

## UTaggedAssetBrowserFilter_Class::ToString

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 170 · prototype

```
UE_API FString UTaggedAssetBrowserFilter_Class::ToString() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144295)

<a id="sym-1144658"></a>

## UTaggedAssetBrowserFilter_Class::GetInstanceIdentifier

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 171 · function

```
TOptional<FString> UTaggedAssetBrowserFilter_Class::GetInstanceIdentifier() const
```

Возвращает результат ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает ToString()
```

<a id="sym-1144659"></a>

## UTaggedAssetBrowserFilter_Class::GetTooltip

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 172 · prototype

```
UE_API FText UTaggedAssetBrowserFilter_Class::GetTooltip() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144296)

<a id="sym-1144660"></a>

## UTaggedAssetBrowserFilter_Class::GetIcon

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 173 · prototype

```
UE_API FSlateIcon UTaggedAssetBrowserFilter_Class::GetIcon() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144297)

<a id="sym-1144661"></a>

## UTaggedAssetBrowserFilter_Class::ModifyARFilterInternal

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserFilters/TaggedAssetBrowser_CommonFilters.h, строка 175 · prototype

```
UE_API void UTaggedAssetBrowserFilter_Class::ModifyARFilterInternal(FARFilter & Filter) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144298)

<a id="sym-1144662"></a>

## FTaggedAssetBrowserContext::DECLARE_DELEGATE_RetVal

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserMenuFilters.h, строка 14 · prototype

```
FTaggedAssetBrowserContext::DECLARE_DELEGATE_RetVal(const class UTaggedAssetBrowserSection *,FOnGetActiveSection)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (const class UTaggedAssetBrowserSection *,FOnGetActiveSection). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1144663"></a>

## UTaggedAssetBrowserFilterBase::IsExtensionFilter

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserMenuFilters.h, строка 80 · prototype

```
bool UTaggedAssetBrowserFilterBase::IsExtensionFilter() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144303)

Комментарий исходника

```
Check outer for if we are a filter in an extension config
```

<a id="sym-1144664"></a>

## UTaggedAssetBrowserFilterBase::Initialize

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserMenuFilters.h, строка 84 · prototype

```
UE_API void UTaggedAssetBrowserFilterBase::Initialize(const FTaggedAssetBrowserContext & InContext)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144304)

Комментарий исходника

```
The filter has a chance to initialize itself with contextual data to actually work.
```

<a id="sym-1144665"></a>

## UTaggedAssetBrowserFilterBase::GetIdentifier

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserMenuFilters.h, строка 86 · prototype

```
UE_API FName UTaggedAssetBrowserFilterBase::GetIdentifier() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144299)

<a id="sym-1144666"></a>

## UTaggedAssetBrowserFilterBase::ToString

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserMenuFilters.h, строка 89 · function

```
FString UTaggedAssetBrowserFilterBase::ToString() const
```

AST · строки 89–89

```
89 Возвращает GetClass()->GetDisplayNameText().ToString()
```

<a id="sym-1144667"></a>

## UTaggedAssetBrowserFilterBase::GetTooltip

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserMenuFilters.h, строка 91 · function

```
FText UTaggedAssetBrowserFilterBase::GetTooltip() const
```

AST · строки 91–91

```
91 Возвращает GetClass()->GetToolTipText()
```

<a id="sym-1144668"></a>

## UTaggedAssetBrowserFilterBase::GetIcon

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserMenuFilters.h, строка 93 · prototype

```
UE_API FSlateIcon UTaggedAssetBrowserFilterBase::GetIcon() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144305)

Комментарий исходника

```
The optional icon to display for this filter.
```

<a id="sym-1144669"></a>

## UTaggedAssetBrowserFilterBase::CreateAdditionalWidgets

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserMenuFilters.h, строка 95 · function

```
void UTaggedAssetBrowserFilterBase::CreateAdditionalWidgets(TSharedPtr<SHorizontalBox> ExtensionBox)
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1144670"></a>

## UTaggedAssetBrowserFilterBase::GetIconBrush

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserMenuFilters.h, строка 97 · prototype

```
UE_API const FSlateBrush * UTaggedAssetBrowserFilterBase::GetIconBrush() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144306)

<a id="sym-1144671"></a>

## UTaggedAssetBrowserFilterBase::ModifyARFilter

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserMenuFilters.h, строка 100 · prototype

```
UE_API void UTaggedAssetBrowserFilterBase::ModifyARFilter(FARFilter & Filter) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144301)

Комментарий исходника

```
How this filter should modify the AR filter, when selected.
```

<a id="sym-1144672"></a>

## UTaggedAssetBrowserFilterBase::ShouldFilterAsset

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserMenuFilters.h, строка 102 · prototype

```
UE_API bool UTaggedAssetBrowserFilterBase::ShouldFilterAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144302)

Комментарий исходника

```
An additional check for each asset that passes the AR filter.
```

<a id="sym-1144673"></a>

## UTaggedAssetBrowserFilterBase::DoesFilterMatchTextQuery

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserMenuFilters.h, строка 105 · prototype

```
UE_API bool UTaggedAssetBrowserFilterBase::DoesFilterMatchTextQuery(const FText & Text)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144307)

Комментарий исходника

```
Used for search purposes. Override this to add your own implementation for your custom filter.
```

<a id="sym-1144674"></a>

## UTaggedAssetBrowserFilterBase::IsSelectedFilter

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserMenuFilters.h, строка 108 · prototype

```
UE_API bool UTaggedAssetBrowserFilterBase::IsSelectedFilter() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144300)

Комментарий исходника

```
If this filter is selected in the Tagged Asset Browser.
```

<a id="sym-1144675"></a>

## UTaggedAssetBrowserFilterBase::InitializeInternal

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserMenuFilters.h, строка 111 · function

```
void UTaggedAssetBrowserFilterBase::InitializeInternal(const FTaggedAssetBrowserContext & InContext)
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1144676"></a>

## UTaggedAssetBrowserFilterBase::GetInstanceIdentifier

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserMenuFilters.h, строка 114 · function

```
TOptional<FString> UTaggedAssetBrowserFilterBase::GetInstanceIdentifier() const
```

AST · строки 114–114

```
114 Возвращает TOptional<FString>()
```

<a id="sym-1144677"></a>

## UTaggedAssetBrowserFilterBase::ModifyARFilterInternal

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserMenuFilters.h, строка 117 · function

```
void UTaggedAssetBrowserFilterBase::ModifyARFilterInternal(FARFilter & Filter) const
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-1144678"></a>

## UTaggedAssetBrowserFilterBase::ShouldFilterAssetInternal

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserMenuFilters.h, строка 119 · function

```
bool UTaggedAssetBrowserFilterBase::ShouldFilterAssetInternal(const FAssetData & InAssetData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 119–119

```
119 Возвращает false
```

<a id="sym-1144679"></a>

## GetTypeHash

Source/Editor/UserAssetTagsEditor/Public/TaggedAssetBrowserMenuFilters.h, строка 126 · prototype

```
uint32 GetTypeHash(const UTaggedAssetBrowserFilterBase & Filter)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144308)

<a id="sym-1144680"></a>

## UE::UserAssetTags::HasUserAssetTag

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagEditorUtilities.h, строка 23 · prototype

```
UE_API bool UE::UserAssetTags::HasUserAssetTag(UObject * Object,FName UserAssetTag)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144313)

<a id="sym-1144681"></a>

## UE::UserAssetTags::HasUserAssetTag

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagEditorUtilities.h, строка 24 · prototype

```
UE_API bool UE::UserAssetTags::HasUserAssetTag(const FAssetData & InAssetData,FName UserAssetTag)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144312)

<a id="sym-1144682"></a>

## UE::UserAssetTags::AddUserAssetTag

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagEditorUtilities.h, строка 26 · prototype

```
UE_API void UE::UserAssetTags::AddUserAssetTag(UObject * Object,FName UserAssetTag)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144314)

<a id="sym-1144683"></a>

## UE::UserAssetTags::RemoveUserAssetTag

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagEditorUtilities.h, строка 27 · prototype

```
UE_API bool UE::UserAssetTags::RemoveUserAssetTag(UObject * Object,FName UserAssetTag)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144315)

<a id="sym-1144684"></a>

## UE::UserAssetTags::GetUserAssetTagsForObject

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagEditorUtilities.h, строка 30 · prototype

```
UE_API TArray<FName> UE::UserAssetTags::GetUserAssetTagsForObject(const UObject * InObject,bool bWithPrefix=false)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144310)

Комментарий исходника

```
Querying all user asset tags is relatively slow since we construct the list of tags by parsing prefixes.
```

<a id="sym-1144685"></a>

## UE::UserAssetTags::GetUserAssetTagsForAssetData

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagEditorUtilities.h, строка 31 · prototype

```
UE_API TArray<FName> UE::UserAssetTags::GetUserAssetTagsForAssetData(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144309)

<a id="sym-1144686"></a>

## UE::UserAssetTags::GetUserAssetTagsFromMetaData

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagEditorUtilities.h, строка 32 · prototype

```
UE_API TArray<FName> UE::UserAssetTags::GetUserAssetTagsFromMetaData(const FMetaData & MetaData,bool bWithPrefix=false)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144311)

<a id="sym-1144687"></a>

## UE::UserAssetTags::GetUATPrefixedTag

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagEditorUtilities.h, строка 41 · prototype

```
FName UE::UserAssetTags::GetUATPrefixedTag(FName InUserAssetTag)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144316)

Комментарий исходника

```
Ensures the User Asset Tag is properly prefixed.
```

<a id="sym-1144688"></a>

## UE::UserAssetTags::GetUATWithoutPrefix

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagEditorUtilities.h, строка 44 · prototype

```
FName UE::UserAssetTags::GetUATWithoutPrefix(FName InUserAssetTag)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144317)

Комментарий исходника

```
Ensures the User Asset Tag is without prefix.
```

<a id="sym-1144689"></a>

## UE::UserAssetTags::SummonUserAssetTagsEditor

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagEditorUtilities.h, строка 47 · prototype

```
void UE::UserAssetTags::SummonUserAssetTagsEditor()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144318)

Комментарий исходника

```
Summons the user asset tags editor by invoking its tab.
```

<a id="sym-1144690"></a>

## UE::UserAssetTags::FindStandaloneConfigurationForExtension

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagEditorUtilities.h, строка 50 · prototype

```
TArray<FAssetData> UE::UserAssetTags::FindStandaloneConfigurationForExtension(const UTaggedAssetBrowserConfiguration * InExtensionAsset)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144319)

Комментарий исходника

```
Helper function to find the matching standalone configuration asset for a given extension asset.
```

<a id="sym-1144691"></a>

## UE::UserAssetTags::FindAllStandaloneConfigurationAssetProfileNames

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagEditorUtilities.h, строка 53 · prototype

```
TArray<FName> UE::UserAssetTags::FindAllStandaloneConfigurationAssetProfileNames()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144320)

Комментарий исходника

```
Helper function to find all profile names for standalone configuration assets.
```

<a id="sym-1144692"></a>

## UE::UserAssetTags::Menus::RegisterMenusAndProfiles

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagMenuHelpers.h, строка 13 · prototype

```
void UE::UserAssetTags::Menus::RegisterMenusAndProfiles()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144323)

<a id="sym-1144693"></a>

## UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagMenuHelpers.h, строка 16 · prototype

```
void UE::UserAssetTags::Menus::RegisterDefaultTaggedAssetBrowserViewOptionsProfile()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144325)

Комментарий исходника

```
Registers a runtime profile for the AssetViewOptions under the name "TaggedAssetBrowser" to hide entries we don't need to display
```

<a id="sym-1144694"></a>

## UE::UserAssetTags::Menus::ExtendContentBrowserAssetContextMenu

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagMenuHelpers.h, строка 19 · prototype

```
void UE::UserAssetTags::Menus::ExtendContentBrowserAssetContextMenu()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144336)

Комментарий исходника

```
Extends the Content Browser context menu by adding the ManageTags UI action.
```

<a id="sym-1144695"></a>

## UE::UserAssetTags::Menus::GatherInfoAboutTags

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagMenuHelpers.h, строка 30 · prototype

```
FMultipleAssetsTagInfo UE::UserAssetTags::Menus::GatherInfoAboutTags(const TArray<FAssetData> & Assets)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144337)

<a id="sym-1144696"></a>

## UE::UserAssetTags::Menus::DetermineInfoText

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagMenuHelpers.h, строка 31 · prototype

```
TOptional<FText> UE::UserAssetTags::Menus::DetermineInfoText(const FMultipleAssetsTagSingleTagInfo & SingleTagInfo,const FMultipleAssetsTagInfo & TotalInfo)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144338)

<a id="sym-1144697"></a>

## UE::UserAssetTags::Menus::AddTagsToAssets

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagMenuHelpers.h, строка 33 · prototype

```
void UE::UserAssetTags::Menus::AddTagsToAssets(FName InUserAssetTag,const TArray<FAssetData> & InAssetData)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144339)

<a id="sym-1144698"></a>

## UE::UserAssetTags::Menus::RemoveTagsFromAssets

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagMenuHelpers.h, строка 34 · prototype

```
void UE::UserAssetTags::Menus::RemoveTagsFromAssets(FName InUserAssetTag,const TArray<FAssetData> & InAssetData)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144340)

<a id="sym-1144699"></a>

## UE::UserAssetTags::Menus::DetermineTagUIStatus

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagMenuHelpers.h, строка 36 · prototype

```
ECheckBoxState UE::UserAssetTags::Menus::DetermineTagUIStatus(FName InUserAssetTag,const TArray<FAssetData> & InAssetData)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144341)

<a id="sym-1144700"></a>

## UUserAssetTagProvider::FResultWithUserFeedback::FResultWithUserFeedback

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagProvider.h, строка 36 · function

```
UUserAssetTagProvider::FResultWithUserFeedback::FResultWithUserFeedback(bool bInCanPerform)
```

AST · строки 36–36

```
36 Инициализирует — : bResult(bInCanPerform)
36 Пустое тело функции.
```

<a id="sym-1144701"></a>

## UUserAssetTagProvider::FResultWithUserFeedback::operator ==

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagProvider.h, строка 42 · function

```
bool UUserAssetTagProvider::FResultWithUserFeedback::operator ==(const bool & bOther) const
```

Результат определяет оператор == для левого операнда bResult и правого операнда bOther.

AST · строки 42–45

```
44 Возвращает bResult == bOther
```

<a id="sym-1144702"></a>

## UUserAssetTagProvider::FResultWithUserFeedback::operator !=

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagProvider.h, строка 47 · function

```
bool UUserAssetTagProvider::FResultWithUserFeedback::operator !=(const bool & bOther) const
```

AST · строки 47–50

```
49 Возвращает !(*this==bOther)
```

<a id="sym-1144703"></a>

## UUserAssetTagProvider::GetDisplayNameText

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagProvider.h, строка 61 · prototype

```
UE_API FText UUserAssetTagProvider::GetDisplayNameText(const UUserAssetTagEditorContext * Context) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144342)

Комментарий исходника

```
By default we return the class display name text.
```

<a id="sym-1144704"></a>

## UUserAssetTagProvider::GetToolTipText

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagProvider.h, строка 63 · prototype

```
UE_API FText UUserAssetTagProvider::GetToolTipText(const UUserAssetTagEditorContext * Context) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144343)

Комментарий исходника

```
By default we return the class tooltip text.
```

<a id="sym-1144705"></a>

## UUserAssetTagProvider::GetSuggestedUserAssetTags

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagProvider.h, строка 66 · function

```
TSet<FName> UUserAssetTagProvider::GetSuggestedUserAssetTags(const UUserAssetTagEditorContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 66–69

```
69 Возвращает true
```

<a id="sym-1144706"></a>

## UUserAssetTagProvider::IsValid

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagProvider.h, строка 72 · function

```
FResultWithUserFeedback UUserAssetTagProvider::IsValid(const UUserAssetTagEditorContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–72

```
72 Возвращает true
```

<a id="sym-1144707"></a>

## UUserAssetTagProvider::GetMenuTypeByDefault

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagProvider.h, строка 76 · function

```
EUserAssetTagProviderMenuType UUserAssetTagProvider::GetMenuTypeByDefault() const
```

AST · строки 76–76

```
76 Возвращает EUserAssetTagProviderMenuType::Section
```

<a id="sym-1144708"></a>

## UUserAssetTagProvider::AddAdditionalSuggestedWidgets

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagProvider.h, строка 79 · function

```
TSharedPtr<SWidget> UUserAssetTagProvider::AddAdditionalSuggestedWidgets(FName UserAssetTag,const UUserAssetTagEditorContext * Context) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 79–79

```
79 Возвращает nullptr
```

<a id="sym-1144709"></a>

## UUserAssetTagProvider::AddAdditionalOwnedTagWidgets

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagProvider.h, строка 82 · function

```
TSharedPtr<SWidget> UUserAssetTagProvider::AddAdditionalOwnedTagWidgets(FName UserAssetTag,const UUserAssetTagEditorContext * Context) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 82–82

```
82 Возвращает nullptr
```

<a id="sym-1144710"></a>

## UUserAssetTagProvider::AddToolbarMenuEntries

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagProvider.h, строка 85 · function

```
void UUserAssetTagProvider::AddToolbarMenuEntries(class UToolMenu * DynamicMenu,const UUserAssetTagEditorContext * Context) const
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1144711"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagsEditorModule.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogUserAssetTags,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1144712"></a>

## FUserAssetTagsEditorModule::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagsEditorModule.h, строка 22 · prototype

```
FUserAssetTagsEditorModule::DECLARE_DELEGATE_RetVal_ThreeParams(TSharedPtr<FHierarchyElementViewModel>,FOnGetViewModelFactory,UHierarchyElement * Element,TSharedPtr<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UDataHierarchyViewModelBase> InViewModel)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<FHierarchyElementViewModel>,FOnGetViewModelFactory,UHierarchyElement * Element,TSharedPtr<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UDataHierarchyViewModelBase> InViewModel). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1144713"></a>

## FUserAssetTagsEditorModule::FUserAssetTagsEditorModule

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagsEditorModule.h, строка 24 · prototype

```
UE_API FUserAssetTagsEditorModule::FUserAssetTagsEditorModule()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144373)

<a id="sym-1144714"></a>

## FUserAssetTagsEditorModule::~FUserAssetTagsEditorModule

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagsEditorModule.h, строка 25 · prototype

```
UE_API FUserAssetTagsEditorModule::~FUserAssetTagsEditorModule()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144374)

<a id="sym-1144715"></a>

## FUserAssetTagsEditorModule::Get

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagsEditorModule.h, строка 27 · prototype

```
UE_API FUserAssetTagsEditorModule & FUserAssetTagsEditorModule::Get()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144379)

<a id="sym-1144716"></a>

## FUserAssetTagsEditorModule::StartupModule

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagsEditorModule.h, строка 29 · prototype

```
UE_API void FUserAssetTagsEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144375)

<a id="sym-1144717"></a>

## FUserAssetTagsEditorModule::ShutdownModule

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagsEditorModule.h, строка 30 · prototype

```
UE_API void FUserAssetTagsEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144378)

<a id="sym-1144718"></a>

## FUserAssetTagsEditorModule::RegisterConfigurationHierarchyElementViewModel

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagsEditorModule.h, строка 33 · prototype

```
UE_API void FUserAssetTagsEditorModule::RegisterConfigurationHierarchyElementViewModel(TSubclassOf<UHierarchyElement> FilterType,FOnGetViewModelFactory InFactory)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144380)

Комментарий исходника

```
To register a custom view model for display in the Tagged Asset Browser.
```

<a id="sym-1144719"></a>

## FUserAssetTagsEditorModule::UnregisterConfigurationHierarchyElementViewModel

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagsEditorModule.h, строка 34 · prototype

```
UE_API void FUserAssetTagsEditorModule::UnregisterConfigurationHierarchyElementViewModel(TSubclassOf<UHierarchyElement> FilterType)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144381)

<a id="sym-1144720"></a>

## FUserAssetTagsEditorModule::GetConfigurationHierarchyViewModelFactories

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagsEditorModule.h, строка 35 · function

```
const TMap<TSubclassOf<UHierarchyElement>,FOnGetViewModelFactory> & FUserAssetTagsEditorModule::GetConfigurationHierarchyViewModelFactories() const
```

Границы Ctags · строки 35–35

```
35 Возвращает ConfigurationHierarchyViewModelFactories
```

<a id="sym-1144721"></a>

## FUserAssetTagsEditorModule::RegisterDefaultConfigurationHierarchyElementViewModels

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagsEditorModule.h, строка 39 · prototype

```
UE_API void FUserAssetTagsEditorModule::RegisterDefaultConfigurationHierarchyElementViewModels()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144382)

<a id="sym-1144722"></a>

## FUserAssetTagsEditorModule::RegisterDetailsCustomizations

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagsEditorModule.h, строка 40 · prototype

```
UE_API void FUserAssetTagsEditorModule::RegisterDetailsCustomizations()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144389)

<a id="sym-1144723"></a>

## FUserAssetTagsEditorModule::OnRegisterCommandList

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagsEditorModule.h, строка 43 · prototype

```
UE_API void FUserAssetTagsEditorModule::OnRegisterCommandList(FName ContextName,TSharedRef<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144390)

Комментарий исходника

```
We extend the Content Browser command list so that the shortcut works.
```

<a id="sym-1144724"></a>

## FUserAssetTagsEditorModule::SpawnUserAssetTagsEditorNomadTab

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagsEditorModule.h, строка 45 · prototype

```
UE_API TSharedRef<SDockTab> FUserAssetTagsEditorModule::SpawnUserAssetTagsEditorNomadTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144391)

<a id="sym-1144725"></a>

## FUserAssetTagsEditorModule::GetAssetRegistryTagsFromUserAssetTags

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagsEditorModule.h, строка 47 · prototype

```
UE_API void FUserAssetTagsEditorModule::GetAssetRegistryTagsFromUserAssetTags(FAssetRegistryTagsContext AssetRegistryTagsContext)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144392)

<a id="sym-1144726"></a>

## FUserAssetTagsEditorModule::TransferUserAssetTagsFromOldPackageToNewPackage

Source/Editor/UserAssetTagsEditor/Public/UserAssetTagsEditorModule.h, строка 48 · prototype

```
UE_API void FUserAssetTagsEditorModule::TransferUserAssetTagsFromOldPackageToNewPackage(const FMetaData & OldMetaData,FMetaData & NewMetaData,const UPackage * OldPackage,UPackage * NewPackage)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144393)

<a id="sym-1144727"></a>

## FTaggedAssetBrowserCustomTabInfo::FTaggedAssetBrowserCustomTabInfo

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 29 · function

```
FTaggedAssetBrowserCustomTabInfo::FTaggedAssetBrowserCustomTabInfo()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1144728"></a>

## FDefaultDetailsTabConfiguration::FDefaultDetailsTabConfiguration

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 46 · function

```
FDefaultDetailsTabConfiguration::FDefaultDetailsTabConfiguration()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1144729"></a>

## STaggedAssetBrowser::SLATE_BEGIN_ARGS

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 70 · function

```
STaggedAssetBrowser::SLATE_BEGIN_ARGS(STaggedAssetBrowser)
```

AST · строки 70–74

```
71 Инициализирует — : _RecentAndFavoritesList(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->GetRecentlyOpenedAssets()) , _AssetSelectionMode(ESelectionMode::Single)
73 Пустое тело функции.
```

<a id="sym-1144730"></a>

## STaggedAssetBrowser::SLATE_ARGUMENT

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 76 · prototype

```
STaggedAssetBrowser::SLATE_ARGUMENT(TArray<UClass * >,AvailableClasses)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The asset types to display.
```

<a id="sym-1144731"></a>

## STaggedAssetBrowser::STaggedAssetBrowser

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 133 · prototype

```
UE_API STaggedAssetBrowser::STaggedAssetBrowser()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144395)

<a id="sym-1144732"></a>

## STaggedAssetBrowser::~STaggedAssetBrowser

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 134 · prototype

```
UE_API STaggedAssetBrowser::~STaggedAssetBrowser()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144396)

<a id="sym-1144733"></a>

## STaggedAssetBrowser::RefreshBackendFilter

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 136 · prototype

```
UE_API void STaggedAssetBrowser::RefreshBackendFilter() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144414)

<a id="sym-1144734"></a>

## STaggedAssetBrowser::GetSelectedAssets

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 138 · prototype

```
UE_API TArray<FAssetData> STaggedAssetBrowser::GetSelectedAssets() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144445)

<a id="sym-1144735"></a>

## STaggedAssetBrowser::GetDisplayedAssetTypes

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 140 · prototype

```
UE_API TArray<UClass * > STaggedAssetBrowser::GetDisplayedAssetTypes() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144397)

<a id="sym-1144736"></a>

## STaggedAssetBrowser::GetFavoritesListAttribute

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 142 · prototype

```
UE_API TAttribute<const FMainMRUFavoritesList * > STaggedAssetBrowser::GetFavoritesListAttribute() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144398)

<a id="sym-1144737"></a>

## STaggedAssetBrowser::GetActiveSection

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 145 · prototype

```
UE_API const UTaggedAssetBrowserSection * STaggedAssetBrowser::GetActiveSection() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144432)

Комментарий исходника

```
Returns the currently active section, or nullptr if no section is active.
```

<a id="sym-1144738"></a>

## STaggedAssetBrowser::GetAssetPicker

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 148 · prototype

```
UE_API TSharedPtr<SAssetPicker> STaggedAssetBrowser::GetAssetPicker() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144399)

Комментарий исходника

```
Returns the asset picker widget inside this browser, if it exists
```

<a id="sym-1144739"></a>

## STaggedAssetBrowser::GetSelectedPrimaryFilters

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 151 · prototype

```
UE_API TArray<const UTaggedAssetBrowserFilterBase * > STaggedAssetBrowser::GetSelectedPrimaryFilters() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144433)

Комментарий исходника

```
Returns the currently selected primary filter items.
```

<a id="sym-1144740"></a>

## STaggedAssetBrowser::GetAllPrimaryFilters

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 154 · prototype

```
UE_API TArray<const UTaggedAssetBrowserFilterBase * > STaggedAssetBrowser::GetAllPrimaryFilters() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144436)

Комментарий исходника

```
Returns all primary filter items in the current section, regardless of selection.
```

<a id="sym-1144741"></a>

## STaggedAssetBrowser::InitializeValues

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 157 · prototype

```
void STaggedAssetBrowser::InitializeValues()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144400)

<a id="sym-1144742"></a>

## STaggedAssetBrowser::RefreshPrimaryFilterRootItems

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 159 · prototype

```
void STaggedAssetBrowser::RefreshPrimaryFilterRootItems(bool bRefreshWidget=true)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144402)

<a id="sym-1144743"></a>

## STaggedAssetBrowser::ApplyFilterExtensions

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 161 · prototype

```
void STaggedAssetBrowser::ApplyFilterExtensions()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144404)

<a id="sym-1144744"></a>

## STaggedAssetBrowser::InitAssetContextMenu

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 163 · prototype

```
void STaggedAssetBrowser::InitAssetContextMenu()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144406)

<a id="sym-1144745"></a>

## STaggedAssetBrowser::CheckValidSetup

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 164 · prototype

```
void STaggedAssetBrowser::CheckValidSetup() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144410)

<a id="sym-1144746"></a>

## STaggedAssetBrowser::CreateCurrentBackendFilter

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 167 · prototype

```
FARFilter STaggedAssetBrowser::CreateCurrentBackendFilter() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144411)

Комментарий исходника

```
This function should take into account all the different widgets states that could affect the FARFilter.
```

<a id="sym-1144747"></a>

## STaggedAssetBrowser::ShouldFilterAsset

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 169 · prototype

```
bool STaggedAssetBrowser::ShouldFilterAsset(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144412)

<a id="sym-1144748"></a>

## STaggedAssetBrowser::NeedsCustomTabArea

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 170 · prototype

```
bool STaggedAssetBrowser::NeedsCustomTabArea() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144413)

<a id="sym-1144749"></a>

## STaggedAssetBrowser::PopulateSectionsSlot

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 172 · prototype

```
void STaggedAssetBrowser::PopulateSectionsSlot()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144415)

<a id="sym-1144750"></a>

## STaggedAssetBrowser::PopulatePrimaryFiltersSlot

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 173 · prototype

```
void STaggedAssetBrowser::PopulatePrimaryFiltersSlot()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144416)

<a id="sym-1144751"></a>

## STaggedAssetBrowser::PopulateAssetBrowserSplitterSlot

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 174 · prototype

```
void STaggedAssetBrowser::PopulateAssetBrowserSplitterSlot()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144417)

<a id="sym-1144752"></a>

## STaggedAssetBrowser::PopulateAssetBrowserContentSlot

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 175 · prototype

```
void STaggedAssetBrowser::PopulateAssetBrowserContentSlot()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144418)

<a id="sym-1144753"></a>

## STaggedAssetBrowser::PopulateCustomTabsSlot

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 176 · prototype

```
void STaggedAssetBrowser::PopulateCustomTabsSlot()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144419)

<a id="sym-1144754"></a>

## STaggedAssetBrowser::OnPrimaryFiltersSlotResized

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 178 · prototype

```
void STaggedAssetBrowser::OnPrimaryFiltersSlotResized(float InSize)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144423)

<a id="sym-1144755"></a>

## STaggedAssetBrowser::OnGetPrimaryFiltersSlotMinSize

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 179 · prototype

```
float STaggedAssetBrowser::OnGetPrimaryFiltersSlotMinSize() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144424)

<a id="sym-1144756"></a>

## STaggedAssetBrowser::OnGetPrimaryFiltersSlotSizeValue

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 180 · prototype

```
float STaggedAssetBrowser::OnGetPrimaryFiltersSlotSizeValue() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144425)

<a id="sym-1144757"></a>

## STaggedAssetBrowser::InitializeFilters

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 183 · prototype

```
void STaggedAssetBrowser::InitializeFilters()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144426)

Комментарий исходника

```
We initialize the duplicated filters contained in the filter root of the asset so that the filters have context available.
```

<a id="sym-1144758"></a>

## STaggedAssetBrowser::OnFilterChanged

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 187 · prototype

```
void STaggedAssetBrowser::OnFilterChanged() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144427)

Комментарий исходника

```
This has to be called whenever any kind of filtering changes and refreshes the actual asset view
```

<a id="sym-1144759"></a>

## STaggedAssetBrowser::FFilterPath::GetEntry

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 193 · function

```
TWeakObjectPtr<UHierarchyElement> STaggedAssetBrowser::FFilterPath::GetEntry() const
```

AST · строки 193–203

```
195 Объявляет — TWeakObjectPtr<UHierarchyElement> Entry = nullptr;
197 Если (Path.Num() > 0)
199   Записывает в Entry значение Path[Path.Num() - 1]
202 Возвращает Entry
```

<a id="sym-1144760"></a>

## STaggedAssetBrowser::FFilterPath::operator ==

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 205 · function

```
bool STaggedAssetBrowser::FFilterPath::operator ==(const FFilterPath & Item) const
```

Результат определяет оператор == для левого операнда Path и правого операнда Item.Path.

AST · строки 205–208

```
207 Возвращает Path == Item.Path
```

<a id="sym-1144761"></a>

## STaggedAssetBrowser::OnFilterSearchTextChanged

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 212 · prototype

```
void STaggedAssetBrowser::OnFilterSearchTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144438)

Комментарий исходника

```
Search functionality
```

<a id="sym-1144762"></a>

## STaggedAssetBrowser::OnSearchButtonClicked

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 213 · prototype

```
void STaggedAssetBrowser::OnSearchButtonClicked(SSearchBox::SearchDirection SearchDirection)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144439)

<a id="sym-1144763"></a>

## STaggedAssetBrowser::OnFilterSearchTextCommitted

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 214 · prototype

```
void STaggedAssetBrowser::OnFilterSearchTextCommitted(const FText & Text,ETextCommit::Type Arg)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144440)

<a id="sym-1144764"></a>

## STaggedAssetBrowser::GetSearchResultData

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 215 · prototype

```
TOptional<SSearchBox::FSearchResultData> STaggedAssetBrowser::GetSearchResultData() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144441)

<a id="sym-1144765"></a>

## STaggedAssetBrowser::GenerateSearchItems

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 216 · prototype

```
void STaggedAssetBrowser::GenerateSearchItems(TWeakObjectPtr<UHierarchyElement> Root,TArray<TWeakObjectPtr<UHierarchyElement>> ParentChain,TArray<FFilterPath> & OutSearchItems) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144437)

<a id="sym-1144766"></a>

## STaggedAssetBrowser::ExpandPrimaryFilterSearchResults

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 217 · prototype

```
void STaggedAssetBrowser::ExpandPrimaryFilterSearchResults()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144428)

<a id="sym-1144767"></a>

## STaggedAssetBrowser::SelectNextPrimaryFilterSearchResult

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 218 · prototype

```
void STaggedAssetBrowser::SelectNextPrimaryFilterSearchResult()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144429)

<a id="sym-1144768"></a>

## STaggedAssetBrowser::SelectPreviousPrimaryFilterSearchResult

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 219 · prototype

```
void STaggedAssetBrowser::SelectPreviousPrimaryFilterSearchResult()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144430)

<a id="sym-1144769"></a>

## STaggedAssetBrowser::OnSectionSelected

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 222 · prototype

```
void STaggedAssetBrowser::OnSectionSelected(const UTaggedAssetBrowserSection * InTaggedAssetBrowserSection)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144431)

Комментарий исходника

```
Sections functionality
```

<a id="sym-1144770"></a>

## STaggedAssetBrowser::OnGetChildFiltersForFilter

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 224 · prototype

```
void STaggedAssetBrowser::OnGetChildFiltersForFilter(TObjectPtr<UHierarchyElement> PrimaryFilter,TArray<TObjectPtr<UHierarchyElement>> & OutChildren) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144442)

<a id="sym-1144771"></a>

## STaggedAssetBrowser::OnCompareFiltersForEquality

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 225 · prototype

```
bool STaggedAssetBrowser::OnCompareFiltersForEquality(const UTaggedAssetBrowserFilterBase & PrimaryFilterA,const UTaggedAssetBrowserFilterBase & PrimaryFilterB) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144443)

<a id="sym-1144772"></a>

## STaggedAssetBrowser::GenerateWidgetRowForPrimaryFilter

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 227 · prototype

```
TSharedRef<ITableRow> STaggedAssetBrowser::GenerateWidgetRowForPrimaryFilter(TObjectPtr<UHierarchyElement> PrimaryFilter,const TSharedRef<STableViewBase> & OwningTable) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144444)

<a id="sym-1144773"></a>

## STaggedAssetBrowser::OnAssetSelected

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 229 · prototype

```
void STaggedAssetBrowser::OnAssetSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144446)

<a id="sym-1144774"></a>

## STaggedAssetBrowser::OnAssetsActivated

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 230 · prototype

```
void STaggedAssetBrowser::OnAssetsActivated(const TArray<FAssetData> & AssetData,EAssetTypeActivationMethod::Type) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144447)

<a id="sym-1144775"></a>

## STaggedAssetBrowser::OnGetAssetContextMenu

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 231 · prototype

```
TSharedPtr<SWidget> STaggedAssetBrowser::OnGetAssetContextMenu(const TArray<FAssetData> & AssetData) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144448)

<a id="sym-1144776"></a>

## STaggedAssetBrowser::OnGetCustomAssetTooltip

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 232 · prototype

```
TSharedRef<SToolTip> STaggedAssetBrowser::OnGetCustomAssetTooltip(FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144449)

<a id="sym-1144777"></a>

## STaggedAssetBrowser::OnPrimaryFilterSelected

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 233 · prototype

```
void STaggedAssetBrowser::OnPrimaryFilterSelected(TObjectPtr<UHierarchyElement> Filter,ESelectInfo::Type Arg)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144450)

<a id="sym-1144778"></a>

## STaggedAssetBrowser::OnGetExtraFrontendFilters

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 235 · prototype

```
TArray<TSharedRef<FFrontendFilter>> STaggedAssetBrowser::OnGetExtraFrontendFilters() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144451)

<a id="sym-1144779"></a>

## STaggedAssetBrowser::OnAssetBrowserConfigPropertyChanged

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 237 · prototype

```
void STaggedAssetBrowser::OnAssetBrowserConfigPropertyChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144452)

<a id="sym-1144780"></a>

## STaggedAssetBrowser::SaveSettings

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 239 · prototype

```
void STaggedAssetBrowser::SaveSettings() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144453)

<a id="sym-1144781"></a>

## STaggedAssetBrowser::LoadSettings

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 240 · prototype

```
void STaggedAssetBrowser::LoadSettings()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144454)

<a id="sym-1144782"></a>

## STaggedAssetBrowser::GetExtensionAssets

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 242 · prototype

```
TArray<UTaggedAssetBrowserConfiguration * > STaggedAssetBrowser::GetExtensionAssets() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144456)

<a id="sym-1144783"></a>

## STaggedAssetBrowser::GetAssetContextMenuName

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 244 · prototype

```
FName STaggedAssetBrowser::GetAssetContextMenuName() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144457)

<a id="sym-1144784"></a>

## STaggedAssetBrowser::FDefaultDetailsTabMembers::OnGetThumbnailVisibility

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 293 · prototype

```
EVisibility STaggedAssetBrowser::FDefaultDetailsTabMembers::OnGetThumbnailVisibility() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144458)

<a id="sym-1144785"></a>

## STaggedAssetBrowser::FSlotValues::FSlotValues

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 308 · prototype

```
STaggedAssetBrowser::FSlotValues::FSlotValues()
```

Явное объявление · строки 308–308

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1144786"></a>

## STaggedAssetBrowserWindow::SLATE_BEGIN_ARGS

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 322 · function

```
STaggedAssetBrowserWindow::SLATE_BEGIN_ARGS(STaggedAssetBrowserWindow)
```

AST · строки 322–324

```
323 Пустое тело функции.
```

<a id="sym-1144787"></a>

## STaggedAssetBrowserWindow::SLATE_ARGUMENT

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 325 · prototype

```
STaggedAssetBrowserWindow::SLATE_ARGUMENT(STaggedAssetBrowser::FArguments,AssetBrowserArgs)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1144788"></a>

## STaggedAssetBrowserWindow::STaggedAssetBrowserWindow

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 331 · function

```
STaggedAssetBrowserWindow::STaggedAssetBrowserWindow()
```

AST · строки 331–331

```
331 Пустое тело функции.
```

<a id="sym-1144789"></a>

## STaggedAssetBrowserWindow::~STaggedAssetBrowserWindow

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 332 · function

```
STaggedAssetBrowserWindow::~STaggedAssetBrowserWindow()
```

AST · строки 332–332

```
332 Пустое тело функции.
```

<a id="sym-1144790"></a>

## STaggedAssetBrowserWindow::HasSelectedAssets

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 334 · prototype

```
UE_API bool STaggedAssetBrowserWindow::HasSelectedAssets() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144460)

<a id="sym-1144791"></a>

## STaggedAssetBrowserWindow::GetSelectedAssets

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 336 · prototype

```
UE_API TArray<FAssetData> STaggedAssetBrowserWindow::GetSelectedAssets() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144461)

<a id="sym-1144792"></a>

## STaggedAssetBrowserWindow::OnKeyDown

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowser.h, строка 339 · prototype

```
UE_API FReply STaggedAssetBrowserWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144462)

<a id="sym-1144793"></a>

## STaggedAssetBrowserAssetFactoryWindow::SLATE_BEGIN_ARGS

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserAssetFactoryWindow.h, строка 29 · function

```
STaggedAssetBrowserAssetFactoryWindow::SLATE_BEGIN_ARGS(STaggedAssetBrowserAssetFactoryWindow)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1144794"></a>

## STaggedAssetBrowserAssetFactoryWindow::SLATE_ARGUMENT

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserAssetFactoryWindow.h, строка 30 · prototype

```
STaggedAssetBrowserAssetFactoryWindow::SLATE_ARGUMENT(STaggedAssetBrowserWindow::FArguments,AssetBrowserWindowArgs)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1144795"></a>

## STaggedAssetBrowserAssetFactoryWindow::SLATE_ARGUMENT_DEFAULT

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserAssetFactoryWindow.h, строка 36 · prototype

```
STaggedAssetBrowserAssetFactoryWindow::SLATE_ARGUMENT_DEFAULT(bool,bUseAssetDefinition)
```

[Одноимённые определения макроса](macros.md#macro-1804)

Комментарий исходника

```
If the asset definition is used, data such as its AssetDisplayName will be used. If not, the class display name is used.
```

<a id="sym-1144796"></a>

## STaggedAssetBrowserAssetFactoryWindow::SLATE_ARGUMENT_DEFAULT

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserAssetFactoryWindow.h, строка 38 · prototype

```
STaggedAssetBrowserAssetFactoryWindow::SLATE_ARGUMENT_DEFAULT(bool,bAllowEmptyAssetCreation)
```

[Одноимённые определения макроса](macros.md#macro-1804)

Комментарий исходника

```
If empty asset creation is allowed, a "Create Empty" button will show up on the bottom left that will terminate the window without a selection.
```

<a id="sym-1144797"></a>

## STaggedAssetBrowserAssetFactoryWindow::SLATE_END_ARGS

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserAssetFactoryWindow.h, строка 39 · prototype

```
STaggedAssetBrowserAssetFactoryWindow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1144798"></a>

## STaggedAssetBrowserAssetFactoryWindow::STaggedAssetBrowserAssetFactoryWindow

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserAssetFactoryWindow.h, строка 43 · function

```
STaggedAssetBrowserAssetFactoryWindow::STaggedAssetBrowserAssetFactoryWindow()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1144799"></a>

## STaggedAssetBrowserAssetFactoryWindow::~STaggedAssetBrowserAssetFactoryWindow

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserAssetFactoryWindow.h, строка 44 · prototype

```
UE_API STaggedAssetBrowserAssetFactoryWindow::~STaggedAssetBrowserAssetFactoryWindow()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144464)

<a id="sym-1144800"></a>

## STaggedAssetBrowserAssetFactoryWindow::ShouldProceedWithAction

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserAssetFactoryWindow.h, строка 47 · function

```
bool STaggedAssetBrowserAssetFactoryWindow::ShouldProceedWithAction() const
```

AST · строки 47–47

```
47 Возвращает bProceedWithAction
```

<a id="sym-1144801"></a>

## STaggedAssetBrowserAssetFactoryWindow::RetrieveFactorySettings

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserAssetFactoryWindow.h, строка 50 · function

```
UObject * STaggedAssetBrowserAssetFactoryWindow::RetrieveFactorySettings() const
```

AST · строки 50–50

```
50 Возвращает FactorySettingsObject
```

<a id="sym-1144802"></a>

## STaggedAssetBrowserAssetFactoryWindow::CheckValidArguments

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserAssetFactoryWindow.h, строка 53 · prototype

```
bool STaggedAssetBrowserAssetFactoryWindow::CheckValidArguments(const FArguments & InArgs) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144465)

<a id="sym-1144803"></a>

## STaggedAssetBrowserAssetFactoryWindow::OnAssetsActivated

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserAssetFactoryWindow.h, строка 56 · prototype

```
void STaggedAssetBrowserAssetFactoryWindow::OnAssetsActivated(const TArray<FAssetData> & AssetData,EAssetTypeActivationMethod::Type)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144466)

Комментарий исходника

```
The function that will be called by our buttons or by the asset picker itself if double-clicking, hitting enter etc.
```

<a id="sym-1144804"></a>

## STaggedAssetBrowserAssetFactoryWindow::Proceed

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserAssetFactoryWindow.h, строка 58 · prototype

```
FReply STaggedAssetBrowserAssetFactoryWindow::Proceed()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144467)

<a id="sym-1144805"></a>

## STaggedAssetBrowserAssetFactoryWindow::Cancel

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserAssetFactoryWindow.h, строка 59 · prototype

```
FReply STaggedAssetBrowserAssetFactoryWindow::Cancel()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144468)

<a id="sym-1144806"></a>

## STaggedAssetBrowserAssetFactoryWindow::GetAssetTypeName

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserAssetFactoryWindow.h, строка 61 · prototype

```
FText STaggedAssetBrowserAssetFactoryWindow::GetAssetTypeName() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144469)

<a id="sym-1144807"></a>

## STaggedAssetBrowserAssetFactoryWindow::GetCreateButtonTooltip

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserAssetFactoryWindow.h, строка 63 · prototype

```
FText STaggedAssetBrowserAssetFactoryWindow::GetCreateButtonTooltip() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144470)

<a id="sym-1144808"></a>

## STaggedAssetBrowserAssetFactoryWindow::CreateFactorySettingsTab

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserAssetFactoryWindow.h, строка 65 · prototype

```
TSharedRef<SWidget> STaggedAssetBrowserAssetFactoryWindow::CreateFactorySettingsTab()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144471)

<a id="sym-1144809"></a>

## STaggedAssetBrowserAssetFactoryWindow::GetReferencerName

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserAssetFactoryWindow.h, строка 67 · prototype

```
UE_API FString STaggedAssetBrowserAssetFactoryWindow::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144472)

<a id="sym-1144810"></a>

## STaggedAssetBrowserAssetFactoryWindow::AddReferencedObjects

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserAssetFactoryWindow.h, строка 68 · prototype

```
UE_API void STaggedAssetBrowserAssetFactoryWindow::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144473)

<a id="sym-1144811"></a>

## STaggedAssetBrowserAssetFactoryWindow::CloseIfOtherWindowFocused

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserAssetFactoryWindow.h, строка 70 · prototype

```
void STaggedAssetBrowserAssetFactoryWindow::CloseIfOtherWindowFocused(const FFocusEvent & FocusEvent,const FWeakWidgetPath & OldWidgetPath,const TSharedPtr<SWidget> & OldFocusedWidget,const FWidgetPath & NewWidgetPath,const TSharedPtr<SWidget> & NewFocusedWidget)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144474)

<a id="sym-1144812"></a>

## STaggedAssetBrowserContent::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserContent.h, строка 17 · function

```
STaggedAssetBrowserContent::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnShouldFilterAsset,const FAssetData &)
```

Границы Ctags · строки 17–22

```
21 Пустое тело функции.
```

<a id="sym-1144813"></a>

## STaggedAssetBrowserContent::SLATE_ARGUMENT

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserContent.h, строка 23 · prototype

```
STaggedAssetBrowserContent::SLATE_ARGUMENT(FAssetPickerConfig,InitialConfig)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1144814"></a>

## STaggedAssetBrowserContent::SetARFilter

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserContent.h, строка 29 · prototype

```
UE_API void STaggedAssetBrowserContent::SetARFilter(FARFilter InFilter)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144477)

<a id="sym-1144815"></a>

## STaggedAssetBrowserContent::GetCurrentSelection

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserContent.h, строка 31 · prototype

```
UE_API TArray<FAssetData> STaggedAssetBrowserContent::GetCurrentSelection() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144478)

<a id="sym-1144816"></a>

## STaggedAssetBrowserContent::GetAssetPicker

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserContent.h, строка 34 · prototype

```
UE_API TSharedPtr<SAssetPicker> STaggedAssetBrowserContent::GetAssetPicker() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144476)

Комментарий исходника

```
Returns the asset picker widget created during construction, if it exists.
```

<a id="sym-1144817"></a>

## STaggedAssetBrowserSection::SLATE_BEGIN_ARGS

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserSections.h, строка 19 · function

```
STaggedAssetBrowserSection::SLATE_BEGIN_ARGS(STaggedAssetBrowserSection)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-1144818"></a>

## STaggedAssetBrowserSection::SLATE_EVENT

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserSections.h, строка 21 · prototype

```
STaggedAssetBrowserSection::SLATE_EVENT(FOnCheckStateChanged,OnCheckStateChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1144819"></a>

## STaggedAssetBrowserSection::OnCheckStateChanged

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserSections.h, строка 29 · prototype

```
void STaggedAssetBrowserSection::OnCheckStateChanged(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144481)

<a id="sym-1144820"></a>

## STaggedAssetBrowserSection::GetCheckState

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserSections.h, строка 30 · prototype

```
ECheckBoxState STaggedAssetBrowserSection::GetCheckState() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144482)

<a id="sym-1144821"></a>

## STaggedAssetBrowserSection::OnGetMenuContent

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserSections.h, строка 31 · prototype

```
TSharedRef<SWidget> STaggedAssetBrowserSection::OnGetMenuContent()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144483)

<a id="sym-1144822"></a>

## STaggedAssetBrowserSection::GetIconForegroundColor

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserSections.h, строка 32 · prototype

```
FSlateColor STaggedAssetBrowserSection::GetIconForegroundColor() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144484)

<a id="sym-1144823"></a>

## STaggedAssetBrowserSection::GetIconBrush

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserSections.h, строка 33 · prototype

```
const FSlateBrush * STaggedAssetBrowserSection::GetIconBrush() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144485)

<a id="sym-1144824"></a>

## STaggedAssetBrowserSection::GetLabelVisibility

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserSections.h, строка 34 · prototype

```
EVisibility STaggedAssetBrowserSection::GetLabelVisibility() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144486)

<a id="sym-1144825"></a>

## STaggedAssetBrowserSection::GetLabelText

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserSections.h, строка 35 · prototype

```
FText STaggedAssetBrowserSection::GetLabelText() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144487)

<a id="sym-1144826"></a>

## STaggedAssetBrowserSections::DECLARE_DELEGATE_OneParam

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserSections.h, строка 48 · function

```
STaggedAssetBrowserSections::DECLARE_DELEGATE_OneParam(FOnSectionSelected,const UTaggedAssetBrowserSection * Section)
```

Границы Ctags · строки 48–52

```
52 Пустое тело функции.
```

<a id="sym-1144827"></a>

## STaggedAssetBrowserSections::SLATE_ARGUMENT

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserSections.h, строка 53 · prototype

```
STaggedAssetBrowserSections::SLATE_ARGUMENT(const UTaggedAssetBrowserSection *,InitiallyActiveSection)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1144828"></a>

## STaggedAssetBrowserSections::RebuildWidget

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserSections.h, строка 60 · prototype

```
UE_API void STaggedAssetBrowserSections::RebuildWidget()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144489)

<a id="sym-1144829"></a>

## STaggedAssetBrowserSections::GetActiveSection

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserSections.h, строка 62 · function

```
const UTaggedAssetBrowserSection * STaggedAssetBrowserSections::GetActiveSection() const
```

Возвращает результат ActiveSection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает ActiveSection.Get()
```

<a id="sym-1144830"></a>

## STaggedAssetBrowserSections::OnSectionSelected

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserSections.h, строка 65 · prototype

```
UE_API void STaggedAssetBrowserSections::OnSectionSelected(ECheckBoxState CheckBoxState,const UTaggedAssetBrowserSection * InSection)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144490)

<a id="sym-1144831"></a>

## STaggedAssetBrowserSections::IsSectionActive

Source/Editor/UserAssetTagsEditor/Public/Widgets/STaggedAssetBrowserSections.h, строка 66 · prototype

```
UE_API ECheckBoxState STaggedAssetBrowserSections::IsSectionActive(const UTaggedAssetBrowserSection * InSection) const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144491)

<a id="sym-1144832"></a>

## FDisplayedPropertyData::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagBrowserSelectedAssetDetails.h, строка 13 · prototype

```
FDisplayedPropertyData::DECLARE_DELEGATE_RetVal_OneParam(bool,FShouldDisplayProperty,const FAssetData &)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FShouldDisplayProperty,const FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1144833"></a>

## FAssetDetailsDisplayInfo::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagBrowserSelectedAssetDetails.h, строка 23 · prototype

```
FAssetDetailsDisplayInfo::DECLARE_DELEGATE_RetVal_OneParam(FText,FGetDescription,const FAssetData &)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetDescription,const FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1144834"></a>

## FTaggedAssetBrowserDetailsDisplayDatabase::RegisterClass

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagBrowserSelectedAssetDetails.h, строка 31 · prototype

```
void FTaggedAssetBrowserDetailsDisplayDatabase::RegisterClass(UClass * Class,FAssetDetailsDisplayInfo ClassInfo)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144492)

<a id="sym-1144835"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagBrowserSelectedAssetDetails.h, строка 35 · prototype

```
DECLARE_DELEGATE_OneParam(FOnAssetTagActivated,const FName & UserAssetTag)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetTagActivated,const FName & UserAssetTag). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1144836"></a>

## SUserAssetTag::SLATE_BEGIN_ARGS

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagBrowserSelectedAssetDetails.h, строка 39 · function

```
SUserAssetTag::SLATE_BEGIN_ARGS(SUserAssetTag)
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1144837"></a>

## SUserAssetTag::SLATE_EVENT

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagBrowserSelectedAssetDetails.h, строка 42 · prototype

```
SUserAssetTag::SLATE_EVENT(FOnAssetTagActivated,OnAssetTagActivated)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1144838"></a>

## SUserAssetTag::OnClicked

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagBrowserSelectedAssetDetails.h, строка 50 · prototype

```
UE_API FReply SUserAssetTag::OnClicked() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144494)

<a id="sym-1144839"></a>

## SUserAssetTagRow::SLATE_BEGIN_ARGS

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagBrowserSelectedAssetDetails.h, строка 60 · function

```
SUserAssetTagRow::SLATE_BEGIN_ARGS(SUserAssetTagRow)
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-1144840"></a>

## SUserAssetTagRow::SLATE_EVENT

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagBrowserSelectedAssetDetails.h, строка 63 · prototype

```
SUserAssetTagRow::SLATE_EVENT(FOnAssetTagActivated,OnAssetTagActivated)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1144841"></a>

## SUserAssetTagBrowserSelectedAssetDetails::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagBrowserSelectedAssetDetails.h, строка 77 · function

```
SUserAssetTagBrowserSelectedAssetDetails::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FOnGenerateWidget,const FAssetData & AssetData)
```

Границы Ctags · строки 77–84

```
83 Пустое тело функции.
```

<a id="sym-1144842"></a>

## SUserAssetTagBrowserSelectedAssetDetails::SLATE_ATTRIBUTE

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagBrowserSelectedAssetDetails.h, строка 85 · prototype

```
SUserAssetTagBrowserSelectedAssetDetails::SLATE_ATTRIBUTE(EVisibility,ShowThumbnailSlotWidget)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1144843"></a>

## SUserAssetTagBrowserSelectedAssetDetails::CopyAssetPathToClipboard

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagBrowserSelectedAssetDetails.h, строка 103 · prototype

```
UE_API FReply SUserAssetTagBrowserSelectedAssetDetails::CopyAssetPathToClipboard() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144497)

<a id="sym-1144844"></a>

## SUserAssetTagBrowserSelectedAssetDetails::CreateAssetThumbnailWidget

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagBrowserSelectedAssetDetails.h, строка 113 · prototype

```
UE_API TSharedRef<SWidget> SUserAssetTagBrowserSelectedAssetDetails::CreateAssetThumbnailWidget()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144498)

<a id="sym-1144845"></a>

## SUserAssetTagBrowserSelectedAssetDetails::CreateTitleWidget

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagBrowserSelectedAssetDetails.h, строка 114 · prototype

```
UE_API TSharedRef<SWidget> SUserAssetTagBrowserSelectedAssetDetails::CreateTitleWidget()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144499)

<a id="sym-1144846"></a>

## SUserAssetTagBrowserSelectedAssetDetails::CreateTypeWidget

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagBrowserSelectedAssetDetails.h, строка 115 · prototype

```
UE_API TSharedRef<SWidget> SUserAssetTagBrowserSelectedAssetDetails::CreateTypeWidget()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144500)

<a id="sym-1144847"></a>

## SUserAssetTagBrowserSelectedAssetDetails::CreatePathWidget

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagBrowserSelectedAssetDetails.h, строка 116 · prototype

```
UE_API TSharedRef<SWidget> SUserAssetTagBrowserSelectedAssetDetails::CreatePathWidget()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144501)

<a id="sym-1144848"></a>

## SUserAssetTagBrowserSelectedAssetDetails::CreateDescriptionWidget

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagBrowserSelectedAssetDetails.h, строка 117 · prototype

```
UE_API TSharedRef<SWidget> SUserAssetTagBrowserSelectedAssetDetails::CreateDescriptionWidget()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144502)

<a id="sym-1144849"></a>

## SUserAssetTagBrowserSelectedAssetDetails::CreateOptionalPropertiesList

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagBrowserSelectedAssetDetails.h, строка 118 · prototype

```
UE_API TSharedRef<SWidget> SUserAssetTagBrowserSelectedAssetDetails::CreateOptionalPropertiesList()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144503)

<a id="sym-1144850"></a>

## SUserAssetTagBrowserSelectedAssetDetails::CreateAssetTagRow

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagBrowserSelectedAssetDetails.h, строка 119 · prototype

```
UE_API TSharedRef<SWidget> SUserAssetTagBrowserSelectedAssetDetails::CreateAssetTagRow()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144504)

<a id="sym-1144851"></a>

## SUserAssetTagsEditor::SLATE_BEGIN_ARGS

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 28 · function

```
SUserAssetTagsEditor::SLATE_BEGIN_ARGS(SUserAssetTagsEditor)
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-1144852"></a>

## SUserAssetTagsEditor::SLATE_END_ARGS

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 32 · prototype

```
SUserAssetTagsEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1144853"></a>

## SUserAssetTagsEditor::~SUserAssetTagsEditor

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 36 · prototype

```
UE_API SUserAssetTagsEditor::~SUserAssetTagsEditor()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144507)

<a id="sym-1144854"></a>

## SUserAssetTagsEditor::GetSelectedAssets

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 38 · function

```
const TArray<FAssetData> & SUserAssetTagsEditor::GetSelectedAssets() const
```

Границы Ctags · строки 38–38

```
38 Возвращает SelectedAssets
```

<a id="sym-1144855"></a>

## SUserAssetTagsEditor::RefreshDataAndMenus

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 40 · prototype

```
UE_API void SUserAssetTagsEditor::RefreshDataAndMenus()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144518)

<a id="sym-1144856"></a>

## SUserAssetTagsEditor::RefreshMenus

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 41 · prototype

```
UE_API void SUserAssetTagsEditor::RefreshMenus()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144519)

<a id="sym-1144857"></a>

## SUserAssetTagsEditor::RefreshSelectedAssetsMenu

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 42 · prototype

```
UE_API void SUserAssetTagsEditor::RefreshSelectedAssetsMenu()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144520)

<a id="sym-1144858"></a>

## SUserAssetTagsEditor::RefreshSuggestedTagMenus

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 43 · prototype

```
UE_API void SUserAssetTagsEditor::RefreshSuggestedTagMenus()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144521)

<a id="sym-1144859"></a>

## SUserAssetTagsEditor::RefreshOwnedTagMenus

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 44 · prototype

```
UE_API void SUserAssetTagsEditor::RefreshOwnedTagMenus()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144522)

<a id="sym-1144860"></a>

## SUserAssetTagsEditor::RefreshProviderExtensionToolbarMenu

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 45 · prototype

```
UE_API void SUserAssetTagsEditor::RefreshProviderExtensionToolbarMenu()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144523)

<a id="sym-1144861"></a>

## SUserAssetTagsEditor::CreateSelectedAssetList

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 48 · prototype

```
UE_API TSharedPtr<SWidget> SUserAssetTagsEditor::CreateSelectedAssetList()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144508)

<a id="sym-1144862"></a>

## SUserAssetTagsEditor::CreateSuggestedTagList

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 49 · prototype

```
UE_API TSharedPtr<SWidget> SUserAssetTagsEditor::CreateSuggestedTagList()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144510)

<a id="sym-1144863"></a>

## SUserAssetTagsEditor::CreateOwnedTagsList

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 50 · prototype

```
UE_API TSharedPtr<SWidget> SUserAssetTagsEditor::CreateOwnedTagsList()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144513)

<a id="sym-1144864"></a>

## SUserAssetTagsEditor::CreateToolbar

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 51 · prototype

```
UE_API TSharedPtr<SWidget> SUserAssetTagsEditor::CreateToolbar()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144515)

<a id="sym-1144865"></a>

## SUserAssetTagsEditor::GetCurrentContentBrowserAssetSelection

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 53 · prototype

```
UE_API TArray<FAssetData> SUserAssetTagsEditor::GetCurrentContentBrowserAssetSelection()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144517)

<a id="sym-1144866"></a>

## SUserAssetTagsEditor::OnCommitNewTag

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 55 · prototype

```
UE_API void SUserAssetTagsEditor::OnCommitNewTag(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144524)

<a id="sym-1144867"></a>

## SUserAssetTagsEditor::OnAddTagButtonClicked

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 56 · prototype

```
UE_API FReply SUserAssetTagsEditor::OnAddTagButtonClicked()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144525)

<a id="sym-1144868"></a>

## SUserAssetTagsEditor::IsAddTagButtonEnabled

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 57 · prototype

```
UE_API bool SUserAssetTagsEditor::IsAddTagButtonEnabled() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144526)

<a id="sym-1144869"></a>

## SUserAssetTagsEditor::GetViewOptionsBadgeIcon

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 59 · prototype

```
UE_API const FSlateBrush * SUserAssetTagsEditor::GetViewOptionsBadgeIcon() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144527)

<a id="sym-1144870"></a>

## SUserAssetTagsEditor::GenerateRowContent_SelectedAsset

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 61 · prototype

```
UE_API TSharedRef<SWidget> SUserAssetTagsEditor::GenerateRowContent_SelectedAsset(const FAssetData & AssetData,const UUserAssetTagEditorContext * Context)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144528)

<a id="sym-1144871"></a>

## SUserAssetTagsEditor::GenerateRowContent_SuggestedTag

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 62 · prototype

```
UE_API TSharedRef<SWidget> SUserAssetTagsEditor::GenerateRowContent_SuggestedTag(FName UserAssetTag,const UUserAssetTagEditorContext * Context)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144529)

<a id="sym-1144872"></a>

## SUserAssetTagsEditor::GenerateRowContent_OwnedTag

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 63 · prototype

```
UE_API TSharedRef<SWidget> SUserAssetTagsEditor::GenerateRowContent_OwnedTag(FName UserAssetTag,const UUserAssetTagEditorContext * Context)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144530)

<a id="sym-1144873"></a>

## SUserAssetTagsEditor::CreateMenuControlWidget

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 64 · prototype

```
UE_API TSharedRef<SWidget> SUserAssetTagsEditor::CreateMenuControlWidget(const FToolMenuContext & ToolMenuContext,const FToolMenuCustomWidgetContext & ToolMenuCustomWidgetContext,const UClass * Class)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144531)

<a id="sym-1144874"></a>

## SUserAssetTagsEditor::OnGetViewOptions

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 66 · prototype

```
UE_API TSharedRef<SWidget> SUserAssetTagsEditor::OnGetViewOptions()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144532)

<a id="sym-1144875"></a>

## SUserAssetTagsEditor::ToggleSortByAlphabet

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 67 · prototype

```
UE_API void SUserAssetTagsEditor::ToggleSortByAlphabet(const FToolMenuContext & ToolMenuContext)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144536)

<a id="sym-1144876"></a>

## SUserAssetTagsEditor::GetShouldSortByAlphabet

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 68 · prototype

```
UE_API ECheckBoxState SUserAssetTagsEditor::GetShouldSortByAlphabet(const FToolMenuContext & ToolMenuContext)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144537)

<a id="sym-1144877"></a>

## SUserAssetTagsEditor::ToggleViewOption_ProviderClass

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 69 · prototype

```
UE_API void SUserAssetTagsEditor::ToggleViewOption_ProviderClass(const FToolMenuContext & ToolMenuContext,const UClass * ProviderClass)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144538)

<a id="sym-1144878"></a>

## SUserAssetTagsEditor::GetViewOptions_IsProviderClassEnabled

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 70 · prototype

```
UE_API ECheckBoxState SUserAssetTagsEditor::GetViewOptions_IsProviderClassEnabled(const FToolMenuContext & ToolMenuContext,const UClass * Class)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144539)

<a id="sym-1144879"></a>

## SUserAssetTagsEditor::SetViewOption_ProviderClassMenuType

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 72 · prototype

```
UE_API void SUserAssetTagsEditor::SetViewOption_ProviderClassMenuType(EUserAssetTagProviderMenuType InMenuType,const UClass * ProviderClass)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144540)

<a id="sym-1144880"></a>

## SUserAssetTagsEditor::GetViewOptions_ProviderClassMenuType

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 73 · prototype

```
UE_API EUserAssetTagProviderMenuType SUserAssetTagsEditor::GetViewOptions_ProviderClassMenuType(const UClass * ProviderClass)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144541)

<a id="sym-1144881"></a>

## SUserAssetTagsEditor::GetAllProviderCDOs

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 75 · prototype

```
UE_API const TArray<const UUserAssetTagProvider * > & SUserAssetTagsEditor::GetAllProviderCDOs()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144542)

<a id="sym-1144882"></a>

## SUserAssetTagsEditor::GetAllValidDefaultEnabledProviderCDOs

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 76 · prototype

```
UE_API TArray<const UUserAssetTagProvider * > SUserAssetTagsEditor::GetAllValidDefaultEnabledProviderCDOs(const UUserAssetTagEditorContext * Context)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144545)

<a id="sym-1144883"></a>

## SUserAssetTagsEditor::GetValidProviderCDOs

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 77 · prototype

```
UE_API TArray<const UUserAssetTagProvider * > SUserAssetTagsEditor::GetValidProviderCDOs(const UUserAssetTagEditorContext * Context)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144547)

<a id="sym-1144884"></a>

## SUserAssetTagsEditor::GetEnabledProviderCDOs

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 78 · prototype

```
UE_API TArray<const UUserAssetTagProvider * > SUserAssetTagsEditor::GetEnabledProviderCDOs(const UUserAssetTagEditorContext * Context)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144549)

<a id="sym-1144885"></a>

## SUserAssetTagsEditor::CreateToggleTagCheckboxAction_SuggestedTag

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 80 · prototype

```
UE_API FToolUIAction SUserAssetTagsEditor::CreateToggleTagCheckboxAction_SuggestedTag(const FName & InUserAssetTag)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144551)

<a id="sym-1144886"></a>

## SUserAssetTagsEditor::CreateToggleTagCheckboxAction_OwnedTag

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 81 · prototype

```
UE_API FToolUIAction SUserAssetTagsEditor::CreateToggleTagCheckboxAction_OwnedTag(const FName & InUserAssetTag)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144554)

<a id="sym-1144887"></a>

## SUserAssetTagsEditor::OnKeyDown

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 83 · prototype

```
UE_API FReply SUserAssetTagsEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144557)

<a id="sym-1144888"></a>

## SUserAssetTagsEditor::OnDocumentationRequested

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 85 · prototype

```
UE_API FReply SUserAssetTagsEditor::OnDocumentationRequested()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144558)

<a id="sym-1144889"></a>

## SUserAssetTagsEditor::GetDocumentationButtonTooltipText

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 86 · prototype

```
UE_API FText SUserAssetTagsEditor::GetDocumentationButtonTooltipText()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144559)

<a id="sym-1144890"></a>

## SUserAssetTagsEditor::OnDeleteTagClicked

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 88 · prototype

```
UE_API FReply SUserAssetTagsEditor::OnDeleteTagClicked(FName InUserAssetTag,const UUserAssetTagEditorContext * Context)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144560)

<a id="sym-1144891"></a>

## SUserAssetTagsEditor::HandleAssetSelectionChanged

Source/Editor/UserAssetTagsEditor/Public/Widgets/SUserAssetTagsEditor.h, строка 90 · prototype

```
UE_API void SUserAssetTagsEditor::HandleAssetSelectionChanged(const TArray<FAssetData> & AssetData,bool bIsPrimaryBrowser)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144561)

<a id="sym-1144892"></a>

## UVREditorAutoScaler::UVREditorAutoScaler

Source/Editor/VREditor/Private/Teleporter/VREditorAutoScaler.cpp, строка 20 · function

```
UVREditorAutoScaler::UVREditorAutoScaler()
```

AST · строки 20–24

```
20 Инициализирует — : Super(), VRMode(nullptr)
23 Пустое тело функции.
```

<a id="sym-1144893"></a>

## UVREditorAutoScaler::Init

Source/Editor/VREditor/Private/Teleporter/VREditorAutoScaler.cpp, строка 26 · function

```
void UVREditorAutoScaler::Init(class UVREditorMode * InVRMode)
```

AST · строки 26–30

```
28 Записывает в VRMode значение InVRMode
29 Вызывает VRMode->GetWorldInteraction().OnViewportInteractionInputAction().AddUObject( this, &UVREditorAutoScaler::OnInteractorAction )
```

<a id="sym-1144894"></a>

## UVREditorAutoScaler::Shutdown

Source/Editor/VREditor/Private/Teleporter/VREditorAutoScaler.cpp, строка 33 · function

```
void UVREditorAutoScaler::Shutdown()
```

AST · строки 33–37

```
35 Вызывает VRMode->GetWorldInteraction().OnViewportInteractionInputAction().RemoveAll( this )
36 Записывает в VRMode значение nullptr
```

<a id="sym-1144895"></a>

## UVREditorAutoScaler::Scale

Source/Editor/VREditor/Private/Teleporter/VREditorAutoScaler.cpp, строка 39 · function

```
void UVREditorAutoScaler::Scale(const float NewWorldToMetersScale)
```

AST · строки 39–51

```
41 Если (VREd::AllowResetScale->GetInt() != 0)
43   Объявляет — UViewportWorldInteraction* WorldInteraction = &VRMode->GetWorldInteraction();
46   Вызывает WorldInteraction->SetWorldToMetersScale( NewWorldToMetersScale, true )
47   Вызывает WorldInteraction->SkipInteractiveWorldMovementThisFrame()
49   Вызывает VRMode->PlaySound(VRMode->GetAssetContainer().AutoScaleSound, VRMode->GetHeadTransform().GetLocation())
```

<a id="sym-1144896"></a>

## UVREditorAutoScaler::OnInteractorAction

Source/Editor/VREditor/Private/Teleporter/VREditorAutoScaler.cpp, строка 54 · function

```
void UVREditorAutoScaler::OnInteractorAction(class FEditorViewportClient & ViewportClient,UViewportInteractor * Interactor,const struct FViewportActionKeyInput & Action,bool & bOutIsInputCaptured,bool & bWasHandled)
```

AST · строки 54–82

```
56 Если (VREd::AllowResetScale->GetInt() != 0)
58   Если ( Action.ActionType == VRActionTypes::ConfirmRadialSelection )
60     Если ( Action.Event == IE_Pressed )
62       Объявляет — const EViewportInteractionDraggingMode DraggingMode = Interactor->GetDraggingMode();
63       Объявляет — UViewportInteractor* OtherInteractor = Interactor->GetOtherInteractor();
66       Если ( DraggingMode == EViewportInteractionDraggingMode::World || ( DraggingMode == EViewportInteractionDraggingMode::AssistingDrag && OtherInteractor != nullptr && OtherInteractor->GetDraggingMode() == EViewportInteractionDraggingMode::World ) )
69         Объявляет — const float DefaultWorldToMetersScale = VRMode->GetSavedEditorState().WorldToMetersScale;
70         Вызывает Scale( DefaultWorldToMetersScale )
72         Записывает в bWasHandled значение true
73         Записывает в bOutIsInputCaptured значение true
76     Иначе
76       Если ( Action.Event == IE_Released )
78         Записывает в bOutIsInputCaptured значение false
```

<a id="sym-1144897"></a>

## UVREditorAutoScaler::UVREditorAutoScaler

Source/Editor/VREditor/Private/Teleporter/VREditorAutoScaler.h, строка 28 · prototype

```
UVREditorAutoScaler::UVREditorAutoScaler()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144892)

Комментарий исходника

```
Default constructor
```

<a id="sym-1144898"></a>

## UVREditorAutoScaler::Init

Source/Editor/VREditor/Private/Teleporter/VREditorAutoScaler.h, строка 31 · prototype

```
void UVREditorAutoScaler::Init(class UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144893)

Комментарий исходника

```
Initializes the automatic scaler
```

<a id="sym-1144899"></a>

## UVREditorAutoScaler::Shutdown

Source/Editor/VREditor/Private/Teleporter/VREditorAutoScaler.h, строка 34 · prototype

```
void UVREditorAutoScaler::Shutdown()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144894)

Комментарий исходника

```
Shuts down the automatic scaler
```

<a id="sym-1144900"></a>

## UVREditorAutoScaler::Scale

Source/Editor/VREditor/Private/Teleporter/VREditorAutoScaler.h, строка 39 · prototype

```
void UVREditorAutoScaler::Scale(const float NewScale)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144895)

Комментарий исходника

```
Actual scale to a certain world to meters
```

<a id="sym-1144901"></a>

## UVREditorAutoScaler::OnInteractorAction

Source/Editor/VREditor/Private/Teleporter/VREditorAutoScaler.h, строка 42 · prototype

```
void UVREditorAutoScaler::OnInteractorAction(class FEditorViewportClient & ViewportClient,class UViewportInteractor * Interactor,const struct FViewportActionKeyInput & Action,bool & bOutIsInputCaptured,bool & bWasHandled)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144896)

Комментарий исходника

```
Called when the user presses a button on their motion controller device
```

<a id="sym-1144902"></a>

## AVREditorTeleporter::AVREditorTeleporter

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 40 · function

```
AVREditorTeleporter::AVREditorTeleporter()
```

AST · строки 40–63

```
40 Инициализирует — : Super(), VRMode(nullptr), TeleportingState(EState::None), TeleportLerpAlpha(0), TeleportStartLocation(FVector::ZeroVector), TeleportGoalLocation(FVector::ZeroVector), TeleportDirectionMeshComponent(nullptr), HMDMeshComponent(nullptr), LeftMotionControllerMeshComponent(nullptr), RightMotionControllerMeshComponent(nullptr), TeleportMID(nullptr), InteractorTryingTeleport(nullptr), OffsetDistance(FVector::ZeroVector), TeleportGoalScale(0), DragRayLength(0), DragRayLengthVelocity(0), bPushedFromEndOfLaser(false), bInitialTeleportAim(true), FadeAlpha(1.0f), bShouldBeVisible(), TeleportTickDelay(0)
62 Пустое тело функции.
```

<a id="sym-1144903"></a>

## AVREditorTeleporter::Init_Implementation

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 65 · function

```
void AVREditorTeleporter::Init_Implementation(class UVREditorMode * InMode)
```

AST · строки 65–113

```
67 Записывает в VRMode значение InMode
70 Вызывает VRMode->OnTickHandle().AddUObject(this, &AVREditorTeleporter::Tick)
71 Вызывает VRMode->GetWorldInteraction().OnPreviewInputAction().AddUObject(this, &AVREditorTeleporter::OnPreviewInputAction)
73 Вызывает SetActorEnableCollision(false)
75 Объявляет — const UVREditorAssetContainer& AssetContainer = VRMode->GetAssetContainer();
78 Объявляет — UMaterialInterface* RoomSpaceMaterial = AssetContainer.TeleportMaterial;
79 Вызывает check(RoomSpaceMaterial != nullptr)
80 Записывает в TeleportMID значение UMaterialInstanceDynamic::Create(RoomSpaceMaterial, this)
81 Вызывает check(TeleportMID != nullptr)
85 Записывает в TeleportDirectionMeshComponent значение VRMode->CreateMesh(this, AssetContainer.TeleportRootMesh, GetRootComponent())
86 Вызывает TeleportDirectionMeshComponent->SetWorldScale3D(FVector(1, 1, 1))
87 Вызывает TeleportDirectionMeshComponent->SetMaterial(0, TeleportMID)
88 Вызывает TeleportDirectionMeshComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
89 Вызывает TeleportDirectionMeshComponent->SetCollisionResponseToAllChannels(ECollisionResponse::ECR_Ignore)
90 Вызывает TeleportDirectionMeshComponent->SetCollisionResponseToChannel(COLLISION_GIZMO, ECollisionResponse::ECR_Ignore)
91 Вызывает TeleportDirectionMeshComponent->SetCastShadow(false)
93 Записывает в HMDMeshComponent значение VRMode->CreateMesh(this, AssetContainer.GenericHMDMesh, GetRootComponent())
94 Вызывает HMDMeshComponent->SetMaterial(0, TeleportMID)
95 Вызывает HMDMeshComponent->SetCastShadow(false)
97 Записывает в LeftMotionControllerMeshComponent значение VRMode->CreateMotionControllerMesh(this, GetRootComponent())
98 Вызывает check(LeftMotionControllerMeshComponent != nullptr)
99 Вызывает LeftMotionControllerMeshComponent->SetCastShadow(false)
101 Записывает в RightMotionControllerMeshComponent значение VRMode->CreateMotionControllerMesh(this, GetRootComponent())
102 Вызывает check(RightMotionControllerMeshComponent != nullptr)
103 Вызывает RightMotionControllerMeshComponent->SetCastShadow(false)
105 Вызывает LeftMotionControllerMeshComponent->SetMaterial(0, TeleportMID)
106 Вызывает RightMotionControllerMeshComponent->SetMaterial(0, TeleportMID)
110 Записывает в TeleportGoalScale значение VRMode->GetSavedEditorState().WorldToMetersScale
112 Вызывает Show(false)
```

<a id="sym-1144904"></a>

## AVREditorTeleporter::Shutdown_Implementation

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 115 · function

```
void AVREditorTeleporter::Shutdown_Implementation()
```

AST · строки 115–120

```
117 Вызывает VRMode->OnTickHandle().RemoveAll(this)
118 Вызывает VRMode->GetWorldInteraction().OnViewportInteractionInputAction().RemoveAll(this)
119 Записывает в VRMode значение nullptr
```

<a id="sym-1144905"></a>

## AVREditorTeleporter::IsAiming

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 122 · function

```
bool AVREditorTeleporter::IsAiming() const
```

Результат определяет оператор == для левого операнда TeleportingState и правого операнда EState::Aiming.

AST · строки 122–125

```
124 Возвращает TeleportingState == EState::Aiming
```

<a id="sym-1144906"></a>

## AVREditorTeleporter::IsTeleporting

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 127 · function

```
bool AVREditorTeleporter::IsTeleporting() const
```

Результат определяет оператор == для левого операнда TeleportingState и правого операнда EState::Teleporting.

AST · строки 127–130

```
129 Возвращает TeleportingState == EState::Teleporting
```

<a id="sym-1144907"></a>

## AVREditorTeleporter::GetVRMode

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 132 · function

```
class:UVREditorMode * AVREditorTeleporter::GetVRMode() const
```

AST · строки 132–135

```
134 Возвращает VRMode
```

<a id="sym-1144908"></a>

## AVREditorTeleporter::Tick

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 137 · function

```
void AVREditorTeleporter::Tick(const float DeltaTime)
```

AST · строки 137–164

```
139 Вызывает UpdateFadingState(DeltaTime)
140 Если (TeleportingState == EState::Aiming && InteractorTryingTeleport != nullptr)
143   Объявляет — UVREditorInteractor* VREditorInteractor = Cast<UVREditorInteractor>(InteractorTryingTeleport);
144   Если ((VREditorInteractor != nullptr && (VREditorInteractor->GetDraggingMode() == EViewportInteractionDraggingMode::World || (VREditorInteractor->GetOtherInteractor() != nullptr && VREditorInteractor->GetOtherInteractor()->GetInteractorData().DraggingMode == EViewportInteractionDraggingMode::World && VREditorInteractor->GetDraggingMode() == EViewportInteractionDraggingMode::AssistingDrag)) && (!FMath::IsNearlyZero(VREditorInteractor->GetSelectAndMoveTriggerValue(), KINDA_SMALL_NUMBER) || (VREditorInteractor->GetControllerType() == EControllerType::Navigation))))
149     Вызывает VREditorInteractor->SetForceShowLaser(true)
153   Вызывает UpdateTeleportAim(DeltaTime)
155 Иначе
155   Если (TeleportingState == EState::Teleporting)
157     Объявляет — static const uint32 StaticTeleportDelay = 2;
158     Если (TeleportTickDelay > StaticTeleportDelay)
160       Вызывает Teleport(DeltaTime)
162     Операция — TeleportTickDelay++
```

<a id="sym-1144909"></a>

## AVREditorTeleporter::StartTeleport_Implementation

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 166 · function

```
void AVREditorTeleporter::StartTeleport_Implementation()
```

AST · строки 166–181

```
169 Если (VREd::TeleportEnableChangeScale->GetInt() != 0 || VREd::TeleportAllowScaleBackToDefault->GetInt() != 0)
172   Вызывает VRMode->GetWorldInteraction().SetWorldToMetersScale(TeleportGoalScale * 100, true)
175 Записывает в TeleportingState значение EState::Teleporting
176 Записывает в TeleportLerpAlpha значение 0.0f
178 Объявляет — const UVREditorAssetContainer& AssetContainer = VRMode->GetAssetContainer();
179 Вызывает VRMode->PlaySound(AssetContainer.TeleportSound, TeleportGoalLocation)
180 Вызывает InteractorTryingTeleport->PlayHapticEffect(1.0f)
```

<a id="sym-1144910"></a>

## AVREditorTeleporter::StartAiming

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 183 · function

```
void AVREditorTeleporter::StartAiming(class UViewportInteractor * Interactor)
```

AST · строки 183–197

```
185 Если (!IsTeleporting() && Interactor != nullptr)
187   Записывает в TeleportGoalScale значение VRMode->GetWorldScaleFactor()
190   Вызывает SetVisibility(true)
191   Записывает в InteractorTryingTeleport значение Interactor
193   Записывает в TeleportingState значение EState::Aiming
194   Вызывает SetColor(VRMode->GetColor(UVREditorMode::EColors::WorldDraggingColor))
195   Вызывает VRMode->GetWorldInteraction().AllowWorldMovement(false)
```

<a id="sym-1144911"></a>

## AVREditorTeleporter::StopAiming

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 199 · function

```
void AVREditorTeleporter::StopAiming()
```

AST · строки 199–218

```
201 Если (!IsTeleporting())
203   Записывает в bPushedFromEndOfLaser значение false
204   Записывает в bInitialTeleportAim значение true
205   Записывает в bShouldBeVisible значение false
206   Вызывает SetVisibility(false)
208   Если (InteractorTryingTeleport != nullptr)
210     Объявляет — UVREditorInteractor* VREditorInteractor = Cast<UVREditorInteractor>( InteractorTryingTeleport );
211     Вызывает VREditorInteractor->SetForceShowLaser(false)
213   Записывает в InteractorTryingTeleport значение nullptr
215   Записывает в TeleportingState значение EState::None
216   Вызывает VRMode->GetWorldInteraction().AllowWorldMovement(true)
```

<a id="sym-1144912"></a>

## AVREditorTeleporter::DoTeleport

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 220 · function

```
void AVREditorTeleporter::DoTeleport()
```

AST · строки 220–231

```
222 Если (!IsTeleporting())
224   Объявляет — UVREditorInteractor* VREditorInteractor = Cast<UVREditorInteractor>( InteractorTryingTeleport );
225   Если (VREditorInteractor && VREditorInteractor == InteractorTryingTeleport && !(VREditorInteractor->IsHoveringOverGizmo() || VREditorInteractor->IsHoveringOverUI()))
228     Вызывает StartTeleport( )
```

<a id="sym-1144913"></a>

## AVREditorTeleporter::GetInteractorTryingTeleport

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 233 · function

```
UViewportInteractor * AVREditorTeleporter::GetInteractorTryingTeleport() const
```

AST · строки 233–236

```
235 Возвращает InteractorTryingTeleport
```

<a id="sym-1144914"></a>

## AVREditorTeleporter::OnPreviewInputAction

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 238 · function

```
void AVREditorTeleporter::OnPreviewInputAction(class FEditorViewportClient & ViewportClient,UViewportInteractor * Interactor,const struct FViewportActionKeyInput & Action,bool & bOutIsInputCaptured,bool & bWasHandled)
```

AST · строки 238–295

```
241 Если (InteractorTryingTeleport != nullptr && InteractorTryingTeleport != Interactor)
243   Завершает вызов без значения
246 Объявляет — UVREditorInteractor* VREditorInteractor = Cast<UVREditorInteractor>(Interactor);
248 Если (VREditorInteractor != nullptr && VREditorInteractor->GetControllerType() == EControllerType::Laser)
250   Объявляет — const bool bDraggingWorldForTeleport = (Interactor->GetDraggingMode () == EViewportInteractionDraggingMode::World && (Interactor->GetOtherInteractor () == nullptr || Interactor->GetOtherInteractor ()->GetDraggingMode () != EViewportInteractionDraggingMode::AssistingDrag)) || (VREditorInteractor->GetControllerType() == EControllerType::Navigation && (Action.ActionType == VRActionTypes::TrackpadDown));
254   Если (bDraggingWorldForTeleport && Action.Event == IE_Pressed && Action.ActionType == ViewportWorldActionTypes::SelectAndMove)
258     Если (InteractorTryingTeleport == nullptr && TeleportingState == EState::None)
260       Записывает в TeleportGoalScale значение VRMode->GetWorldScaleFactor ()
263       Вызывает SetVisibility ( true )
264       Записывает в InteractorTryingTeleport значение Interactor
266       Записывает в TeleportingState значение EState::Aiming
267       Вызывает SetColor ( VRMode->GetColor ( UVREditorMode::EColors::WorldDraggingColor ) )
268       Вызывает VRMode->GetWorldInteraction ().AllowWorldMovement ( false )
271     Записывает в bWasHandled значение true
274   Если (Action.Event == IE_Released && Action.ActionType == ViewportWorldActionTypes::SelectAndMove && InteractorTryingTeleport != nullptr && InteractorTryingTeleport == Interactor)
278     Если (!(VREditorInteractor->IsHoveringOverGizmo () || VREditorInteractor->IsHoveringOverUI ()))
281       Вызывает StartTeleport ( )
283       Записывает в bPushedFromEndOfLaser значение false
284       Записывает в bInitialTeleportAim значение true
285       Записывает в bShouldBeVisible значение false
286       Вызывает SetVisibility ( false )
288       Вызывает VREditorInteractor->SetForceShowLaser ( false )
289       Записывает в InteractorTryingTeleport значение nullptr
291       Записывает в bWasHandled значение true
```

<a id="sym-1144915"></a>

## AVREditorTeleporter::Teleport

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 297 · function

```
void AVREditorTeleporter::Teleport(const float DeltaTime)
```

AST · строки 297–316

```
299 Если (TeleportLerpAlpha == 0.0f)
301   Записывает в TeleportStartLocation значение VRMode->GetRoomTransform().GetLocation()
304 Объявляет — FTransform RoomTransform = VRMode->GetRoomTransform();
305 Обновляет TeleportLerpAlpha операцией += с DeltaTime
306 Если (TeleportLerpAlpha > VREd::TeleportLerpTime->GetFloat())
309   Вызывает TeleportDone()
313 Объявляет — FVector NewLocation = FMath::Lerp(TeleportStartLocation, TeleportGoalLocation, TeleportLerpAlpha / VREd::TeleportLerpTime->GetFloat());
314 Вызывает RoomTransform.SetLocation(NewLocation)
315 Вызывает VRMode->SetRoomTransform(RoomTransform)
```

<a id="sym-1144916"></a>

## AVREditorTeleporter::TeleportDone_Implementation

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 318 · function

```
void AVREditorTeleporter::TeleportDone_Implementation()
```

AST · строки 318–335

```
320 Объявляет — UVREditorInteractor* VREditorInteractor = Cast<UVREditorInteractor>( InteractorTryingTeleport );
323 Если (VREditorInteractor != nullptr && VREditorInteractor->IsTouchingTrackpad())
325   Записывает в TeleportingState значение EState::Aiming
327 Иначе
329   Записывает в TeleportingState значение EState::None
332 Записывает в TeleportLerpAlpha значение VREd::TeleportLerpTime->GetFloat()
333 Вызывает VRMode->GetWorldInteraction().AllowWorldMovement( true )
334 Записывает в TeleportTickDelay значение 0
```

<a id="sym-1144917"></a>

## AVREditorTeleporter::UpdateTeleportAim

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 337 · function

```
void AVREditorTeleporter::UpdateTeleportAim(const float DeltaTime)
```

AST · строки 337–416

```
339 Объявляет — UVREditorInteractor* VREditorInteractor = Cast<UVREditorInteractor>(InteractorTryingTeleport);
340 Если (VREditorInteractor)
342   Вызывает Show(!(VREditorInteractor->IsHoveringOverGizmo() || VREditorInteractor->IsHoveringOverUI()))
344   Объявляет — FVector LaserPointerStart, LaserPointerEnd, EndLocation;
345   Если (VREditorInteractor->GetLaserPointer(LaserPointerStart, LaserPointerEnd) && TeleportingState == EState::Aiming)
347     Объявляет — bool bAllowPushPull = VREd::TeleportAllowPushPull->GetInt() == 0 ? false : true;
349     Если (VREd::TeleportEnableChangeScale->GetInt() != 0)
351       Объявляет — const float SlideDelta = GetSlideDelta(VREditorInteractor, 0);
352       Если (SlideDelta != 0.0f)
355         Обновляет TeleportGoalScale операцией += с SlideDelta * (TeleportGoalScale * VREd::TeleportScaleSensitivity->GetFloat())
357         Объявляет — const float MinScale = VRMode->GetWorldInteraction().GetMinScale() * 0.01f;
358         Объявляет — const float MaxScale = VRMode->GetWorldInteraction().GetMaxScale() * 0.01f;
361         Записывает в TeleportGoalScale значение FMath::Clamp(TeleportGoalScale, MinScale, MaxScale)
362         Записывает в bAllowPushPull значение false
365     Иначе
365       Если (VREd::TeleportAllowScaleBackToDefault->GetInt() != 0)
367         Записывает в TeleportGoalScale значение VRMode->GetSavedEditorState().WorldToMetersScale / 100.f
369       Иначе
371         Записывает в TeleportGoalScale значение VRMode->GetWorldScaleFactor()
375     Объявляет — FHitResult HitResult = VREditorInteractor->GetHitResultFromLaserPointer(nullptr, EHitResultGizmoFilterMode::NoGizmos, nullptr, false, VREd::TeleportLaserPointerLength->GetFloat());
376     Если (HitResult.bBlockingHit && !bPushedFromEndOfLaser)
379       Записывает в OffsetDistance значение HitResult.ImpactNormal * (50 * TeleportGoalScale)
380       Объявляет — double OffsetFromImpactNormalZ = (HitResult.ImpactNormal.Z - 1.0f);
381       Обновляет OffsetFromImpactNormalZ операцией -= с (OffsetFromImpactNormalZ * VREd::TeleportOffsetMultiplier->GetFloat())
382       Записывает в OffsetDistance.Z значение OffsetFromImpactNormalZ * (((VRMode->GetHeadTransform().GetLocation().Z - VRMode->GetRoomTransform().GetLocation().Z) / VRMode->GetWorldScaleFactor()) * TeleportGoalScale)
385       Записывает в EndLocation значение HitResult.Location + OffsetDistance
388       Записывает в DragRayLength значение FVector::Dist(LaserPointerStart, HitResult.ImpactPoint)
391     Иначе
393       Записывает в EndLocation значение UpdatePushPullTeleporter(VREditorInteractor, LaserPointerStart, LaserPointerEnd, bAllowPushPull)
397     Если (VREditorInteractor->GetControllerType() != EControllerType::Navigation && !bPushedFromEndOfLaser && bAllowPushPull && GetSlideDelta(VREditorInteractor, 1) != 0.0f)
399       Записывает в bPushedFromEndOfLaser значение true
403     Если (!bInitialTeleportAim)
405       Объявляет — FVector TeleporterAndAimLocationOffset = EndLocation - GetActorLocation();
406       Если (TeleporterAndAimLocationOffset.Size() > (VRMode->GetWorldScaleFactor() * 1.0f))
408         Записывает в EndLocation значение GetActorLocation() + (TeleporterAndAimLocationOffset * VREd::TeleportDragSpeed->GetFloat())
412     Вызывает UpdateVisuals(EndLocation)
413     Записывает в bInitialTeleportAim значение false
```

<a id="sym-1144918"></a>

## AVREditorTeleporter::UpdatePushPullTeleporter

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 418 · function

```
FVector AVREditorTeleporter::UpdatePushPullTeleporter(UVREditorInteractor * VREditorInteractor,const FVector & LaserPointerStart,const FVector & LaserPointerEnd,const bool bEnablePushPull)
```

AST · строки 418–429

```
420 Если (bEnablePushPull && GetSlideDelta(VREditorInteractor, 1) != 0.0f)
422   Вызывает VREditorInteractor->CalculateDragRay(DragRayLength, DragRayLengthVelocity)
425 Объявляет — FVector Direction = LaserPointerEnd - LaserPointerStart;
426 Вызывает Direction.Normalize()
428 Возвращает (LaserPointerStart + (Direction * DragRayLength)) + OffsetDistance
```

<a id="sym-1144919"></a>

## AVREditorTeleporter::SetVisibility

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 431 · function

```
void AVREditorTeleporter::SetVisibility(const bool bVisible)
```

AST · строки 431–437

```
433 Вызывает TeleportDirectionMeshComponent->SetVisibility(bVisible)
434 Вызывает HMDMeshComponent->SetVisibility(bVisible)
435 Вызывает LeftMotionControllerMeshComponent->SetVisibility(bVisible)
436 Вызывает RightMotionControllerMeshComponent->SetVisibility(bVisible)
```

<a id="sym-1144920"></a>

## AVREditorTeleporter::SetColor

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 439 · function

```
void AVREditorTeleporter::SetColor(const FLinearColor & Color)
```

AST · строки 439–443

```
441 Объявляет — static FName StaticRoomspaceMeshColorName("Color");
442 Вызывает TeleportMID->SetVectorParameterValue(StaticRoomspaceMeshColorName, Color)
```

<a id="sym-1144921"></a>

## AVREditorTeleporter::UpdateVisuals

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 445 · function

```
void AVREditorTeleporter::UpdateVisuals(const FVector & NewLocation)
```

AST · строки 445–492

```
447 Объявляет — const float WorldScale = VRMode->GetWorldScaleFactor();
448 Объявляет — const float CalculatedScale = CalculateAnimatedScaleFactor();
449 Объявляет — const FVector AnimatedScale = FVector(TeleportGoalScale * CalculatedScale);
451 Вызывает SetActorLocation(NewLocation)
452 Объявляет — FTransform HMDTransform = VRMode->GetHeadTransform();
456 Объявляет — const FRotator TeleportDirection = FRotator(0.f, HMDTransform.GetRotation().Rotator().Yaw, 0.f);
457 Вызывает TeleportDirectionMeshComponent->SetWorldRotation(TeleportDirection)
458 Вызывает TeleportDirectionMeshComponent->SetWorldScale3D(AnimatedScale)
459 Вызывает TeleportDirectionMeshComponent->SetRelativeLocation(FVector(0.0f, 0.0f, AnimatedScale.Z * 0.5f))
462 Вызывает HMDTransform.SetLocation(FVector(NewLocation.X, NewLocation.Y, NewLocation.Z + ((VRMode->GetRoomSpaceHeadTransform().GetLocation().Z / WorldScale) * TeleportGoalScale)))
463 Вызывает HMDTransform.SetScale3D(AnimatedScale)
464 Вызывает HMDMeshComponent->SetWorldTransform(HMDTransform)
467 Объявляет — FTransform HeadToWorld = VRMode->GetHeadTransform();
468 Вызывает HeadToWorld.SetRotation(FQuat::Identity)
469 Объявляет — const FTransform RoomToWorld = VRMode->GetRoomTransform();
470 Объявляет — FTransform RoomToHeadInWorld = RoomToWorld.GetRelativeTransform(HeadToWorld);
471 Вызывает RoomToHeadInWorld.SetLocation(FVector((RoomToHeadInWorld.GetLocation() / WorldScale) * TeleportGoalScale))
473 Вызывает HMDTransform.SetRotation(FQuat::Identity)
474 Объявляет — FTransform TeleportRoomInWorld = HMDTransform + RoomToHeadInWorld;
475 Записывает в TeleportGoalLocation значение TeleportRoomInWorld.GetLocation()
478 Цикл — for (int i = 0; i < 2; i++)
480   Объявляет — UVREditorInteractor* Interactor = i == 0 ? VRMode->GetHandInteractor(EControllerHand::Left) : VRMode->GetHandInteractor(EControllerHand::Right);
481   Объявляет — UStaticMeshComponent* MotionControllerMeshComponent = i == 0 ? LeftMotionControllerMeshComponent : RightMotionControllerMeshComponent;
483   Объявляет — FTransform MotionControllerToWorld = Interactor->GetTransform();
484   Объявляет — FTransform MotionControllerToHeadInWorld = MotionControllerToWorld.GetRelativeTransform(HeadToWorld);
485   Вызывает MotionControllerToHeadInWorld.SetLocation(FVector((MotionControllerToHeadInWorld.GetLocation() / WorldScale) * TeleportGoalScale))
486   Объявляет — FTransform TeleportedMotionControllerToWorld = HMDTransform + MotionControllerToHeadInWorld;
487   Вызывает TeleportedMotionControllerToWorld.SetRotation(MotionControllerToWorld.GetRotation())
488   Вызывает TeleportedMotionControllerToWorld.SetScale3D(AnimatedScale)
490   Вызывает MotionControllerMeshComponent->SetWorldTransform(TeleportedMotionControllerToWorld)
```

<a id="sym-1144922"></a>

## AVREditorTeleporter::Show

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 494 · function

```
void AVREditorTeleporter::Show(const bool bShow)
```

AST · строки 494–510

```
497 Если (bShow)
499   Если (!bShouldBeVisible.IsSet() || bShouldBeVisible.GetValue() != bShow)
501     Записывает в bShouldBeVisible значение true
502     Записывает в FadeAlpha значение 0.0f
505 Иначе
507   Записывает в bShouldBeVisible значение false
508   Вызывает SetVisibility(false)
```

<a id="sym-1144923"></a>

## AVREditorTeleporter::UpdateFadingState

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 512 · function

```
void AVREditorTeleporter::UpdateFadingState(const float DeltaTime)
```

AST · строки 512–528

```
514 Если (bShouldBeVisible.IsSet() && bShouldBeVisible.GetValue())
516   Обновляет FadeAlpha операцией += с VREd::TeleportFadeInAnimateSpeed->GetFloat() * DeltaTime
517   Записывает в FadeAlpha значение FMath::Clamp(FadeAlpha, 0.0f, 1.0f)
519   Если (FadeAlpha > 0.0f + KINDA_SMALL_NUMBER)
522     Если (!TeleportDirectionMeshComponent->IsVisible())
524       Вызывает SetVisibility(true)
```

<a id="sym-1144924"></a>

## AVREditorTeleporter::CalculateAnimatedScaleFactor

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 530 · function

```
float AVREditorTeleporter::CalculateAnimatedScaleFactor() const
```

AST · строки 530–538

```
532 Объявляет — const float AnimationOvershootAmount = 0.7f;
533 Объявляет — const float EasedAlpha = UVREditorMode::OvershootEaseOut(FadeAlpha, AnimationOvershootAmount);
536 Объявляет — const float Scale = FMath::Max(0.1f, EasedAlpha);
537 Возвращает Scale * Scale
```

<a id="sym-1144925"></a>

## AVREditorTeleporter::GetSlideDelta_Implementation

Source/Editor/VREditor/Private/Teleporter/VREditorTeleporter.cpp, строка 540 · function

```
float AVREditorTeleporter::GetSlideDelta_Implementation(UVREditorInteractor * Interactor,const bool Axis)
```

AST · строки 540–562

```
542 Объявляет — static const FName SteamVR(TEXT("SteamVR"));
544 Объявляет — FVector2D SlideDelta = FVector2D::ZeroVector;
545 Объявляет — const bool bIsAbsolute = (VRMode->GetHMDDeviceType() == SteamVR);
546 Если (bIsAbsolute)
548   Записывает в SlideDelta значение FVector2D(Interactor->GetTrackpadSlideDelta(0), Interactor->GetTrackpadSlideDelta(1))
550 Иначе
552   Записывает в SlideDelta значение Interactor->GetTrackpadPosition()
555 Объявляет — float Result = 0.0f;
556 Если (FMath::Abs(SlideDelta[Axis]) > FMath::Abs(SlideDelta[!Axis]))
558   Записывает в Result значение (float) SlideDelta[Axis]
561 Возвращает Result
```

<a id="sym-1144926"></a>

## UVREditorBaseUserWidget::UVREditorBaseUserWidget

Source/Editor/VREditor/Private/UI/VREditorBaseUserWidget.cpp, строка 11 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UVREditorBaseUserWidget::UVREditorBaseUserWidget(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
12 Инициализирует — : Super( ObjectInitializer ), Owner( nullptr )
14 Пустое тело функции.
```

<a id="sym-1144927"></a>

## UVREditorBaseUserWidget::SetOwner

Source/Editor/VREditor/Private/UI/VREditorBaseUserWidget.cpp, строка 18 · function

```
void UVREditorBaseUserWidget::SetOwner(class AVREditorFloatingUI * NewOwner)
```

Выполняет присваивание Owner из NewOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в Owner значение NewOwner
```

<a id="sym-1144928"></a>

## UVREditorBaseUserWidget::UVREditorBaseUserWidget

Source/Editor/VREditor/Private/UI/VREditorBaseUserWidget.h, строка 27 · prototype

```
UVREditorBaseUserWidget::UVREditorBaseUserWidget(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144926)

Комментарий исходника

```
Default constructor that sets up CDO properties
```

<a id="sym-1144929"></a>

## UVREditorBaseUserWidget::GetOwner

Source/Editor/VREditor/Private/UI/VREditorBaseUserWidget.h, строка 30 · function

```
class:AVREditorFloatingUI * UVREditorBaseUserWidget::GetOwner()
```

Возвращает результат Owner.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает Owner.Get()
```

<a id="sym-1144930"></a>

## UVREditorBaseUserWidget::GetOwner

Source/Editor/VREditor/Private/UI/VREditorBaseUserWidget.h, строка 36 · function

```
const class AVREditorFloatingUI * UVREditorBaseUserWidget::GetOwner() const
```

Возвращает результат Owner.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает Owner.Get()
```

<a id="sym-1144931"></a>

## UVREditorBaseUserWidget::SetOwner

Source/Editor/VREditor/Private/UI/VREditorBaseUserWidget.h, строка 42 · prototype

```
void UVREditorBaseUserWidget::SetOwner(class AVREditorFloatingUI * NewOwner)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144927)

Комментарий исходника

```
Sets the UI system that owns this widget
```

<a id="sym-1144932"></a>

## AVREditorDockableCameraWindow::AVREditorDockableCameraWindow

Source/Editor/VREditor/Private/UI/VREditorDockableCameraWindow.cpp, строка 8 · function

```
AVREditorDockableCameraWindow::AVREditorDockableCameraWindow(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
8 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<UVREditorCameraWidgetComponent>(TEXT("WidgetComponent")))
10 Пустое тело функции.
```

<a id="sym-1144933"></a>

## AVREditorDockableCameraWindow::AVREditorDockableCameraWindow

Source/Editor/VREditor/Private/UI/VREditorDockableCameraWindow.h, строка 19 · prototype

```
AVREditorDockableCameraWindow::AVREditorDockableCameraWindow(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144932)

Комментарий исходника

```
Default constructor
```

<a id="sym-1144934"></a>

## AVREditorDockableWindow::AVREditorDockableWindow

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.cpp, строка 32 · function

```
AVREditorDockableWindow::AVREditorDockableWindow(const FObjectInitializer & ObjectInitializer)
```

AST · строки 32–42

```
32 Инициализирует — : Super(ObjectInitializer), bIsLaserAimingTowardUI(false), AimingAtMeFadeAlpha(0.0f), bIsHoveringOverSelectionBar(false), SelectionBarHoverAlpha(0.0f), bIsHoveringOverCloseButton(false), CloseButtonHoverAlpha(0.0f), DockSelectDistance(0.0f)
41 Пустое тело функции.
```

<a id="sym-1144935"></a>

## AVREditorDockableWindow::PostActorCreated

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.cpp, строка 44 · function

```
void AVREditorDockableWindow::PostActorCreated()
```

AST · строки 44–133

```
46 Вызывает Super::PostActorCreated()
48 Объявляет — const UVREditorAssetContainer& AssetContainer = UVREditorMode::LoadAssetContainer();
51 Вызывает SetWindowMesh(AssetContainer.WindowMesh)
53 Объявляет — UMaterialInterface* HoverMaterial = AssetContainer.WindowMaterial;
54 Объявляет — UMaterialInterface* TranslucentHoverMaterial = AssetContainer.WindowMaterial;
56 Объявляет — const FRotator RelativeRotation(30.f, 0.f, 0.f);
58 Объявляет — UStaticMesh* DockingMesh = AssetContainer.DockingButtonMesh;
60 Записывает в DockButtonMeshComponent значение NewObject<UStaticMeshComponent>(this, TEXT( "DockMesh" ) )
61 Вызывает DockButtonMeshComponent->SetupAttachment(RootComponent)
62 Вызывает DockButtonMeshComponent->RegisterComponent()
63 Вызывает DockButtonMeshComponent->SetStaticMesh(DockingMesh)
64 Вызывает DockButtonMeshComponent->SetMobility( EComponentMobility::Movable )
66 Вызывает DockButtonMeshComponent->SetGenerateOverlapEvents(false)
67 Вызывает DockButtonMeshComponent->SetCanEverAffectNavigation( false )
68 Записывает в DockButtonMeshComponent->bCastDynamicShadow значение false
69 Записывает в DockButtonMeshComponent->bCastStaticShadow значение false
70 Записывает в DockButtonMeshComponent->bAffectDistanceFieldLighting значение false
71 Вызывает DockButtonMeshComponent->SetRelativeRotation(RelativeRotation)
74 Записывает в DockButtonMID значение UMaterialInstanceDynamic::Create( HoverMaterial, GetTransientPackage() )
75 Вызывает check(DockButtonMID != nullptr )
76 Вызывает DockButtonMeshComponent->SetMaterial( 0, DockButtonMID)
77 Вызывает DockButtonMeshComponent->SetMaterial(1, DockButtonMID)
79 Объявляет — UStaticMesh* SelectionMesh = AssetContainer.WindowSelectionBarMesh;
81 Записывает в SelectionBarMeshComponent значение NewObject<UStaticMeshComponent>(this, TEXT("SelectionBarMesh"))
82 Вызывает SelectionBarMeshComponent->SetupAttachment(RootComponent)
83 Вызывает SelectionBarMeshComponent->SetMobility(EComponentMobility::Movable)
84 Вызывает SelectionBarMeshComponent->RegisterComponent()
85 Вызывает SelectionBarMeshComponent->SetStaticMesh(SelectionMesh)
86 Вызывает SelectionBarMeshComponent->SetGenerateOverlapEvents(false)
87 Вызывает SelectionBarMeshComponent->SetCanEverAffectNavigation(false)
88 Записывает в SelectionBarMeshComponent->bCastDynamicShadow значение false
89 Записывает в SelectionBarMeshComponent->bCastStaticShadow значение false
90 Записывает в SelectionBarMeshComponent->bAffectDistanceFieldLighting значение false
91 Вызывает SelectionBarMeshComponent->SetRelativeRotation(RelativeRotation)
94 Записывает в SelectionBarMID значение UMaterialInstanceDynamic::Create(HoverMaterial, GetTransientPackage())
95 Вызывает check(SelectionBarMID != nullptr)
96 Вызывает SelectionBarMeshComponent->SetMaterial(0, SelectionBarMID)
97 Записывает в SelectionBarTranslucentMID значение UMaterialInstanceDynamic::Create(TranslucentHoverMaterial, GetTransientPackage())
98 Вызывает check(SelectionBarTranslucentMID != nullptr)
99 Вызывает SelectionBarMeshComponent->SetMaterial(1, SelectionBarTranslucentMID)
103 Объявляет — UStaticMesh* CloseButtonMesh = AssetContainer.WindowCloseButtonMesh;
105 Записывает в CloseButtonMeshComponent значение NewObject<UStaticMeshComponent>(this, TEXT("CloseButtonMesh"))
106 Вызывает CloseButtonMeshComponent->SetStaticMesh(CloseButtonMesh)
107 Вызывает CloseButtonMeshComponent->SetMobility(EComponentMobility::Movable)
108 Вызывает CloseButtonMeshComponent->SetupAttachment(RootComponent)
109 Вызывает CloseButtonMeshComponent->RegisterComponent()
110 Вызывает CloseButtonMeshComponent->SetGenerateOverlapEvents(false)
111 Вызывает CloseButtonMeshComponent->SetCanEverAffectNavigation(false)
112 Записывает в CloseButtonMeshComponent->bCastDynamicShadow значение false
113 Записывает в CloseButtonMeshComponent->bCastStaticShadow значение false
114 Записывает в CloseButtonMeshComponent->bAffectDistanceFieldLighting значение false
115 Вызывает CloseButtonMeshComponent->SetRelativeRotation(RelativeRotation)
117 Записывает в CloseButtonMID значение UMaterialInstanceDynamic::Create(HoverMaterial, GetTransientPackage())
118 Вызывает check(CloseButtonMID != nullptr)
119 Вызывает CloseButtonMeshComponent->SetMaterial(0, CloseButtonMID)
120 Записывает в CloseButtonTranslucentMID значение UMaterialInstanceDynamic::Create(TranslucentHoverMaterial, GetTransientPackage())
121 Вызывает check(CloseButtonTranslucentMID != nullptr)
122 Вызывает CloseButtonMeshComponent->SetMaterial(1, CloseButtonTranslucentMID)
127 Вызывает SelectionBarMeshComponent->SetVisibility(false)
128 Вызывает CloseButtonMeshComponent->SetVisibility(false)
131 Записывает в DragOperationComponent значение NewObject<UViewportDragOperationComponent>(this, TEXT("DragOperation"))
132 Вызывает DragOperationComponent->SetDragOperationClass(UDockableWindowDragOperation::StaticClass())
```

<a id="sym-1144936"></a>

## AVREditorDockableWindow::SetupWidgetComponent

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.cpp, строка 137 · function

```
void AVREditorDockableWindow::SetupWidgetComponent()
```

AST · строки 137–158

```
139 Вызывает Super::SetupWidgetComponent()
142 Если (CreationContext.bMaskOutWidgetBackground)
144   Вызывает WidgetComponent->SetOpacityFromTexture(1.0f)
145   Вызывает WidgetComponent->SetBackgroundColor(FLinearColor::Transparent)
146   Вызывает WidgetComponent->SetBlendMode(EWidgetBlendMode::Transparent)
149 Иначе
151   Вызывает WidgetComponent->SetOpacityFromTexture(0.0f)
152   Вызывает WidgetComponent->SetBackgroundColor(FLinearColor::Black)
153   Вызывает WidgetComponent->SetBlendMode(EWidgetBlendMode::Opaque)
156 Вызывает SetSelectionBarColor( GetOwner().GetOwner().GetColor( UVREditorMode::EColors::UISelectionBarColor ) )
157 Вызывает SetCloseButtonColor( GetOwner().GetOwner().GetColor( UVREditorMode::EColors::UICloseButtonColor ) )
```

<a id="sym-1144937"></a>

## AVREditorDockableWindow::SetCollision

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.cpp, строка 161 · function

```
void AVREditorDockableWindow::SetCollision(const ECollisionEnabled::Type InCollisionType,const ECollisionResponse InCollisionResponse,const ECollisionChannel InCollisionChannel)
```

AST · строки 161–170

```
163 Вызывает AVREditorFloatingUI::SetCollision(InCollisionType, InCollisionResponse, InCollisionChannel)
165 Вызывает SelectionBarMeshComponent->SetCollisionEnabled(InCollisionType)
166 Вызывает SelectionBarMeshComponent->SetCollisionResponseToAllChannels(InCollisionResponse)
167 Вызывает SelectionBarMeshComponent->SetCollisionObjectType(InCollisionChannel)
168 Вызывает CloseButtonMeshComponent->SetCollisionEnabled(InCollisionType)
169 Вызывает CloseButtonMeshComponent->SetCollisionResponseToAllChannels(InCollisionResponse)
```

<a id="sym-1144938"></a>

## AVREditorDockableWindow::TickManually

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.cpp, строка 173 · function

```
void AVREditorDockableWindow::TickManually(float DeltaTime)
```

AST · строки 173–333

```
175 Вызывает Super::TickManually( DeltaTime )
177 Если ( WidgetComponent->IsVisible() )
179   Объявляет — const FVector2D Size = GetSize();
180   Объявляет — const float WorldScaleFactor = GetOwner().GetOwner().GetWorldScaleFactor();
181   Объявляет — const FVector AnimatedScale = CalculateAnimatedScale();
183   Объявляет — const float CurrentScaleFactor = GetDockedTo() == EDockedTo::Nothing ? WorldPlacedScaleFactor : WorldScaleFactor;
185   Записывает в bIsLaserAimingTowardUI значение false
187   Если (!GetOwner().IsDraggingDockUI())
189     Объявляет — const FTransform UICapsuleTransform = this->GetActorTransform();
191     Объявляет — const FVector UICapsuleStart = FVector( 0.0f, 0.0f, -Size.Y * 0.4f ) * CurrentScaleFactor * AnimatedScale;
192     Объявляет — const FVector UICapsuleEnd = FVector( 0.0f, 0.0f, Size.Y * 0.4f ) * CurrentScaleFactor * AnimatedScale;
193     Объявляет — const float UICapsuleLocalRadius = (float)Size.X * 0.5f * CurrentScaleFactor * (float)AnimatedScale.Y;
194     Объявляет — const float MinDistanceToUICapsule = 10.0f * CurrentScaleFactor * (float)AnimatedScale.Y;
195     Объявляет — const FVector UIForwardVector = FVector::ForwardVector;
196     Объявляет — const float MinDotForAimingAtOtherHand = -1.1f;
198     Перебор — for( UViewportInteractor* Interactor : GetOwner().GetOwner().GetWorldInteraction().GetInteractors() )
200       Если ( GetOwner().GetOwner().IsHandAimingTowardsCapsule( Interactor, UICapsuleTransform, UICapsuleStart, UICapsuleEnd, UICapsuleLocalRadius, MinDistanceToUICapsule, UIForwardVector, MinDotForAimingAtOtherHand ) )
202         Записывает в bIsLaserAimingTowardUI значение true
206     Если ( bIsLaserAimingTowardUI )
208       Обновляет AimingAtMeFadeAlpha операцией += с DeltaTime / VREd::DockUIFadeAnimationDuration->GetFloat()
210     Иначе
212       Обновляет AimingAtMeFadeAlpha операцией -= с DeltaTime / VREd::DockUIFadeAnimationDuration->GetFloat()
212       Операция — ;
214     Записывает в AimingAtMeFadeAlpha значение FMath::Clamp( AimingAtMeFadeAlpha, 0.0f, 1.0f )
217   Объявляет — const float AnimationOvershootAmount = 1.0f;
218   Объявляет — float EasedAimingAtMeFadeAlpha = UVREditorMode::OvershootEaseOut( AimingAtMeFadeAlpha, AnimationOvershootAmount );
223   Объявляет — const bool bIsVisible = CreationContext.bHideWindowHandles ? false : (EasedAimingAtMeFadeAlpha > KINDA_SMALL_NUMBER ? true : false);
225   Вызывает DockButtonMeshComponent->SetVisibility(bIsVisible)
226   Вызывает SelectionBarMeshComponent->SetVisibility(bIsVisible)
227   Вызывает CloseButtonMeshComponent->SetVisibility(bIsVisible)
230   Если (CreationContext.bHideWindowHandles)
232     Вызывает DockButtonMeshComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
233     Вызывает SelectionBarMeshComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
234     Вызывает CloseButtonMeshComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
238   Если (CreationContext.bNoCloseButton)
240     Вызывает CloseButtonMeshComponent->SetVisibility(false)
241     Вызывает CloseButtonMeshComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
244   Записывает в EasedAimingAtMeFadeAlpha значение FMath::Max( 0.001f, EasedAimingAtMeFadeAlpha )
247   Если (bIsHoveringOverDockButton)
249     Обновляет DockButtonHoverAlpha операцией += с DeltaTime / VREd::DockUIHoverAnimationDuration->GetFloat()
251   Иначе
253     Обновляет DockButtonHoverAlpha операцией -= с DeltaTime / VREd::DockUIHoverAnimationDuration->GetFloat()
253     Операция — ;
255   Записывает в DockButtonHoverAlpha значение FMath::Clamp(DockButtonHoverAlpha, 0.0f, 1.0f)
258   Объявляет — const FVector DockButtonSize(5.0f, Size.X * 0.12f, Size.X * 0.1f);
259   Объявляет — FVector DockButtonScale = DockButtonSize * AnimatedScale * CurrentScaleFactor * EasedAimingAtMeFadeAlpha;
260   Обновляет DockButtonScale операцией *= с FMath::Lerp(1.0f, VREd::DockUIHoverScale->GetFloat(), DockButtonHoverAlpha)
262   Вызывает DockButtonMeshComponent->SetRelativeScale3D(DockButtonScale)
263   Объявляет — const FVector DockButtonRelativeLocation = FVector( 6.5f, ((Size.X * 0.5f) - (DockButtonSize.Y * 0.5f)), -(Size.Y * 0.5f + (DockButtonSize.Z * 1.5f) + VREd::DockUISelectionBarVerticalOffset->GetFloat())) * AnimatedScale * CurrentScaleFactor;
267   Вызывает DockButtonMeshComponent->SetRelativeLocation(DockButtonRelativeLocation)
269   Вызывает SetDockButtonColor(GetOwner().GetOwner().GetColor(bIsHoveringOverDockButton ? UVREditorMode::EColors::UICloseButtonHoverColor : GetDockedTo() == EDockedTo::Nothing ? UVREditorMode::EColors::SelectionColor : UVREditorMode::EColors::UICloseButtonColor))
274   Если (bIsHoveringOverCloseButton)
276     Обновляет CloseButtonHoverAlpha операцией += с DeltaTime / VREd::DockUIHoverAnimationDuration->GetFloat()
278   Иначе
280     Обновляет CloseButtonHoverAlpha операцией -= с DeltaTime / VREd::DockUIHoverAnimationDuration->GetFloat()
280     Операция — ;
282   Записывает в CloseButtonHoverAlpha значение FMath::Clamp(CloseButtonHoverAlpha, 0.0f, 1.0f)
285   Объявляет — const FVector CloseButtonSize(20.0f, Size.X * 0.1f, Size.X * 0.1f);
286   Объявляет — FVector CloseButtonScale = CloseButtonSize * AnimatedScale * CurrentScaleFactor * EasedAimingAtMeFadeAlpha;
287   Обновляет CloseButtonScale операцией *= с FMath::Lerp(1.0f, VREd::DockUIHoverScale->GetFloat(), CloseButtonHoverAlpha)
289   Вызывает CloseButtonMeshComponent->SetRelativeScale3D(CloseButtonScale)
290   Объявляет — const FVector CloseButtonRelativeLocation = FVector( 4.0f, -((Size.X * 0.5f) - (CloseButtonSize.Y * 0.5f)), -(Size.Y * 0.5f + CloseButtonSize.Z + VREd::DockUISelectionBarVerticalOffset->GetFloat())) * AnimatedScale * CurrentScaleFactor;
294   Вызывает CloseButtonMeshComponent->SetRelativeLocation(CloseButtonRelativeLocation)
296   Вызывает SetCloseButtonColor(GetOwner().GetOwner().GetColor(bIsHoveringOverCloseButton ? UVREditorMode::EColors::UICloseButtonHoverColor : UVREditorMode::EColors::UICloseButtonColor))
301   Если ( bIsHoveringOverSelectionBar )
303     Обновляет SelectionBarHoverAlpha операцией += с DeltaTime / VREd::DockUIHoverAnimationDuration->GetFloat()
305   Иначе
307     Обновляет SelectionBarHoverAlpha операцией -= с DeltaTime / VREd::DockUIHoverAnimationDuration->GetFloat()
307     Операция — ;
309   Записывает в SelectionBarHoverAlpha значение FMath::Clamp( SelectionBarHoverAlpha, 0.0f, 1.0f )
312   Объявляет — float SelectionBarWidth = CreationContext.bNoCloseButton ? 0.82f : 0.7f;
314   Объявляет — const FVector SelectionBarSize(20.0f, Size.X * SelectionBarWidth, Size.X * 0.1f);
315   Объявляет — FVector SelectionBarScale = SelectionBarSize * AnimatedScale * CurrentScaleFactor;
316   Обновляет SelectionBarScale операцией *= с FMath::Lerp( 1.0f, VREd::DockUIHoverScale->GetFloat(), SelectionBarHoverAlpha )
319   Обновляет SelectionBarScale.Z операцией *= с EasedAimingAtMeFadeAlpha
321   Вызывает SelectionBarMeshComponent->SetRelativeScale3D( SelectionBarScale )
322   Объявляет — const FVector SelectionBarRelativeLocation = FVector( 4.0f, (Size.X * 0.5f - (SelectionBarSize.Y * 0.5f) - (1.5f * CloseButtonSize.Y)), -(Size.Y * 0.5f + SelectionBarSize.Z + VREd::DockUISelectionBarVerticalOffset->GetFloat())) * AnimatedScale * CurrentScaleFactor;
326   Вызывает SelectionBarMeshComponent->SetRelativeLocation( SelectionBarRelativeLocation )
328   Вызывает SetSelectionBarColor( GetOwner().GetOwner().GetColor( bIsHoveringOverSelectionBar ? UVREditorMode::EColors::UISelectionBarHoverColor : UVREditorMode::EColors::UISelectionBarColor ) )
```

<a id="sym-1144939"></a>

## AVREditorDockableWindow::UpdateRelativeRoomTransform

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.cpp, строка 335 · function

```
void AVREditorDockableWindow::UpdateRelativeRoomTransform()
```

AST · строки 335–348

```
337 Объявляет — const FTransform RoomToWorld = GetOwner().GetOwner().GetRoomTransform();
338 Объявляет — const FTransform WorldToRoom = RoomToWorld.Inverse();
340 Объявляет — const FTransform WindowToWorldTransform = GetActorTransform();
341 Объявляет — const FTransform WindowToRoomTransform = WindowToWorldTransform * WorldToRoom;
343 Объявляет — const FVector RoomSpaceWindowLocation = WindowToRoomTransform.GetLocation() / GetOwner().GetOwner().GetWorldScaleFactor();
343 Операция — ;
344 Объявляет — const FQuat RoomSpaceWindowRotation = WindowToRoomTransform.GetRotation();
346 Вызывает SetRelativeOffset( RoomSpaceWindowLocation )
347 Вызывает SetLocalRotation( RoomSpaceWindowRotation.Rotator() )
```

<a id="sym-1144940"></a>

## AVREditorDockableWindow::GetCloseButtonMeshComponent

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.cpp, строка 350 · function

```
UStaticMeshComponent * AVREditorDockableWindow::GetCloseButtonMeshComponent() const
```

AST · строки 350–353

```
352 Возвращает CloseButtonMeshComponent
```

<a id="sym-1144941"></a>

## AVREditorDockableWindow::GetSelectionBarMeshComponent

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.cpp, строка 355 · function

```
UStaticMeshComponent * AVREditorDockableWindow::GetSelectionBarMeshComponent() const
```

AST · строки 355–358

```
357 Возвращает SelectionBarMeshComponent
```

<a id="sym-1144942"></a>

## AVREditorDockableWindow::GetDockSelectDistance

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.cpp, строка 360 · function

```
float AVREditorDockableWindow::GetDockSelectDistance() const
```

AST · строки 360–363

```
362 Возвращает DockSelectDistance
```

<a id="sym-1144943"></a>

## AVREditorDockableWindow::SetDockSelectDistance

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.cpp, строка 365 · function

```
void AVREditorDockableWindow::SetDockSelectDistance(const float InDockDistance)
```

Выполняет присваивание DockSelectDistance из InDockDistance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 365–368

```
367 Записывает в DockSelectDistance значение InDockDistance
```

<a id="sym-1144944"></a>

## AVREditorDockableWindow::OnPressed

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.cpp, строка 370 · function

```
void AVREditorDockableWindow::OnPressed(UViewportInteractor * Interactor,const FHitResult & InHitResult,bool & bOutResultedInDrag)
```

AST · строки 370–403

```
372 Записывает в bOutResultedInDrag значение false
374 Объявляет — UVREditorInteractor* VREditorInteractor = Cast<UVREditorInteractor>( Interactor );
375 Если ( VREditorInteractor != nullptr )
377   Если ( InHitResult.Component == GetCloseButtonMeshComponent() )
380     Объявляет — const bool bShouldShow = false;
381     Объявляет — const bool bSpawnInFront = false;
382     Вызывает GetOwner().ShowEditorUIPanel(this, VREditorInteractor, bShouldShow, bSpawnInFront)
384   Если (InHitResult.Component == DockButtonMeshComponent)
386     Если (GetDockedTo() == EDockedTo::Nothing)
388       Вызывает SetDockedTo(EDockedTo::Room)
390     Иначе
390       Если (GetDockedTo() == EDockedTo::Room)
392         Вызывает SetDockedTo(EDockedTo::Nothing)
393         Записывает в WorldPlacedScaleFactor значение GetOwner().GetOwner().GetWorldScaleFactor()
396   Иначе
396     Если (InHitResult.Component == GetSelectionBarMeshComponent() && !GetOwner().IsDraggingPanelFromOpen())
398       Записывает в bOutResultedInDrag значение true
399       Вызывает SetDockSelectDistance((float)(InHitResult.TraceStart - InHitResult.Location ).Size())
400       Вызывает GetOwner().StartDraggingDockUI(this, VREditorInteractor, DockSelectDistance)
```

<a id="sym-1144945"></a>

## AVREditorDockableWindow::OnHover

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.cpp, строка 405 · function

```
void AVREditorDockableWindow::OnHover(UViewportInteractor * Interactor)
```

AST · строки 405–408

```
406 Пустое тело функции.
```

<a id="sym-1144946"></a>

## AVREditorDockableWindow::OnHoverEnter

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.cpp, строка 410 · function

```
void AVREditorDockableWindow::OnHoverEnter(UViewportInteractor * Interactor,const FHitResult & InHitResult)
```

AST · строки 410–426

```
412 Если ( SelectionBarMeshComponent == InHitResult.GetComponent() )
414   Записывает в bIsHoveringOverSelectionBar значение true
417 Если ( CloseButtonMeshComponent == InHitResult.GetComponent() )
419   Записывает в bIsHoveringOverCloseButton значение true
422 Если (DockButtonMeshComponent == InHitResult.GetComponent())
424   Записывает в bIsHoveringOverDockButton значение true
```

<a id="sym-1144947"></a>

## AVREditorDockableWindow::OnHoverLeave

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.cpp, строка 428 · function

```
void AVREditorDockableWindow::OnHoverLeave(UViewportInteractor * Interactor,const UActorComponent * NewComponent)
```

AST · строки 428–450

```
430 Объявляет — UActorComponent* OtherInteractorHoveredComponent = nullptr;
431 Если ( Interactor->GetOtherInteractor() != nullptr )
433   Записывает в OtherInteractorHoveredComponent значение Interactor->GetOtherInteractor()->GetLastHoverComponent()
436 Если ( OtherInteractorHoveredComponent != SelectionBarMeshComponent && NewComponent != SelectionBarMeshComponent && !GetDragOperationComponent()->IsDragging() )
438   Записывает в bIsHoveringOverSelectionBar значение false
441 Если ( OtherInteractorHoveredComponent != CloseButtonMeshComponent && NewComponent != CloseButtonMeshComponent )
443   Записывает в bIsHoveringOverCloseButton значение false
446 Если (OtherInteractorHoveredComponent != DockButtonMeshComponent && NewComponent != DockButtonMeshComponent)
448   Записывает в bIsHoveringOverDockButton значение false
```

<a id="sym-1144948"></a>

## AVREditorDockableWindow::OnDragRelease

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.cpp, строка 452 · function

```
void AVREditorDockableWindow::OnDragRelease(UViewportInteractor * Interactor)
```

AST · строки 452–460

```
454 Объявляет — UVREditorInteractor* VREditorInteractor = Cast<UVREditorInteractor>( Interactor );
455 Если ( VREditorInteractor != nullptr )
457   Объявляет — UVREditorUISystem& UISystem = GetOwner();
458   Вызывает UISystem.StopDraggingDockUI( VREditorInteractor )
```

<a id="sym-1144949"></a>

## AVREditorDockableWindow::GetDragOperationComponent

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.cpp, строка 462 · function

```
UViewportDragOperationComponent * AVREditorDockableWindow::GetDragOperationComponent()
```

AST · строки 462–465

```
464 Возвращает DragOperationComponent
```

<a id="sym-1144950"></a>

## AVREditorDockableWindow::SetWindowMesh

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.cpp, строка 467 · function

```
void AVREditorDockableWindow::SetWindowMesh(UStaticMesh * WindowMesh)
```

AST · строки 467–471

```
469 Вызывает WindowMeshComponent->SetStaticMesh(WindowMesh)
470 Вызывает check(WindowMeshComponent != nullptr)
```

<a id="sym-1144951"></a>

## AVREditorDockableWindow::SetSelectionBarColor

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.cpp, строка 473 · function

```
void AVREditorDockableWindow::SetSelectionBarColor(const FLinearColor & LinearColor)
```

AST · строки 473–478

```
475 Объявляет — static FName StaticColorParameterName( "Color" );
476 Вызывает SelectionBarMID->SetVectorParameterValue( StaticColorParameterName, LinearColor )
477 Вызывает SelectionBarTranslucentMID->SetVectorParameterValue( StaticColorParameterName, LinearColor )
```

<a id="sym-1144952"></a>

## AVREditorDockableWindow::SetCloseButtonColor

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.cpp, строка 480 · function

```
void AVREditorDockableWindow::SetCloseButtonColor(const FLinearColor & LinearColor)
```

AST · строки 480–485

```
482 Объявляет — static FName StaticColorParameterName( "Color" );
483 Вызывает CloseButtonMID->SetVectorParameterValue( StaticColorParameterName, LinearColor )
484 Вызывает CloseButtonTranslucentMID->SetVectorParameterValue( StaticColorParameterName, LinearColor )
```

<a id="sym-1144953"></a>

## AVREditorDockableWindow::SetDockButtonColor

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.cpp, строка 487 · function

```
void AVREditorDockableWindow::SetDockButtonColor(const FLinearColor & LinearColor)
```

AST · строки 487–491

```
489 Объявляет — static FName StaticColorParameterName("Color");
490 Вызывает DockButtonMID->SetVectorParameterValue(StaticColorParameterName, LinearColor)
```

<a id="sym-1144954"></a>

## UDockableWindowDragOperation::ExecuteDrag

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.cpp, строка 496 · function

```
void UDockableWindowDragOperation::ExecuteDrag(UViewportInteractor * Interactor,IViewportInteractableInterface * Interactable)
```

AST · строки 496–548

```
500 Если (!Interactable || !IsValid(Interactable->_getUObject()) || !Interactable->_getUObject()->IsA(AVREditorDockableWindow::StaticClass()))
502   Завершает вызов без значения
504 Объявляет — AVREditorDockableWindow* DockableWindow = (AVREditorDockableWindow*)Interactable->_getUObject();
506 Объявляет — UVREditorInteractor* VREditorInteractor = Cast<UVREditorInteractor>(Interactor);
507 Если ( VREditorInteractor && DockableWindow )
509   Объявляет — UVREditorUISystem& UISystem = DockableWindow->GetOwner();
511   Если (UISystem.CanScalePanel())
513     Объявляет — float NewUIScale = DockableWindow->GetScale() + VREditorInteractor->GetSlideDelta();
514     Если (NewUIScale <= UISystem.GetMinDockWindowSize())
516       Записывает в NewUIScale значение UISystem.GetMinDockWindowSize()
518     Иначе
518       Если (NewUIScale >= UISystem.GetMaxDockWindowSize())
520         Записывает в NewUIScale значение UISystem.GetMaxDockWindowSize()
522     Вызывает DockableWindow->SetScale(NewUIScale)
525   Объявляет — const FTransform UIToWorld = UISystem.MakeDockableUITransform( DockableWindow, VREditorInteractor, DockableWindow->GetDockSelectDistance() );
526   Объявляет — FTransform SmoothedUIToWorld = UIToWorld;
527   Если ( LastUIToWorld.IsSet() )
529     Вызывает SmoothedUIToWorld.Blend( UIToWorld, LastUIToWorld.GetValue(), VREd::DockUIDragSmoothingAmount->GetFloat() )
533   Объявляет — const FTransform LaserImpactToWorld = UISystem.MakeDockableUITransformOnLaser( DockableWindow, VREditorInteractor, DockableWindow->GetDockSelectDistance() );
534   Объявляет — FTransform SmoothedLaserImpactToWorld = LaserImpactToWorld;
535   Если ( LastLaserImpactToWorld.IsSet() )
537     Вызывает SmoothedLaserImpactToWorld.Blend( LaserImpactToWorld, LastLaserImpactToWorld.GetValue(), VREd::DockUIDragSmoothingAmount->GetFloat() )
540   Вызывает DockableWindow->SetActorTransform( SmoothedUIToWorld )
541   Вызывает DockableWindow->UpdateRelativeRoomTransform()
543   Вызывает Interactor->SetHoverLocation(SmoothedLaserImpactToWorld.GetLocation())
545   Записывает в LastUIToWorld значение SmoothedUIToWorld
546   Записывает в LastLaserImpactToWorld значение SmoothedLaserImpactToWorld
```

<a id="sym-1144955"></a>

## AVREditorDockableWindow::AVREditorDockableWindow

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.h, строка 30 · prototype

```
AVREditorDockableWindow::AVREditorDockableWindow(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144934)

Комментарий исходника

```
Default constructor
```

<a id="sym-1144956"></a>

## AVREditorDockableWindow::PostActorCreated

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.h, строка 31 · prototype

```
void AVREditorDockableWindow::PostActorCreated()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144935)

<a id="sym-1144957"></a>

## AVREditorDockableWindow::TickManually

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.h, строка 34 · prototype

```
void AVREditorDockableWindow::TickManually(float DeltaTime)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144938)

Комментарий исходника

```
Updates the meshes for the UI
```

<a id="sym-1144958"></a>

## AVREditorDockableWindow::UpdateRelativeRoomTransform

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.h, строка 37 · prototype

```
void AVREditorDockableWindow::UpdateRelativeRoomTransform()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144939)

Комментарий исходника

```
Updates the last dragged relative position
```

<a id="sym-1144959"></a>

## AVREditorDockableWindow::GetCloseButtonMeshComponent

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.h, строка 40 · prototype

```
UStaticMeshComponent * AVREditorDockableWindow::GetCloseButtonMeshComponent() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144940)

Комментарий исходника

```
Gets the close button component
```

<a id="sym-1144960"></a>

## AVREditorDockableWindow::GetSelectionBarMeshComponent

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.h, строка 43 · prototype

```
UStaticMeshComponent * AVREditorDockableWindow::GetSelectionBarMeshComponent() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144941)

Комментарий исходника

```
Gets the selection bar component
```

<a id="sym-1144961"></a>

## AVREditorDockableWindow::GetDockSelectDistance

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.h, строка 46 · prototype

```
float AVREditorDockableWindow::GetDockSelectDistance() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144942)

Комментарий исходника

```
Gets the distance between the interactor and the window when starting drag
```

<a id="sym-1144962"></a>

## AVREditorDockableWindow::SetDockSelectDistance

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.h, строка 49 · prototype

```
void AVREditorDockableWindow::SetDockSelectDistance(const float InDockDistance)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144943)

Комментарий исходника

```
Set the distance between the interactor and the window when starting drag
```

<a id="sym-1144963"></a>

## AVREditorDockableWindow::OnPressed

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.h, строка 52 · prototype

```
void AVREditorDockableWindow::OnPressed(UViewportInteractor * Interactor,const FHitResult & InHitResult,bool & bOutResultedInDrag)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144944)

Комментарий исходника

```
IViewportInteractableInterface
```

<a id="sym-1144964"></a>

## AVREditorDockableWindow::OnHover

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.h, строка 53 · prototype

```
void AVREditorDockableWindow::OnHover(UViewportInteractor * Interactor)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144945)

<a id="sym-1144965"></a>

## AVREditorDockableWindow::OnHoverEnter

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.h, строка 56 · prototype

```
void AVREditorDockableWindow::OnHoverEnter(UViewportInteractor * Interactor,const FHitResult & InHitResult)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144946)

Комментарий исходника

```
Enter hover with laser changes the color of SelectionMesh and CloseButtonMesh
```

<a id="sym-1144966"></a>

## AVREditorDockableWindow::OnHoverLeave

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.h, строка 59 · prototype

```
void AVREditorDockableWindow::OnHoverLeave(UViewportInteractor * Interactor,const UActorComponent * NewComponent)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144947)

Комментарий исходника

```
Leaving hover with laser changes the color of SelectionMesh and CloseButtonMesh
```

<a id="sym-1144967"></a>

## AVREditorDockableWindow::OnDragRelease

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.h, строка 60 · prototype

```
void AVREditorDockableWindow::OnDragRelease(UViewportInteractor * Interactor)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144948)

<a id="sym-1144968"></a>

## AVREditorDockableWindow::GetDragOperationComponent

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.h, строка 61 · prototype

```
class:UViewportDragOperationComponent * AVREditorDockableWindow::GetDragOperationComponent()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144949)

<a id="sym-1144969"></a>

## AVREditorDockableWindow::CanBeSelected

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.h, строка 62 · function

```
bool AVREditorDockableWindow::CanBeSelected()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–62

```
62 Возвращает false
```

<a id="sym-1144970"></a>

## AVREditorDockableWindow::SetupWidgetComponent

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.h, строка 67 · prototype

```
void AVREditorDockableWindow::SetupWidgetComponent()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144936)

Комментарий исходника

```
AVREditorFloatingUI overrides
```

<a id="sym-1144971"></a>

## AVREditorDockableWindow::SetCollision

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.h, строка 68 · prototype

```
void AVREditorDockableWindow::SetCollision(const ECollisionEnabled::Type InCollisionType,const ECollisionResponse InCollisionResponse,const ECollisionChannel InCollisionChannel)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144937)

<a id="sym-1144972"></a>

## AVREditorDockableWindow::SetWindowMesh

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.h, строка 73 · prototype

```
void AVREditorDockableWindow::SetWindowMesh(UStaticMesh * WindowMesh)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144950)

Комментарий исходника

```
Set the static mesh for the main window that backs our content
```

<a id="sym-1144973"></a>

## AVREditorDockableWindow::SetSelectionBarColor

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.h, строка 76 · prototype

```
void AVREditorDockableWindow::SetSelectionBarColor(const FLinearColor & LinearColor)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144951)

Комментарий исходника

```
Set the color on the dynamic materials of the selection bar
```

<a id="sym-1144974"></a>

## AVREditorDockableWindow::SetCloseButtonColor

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.h, строка 79 · prototype

```
void AVREditorDockableWindow::SetCloseButtonColor(const FLinearColor & LinearColor)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144952)

Комментарий исходника

```
Set the color on the dynamic materials of the close button
```

<a id="sym-1144975"></a>

## AVREditorDockableWindow::SetDockButtonColor

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.h, строка 82 · prototype

```
void AVREditorDockableWindow::SetDockButtonColor(const FLinearColor & LinearColor)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144953)

Комментарий исходника

```
Set the color on the dynamic materials of the dock button
```

<a id="sym-1144976"></a>

## UDockableWindowDragOperation::ExecuteDrag

Source/Editor/VREditor/Private/UI/VREditorDockableWindow.h, строка 159 · prototype

```
void UDockableWindowDragOperation::ExecuteDrag(class UViewportInteractor * Interactor,IViewportInteractableInterface * Interactable)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144954)

Комментарий исходника

```
IViewportDragOperation
```

<a id="sym-1144977"></a>

## AVREditorFloatingCameraUI::AVREditorFloatingCameraUI

Source/Editor/VREditor/Private/UI/VREditorFloatingCameraUI.cpp, строка 23 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AVREditorFloatingCameraUI::AVREditorFloatingCameraUI(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–38

```
24 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<UVREditorCameraWidgetComponent>(TEXT("WidgetComponent"))), OffsetFromCamera( -25.0f, 0.0f, 30.0f )
27 Если (HasAnyFlags(RF_ClassDefaultObject))
29   Завершает вызов без значения
33 Объявляет — const UVREditorAssetContainer& AssetContainer = UVREditorMode::LoadAssetContainer();
34 Объявляет — UStaticMesh* WindowMesh = AssetContainer.WindowMesh;
35 Вызывает WindowMeshComponent->SetStaticMesh(WindowMesh)
36 Вызывает check(WindowMeshComponent != nullptr)
```

<a id="sym-1144978"></a>

## AVREditorFloatingCameraUI::SetLinkedActor

Source/Editor/VREditor/Private/UI/VREditorFloatingCameraUI.cpp, строка 40 · function

```
void AVREditorFloatingCameraUI::SetLinkedActor(class AActor * InActor)
```

Выполняет присваивание LinkedActor из InActor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в LinkedActor значение InActor
```

<a id="sym-1144979"></a>

## AVREditorFloatingCameraUI::MakeCustomUITransform

Source/Editor/VREditor/Private/UI/VREditorFloatingCameraUI.cpp, строка 45 · function

```
FTransform AVREditorFloatingCameraUI::MakeCustomUITransform()
```

AST · строки 45–59

```
47 Объявляет — FTransform CameraTransform = FTransform::Identity;
48 Объявляет — FTransform UITransform = FTransform::Identity;
49 Если (LinkedActor != nullptr)
51   Записывает в CameraTransform значение LinkedActor->GetTransform()
53   Объявляет — const FTransform UIFlipTransform(FRotator(0.0f, 180.0f, 0.0f).Quaternion(), FVector::ZeroVector);
54   Объявляет — const FTransform OffsetTransform(FRotator::ZeroRotator, OffsetFromCamera);
56   Записывает в UITransform значение UIFlipTransform * OffsetTransform * CameraTransform
58 Возвращает UITransform
```

<a id="sym-1144980"></a>

## AVREditorFloatingCameraUI::AVREditorFloatingCameraUI

Source/Editor/VREditor/Private/UI/VREditorFloatingCameraUI.h, строка 34 · prototype

```
AVREditorFloatingCameraUI::AVREditorFloatingCameraUI(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144977)

<a id="sym-1144981"></a>

## AVREditorFloatingCameraUI::SetLinkedActor

Source/Editor/VREditor/Private/UI/VREditorFloatingCameraUI.h, строка 35 · prototype

```
void AVREditorFloatingCameraUI::SetLinkedActor(class AActor * InActor)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144978)

<a id="sym-1144982"></a>

## AVREditorFloatingCameraUI::MakeCustomUITransform

Source/Editor/VREditor/Private/UI/VREditorFloatingCameraUI.h, строка 37 · prototype

```
FTransform AVREditorFloatingCameraUI::MakeCustomUITransform()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144979)

<a id="sym-1144983"></a>

## AVREditorFloatingUI::AVREditorFloatingUI

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 22 · function

```
AVREditorFloatingUI::AVREditorFloatingUI(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–60

```
23 Инициализирует — : Super(), SlateWidget(nullptr), UserWidget(nullptr), WidgetComponent(nullptr), Resolution(0, 0), Owner(nullptr), UserWidgetClass(nullptr), bShouldBeVisible(), FadeAlpha( 1.0f ), FadeDelay( 0.0f ), InitialScale( 1.0f ), UISystemID(NAME_None), bClearWidgetOnHide(false)
37 Объявляет — const bool bTransient = true;
38 Объявляет — USceneComponent* SceneComponent = CreateDefaultSubobject<USceneComponent>(TEXT("SceneComponent"), bTransient);
39 Вызывает check(SceneComponent != nullptr)
40 Записывает в this->RootComponent значение SceneComponent
42 Записывает в WidgetComponent значение CreateDefaultSubobject<UVREditorWidgetComponent>(TEXT("WidgetComponent"), bTransient)
43 Вызывает WidgetComponent->SetEditTimeUsable(true)
44 Вызывает WidgetComponent->SetupAttachment(SceneComponent)
45 Записывает в WidgetComponent->PrimaryComponentTick.bTickEvenWhenPaused значение true
46 Записывает в InitialScale значение Scale
49 Записывает в WindowMeshComponent значение CreateDefaultSubobject<UStaticMeshComponent>(TEXT("WindowMesh"))
50 Вызывает WindowMeshComponent->SetMobility(EComponentMobility::Movable)
51 Вызывает WindowMeshComponent->SetupAttachment(RootComponent)
53 Вызывает WindowMeshComponent->SetGenerateOverlapEvents(false)
54 Вызывает WindowMeshComponent->SetCanEverAffectNavigation(false)
55 Записывает в WindowMeshComponent->bCastDynamicShadow значение false
56 Записывает в WindowMeshComponent->bCastStaticShadow значение false
57 Записывает в WindowMeshComponent->bAffectDistanceFieldLighting значение false
58 Записывает в WindowMeshComponent->bSelectable значение false
```

<a id="sym-1144984"></a>

## AVREditorFloatingUI::SetupWidgetComponent

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 63 · function

```
void AVREditorFloatingUI::SetupWidgetComponent()
```

AST · строки 63–132

```
65 Вызывает WidgetComponent->SetTwoSided(false)
67 Если (SlateWidget.IsValid())
70   Вызывает WidgetComponent->SetOpacityFromTexture(0.0f)
71   Вызывает WidgetComponent->SetBackgroundColor(FLinearColor::Black)
72   Вызывает WidgetComponent->SetBlendMode(EWidgetBlendMode::Opaque)
74 Иначе
76   Если (!CreationContext.bMaskOutWidgetBackground)
78     Вызывает WidgetComponent->SetOpacityFromTexture(1.0f)
79     Вызывает WidgetComponent->SetBackgroundColor(FLinearColor::Transparent)
80     Вызывает WidgetComponent->SetBlendMode(EWidgetBlendMode::Masked)
82   Иначе
84     Вызывает WidgetComponent->SetOpacityFromTexture(1.0f)
85     Вызывает WidgetComponent->SetBackgroundColor(FLinearColor::Transparent)
86     Вызывает WidgetComponent->SetBlendMode(EWidgetBlendMode::Transparent)
92 Вызывает WidgetComponent->SetDrawSize(FVector2D(Resolution.X, Resolution.Y))
95 Если (SlateWidget.IsValid())
97   Вызывает WidgetComponent->SetSlateWidget(SlateWidget.ToSharedRef())
99 Иначе
99   Если (UserWidgetClass != nullptr)
104     Записывает в UserWidget значение CreateWidget<UUserWidget>(GetWorld(), UserWidgetClass)
105     Вызывает check(UserWidget != nullptr)
107     Вызывает WidgetComponent->SetWidget(UserWidget)
114 Вызывает ShowUI(false)
117 Вызывает UpdateFadingState(0.0f)
120 Вызывает UpdateTransformIfDocked()
124 Объявляет — const float WindowMeshSize = 100.0f;
126 Объявляет — const FVector WindowMeshScale = FVector( 1.0f, GetSize().X / WindowMeshSize, GetSize().Y / WindowMeshSize) * GetOwner().GetOwner().GetWorldScaleFactor();
130 Вызывает WindowMeshComponent->SetRelativeScale3D(WindowMeshScale)
```

<a id="sym-1144985"></a>

## AVREditorFloatingUI::SetSlateWidget

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 134 · function

```
void AVREditorFloatingUI::SetSlateWidget(UVREditorUISystem & InitOwner,const VREditorPanelID & InID,const TSharedRef<SWidget> & InitSlateWidget,const FIntPoint InitResolution,const float InitScale,const EDockedTo InitDockedTo)
```

AST · строки 134–151

```
136 Записывает в Owner значение &InitOwner
137 Вызывает SetVRMode(&Owner->GetOwner())
139 Записывает в UISystemID значение InID
141 Записывает в SlateWidget значение InitSlateWidget
143 Записывает в Resolution значение InitResolution
144 Вызывает check(Resolution.X > 0 && Resolution.Y > 0)
146 Записывает в Scale значение InitScale
147 Записывает в InitialScale значение Scale
149 Вызывает SetDockedTo(InitDockedTo)
150 Вызывает SetupWidgetComponent()
```

<a id="sym-1144986"></a>

## AVREditorFloatingUI::SetSlateWidget

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 153 · function

```
void AVREditorFloatingUI::SetSlateWidget(const TSharedRef<SWidget> & InitSlateWidget)
```

AST · строки 153–157

```
155 Записывает в SlateWidget значение InitSlateWidget
156 Вызывает SetupWidgetComponent()
```

<a id="sym-1144987"></a>

## AVREditorFloatingUI::SetUMGWidget

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 159 · function

```
void AVREditorFloatingUI::SetUMGWidget(UVREditorUISystem & InitOwner,const VREditorPanelID & InID,TSubclassOf<UUserWidget> InitUserWidgetClass,const FIntPoint InitResolution,const float InitScale,const EDockedTo InitDockedTo)
```

AST · строки 159–177

```
161 Записывает в Owner значение &InitOwner
162 Вызывает SetVRMode(&Owner->GetOwner())
164 Записывает в UISystemID значение InID
166 Записывает в UserWidgetClass значение InitUserWidgetClass
168 Записывает в Resolution значение InitResolution
169 Вызывает check(Resolution.X > 0 && Resolution.Y > 0)
171 Записывает в Scale значение InitScale
172 Записывает в InitialScale значение Scale
174 Вызывает SetDockedTo(InitDockedTo)
176 Вызывает SetupWidgetComponent()
```

<a id="sym-1144988"></a>

## AVREditorFloatingUI::TickManually

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 179 · function

```
void AVREditorFloatingUI::TickManually(float DeltaTime)
```

AST · строки 179–201

```
181 Вызывает Super::TickManually(DeltaTime)
183 Если (WindowMeshComponent != nullptr && WidgetComponent->IsVisible())
185   Объявляет — const float WorldScaleFactor = GetOwner().GetOwner().GetWorldScaleFactor();
187   Объявляет — const float CurrentScaleFactor = (GetDockedTo() == EDockedTo::Nothing && WorldPlacedScaleFactor != 0) ? WorldPlacedScaleFactor : WorldScaleFactor;
189   Объявляет — const FVector AnimatedScale = CalculateAnimatedScale();
190   Объявляет — const FVector2D Size = GetSize();
191   Объявляет — const float WindowMeshSize = 100.0f;
193   Объявляет — const FVector WindowMeshScale = FVector(1.0, Size.X / WindowMeshSize, Size.Y / WindowMeshSize) * AnimatedScale * CurrentScaleFactor;
196   Вызывает WindowMeshComponent->SetRelativeScale3D(WindowMeshScale)
198   Объявляет — const FVector NewScale(GetScale() * AnimatedScale * CurrentScaleFactor);
199   Вызывает SetWidgetComponentScale(NewScale)
```

<a id="sym-1144989"></a>

## AVREditorFloatingUI::Destroyed

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 203 · function

```
void AVREditorFloatingUI::Destroyed()
```

AST · строки 203–211

```
205 Если (IsValidChecked(this))
207   Вызывает CleanupWidgetReferences()
210 Вызывает Super::Destroyed()
```

<a id="sym-1144990"></a>

## AVREditorFloatingUI::CleanupWidgetReferences

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 213 · function

```
void AVREditorFloatingUI::CleanupWidgetReferences()
```

AST · строки 213–235

```
215 Если (WidgetComponent != nullptr)
218   Вызывает WidgetComponent->SetSlateWidget(nullptr)
219   Вызывает WidgetComponent->SetWidget(nullptr)
220   Записывает в WidgetComponent значение nullptr
223 Если (SlateWidget.IsValid())
225   Вызывает SlateWidget.Reset()
230 Если (UserWidget != nullptr)
232   Вызывает UserWidget->MarkAsGarbage()
233   Записывает в UserWidget значение nullptr
```

<a id="sym-1144991"></a>

## AVREditorFloatingUI::SetTransform

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 237 · function

```
void AVREditorFloatingUI::SetTransform(const FTransform & Transform)
```

AST · строки 237–250

```
239 Если (!IsHidden())
241   Объявляет — const FVector AnimatedScale = CalculateAnimatedScale();
242   Объявляет — FTransform AnimatedTransform = Transform;
243   Вызывает AnimatedTransform.SetScale3D(AnimatedTransform.GetScale3D() * AnimatedScale)
245   Вызывает RootComponent->SetWorldLocation(AnimatedTransform.GetLocation())
246   Вызывает RootComponent->SetWorldRotation(AnimatedTransform.GetRotation())
248   Вызывает SetWidgetComponentScale(AnimatedTransform.GetScale3D())
```

<a id="sym-1144992"></a>

## AVREditorFloatingUI::BeginDestroy

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 253 · function

```
void AVREditorFloatingUI::BeginDestroy()
```

AST · строки 253–258

```
255 Вызывает CleanupWidgetReferences()
257 Вызывает Super::BeginDestroy()
```

<a id="sym-1144993"></a>

## AVREditorFloatingUI::UpdateFadingState

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 260 · function

```
void AVREditorFloatingUI::UpdateFadingState(const float DeltaTime)
```

AST · строки 260–328

```
262 Если (FadeDelay > 0.f)
264   Обновляет FadeDelay операцией -= с DeltaTime
266 Иначе
268   Если (bShouldBeVisible.GetValue())
270     Обновляет FadeAlpha операцией += с VREd::UIFadeSpeed->GetFloat() * DeltaTime
272   Иначе
274     Обновляет FadeAlpha операцией -= с VREd::UIFadeSpeed->GetFloat() * DeltaTime
276   Записывает в FadeAlpha значение FMath::Clamp(FadeAlpha, 0.0f, 1.0f)
278   Если (FadeAlpha > 0.0f + KINDA_SMALL_NUMBER)
281     Если (IsHidden())
283       Вызывает SetHidden(false)
286       Объявляет — TInlineComponentArray<USceneComponent*> ComponentArray;
287       Вызывает GetComponents(ComponentArray)
288       Перебор — for (USceneComponent* Component : ComponentArray)
290         Вызывает Component->SetVisibility(true)
292       Записывает в FadeDelay значение 0.0f
296   Если (FadeAlpha >= 1.0f - KINDA_SMALL_NUMBER)
300   Иначе
300     Если (FadeAlpha <= 0.0f + KINDA_SMALL_NUMBER)
303       Если (!IsHidden())
305         Вызывает SetHidden(true)
307         Объявляет — TInlineComponentArray<USceneComponent*> ComponentArray;
308         Вызывает GetComponents(ComponentArray)
309         Перебор — for (USceneComponent* Component : ComponentArray)
311           Вызывает Component->SetVisibility(false)
313         Записывает в FadeDelay значение 0.0f
315         Если (bClearWidgetOnHide)
317           Вызывает SetSlateWidget(SNullWidget::NullWidget)
318           Записывает в bClearWidgetOnHide значение false
324   Объявляет — const float UIBrightness = FadeAlpha * GetDefault<UVRModeSettings>()->UIBrightness;
325   Вызывает WidgetComponent->SetTintColorAndOpacity(FLinearColor(UIBrightness, UIBrightness, UIBrightness).CopyWithNewOpacity(FadeAlpha))
```

<a id="sym-1144994"></a>

## AVREditorFloatingUI::CalculateAnimatedScale

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 330 · function

```
FVector AVREditorFloatingUI::CalculateAnimatedScale() const
```

AST · строки 330–345

```
332 Объявляет — const float AnimationOvershootAmount = 0.7f;
333 Объявляет — float EasedAlpha = UVREditorMode::OvershootEaseOut(FadeAlpha, AnimationOvershootAmount);
334 Записывает в EasedAlpha значение FMath::Clamp(EasedAlpha, 0.01f, 1.0f + AnimationOvershootAmount)
337 Объявляет — const float ZScale = FMath::Max(0.001f, EasedAlpha);
338 Объявляет — const float YScale = FMath::Max(0.001f, 0.7f + 0.3f * EasedAlpha);
340 Объявляет — FVector AnimatedScale = FVector(1.0f, YScale, ZScale);
341 Обновляет AnimatedScale.Y операцией *= с YScale
342 Обновляет AnimatedScale.Z операцией *= с ZScale
344 Возвращает AnimatedScale
```

<a id="sym-1144995"></a>

## AVREditorFloatingUI::SetCollision

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 347 · function

```
void AVREditorFloatingUI::SetCollision(const ECollisionEnabled::Type InCollisionType,const ECollisionResponse InCollisionResponse,const ECollisionChannel InCollisionChannel)
```

AST · строки 347–359

```
349 Вызывает WidgetComponent->SetCollisionEnabled(InCollisionType)
350 Вызывает WidgetComponent->SetCollisionResponseToAllChannels(InCollisionResponse)
351 Вызывает WidgetComponent->SetCollisionObjectType(InCollisionChannel)
353 Если (WindowMeshComponent)
355   Вызывает WindowMeshComponent->SetCollisionEnabled(InCollisionType)
356   Вызывает WindowMeshComponent->SetCollisionResponseToAllChannels(InCollisionResponse)
357   Вызывает WindowMeshComponent->SetCollisionObjectType(InCollisionChannel)
```

<a id="sym-1144996"></a>

## AVREditorFloatingUI::GetUserWidget

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 361 · function

```
UUserWidget * AVREditorFloatingUI::GetUserWidget()
```

AST · строки 361–364

```
363 Возвращает UserWidget
```

<a id="sym-1144997"></a>

## AVREditorFloatingUI::GetInitialScale

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 366 · function

```
float AVREditorFloatingUI::GetInitialScale() const
```

AST · строки 366–369

```
368 Возвращает InitialScale
```

<a id="sym-1144998"></a>

## AVREditorFloatingUI::ShowUI

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 371 · function

```
void AVREditorFloatingUI::ShowUI(const bool bShow,const bool bAllowFading,const float InitFadeDelay,const bool bInClearWidgetOnHide)
```

AST · строки 371–416

```
373 Если (!bShouldBeVisible.IsSet() || bShow != bShouldBeVisible.GetValue())
375   Записывает в bShouldBeVisible значение bShow
377   Если (!bAllowFading)
379     Вызывает SetHidden(!bShow)
381     Объявляет — TInlineComponentArray<USceneComponent*> ComponentArray;
382     Вызывает GetComponents(ComponentArray)
383     Перебор — for (USceneComponent* Component : ComponentArray)
385       Вызывает Component->SetVisibility(bShow)
387     Записывает в FadeAlpha значение bShow ? 1.0f : 0.0f
388     Если (bInClearWidgetOnHide )
390       Вызывает SetSlateWidget(SNullWidget::NullWidget)
393   Иначе
395     Если (bInClearWidgetOnHide)
397       Записывает в bClearWidgetOnHide значение bInClearWidgetOnHide
404   Если (bShow)
406     Вызывает SetCollision(ECollisionEnabled::QueryOnly, ECollisionResponse::ECR_Block, ECollisionChannel::ECC_WorldStatic)
408   Иначе
410     Вызывает SetCollision(ECollisionEnabled::NoCollision, ECollisionResponse::ECR_Ignore, ECollisionChannel::ECC_Visibility)
414   Записывает в FadeDelay значение InitFadeDelay
```

<a id="sym-1144999"></a>

## AVREditorFloatingUI::SetResolution

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 419 · function

```
void AVREditorFloatingUI::SetResolution(const FIntPoint & InResolution)
```

AST · строки 419–435

```
421 Записывает в Resolution значение InResolution
422 Вызывает check(Resolution.X > 0 && Resolution.Y > 0)
424 Вызывает WidgetComponent->SetDrawSize(FVector2D(Resolution.X, Resolution.Y))
427 Объявляет — const float WindowMeshSize = 100.0f;
429 Объявляет — const FVector WindowMeshScale = FVector( 1.0f, GetSize().X / WindowMeshSize, GetSize().Y / WindowMeshSize) * GetOwner().GetOwner().GetWorldScaleFactor();
433 Вызывает WindowMeshComponent->SetRelativeScale3D(WindowMeshScale)
```

<a id="sym-1145000"></a>

## AVREditorFloatingUI::GetSize

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 437 · function

```
FVector2D AVREditorFloatingUI::GetSize() const
```

AST · строки 437–441

```
439 Объявляет — const float Aspect = (float)Resolution.X / (float)Resolution.Y;
440 Возвращает FVector2D(Scale, Scale / Aspect)
```

