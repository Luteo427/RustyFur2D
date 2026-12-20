# Записи 1137001–1138000

[По модулям](README.md) · [Предыдущий том](symbols-1137.md) · [Следующий том](symbols-1139.md)

<a id="sym-1137001"></a>

## FObjectGraph::FObjectGraph

Source/Editor/UnrealEd/Public/Commandlets/EditorCommandlets.h, строка 226 · prototype

```
FObjectGraph::FObjectGraph(UObject * RootObject,int32 PackageIndex,TArray<struct FObjectComparison> * ObjectsToIgnore=NULL)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117421)

Комментарий исходника

```
Constructor

@param	RootObject			the top-level object for this object graph
@param	PackageIndex		the index [into the Packages array] for the package that this object graph belongs to
@param	ObjectsToIgnore		optional list of objects to not include in this object graph, even if they are contained within RootObject
```

<a id="sym-1137002"></a>

## FObjectGraph::GetRootObject

Source/Editor/UnrealEd/Public/Commandlets/EditorCommandlets.h, строка 231 · prototype

```
UObject * FObjectGraph::GetRootObject() const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117422)

Комментарий исходника

```
Returns the root of this object graph.
```

<a id="sym-1137003"></a>

## UExtractLocResCommandlet::Main

Source/Editor/UnrealEd/Public/Commandlets/ExtractLocResCommandlet.h, строка 25 · prototype

```
int32 UExtractLocResCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117577)

<a id="sym-1137004"></a>

## IChunkDataGenerator::~IChunkDataGenerator

Source/Editor/UnrealEd/Public/Commandlets/IChunkDataGenerator.h, строка 30 · prototype

```
IChunkDataGenerator::~IChunkDataGenerator()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1137005"></a>

## IChunkDataGenerator::FBeginGenerateContext::GetCurrentChunkIds

Source/Editor/UnrealEd/Public/Commandlets/IChunkDataGenerator.h, строка 39 · prototype

```
TConstArrayView<int32> IChunkDataGenerator::FBeginGenerateContext::GetCurrentChunkIds()
```

[Разбор связанной реализации](symbols-1138.md#sym-1137012)

Комментарий исходника

```
Get the list of ChunkIds that are referenced from the current cook. Files for other ChunkIds might
exist on disk from previous cooks, and should be deleted.
```

<a id="sym-1137006"></a>

## IChunkDataGenerator::FBeginGenerateContext::GetTargetPlatform

Source/Editor/UnrealEd/Public/Commandlets/IChunkDataGenerator.h, строка 41 · prototype

```
const ITargetPlatform * IChunkDataGenerator::FBeginGenerateContext::GetTargetPlatform()
```

[Разбор связанной реализации](symbols-1138.md#sym-1137013)

Комментарий исходника

```
The TargetPlatform for which chunks are being generated.
```

<a id="sym-1137007"></a>

## IChunkDataGenerator::FBeginGenerateContext::GetSandboxFile

Source/Editor/UnrealEd/Public/Commandlets/IChunkDataGenerator.h, строка 43 · prototype

```
FSandboxPlatformFile * IChunkDataGenerator::FBeginGenerateContext::GetSandboxFile()
```

[Разбор связанной реализации](symbols-1138.md#sym-1137014)

Комментарий исходника

```
The sandbox location that staging data for this chunks should be written to.
```

<a id="sym-1137008"></a>

## IChunkDataGenerator::BeginGenerateChunkDataFiles

Source/Editor/UnrealEd/Public/Commandlets/IChunkDataGenerator.h, строка 57 · function

```
void IChunkDataGenerator::BeginGenerateChunkDataFiles(FBeginGenerateContext & Context)
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-1137009"></a>

## IChunkDataGenerator::GenerateChunkDataFiles

Source/Editor/UnrealEd/Public/Commandlets/IChunkDataGenerator.h, строка 71 · function

```
void IChunkDataGenerator::GenerateChunkDataFiles(const int32 InChunkId,const TSet<FName> & InPackagesInChunk,const ITargetPlatform * TargetPlatform,FSandboxPlatformFile * InSandboxFile,TArray<FString> & OutChunkFilenames)
```

AST · строки 71–74

```
73 Пустое тело функции.
```

<a id="sym-1137010"></a>

## IChunkDataGenerator::AddChunkDataGeneratorFactory

Source/Editor/UnrealEd/Public/Commandlets/IChunkDataGenerator.h, строка 76 · prototype

```
void IChunkDataGenerator::AddChunkDataGeneratorFactory(const TFunction<TSharedRef<IChunkDataGenerator> (const UE::Cook::ICookInfo &)> & InChunkGeneratorFactory)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117906)

<a id="sym-1137011"></a>

## IChunkDataGenerator::GetChunkDataGeneratorFactories

Source/Editor/UnrealEd/Public/Commandlets/IChunkDataGenerator.h, строка 77 · prototype

```
const TArray<TFunction<TSharedRef<IChunkDataGenerator> (const UE::Cook::ICookInfo &)>> & IChunkDataGenerator::GetChunkDataGeneratorFactories()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117907)

<a id="sym-1137012"></a>

## IChunkDataGenerator::FBeginGenerateContext::GetCurrentChunkIds

Source/Editor/UnrealEd/Public/Commandlets/IChunkDataGenerator.h, строка 88 · function

```
TConstArrayView<int32> IChunkDataGenerator::FBeginGenerateContext::GetCurrentChunkIds()
```

Границы Ctags · строки 88–91

```
90 Возвращает CurrentChunkIds
```

<a id="sym-1137013"></a>

## IChunkDataGenerator::FBeginGenerateContext::GetTargetPlatform

Source/Editor/UnrealEd/Public/Commandlets/IChunkDataGenerator.h, строка 92 · function

```
const ITargetPlatform * IChunkDataGenerator::FBeginGenerateContext::GetTargetPlatform()
```

Границы Ctags · строки 92–95

```
94 Возвращает TargetPlatform
```

<a id="sym-1137014"></a>

## IChunkDataGenerator::FBeginGenerateContext::GetSandboxFile

Source/Editor/UnrealEd/Public/Commandlets/IChunkDataGenerator.h, строка 96 · function

```
FSandboxPlatformFile * IChunkDataGenerator::FBeginGenerateContext::GetSandboxFile()
```

Границы Ctags · строки 96–99

```
98 Возвращает SandboxFile
```

<a id="sym-1137015"></a>

## UImportAssetsCommandlet::Main

Source/Editor/UnrealEd/Public/Commandlets/ImportAssetsCommandlet.h, строка 19 · prototype

```
int32 UImportAssetsCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117916)

Комментарий исходника

```
Runs the commandlet
```

<a id="sym-1137016"></a>

## UImportAssetsCommandlet::ParseParams

Source/Editor/UnrealEd/Public/Commandlets/ImportAssetsCommandlet.h, строка 26 · prototype

```
bool UImportAssetsCommandlet::ParseParams(const FString & InParams)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117910)

Комментарий исходника

```
Parses the command line parameters 
@param InParams - The parameters to parse
```

<a id="sym-1137017"></a>

## UImportAssetsCommandlet::ParseImportSettings

Source/Editor/UnrealEd/Public/Commandlets/ImportAssetsCommandlet.h, строка 33 · prototype

```
bool UImportAssetsCommandlet::ParseImportSettings(const FString & InImportSettingsFile)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117911)

Комментарий исходника

```
Parses import settings from a json file

@param InImportSettingsFile - The filename to parse
```

<a id="sym-1137018"></a>

## UImportAssetsCommandlet::ImportAndSave

Source/Editor/UnrealEd/Public/Commandlets/ImportAssetsCommandlet.h, строка 40 · prototype

```
bool UImportAssetsCommandlet::ImportAndSave(const TArray<UAutomatedAssetImportData * > & AssetImportList)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117913)

Комментарий исходника

```
Imports and saves assets

@param AssetImportList	List of import data to import.  Each element in the list represents a list of assets using the same import settings
```

<a id="sym-1137019"></a>

## UImportAssetsCommandlet::LoadLevel

Source/Editor/UnrealEd/Public/Commandlets/ImportAssetsCommandlet.h, строка 43 · prototype

```
bool UImportAssetsCommandlet::LoadLevel(const FString & LevelToLoad)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117914)

Комментарий исходника

```
Loads a level to be used for spawning actors from import factories
```

<a id="sym-1137020"></a>

## UImportAssetsCommandlet::PrintUsage

Source/Editor/UnrealEd/Public/Commandlets/ImportAssetsCommandlet.h, строка 46 · prototype

```
void UImportAssetsCommandlet::PrintUsage()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117908)

Комментарий исходника

```
Prints command line arguments
```

<a id="sym-1137021"></a>

## UImportAssetsCommandlet::ClearDirtyPackages

Source/Editor/UnrealEd/Public/Commandlets/ImportAssetsCommandlet.h, строка 51 · prototype

```
void UImportAssetsCommandlet::ClearDirtyPackages()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117915)

Комментарий исходника

```
Clears dirty flag from all packages
```

<a id="sym-1137022"></a>

## WorldPartitionCommandletHelpers::DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Public/Commandlets/WorldPartitionCommandletHelpers.h, строка 15 · prototype

```
WorldPartitionCommandletHelpers::DECLARE_LOG_CATEGORY_EXTERN(LogWorldPartitionCommandletUtils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1137023"></a>

## WorldPartitionCommandletHelpers::LoadAndInitWorld

Source/Editor/UnrealEd/Public/Commandlets/WorldPartitionCommandletHelpers.h, строка 17 · prototype

```
UWorld * WorldPartitionCommandletHelpers::LoadAndInitWorld(const FString & LevelToLoad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1137024"></a>

## WorldPartitionCommandletHelpers::LoadWorld

Source/Editor/UnrealEd/Public/Commandlets/WorldPartitionCommandletHelpers.h, строка 18 · prototype

```
UWorld * WorldPartitionCommandletHelpers::LoadWorld(const FString & LevelToLoad)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118347)

<a id="sym-1137025"></a>

## WorldPartitionCommandletHelpers::InitLevel

Source/Editor/UnrealEd/Public/Commandlets/WorldPartitionCommandletHelpers.h, строка 19 · prototype

```
ULevel * WorldPartitionCommandletHelpers::InitLevel(UWorld * World)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118348)

<a id="sym-1137026"></a>

## WorldPartitionCommandletHelpers::Checkout

Source/Editor/UnrealEd/Public/Commandlets/WorldPartitionCommandletHelpers.h, строка 21 · prototype

```
bool WorldPartitionCommandletHelpers::Checkout(const TArray<UPackage * > & PackagesToCheckout,FPackageSourceControlHelper & SCHelper)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118349)

<a id="sym-1137027"></a>

## WorldPartitionCommandletHelpers::Checkout

Source/Editor/UnrealEd/Public/Commandlets/WorldPartitionCommandletHelpers.h, строка 22 · prototype

```
bool WorldPartitionCommandletHelpers::Checkout(UPackage * PackagesToCheckout,FPackageSourceControlHelper & SCHelper)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118350)

<a id="sym-1137028"></a>

## WorldPartitionCommandletHelpers::Save

Source/Editor/UnrealEd/Public/Commandlets/WorldPartitionCommandletHelpers.h, строка 23 · prototype

```
bool WorldPartitionCommandletHelpers::Save(const TArray<UPackage * > & PackagesToSave)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118351)

<a id="sym-1137029"></a>

## WorldPartitionCommandletHelpers::Save

Source/Editor/UnrealEd/Public/Commandlets/WorldPartitionCommandletHelpers.h, строка 24 · prototype

```
bool WorldPartitionCommandletHelpers::Save(UPackage * PackagesToSave)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118352)

<a id="sym-1137030"></a>

## WorldPartitionCommandletHelpers::AddToSourceControl

Source/Editor/UnrealEd/Public/Commandlets/WorldPartitionCommandletHelpers.h, строка 25 · prototype

```
bool WorldPartitionCommandletHelpers::AddToSourceControl(const TArray<UPackage * > & PackagesToAdd,FPackageSourceControlHelper & SCHelper)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118353)

<a id="sym-1137031"></a>

## WorldPartitionCommandletHelpers::AddToSourceControl

Source/Editor/UnrealEd/Public/Commandlets/WorldPartitionCommandletHelpers.h, строка 26 · prototype

```
bool WorldPartitionCommandletHelpers::AddToSourceControl(UPackage * PackageToAdd,FPackageSourceControlHelper & SCHelper)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118354)

<a id="sym-1137032"></a>

## WorldPartitionCommandletHelpers::Delete

Source/Editor/UnrealEd/Public/Commandlets/WorldPartitionCommandletHelpers.h, строка 27 · prototype

```
bool WorldPartitionCommandletHelpers::Delete(const TArray<UPackage * > & PackagesToDelete,FPackageSourceControlHelper & SCHelper)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118355)

<a id="sym-1137033"></a>

## WorldPartitionCommandletHelpers::Delete

Source/Editor/UnrealEd/Public/Commandlets/WorldPartitionCommandletHelpers.h, строка 28 · prototype

```
bool WorldPartitionCommandletHelpers::Delete(UPackage * PackagesToDelete,FPackageSourceControlHelper & SCHelper)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118356)

<a id="sym-1137034"></a>

## WorldPartitionCommandletHelpers::CheckoutSaveAdd

Source/Editor/UnrealEd/Public/Commandlets/WorldPartitionCommandletHelpers.h, строка 31 · function

```
bool WorldPartitionCommandletHelpers::CheckoutSaveAdd(T && ToSave,FPackageSourceControlHelper & SCHelper)
```

AST · строки 31–42

```
33 Если (Checkout(ToSave, SCHelper))
35   Если (Save(ToSave))
37     Возвращает AddToSourceControl(ToSave, SCHelper)
41 Возвращает false
```

<a id="sym-1137035"></a>

## IComponentAssetBroker::GetSupportedAssetClass

Source/Editor/UnrealEd/Public/ComponentAssetBroker.h, строка 30 · prototype

```
UClass * IComponentAssetBroker::GetSupportedAssetClass()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1137036"></a>

## IComponentAssetBroker::AssignAssetToComponent

Source/Editor/UnrealEd/Public/ComponentAssetBroker.h, строка 33 · prototype

```
bool IComponentAssetBroker::AssignAssetToComponent(UActorComponent * InComponent,UObject * InAsset)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1137037"></a>

## IComponentAssetBroker::GetAssetFromComponent

Source/Editor/UnrealEd/Public/ComponentAssetBroker.h, строка 36 · prototype

```
UObject * IComponentAssetBroker::GetAssetFromComponent(UActorComponent * InComponent)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1137038"></a>

## IComponentAssetBroker::~IComponentAssetBroker

Source/Editor/UnrealEd/Public/ComponentAssetBroker.h, строка 38 · prototype

```
IComponentAssetBroker::~IComponentAssetBroker()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1137039"></a>

## FComponentAssetBrokerage::GetComponentsForAsset

Source/Editor/UnrealEd/Public/ComponentAssetBroker.h, строка 49 · prototype

```
TArray<TSubclassOf<UActorComponent>> FComponentAssetBrokerage::GetComponentsForAsset(const UObject * InAsset)
```

Комментарий исходника

```
Find set of components that support this asset
```

<a id="sym-1137040"></a>

## FComponentAssetBrokerage::GetPrimaryComponentForAsset

Source/Editor/UnrealEd/Public/ComponentAssetBroker.h, строка 52 · prototype

```
TSubclassOf<UActorComponent> FComponentAssetBrokerage::GetPrimaryComponentForAsset(UClass * InAssetClass)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118455)

Комментарий исходника

```
Get the primary component for this asset
```

<a id="sym-1137041"></a>

## FComponentAssetBrokerage::AssignAssetToComponent

Source/Editor/UnrealEd/Public/ComponentAssetBroker.h, строка 55 · prototype

```
bool FComponentAssetBrokerage::AssignAssetToComponent(UActorComponent * InComponent,UObject * InAsset)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118456)

Комментарий исходника

```
Assign the assigned asset to the supplied component
```

<a id="sym-1137042"></a>

## FComponentAssetBrokerage::GetAssetFromComponent

Source/Editor/UnrealEd/Public/ComponentAssetBroker.h, строка 58 · prototype

```
UObject * FComponentAssetBrokerage::GetAssetFromComponent(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118457)

Комментарий исходника

```
Get the currently assigned asset from the component
```

<a id="sym-1137043"></a>

## FComponentAssetBrokerage::SupportsAssets

Source/Editor/UnrealEd/Public/ComponentAssetBroker.h, строка 61 · prototype

```
bool FComponentAssetBrokerage::SupportsAssets(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118458)

Комментарий исходника

```
See if this component supports assets of any type
```

<a id="sym-1137044"></a>

## FComponentAssetBrokerage::RegisterAssetToComponentMapping

Source/Editor/UnrealEd/Public/ComponentAssetBroker.h, строка 64 · prototype

```
void FComponentAssetBrokerage::RegisterAssetToComponentMapping(UClass * InAssetClass,TSubclassOf<UActorComponent> InComponentClass,bool bSetAsPrimary)
```

Комментарий исходника

```
Register a component class for a specified asset class
```

<a id="sym-1137045"></a>

## FComponentAssetBrokerage::UnregisterAssetToComponentMapping

Source/Editor/UnrealEd/Public/ComponentAssetBroker.h, строка 67 · prototype

```
void FComponentAssetBrokerage::UnregisterAssetToComponentMapping(UClass * InAssetClass,TSubclassOf<UActorComponent> InComponentClass)
```

Комментарий исходника

```
Unregister a component type for a specified asset class
```

<a id="sym-1137046"></a>

## FComponentAssetBrokerage::FindBrokerByComponentType

Source/Editor/UnrealEd/Public/ComponentAssetBroker.h, строка 70 · prototype

```
TSharedPtr<IComponentAssetBroker> FComponentAssetBrokerage::FindBrokerByComponentType(TSubclassOf<UActorComponent> InComponentClass)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118463)

Комментарий исходника

```
Try to find the broker for the specified component type
```

<a id="sym-1137047"></a>

## FComponentAssetBrokerage::FindBrokerByAssetType

Source/Editor/UnrealEd/Public/ComponentAssetBroker.h, строка 73 · prototype

```
TSharedPtr<IComponentAssetBroker> FComponentAssetBrokerage::FindBrokerByAssetType(UClass * InAssetClass)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118464)

Комментарий исходника

```
Try to find the *primary* broker for the specified asset type
```

<a id="sym-1137048"></a>

## FComponentAssetBrokerage::GetSupportedAssets

Source/Editor/UnrealEd/Public/ComponentAssetBroker.h, строка 76 · prototype

```
TArray<UClass * > FComponentAssetBrokerage::GetSupportedAssets(UClass * InFilterComponentClass=NULL)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118465)

Комментарий исходника

```
Get the currently supported assets, optionally filtered by the supplied component class
```

<a id="sym-1137049"></a>

## FComponentAssetBrokerage::RegisterBroker

Source/Editor/UnrealEd/Public/ComponentAssetBroker.h, строка 80 · prototype

```
void FComponentAssetBrokerage::RegisterBroker(TSharedPtr<IComponentAssetBroker> Broker,TSubclassOf<UActorComponent> InComponentClass,bool bSetAsPrimary,bool bMapComponentForAssets)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118461)

Комментарий исходника

```
Register a component class for a specified asset class
```

<a id="sym-1137050"></a>

## FComponentAssetBrokerage::UnregisterBroker

Source/Editor/UnrealEd/Public/ComponentAssetBroker.h, строка 83 · prototype

```
void FComponentAssetBrokerage::UnregisterBroker(TSharedPtr<IComponentAssetBroker> Broker)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118462)

Комментарий исходника

```
Unregister a component type for a specified asset class
```

<a id="sym-1137051"></a>

## FComponentAssetBrokerage::PRIVATE_ShutdownBrokerage

Source/Editor/UnrealEd/Public/ComponentAssetBroker.h, строка 86 · prototype

```
void FComponentAssetBrokerage::PRIVATE_ShutdownBrokerage()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118459)

Комментарий исходника

```
Shut down the brokerage; should only be called by the editor during shutdown
```

<a id="sym-1137052"></a>

## FComponentAssetBrokerage::FComponentAssetBrokerage

Source/Editor/UnrealEd/Public/ComponentAssetBroker.h, строка 89 · function

```
FComponentAssetBrokerage::FComponentAssetBrokerage()
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1137053"></a>

## FComponentAssetBrokerage::InitializeMap

Source/Editor/UnrealEd/Public/ComponentAssetBroker.h, строка 91 · prototype

```
void FComponentAssetBrokerage::InitializeMap()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118460)

<a id="sym-1137054"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/ComponentTypeRegistry.h, строка 12 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnComponentTypeListChanged)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnComponentTypeListChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1137055"></a>

## FComponentTypeRegistry::Get

Source/Editor/UnrealEd/Public/ComponentTypeRegistry.h, строка 30 · prototype

```
FComponentTypeRegistry & FComponentTypeRegistry::Get()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118503)

<a id="sym-1137056"></a>

## FComponentTypeRegistry::SubscribeToComponentList

Source/Editor/UnrealEd/Public/ComponentTypeRegistry.h, строка 38 · prototype

```
FOnComponentTypeListChanged & FComponentTypeRegistry::SubscribeToComponentList(TArray<FComponentClassComboEntryPtr> * & OutComponentList)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118504)

Комментарий исходника

```
Called when the user changes the text in the search box.
@OutComponentList Pointer that will be set to the (globally shared) component type list.
@return Delegate that can be used to handle change notifications. Change notifications are raised when entries are 
added or removed from the component type list.
```

<a id="sym-1137057"></a>

## FComponentTypeRegistry::SubscribeToComponentList

Source/Editor/UnrealEd/Public/ComponentTypeRegistry.h, строка 39 · prototype

```
FOnComponentTypeListChanged & FComponentTypeRegistry::SubscribeToComponentList(const TArray<FComponentTypeEntry> * & OutComponentList)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118505)

<a id="sym-1137058"></a>

## FComponentTypeRegistry::GetOnComponentTypeListChanged

Source/Editor/UnrealEd/Public/ComponentTypeRegistry.h, строка 40 · prototype

```
FOnComponentTypeListChanged & FComponentTypeRegistry::GetOnComponentTypeListChanged()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118506)

<a id="sym-1137059"></a>

## FComponentTypeRegistry::InvalidateClass

Source/Editor/UnrealEd/Public/ComponentTypeRegistry.h, строка 45 · prototype

```
void FComponentTypeRegistry::InvalidateClass(TSubclassOf<UActorComponent> ClassToUpdate)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118511)

Комментарий исходника

```
Called when a specific class has been updated and should force the component type registry to update as well
```

<a id="sym-1137060"></a>

## FComponentTypeRegistry::Invalidate

Source/Editor/UnrealEd/Public/ComponentTypeRegistry.h, строка 48 · prototype

```
void FComponentTypeRegistry::Invalidate()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118512)

Комментарий исходника

```
Schedules a full update of the component type registry on the next frame
```

<a id="sym-1137061"></a>

## FComponentTypeRegistry::FindClassEntryForObjectPath

Source/Editor/UnrealEd/Public/ComponentTypeRegistry.h, строка 53 · prototype

```
FComponentClassComboEntryPtr FComponentTypeRegistry::FindClassEntryForObjectPath(FTopLevelAssetPath InObjectPath) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118513)

Комментарий исходника

```
Attempts to locate the class entry corresponding to the given object path.
```

<a id="sym-1137062"></a>

## FComponentTypeRegistry::OnReloadComplete

Source/Editor/UnrealEd/Public/ComponentTypeRegistry.h, строка 56 · prototype

```
void FComponentTypeRegistry::OnReloadComplete(EReloadCompleteReason Reason)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118509)

<a id="sym-1137063"></a>

## FComponentTypeRegistry::OnBlueprintGeneratedClassUnloaded

Source/Editor/UnrealEd/Public/ComponentTypeRegistry.h, строка 57 · prototype

```
void FComponentTypeRegistry::OnBlueprintGeneratedClassUnloaded(UBlueprintGeneratedClass * BlueprintGeneratedClass)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118510)

<a id="sym-1137064"></a>

## FComponentTypeRegistry::FComponentTypeRegistry

Source/Editor/UnrealEd/Public/ComponentTypeRegistry.h, строка 60 · prototype

```
FComponentTypeRegistry::FComponentTypeRegistry()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118507)

<a id="sym-1137065"></a>

## FComponentTypeRegistry::~FComponentTypeRegistry

Source/Editor/UnrealEd/Public/ComponentTypeRegistry.h, строка 61 · prototype

```
FComponentTypeRegistry::~FComponentTypeRegistry()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118508)

<a id="sym-1137066"></a>

## HComponentVisProxy::DECLARE_HIT_PROXY

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 42 · prototype

```
HComponentVisProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1137067"></a>

## HComponentVisProxy::HComponentVisProxy

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 44 · function

```
HComponentVisProxy::HComponentVisProxy(const UActorComponent * InComponent,EHitProxyPriority InPriority=HPP_Wireframe)
```

AST · строки 44–47

```
45 Инициализирует — : HHitProxy(InPriority) , Component(InComponent)
47 Пустое тело функции.
```

<a id="sym-1137068"></a>

## HComponentVisProxy::GetMouseCursor

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 49 · function

```
EMouseCursor::Type HComponentVisProxy::GetMouseCursor()
```

AST · строки 49–52

```
51 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-1137069"></a>

## HComponentVisProxy::GetElementHandle

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 54 · function

```
FTypedElementHandle HComponentVisProxy::GetElementHandle() const
```

AST · строки 54–59

```
56 Возвращает Component.IsValid() ? UEngineElementsLibrary::AcquireEditorComponentElementHandle(Component.Get()) : FTypedElementHandle()
```

<a id="sym-1137070"></a>

## FPropertyNameAndIndex::FPropertyNameAndIndex

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 70 · function

```
GENERATED_USTRUCT_BODY () FPropertyNameAndIndex::FPropertyNameAndIndex()
```

AST · строки 70–73

```
71 Инициализирует — : Name(NAME_None) , Index(INDEX_NONE)
73 Пустое тело функции.
```

<a id="sym-1137071"></a>

## FPropertyNameAndIndex::FPropertyNameAndIndex

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 75 · function

```
FPropertyNameAndIndex::FPropertyNameAndIndex(FName InName,int32 InIndex=0)
```

AST · строки 75–78

```
76 Инициализирует — : Name(InName) , Index(InIndex)
78 Пустое тело функции.
```

<a id="sym-1137072"></a>

## FPropertyNameAndIndex::IsValid

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 80 · function

```
bool FPropertyNameAndIndex::IsValid() const
```

AST · строки 80–80

```
80 Возвращает Name != NAME_None && Index != INDEX_NONE
```

<a id="sym-1137073"></a>

## FPropertyNameAndIndex::Clear

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 82 · function

```
void FPropertyNameAndIndex::Clear()
```

AST · строки 82–86

```
84 Записывает в Name значение NAME_None
85 Записывает в Index значение INDEX_NONE
```

<a id="sym-1137074"></a>

## FPropertyNameAndIndex::operator ==

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 88 · function

```
bool FPropertyNameAndIndex::operator ==(const FPropertyNameAndIndex & InRHS) const
```

AST · строки 88–91

```
90 Возвращает (Name == InRHS.Name && Index == InRHS.Index)
```

<a id="sym-1137075"></a>

## FComponentPropertyPath::FComponentPropertyPath

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 110 · prototype

```
GENERATED_USTRUCT_BODY () FComponentPropertyPath::FComponentPropertyPath()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1137076"></a>

## FComponentPropertyPath::FComponentPropertyPath

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 111 · function

```
FComponentPropertyPath::FComponentPropertyPath(const UActorComponent * Component)
```

Передаёт управление Set с аргументами Component. Сам вызов записан как отдельная инструкция.

AST · строки 111–111

```
111 Вызывает Set(Component)
```

<a id="sym-1137077"></a>

## FComponentPropertyPath::Reset

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 114 · function

```
void FComponentPropertyPath::Reset()
```

AST · строки 114–119

```
116 Записывает в ParentOwningActor значение nullptr
117 Записывает в LastResortComponentPtr значение nullptr
118 Вызывает PropertyChain.Reset()
```

<a id="sym-1137078"></a>

## FComponentPropertyPath::GetParentOwningActor

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 122 · function

```
AActor * FComponentPropertyPath::GetParentOwningActor() const
```

Возвращает результат ParentOwningActor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает ParentOwningActor.Get()
```

<a id="sym-1137079"></a>

## FComponentPropertyPath::GetComponent

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 125 · prototype

```
UActorComponent * FComponentPropertyPath::GetComponent() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118517)

Комментарий исходника

```
Gets a pointer to the component, or nullptr if it is not valid
```

<a id="sym-1137080"></a>

## FComponentPropertyPath::IsValid

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 128 · prototype

```
bool FComponentPropertyPath::IsValid() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118518)

Комментарий исходника

```
Determines whether the property path is valid or not
```

<a id="sym-1137081"></a>

## FComponentPropertyPath::operator ==

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 130 · function

```
bool FComponentPropertyPath::operator ==(const FComponentPropertyPath & InRHS) const
```

AST · строки 130–133

```
132 Возвращает (ParentOwningActor == InRHS.ParentOwningActor && LastResortComponentPtr == InRHS.LastResortComponentPtr && PropertyChain == InRHS.PropertyChain)
```

<a id="sym-1137082"></a>

## FComponentPropertyPath::operator !=

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 135 · function

```
bool FComponentPropertyPath::operator !=(const FComponentPropertyPath & InRHS) const
```

AST · строки 135–138

```
137 Возвращает (ParentOwningActor != InRHS.ParentOwningActor || LastResortComponentPtr != InRHS.LastResortComponentPtr || PropertyChain != InRHS.PropertyChain)
```

<a id="sym-1137083"></a>

## FComponentPropertyPath::Set

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 143 · prototype

```
void FComponentPropertyPath::Set(const UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118516)

Комментарий исходника

```
Sets the component referred to by the object
```

<a id="sym-1137084"></a>

## FComponentVisualizer::FComponentVisualizer

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 161 · function

```
FComponentVisualizer::FComponentVisualizer()
```

AST · строки 161–161

```
161 Пустое тело функции.
```

<a id="sym-1137085"></a>

## FComponentVisualizer::~FComponentVisualizer

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 162 · prototype

```
FComponentVisualizer::~FComponentVisualizer()
```

Явное объявление · строки 162–162

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1137086"></a>

## FComponentVisualizer::OnRegister

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 165 · function

```
void FComponentVisualizer::OnRegister()
```

AST · строки 165–165

```
165 Пустое тело функции.
```

<a id="sym-1137087"></a>

## FComponentVisualizer::ShouldShowForSelectedSubcomponents

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 167 · function

```
bool FComponentVisualizer::ShouldShowForSelectedSubcomponents(const UActorComponent * Component)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 167–167

```
167 Возвращает true
```

<a id="sym-1137088"></a>

## FComponentVisualizer::DrawVisualization

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 169 · function

```
void FComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-1137089"></a>

## FComponentVisualizer::DrawVisualizationHUD

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 171 · function

```
void FComponentVisualizer::DrawVisualizationHUD(const UActorComponent * Component,const FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-1137090"></a>

## FComponentVisualizer::VisProxyHandleClick

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 173 · function

```
bool FComponentVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * VisProxy,const FViewportClick & Click)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 173–173

```
173 Возвращает false
```

<a id="sym-1137091"></a>

## FComponentVisualizer::ShouldAutoSelectElementOnHandleClick

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 178 · prototype

```
bool FComponentVisualizer::ShouldAutoSelectElementOnHandleClick() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118519)

Комментарий исходника

```
Determines whether, if the visualizer returns true from VisProxyHandleClick, the hitproxy element should
 be automatically selected. By default, uses the value of Editor.ComponentVisualizer.AutoSelectComponent.
```

<a id="sym-1137092"></a>

## FComponentVisualizer::EndEditing

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 180 · function

```
void FComponentVisualizer::EndEditing()
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-1137093"></a>

## FComponentVisualizer::GetWidgetLocation

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 182 · function

```
bool FComponentVisualizer::GetWidgetLocation(const FEditorViewportClient * ViewportClient,FVector & OutLocation) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 182–182

```
182 Возвращает false
```

<a id="sym-1137094"></a>

## FComponentVisualizer::GetCustomInputCoordinateSystem

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 184 · function

```
bool FComponentVisualizer::GetCustomInputCoordinateSystem(const FEditorViewportClient * ViewportClient,FMatrix & OutMatrix) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 184–184

```
184 Возвращает false
```

<a id="sym-1137095"></a>

## FComponentVisualizer::HandleInputDelta

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 186 · function

```
bool FComponentVisualizer::HandleInputDelta(FEditorViewportClient * ViewportClient,FViewport * Viewport,FVector & DeltaTranslate,FRotator & DeltaRotate,FVector & DeltaScale)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 186–186

```
186 Возвращает false
```

<a id="sym-1137096"></a>

## FComponentVisualizer::HandleInputKey

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 188 · function

```
bool FComponentVisualizer::HandleInputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 188–188

```
188 Возвращает false
```

<a id="sym-1137097"></a>

## FComponentVisualizer::HandleModifiedClick

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 190 · function

```
bool FComponentVisualizer::HandleModifiedClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 190–190

```
190 Возвращает false
```

<a id="sym-1137098"></a>

## FComponentVisualizer::HandleBoxSelect

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 192 · function

```
bool FComponentVisualizer::HandleBoxSelect(const FBox & InBox,FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 192–192

```
192 Возвращает false
```

<a id="sym-1137099"></a>

## FComponentVisualizer::HandleFrustumSelect

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 194 · function

```
bool FComponentVisualizer::HandleFrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 194–194

```
194 Возвращает false
```

<a id="sym-1137100"></a>

## FComponentVisualizer::HasFocusOnSelectionBoundingBox

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 196 · function

```
bool FComponentVisualizer::HasFocusOnSelectionBoundingBox(FBox & OutBoundingBox)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 196–196

```
196 Возвращает false
```

<a id="sym-1137101"></a>

## FComponentVisualizer::HandleSnapTo

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 198 · function

```
bool FComponentVisualizer::HandleSnapTo(const bool bInAlign,const bool bInUseLineTrace,const bool bInUseBounds,const bool bInUsePivot,AActor * InDestination)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 198–198

```
198 Возвращает false
```

<a id="sym-1137102"></a>

## FComponentVisualizer::TrackingStarted

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 200 · function

```
void FComponentVisualizer::TrackingStarted(FEditorViewportClient * InViewportClient)
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-1137103"></a>

## FComponentVisualizer::TrackingStopped

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 202 · function

```
void FComponentVisualizer::TrackingStopped(FEditorViewportClient * InViewportClient,bool bInDidMove)
```

AST · строки 202–202

```
202 Пустое тело функции.
```

<a id="sym-1137104"></a>

## FComponentVisualizer::GetEditedComponent

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 204 · function

```
UActorComponent * FComponentVisualizer::GetEditedComponent() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 204–204

```
204 Возвращает nullptr
```

<a id="sym-1137105"></a>

## FComponentVisualizer::GenerateContextMenu

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 207 · function

```
TSharedPtr<SWidget> FComponentVisualizer::GenerateContextMenu() const
```

AST · строки 207–207

```
207 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1137106"></a>

## FComponentVisualizer::IsVisualizingArchetype

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 209 · function

```
bool FComponentVisualizer::IsVisualizingArchetype() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 209–209

```
209 Возвращает false
```

<a id="sym-1137107"></a>

## FComponentVisualizer::NotifyPropertyModified

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 215 · prototype

```
void FComponentVisualizer::NotifyPropertyModified(UActorComponent * Component,FProperty * Property,EPropertyChangeType::Type PropertyChangeType=EPropertyChangeType::Unspecified)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118520)

Комментарий исходника

```
Notify that a component property has been modified
```

<a id="sym-1137108"></a>

## FComponentVisualizer::NotifyPropertiesModified

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 218 · prototype

```
void FComponentVisualizer::NotifyPropertiesModified(UActorComponent * Component,const TArray<FProperty * > & Properties,EPropertyChangeType::Type PropertyChangeType=EPropertyChangeType::Unspecified)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118521)

Комментарий исходника

```
Notify that many component properties have been modified
```

<a id="sym-1137109"></a>

## FCachedComponentVisualizer::FCachedComponentVisualizer

Source/Editor/UnrealEd/Public/ComponentVisualizer.h, строка 226 · function

```
FCachedComponentVisualizer::FCachedComponentVisualizer(UActorComponent * InComponent,TSharedPtr<FComponentVisualizer> & InVisualizer)
```

AST · строки 226–229

```
227 Инициализирует — : ComponentPropertyPath(InComponent) , Visualizer(InVisualizer)
229 Пустое тело функции.
```

<a id="sym-1137110"></a>

## FComponentVisualizerManager::FComponentVisualizerManager

Source/Editor/UnrealEd/Public/ComponentVisualizerManager.h, строка 18 · prototype

```
FComponentVisualizerManager::FComponentVisualizerManager()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118522)

<a id="sym-1137111"></a>

## FComponentVisualizerManager::~FComponentVisualizerManager

Source/Editor/UnrealEd/Public/ComponentVisualizerManager.h, строка 19 · prototype

```
FComponentVisualizerManager::~FComponentVisualizerManager()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1137112"></a>

## FComponentVisualizerManager::HandleProxyForComponentVis

Source/Editor/UnrealEd/Public/ComponentVisualizerManager.h, строка 23 · prototype

```
bool FComponentVisualizerManager::HandleProxyForComponentVis(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118524)

Комментарий исходника

```
Activate a component visualizer given a clicked proxy
```

<a id="sym-1137113"></a>

## FComponentVisualizerManager::GetActiveComponentVis

Source/Editor/UnrealEd/Public/ComponentVisualizerManager.h, строка 26 · prototype

```
TSharedPtr<FComponentVisualizer> FComponentVisualizerManager::GetActiveComponentVis()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118525)

Комментарий исходника

```
Get the active component visualizer.
```

<a id="sym-1137114"></a>

## FComponentVisualizerManager::SetActiveComponentVis

Source/Editor/UnrealEd/Public/ComponentVisualizerManager.h, строка 29 · prototype

```
bool FComponentVisualizerManager::SetActiveComponentVis(FEditorViewportClient * InViewportClient,TSharedPtr<FComponentVisualizer> & InVisualizer)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118526)

Комментарий исходника

```
Activate a component visualizer given the specific visualizer
```

<a id="sym-1137115"></a>

## FComponentVisualizerManager::ClearActiveComponentVis

Source/Editor/UnrealEd/Public/ComponentVisualizerManager.h, строка 32 · prototype

```
void FComponentVisualizerManager::ClearActiveComponentVis()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118527)

Комментарий исходника

```
Clear active component visualizer
```

<a id="sym-1137116"></a>

## FComponentVisualizerManager::HandleClick

Source/Editor/UnrealEd/Public/ComponentVisualizerManager.h, строка 35 · prototype

```
bool FComponentVisualizerManager::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118523)

Комментарий исходника

```
Handle a click on the specified level editor viewport client
```

<a id="sym-1137117"></a>

## FComponentVisualizerManager::HandleInputKey

Source/Editor/UnrealEd/Public/ComponentVisualizerManager.h, строка 38 · prototype

```
bool FComponentVisualizerManager::HandleInputKey(FEditorViewportClient * InViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118528)

Комментарий исходника

```
Pass key input to active visualizer
```

<a id="sym-1137118"></a>

## FComponentVisualizerManager::HandleInputDelta

Source/Editor/UnrealEd/Public/ComponentVisualizerManager.h, строка 41 · prototype

```
bool FComponentVisualizerManager::HandleInputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118529)

Комментарий исходника

```
Pass delta input to active visualizer
```

<a id="sym-1137119"></a>

## FComponentVisualizerManager::HandleBoxSelect

Source/Editor/UnrealEd/Public/ComponentVisualizerManager.h, строка 44 · prototype

```
bool FComponentVisualizerManager::HandleBoxSelect(const FBox & InBox,FEditorViewportClient * InViewportClient,FViewport * InViewport) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118531)

Комментарий исходника

```
Pass box select input to active visualizer
```

<a id="sym-1137120"></a>

## FComponentVisualizerManager::HandleFrustumSelect

Source/Editor/UnrealEd/Public/ComponentVisualizerManager.h, строка 47 · prototype

```
bool FComponentVisualizerManager::HandleFrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,FViewport * InViewport) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118530)

Комментарий исходника

```
Pass frustum select input to active visualizer
```

<a id="sym-1137121"></a>

## FComponentVisualizerManager::HasFocusOnSelectionBoundingBox

Source/Editor/UnrealEd/Public/ComponentVisualizerManager.h, строка 50 · prototype

```
bool FComponentVisualizerManager::HasFocusOnSelectionBoundingBox(FBox & OutBoundingBox) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118532)

Комментарий исходника

```
Return whether focus on selection should focus on bounding box defined by active visualizer
```

<a id="sym-1137122"></a>

## FComponentVisualizerManager::HandleSnapTo

Source/Editor/UnrealEd/Public/ComponentVisualizerManager.h, строка 53 · prototype

```
bool FComponentVisualizerManager::HandleSnapTo(const bool bInAlign,const bool bInUseLineTrace,const bool bInUseBounds,const bool bInUsePivot,AActor * InDestination)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118533)

Комментарий исходника

```
Pass snap input to active visualizer
```

<a id="sym-1137123"></a>

## FComponentVisualizerManager::GetWidgetLocation

Source/Editor/UnrealEd/Public/ComponentVisualizerManager.h, строка 56 · prototype

```
bool FComponentVisualizerManager::GetWidgetLocation(const FEditorViewportClient * InViewportClient,FVector & OutLocation) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118534)

Комментарий исходника

```
Get widget location from active visualizer
```

<a id="sym-1137124"></a>

## FComponentVisualizerManager::GetCustomInputCoordinateSystem

Source/Editor/UnrealEd/Public/ComponentVisualizerManager.h, строка 59 · prototype

```
bool FComponentVisualizerManager::GetCustomInputCoordinateSystem(const FEditorViewportClient * InViewportClient,FMatrix & OutMatrix) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118535)

Комментарий исходника

```
Get custom widget coordinate system from active visualizer
```

<a id="sym-1137125"></a>

## FComponentVisualizerManager::TrackingStarted

Source/Editor/UnrealEd/Public/ComponentVisualizerManager.h, строка 62 · prototype

```
void FComponentVisualizerManager::TrackingStarted(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118536)

Комментарий исходника

```
Gets called when the mouse tracking has started (dragging behavior)
```

<a id="sym-1137126"></a>

## FComponentVisualizerManager::TrackingStopped

Source/Editor/UnrealEd/Public/ComponentVisualizerManager.h, строка 65 · prototype

```
void FComponentVisualizerManager::TrackingStopped(FEditorViewportClient * InViewportClient,bool bInDidMove)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118537)

Комментарий исходника

```
Gets called when the mouse tracking has stopped (dragging behavior)
```

<a id="sym-1137127"></a>

## FComponentVisualizerManager::GenerateContextMenuForComponentVis

Source/Editor/UnrealEd/Public/ComponentVisualizerManager.h, строка 68 · prototype

```
TSharedPtr<SWidget> FComponentVisualizerManager::GenerateContextMenuForComponentVis() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118538)

Комментарий исходника

```
Generate context menu for the component visualizer
```

<a id="sym-1137128"></a>

## FComponentVisualizerManager::IsActive

Source/Editor/UnrealEd/Public/ComponentVisualizerManager.h, строка 71 · prototype

```
bool FComponentVisualizerManager::IsActive() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118539)

Комментарий исходника

```
Returns whether there is currently an active visualizer
```

<a id="sym-1137129"></a>

## FComponentVisualizerManager::IsVisualizingArchetype

Source/Editor/UnrealEd/Public/ComponentVisualizerManager.h, строка 74 · prototype

```
bool FComponentVisualizerManager::IsVisualizingArchetype() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118540)

Комментарий исходника

```
Returns whether the component being visualized is an archetype or not
```

<a id="sym-1137130"></a>

## FConsolidateToolWindow::AddConsolidationObjects

Source/Editor/UnrealEd/Public/ConsolidateWindow.h, строка 22 · prototype

```
void FConsolidateToolWindow::AddConsolidationObjects(const TArray<UObject * > & InObjects,UObject * SelectedItem=nullptr)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118577)

Комментарий исходника

```
Attempt to add the provided objects to the consolidation panel; Only adds objects which are compatible with objects already existing within the panel, if any

@param	InObjects			Objects to attempt to add to the panel
```

<a id="sym-1137131"></a>

## FConsolidateToolWindow::DetermineAssetCompatibility

Source/Editor/UnrealEd/Public/ConsolidateWindow.h, строка 33 · prototype

```
bool FConsolidateToolWindow::DetermineAssetCompatibility(const TArray<UObject * > & InProposedObjects,TArray<UObject * > & OutCompatibleObjects)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118578)

Комментарий исходника

```
Determine the compatibility of the passed in objects with the objects already present in the consolidation panel

@param	InProposedObjects		Objects to check compatibility with vs. the objects already present in the consolidation panel
@param	OutCompatibleObjects	[out]Objects from the passed in array which are compatible with those already present in the
								consolidation panel, if any

@return	true if all of the passed in objects are compatible, false otherwise
```

<a id="sym-1137132"></a>

## ICookPackageSplitter::RequiresCachedCookedPlatformDataBeforeSplit

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 47 · function

```
bool ICookPackageSplitter::RequiresCachedCookedPlatformDataBeforeSplit()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-1137133"></a>

## ICookPackageSplitter::ShouldSplit

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 49 · function

```
bool ICookPackageSplitter::ShouldSplit(UObject * SplitData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-1137134"></a>

## ICookPackageSplitter::GetSplitterDebugName

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 51 · function

```
FString ICookPackageSplitter::GetSplitterDebugName()
```

Возвращает результат TEXT с аргументами "<NoNameSpecified>". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает TEXT("<NoNameSpecified>")
```

<a id="sym-1137135"></a>

## ICookPackageSplitter::~ICookPackageSplitter

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 55 · prototype

```
ICookPackageSplitter::~ICookPackageSplitter()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1137136"></a>

## ICookPackageSplitter::Initialize

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 61 · function

```
void ICookPackageSplitter::Initialize(UPackage * OwnerPackage,UObject * OwnerObject)
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-1137137"></a>

## ICookPackageSplitter::Teardown

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 71 · function

```
void ICookPackageSplitter::Teardown(ETeardown Status)
```

AST · строки 71–73

```
72 Пустое тело функции.
```

<a id="sym-1137138"></a>

## ICookPackageSplitter::UseInternalReferenceToAvoidGarbageCollect

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 79 · function

```
bool ICookPackageSplitter::UseInternalReferenceToAvoidGarbageCollect()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 79–82

```
81 Возвращает false
```

<a id="sym-1137139"></a>

## ICookPackageSplitter::RequiresGeneratorPackageDestructBeforeResplit

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 94 · function

```
bool ICookPackageSplitter::RequiresGeneratorPackageDestructBeforeResplit()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 94–97

```
96 Возвращает false
```

<a id="sym-1137140"></a>

## ICookPackageSplitter::RequiresEmptyPackageBeforePopulate

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 103 · function

```
bool ICookPackageSplitter::RequiresEmptyPackageBeforePopulate(const UPackage * Package)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–106

```
105 Возвращает true
```

<a id="sym-1137141"></a>

## ICookPackageSplitter::DoesGeneratedRequireGenerator

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 149 · function

```
EGeneratedRequiresGenerator ICookPackageSplitter::DoesGeneratedRequireGenerator()
```

AST · строки 149–152

```
151 Возвращает EGeneratedRequiresGenerator::None
```

<a id="sym-1137142"></a>

## ICookPackageSplitter::FGeneratedPackage::SetCreateAsMap

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 184 · function

```
void ICookPackageSplitter::FGeneratedPackage::SetCreateAsMap(bool bInCreateAsMap)
```

Выполняет присваивание bCreateAsMap из bInCreateAsMap. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–184

```
184 Записывает в bCreateAsMap значение bInCreateAsMap
```

<a id="sym-1137143"></a>

## ICookPackageSplitter::FGeneratedPackage::GetCreateAsMap

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 185 · function

```
const TOptional<bool> & ICookPackageSplitter::FGeneratedPackage::GetCreateAsMap() const
```

Границы Ctags · строки 185–185

```
185 Возвращает bCreateAsMap
```

<a id="sym-1137144"></a>

## ICookPackageSplitter::GetGenerateList

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 215 · function

```
TArray<FGeneratedPackage> ICookPackageSplitter::GetGenerateList(const UPackage * OwnerPackage,const UObject * OwnerObject)
```

AST · строки 215–218

```
217 Возвращает TArray<FGeneratedPackage>()
```

<a id="sym-1137145"></a>

## ICookPackageSplitter::ReportGenerationManifest

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 221 · function

```
FGenerationManifest ICookPackageSplitter::ReportGenerationManifest(const UPackage * OwnerPackage,const UObject * OwnerObject)
```

Возвращает результат FGenerationManifest без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–225

```
224 Возвращает FGenerationManifest()
```

<a id="sym-1137146"></a>

## ICookPackageSplitter::FPopulateContext::FPopulateContext

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 254 · prototype

```
ICookPackageSplitter::FPopulateContext::FPopulateContext(UE::Cook::CookPackageSplitter::FPopulateContextData & InData)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119639)

<a id="sym-1137147"></a>

## ICookPackageSplitter::FPopulateContext::GetOwnerPackage

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 257 · prototype

```
UPackage * ICookPackageSplitter::FPopulateContext::GetOwnerPackage() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119640)

Комментарий исходника

```
The generator package being split.
```

<a id="sym-1137148"></a>

## ICookPackageSplitter::FPopulateContext::GetOwnerObject

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 259 · prototype

```
UObject * ICookPackageSplitter::FPopulateContext::GetOwnerObject() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119641)

Комментарий исходника

```
The SplitDataClass instance that this CookPackageSplitter instance was created for.
```

<a id="sym-1137149"></a>

## ICookPackageSplitter::FPopulateContext::GetGeneratedPackages

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 267 · prototype

```
TConstArrayView<ICookPackageSplitter::FGeneratedPackageForPopulate> & ICookPackageSplitter::FPopulateContext::GetGeneratedPackages()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119642)

Комментарий исходника

```
Placeholder UPackage and relative path information for all packages that will be generated.

This function is only available in Populate and PreSave calls. It returns an empty array during PostSave.
This function is only available in calls on the generator package. It returns an empty array during calls to
generated packages.
```

<a id="sym-1137150"></a>

## ICookPackageSplitter::FPopulateContext::IsCalledOnGenerator

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 273 · prototype

```
bool ICookPackageSplitter::FPopulateContext::IsCalledOnGenerator() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119643)

Комментарий исходника

```
Returns true during calls on the generator package (e.g. PopulateGeneratorPackage). Returns false during
calls on the generated packages (e.g. PopulateGeneratedPackage).
```

<a id="sym-1137151"></a>

## ICookPackageSplitter::FPopulateContext::GetTargetPackage

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 280 · prototype

```
UPackage * ICookPackageSplitter::FPopulateContext::GetTargetPackage() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119644)

Комментарий исходника

```
Returns the UPackage for which the event is being called. Returns the OwnerPackage if IsCalledOnGenerator,
returns the targetgenerated package if !IsCalledOnGenerator.
Guaranteed to not return nullptr.
```

<a id="sym-1137152"></a>

## ICookPackageSplitter::FPopulateContext::GetTargetGeneratedPackage

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 288 · prototype

```
const FGeneratedPackageForPopulate * ICookPackageSplitter::FPopulateContext::GetTargetGeneratedPackage() const
```

Комментарий исходника

```
Returns the FGeneratedPackageForPopulate for the package for which the event is being called.

Guaranteed to return non-null if !IsCalledOnGenerator().
Returns null if IsCalledOnGenerator().
```

<a id="sym-1137153"></a>

## ICookPackageSplitter::FPopulateContext::ReportObjectToMove

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 297 · prototype

```
void ICookPackageSplitter::FPopulateContext::ReportObjectToMove(UObject * Object)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119646)

Комментарий исходника

```
Report objects that will be moved into the Generator or Generated package during its save.
This is optional - these reported objects are processed (BeginCacheForCookPlatformData) asynchronously
instead of synchronously during save.

This callback is only valid during Populate functions. It is ignored during PreSave and PostSave functions.
```

<a id="sym-1137154"></a>

## ICookPackageSplitter::FPopulateContext::ReportObjectsToMove

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 298 · prototype

```
void ICookPackageSplitter::FPopulateContext::ReportObjectsToMove(TConstArrayView<UObject * > Objects)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119647)

<a id="sym-1137155"></a>

## ICookPackageSplitter::FPopulateContext::ReportKeepReferencedPackage

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 311 · prototype

```
void ICookPackageSplitter::FPopulateContext::ReportKeepReferencedPackage(UPackage * Package)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119648)

Комментарий исходника

```
Report a package to keep referenced until the generator/generated package finishes save.
When called for a Generator, if DoesGeneratedRequireGenerator() >= Populate, these will also be kept
referenced until all generated packages finish saving or the splitter is destroyed.

This is partially optional; the CookPackageSplitter can also manage the lifetime of the objects
internally. But allowing objects necessary for the save to be garbage collected will cause performance
problems and possibly errors, so either this method or some other internal method must be used.

This callback is only valid during Populate and PreSave functions. It is ignored during PostSave functions.
```

<a id="sym-1137156"></a>

## ICookPackageSplitter::FPopulateContext::ReportKeepReferencedPackages

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 312 · prototype

```
void ICookPackageSplitter::FPopulateContext::ReportKeepReferencedPackages(TConstArrayView<UPackage * > Packages)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119649)

<a id="sym-1137157"></a>

## ICookPackageSplitter::FPopulateContext::ReportSaveDependency

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 321 · prototype

```
void ICookPackageSplitter::FPopulateContext::ReportSaveDependency(UE::Cook::FCookDependency CookDependency)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119650)

Комментарий исходника

```
Add the given FCookDependency to the build dependencies for the TargetGeneratedPackage. Incremental cooks
will invalidate the package and recook it if the CookDependency changes.

This callback is only valid during Populate and PreSave functions. It is ignored during PostSave functions.
This callback is only valid in calls on generated packages. It is ignored during calls to the generator.
```

<a id="sym-1137158"></a>

## ICookPackageSplitter::PopulateGeneratorPackage

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 349 · function

```
bool ICookPackageSplitter::PopulateGeneratorPackage(FPopulateContext & PopulateContext)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 349–352

```
351 Возвращает true
```

<a id="sym-1137159"></a>

## ICookPackageSplitter::PreSaveGeneratorPackage

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 363 · function

```
bool ICookPackageSplitter::PreSaveGeneratorPackage(FPopulateContext & PopulateContext)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 363–366

```
365 Возвращает true
```

<a id="sym-1137160"></a>

## ICookPackageSplitter::PostSaveGeneratorPackage

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 375 · function

```
void ICookPackageSplitter::PostSaveGeneratorPackage(FPopulateContext & PopulateContext)
```

AST · строки 375–377

```
376 Пустое тело функции.
```

<a id="sym-1137161"></a>

## ICookPackageSplitter::PopulateGeneratedPackage

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 392 · function

```
bool ICookPackageSplitter::PopulateGeneratedPackage(FPopulateContext & PopulateContext)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 392–395

```
394 Возвращает true
```

<a id="sym-1137162"></a>

## ICookPackageSplitter::PreSaveGeneratedPackage

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 403 · function

```
bool ICookPackageSplitter::PreSaveGeneratedPackage(FPopulateContext & PopulateContext)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 403–406

```
405 Возвращает true
```

<a id="sym-1137163"></a>

## ICookPackageSplitter::PostSaveGeneratedPackage

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 413 · function

```
void ICookPackageSplitter::PostSaveGeneratedPackage(FPopulateContext & PopulateContext)
```

AST · строки 413–415

```
414 Пустое тело функции.
```

<a id="sym-1137164"></a>

## ICookPackageSplitter::OnOwnerReloaded

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 418 · function

```
void ICookPackageSplitter::OnOwnerReloaded(UPackage * OwnerPackage,UObject * OwnerObject)
```

AST · строки 418–418

```
418 Пустое тело функции.
```

<a id="sym-1137165"></a>

## ICookPackageSplitter::GetGeneratedPackageSubPath

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 423 · prototype

```
const TCHAR * ICookPackageSplitter::GetGeneratedPackageSubPath()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121108)

Комментарий исходника

```
The name of the _Generated_ subdirectory that is the parent directory of a splitter's generated packages.
```

<a id="sym-1137166"></a>

## ICookPackageSplitter::IsUnderGeneratedPackageSubPath

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 425 · prototype

```
bool ICookPackageSplitter::IsUnderGeneratedPackageSubPath(FStringView FileOrLongPackagePath)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121109)

Комментарий исходника

```
Return true if the given path is a _Generated_ directory, or a subpath under it.
```

<a id="sym-1137167"></a>

## ICookPackageSplitter::ConstructGeneratedPackageName

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 432 · prototype

```
FString ICookPackageSplitter::ConstructGeneratedPackageName(FName OwnerPackageName,FStringView RelPath,FStringView GeneratedRootOverride=FStringView ())
```

[Разбор связанной реализации](symbols-1122.md#sym-1121110)

Комментарий исходника

```
Return the full packagename that will be used for a GeneratedPackage, based on the GeneratorPackage's name and
on the RelPath and optional GeneratedRootPath that the splitter provides in the FGeneratedPackage it reports in
the GenerationManifest.
```

<a id="sym-1137168"></a>

## ICookPackageSplitter::PopulateGeneratorPackage

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 442 · prototype

```
bool ICookPackageSplitter::PopulateGeneratorPackage(UPackage * OwnerPackage,UObject * OwnerObject,const TArray<ICookPackageSplitter::FGeneratedPackageForPopulate> & GeneratedPackages,TArray<UObject * > & OutObjectsToMove,TArray<UPackage * > & OutKeepReferencedPackages)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119651)

<a id="sym-1137169"></a>

## ICookPackageSplitter::PreSaveGeneratorPackage

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 446 · prototype

```
bool ICookPackageSplitter::PreSaveGeneratorPackage(UPackage * OwnerPackage,UObject * OwnerObject,const TArray<FGeneratedPackageForPopulate> & PlaceholderPackages,TArray<UPackage * > & OutKeepReferencedPackages)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119652)

<a id="sym-1137170"></a>

## ICookPackageSplitter::PostSaveGeneratorPackage

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 449 · prototype

```
void ICookPackageSplitter::PostSaveGeneratorPackage(UPackage * OwnerPackage,UObject * OwnerObject)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119653)

<a id="sym-1137171"></a>

## ICookPackageSplitter::PopulateGeneratedPackage

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 451 · prototype

```
bool ICookPackageSplitter::PopulateGeneratedPackage(UPackage * OwnerPackage,UObject * OwnerObject,const FGeneratedPackageForPopulate & GeneratedPackage,TArray<UObject * > & OutObjectsToMove,TArray<UPackage * > & OutKeepReferencedPackages)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119654)

<a id="sym-1137172"></a>

## ICookPackageSplitter::PreSaveGeneratedPackage

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 455 · prototype

```
bool ICookPackageSplitter::PreSaveGeneratedPackage(UPackage * OwnerPackage,UObject * OwnerObject,const FGeneratedPackageForPopulate & GeneratedPackage,TArray<UPackage * > & OutKeepReferencedPackages)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119655)

<a id="sym-1137173"></a>

## ICookPackageSplitter::PostSaveGeneratedPackage

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 458 · prototype

```
void ICookPackageSplitter::PostSaveGeneratedPackage(UPackage * OwnerPackage,UObject * OwnerObject,const FGeneratedPackageForPopulate & GeneratedPackage)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119656)

<a id="sym-1137174"></a>

## ICookPackageSplitter::WarnIfDeprecatedVirtualNotCalled

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 461 · prototype

```
void ICookPackageSplitter::WarnIfDeprecatedVirtualNotCalled(const TCHAR * FunctionName)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119657)

<a id="sym-1137175"></a>

## UE::Cook::Private::FRegisteredCookPackageSplitter::FRegisteredCookPackageSplitter

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 475 · prototype

```
UE::Cook::Private::FRegisteredCookPackageSplitter::FRegisteredCookPackageSplitter()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121111)

<a id="sym-1137176"></a>

## UE::Cook::Private::FRegisteredCookPackageSplitter::~FRegisteredCookPackageSplitter

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 476 · prototype

```
UE::Cook::Private::FRegisteredCookPackageSplitter::~FRegisteredCookPackageSplitter()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121112)

<a id="sym-1137177"></a>

## UE::Cook::Private::FRegisteredCookPackageSplitter::GetSplitDataClass

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 478 · prototype

```
UClass * UE::Cook::Private::FRegisteredCookPackageSplitter::GetSplitDataClass() const
```

Явное объявление · строки 478–478

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1137178"></a>

## UE::Cook::Private::FRegisteredCookPackageSplitter::RequiresCachedCookedPlatformDataBeforeSplit

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 479 · prototype

```
bool UE::Cook::Private::FRegisteredCookPackageSplitter::RequiresCachedCookedPlatformDataBeforeSplit() const
```

Явное объявление · строки 479–479

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1137179"></a>

## UE::Cook::Private::FRegisteredCookPackageSplitter::ShouldSplitPackage

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 480 · prototype

```
bool UE::Cook::Private::FRegisteredCookPackageSplitter::ShouldSplitPackage(UObject * Object) const
```

Явное объявление · строки 480–480

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1137180"></a>

## UE::Cook::Private::FRegisteredCookPackageSplitter::CreateInstance

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 481 · prototype

```
ICookPackageSplitter * UE::Cook::Private::FRegisteredCookPackageSplitter::CreateInstance(UPackage * OwnerPackage,UObject * OwnerObject) const
```

Явное объявление · строки 481–481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1137181"></a>

## UE::Cook::Private::FRegisteredCookPackageSplitter::GetSplitterDebugName

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 482 · prototype

```
FString UE::Cook::Private::FRegisteredCookPackageSplitter::GetSplitterDebugName() const
```

Явное объявление · строки 482–482

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1137182"></a>

## UE::Cook::Private::FRegisteredCookPackageSplitter::ForEach

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 484 · prototype

```
void UE::Cook::Private::FRegisteredCookPackageSplitter::ForEach(TFunctionRef<void (FRegisteredCookPackageSplitter *)> Func)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121114)

<a id="sym-1137183"></a>

## UE::Cook::Private::FRegisteredCookPackageSplitter::GetRegisteredList

Source/Editor/UnrealEd/Public/CookPackageSplitter.h, строка 488 · prototype

```
TLinkedList<FRegisteredCookPackageSplitter * > * & UE::Cook::Private::FRegisteredCookPackageSplitter::GetRegisteredList()
```

[Разбор связанной реализации](symbols-1122.md#sym-1121113)

<a id="sym-1137184"></a>

## CookProfiling::CollectAccumulatedDDCStats

Source/Editor/UnrealEd/Public/Cooker/CookProfiling.h, строка 20 · prototype

```
void CookProfiling::CollectAccumulatedDDCStats(TArray<FDerivedDataCacheResourceStat> DDCResourceUsageStats,TMap<FString,FDerivedDataCacheResourceStat> & StatsPerAssetType)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121219)

<a id="sym-1137185"></a>

## CookProfiling::CollectAttributesForAccumulatedDDCUsageStats

Source/Editor/UnrealEd/Public/Cooker/CookProfiling.h, строка 24 · prototype

```
void CookProfiling::CollectAttributesForAccumulatedDDCUsageStats(TMap<FString,FDerivedDataCacheResourceStat> StatsPerAssetType,TArray<FAnalyticsEventAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121220)

<a id="sym-1137186"></a>

## CookProfiling::GatherAccumulatedDDCStats

Source/Editor/UnrealEd/Public/Cooker/CookProfiling.h, строка 28 · prototype

```
void CookProfiling::GatherAccumulatedDDCStats(TArray<FAnalyticsEventAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121221)

<a id="sym-1137187"></a>

## SCreditsScreen::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/CreditsScreen.h, строка 23 · function

```
SCreditsScreen::SLATE_BEGIN_ARGS(SCreditsScreen)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-1137188"></a>

## SCreditsScreen::SLATE_END_ARGS

Source/Editor/UnrealEd/Public/CreditsScreen.h, строка 25 · prototype

```
SCreditsScreen::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1137189"></a>

## SCreditsScreen::RollCredits

Source/Editor/UnrealEd/Public/CreditsScreen.h, строка 34 · prototype

```
EActiveTimerReturnType SCreditsScreen::RollCredits(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123347)

Комментарий исходника

```
Animates the credits during play
```

<a id="sym-1137190"></a>

## SCreditsScreen::HandleTogglePlayPause

Source/Editor/UnrealEd/Public/CreditsScreen.h, строка 37 · prototype

```
FReply SCreditsScreen::HandleTogglePlayPause()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123348)

Комментарий исходника

```
Handles the user clicking the play/pause toggle button.
```

<a id="sym-1137191"></a>

## SCreditsScreen::HandleUserScrolled

Source/Editor/UnrealEd/Public/CreditsScreen.h, строка 40 · prototype

```
void SCreditsScreen::HandleUserScrolled(float ScrollOffset)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123349)

Комментарий исходника

```
Handles when the user scrolls so that we can stop the auto-scrolling when they scroll backwards.
```

<a id="sym-1137192"></a>

## SCreditsScreen::OnBrowserLinkClicked

Source/Editor/UnrealEd/Public/CreditsScreen.h, строка 43 · prototype

```
void SCreditsScreen::OnBrowserLinkClicked(const FSlateHyperlinkRun::FMetadata & Metadata)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123351)

Комментарий исходника

```
Handles the user clicking links in the credits
```

<a id="sym-1137193"></a>

## SCreditsScreen::GetTogglePlayPauseBrush

Source/Editor/UnrealEd/Public/CreditsScreen.h, строка 46 · prototype

```
const FSlateBrush * SCreditsScreen::GetTogglePlayPauseBrush() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123350)

Комментарий исходника

```
Gets the current brush (play or pause) icon for the play/pause button
```

<a id="sym-1137194"></a>

## FCurveTableEditorUtils::FCurveTableEditorManager::FCurveTableEditorManager

Source/Editor/UnrealEd/Public/CurveTableEditorUtils.h, строка 29 · function

```
FCurveTableEditorUtils::FCurveTableEditorManager::FCurveTableEditorManager()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1137195"></a>

## FCurveTableEditorUtils::FCurveTableEditorManager::Get

Source/Editor/UnrealEd/Public/CurveTableEditorUtils.h, строка 31 · prototype

```
FCurveTableEditorManager & FCurveTableEditorUtils::FCurveTableEditorManager::Get()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123352)

<a id="sym-1137196"></a>

## FCurveTableEditorUtils::FCurveTableEditorManager::ListenerType::SelectionChange

Source/Editor/UnrealEd/Public/CurveTableEditorUtils.h, строка 36 · function

```
void FCurveTableEditorUtils::FCurveTableEditorManager::ListenerType::SelectionChange(const UCurveTable * CurveTable,FName RowName)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1137197"></a>

## FCurveTableEditorUtils::BroadcastPreChange

Source/Editor/UnrealEd/Public/CurveTableEditorUtils.h, строка 42 · prototype

```
void FCurveTableEditorUtils::BroadcastPreChange(UCurveTable * DataTable,ECurveTableChangeInfo Info)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123353)

<a id="sym-1137198"></a>

## FCurveTableEditorUtils::BroadcastPostChange

Source/Editor/UnrealEd/Public/CurveTableEditorUtils.h, строка 43 · prototype

```
void FCurveTableEditorUtils::BroadcastPostChange(UCurveTable * DataTable,ECurveTableChangeInfo Info)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123354)

<a id="sym-1137199"></a>

## FDataTableEditorUtils::FDataTableEditorManager::FDataTableEditorManager

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 73 · function

```
FDataTableEditorUtils::FDataTableEditorManager::FDataTableEditorManager()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1137200"></a>

## FDataTableEditorUtils::FDataTableEditorManager::Get

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 75 · prototype

```
FDataTableEditorManager & FDataTableEditorUtils::FDataTableEditorManager::Get()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123387)

<a id="sym-1137201"></a>

## FDataTableEditorUtils::FDataTableEditorManager::ListenerType::SelectionChange

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 80 · function

```
void FDataTableEditorUtils::FDataTableEditorManager::ListenerType::SelectionChange(const UDataTable * DataTable,FName RowName)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1137202"></a>

## FDataTableEditorUtils::RemoveRow

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 86 · prototype

```
bool FDataTableEditorUtils::RemoveRow(UDataTable * DataTable,FName Name)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123388)

<a id="sym-1137203"></a>

## FDataTableEditorUtils::AddRow

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 87 · prototype

```
uint8 * FDataTableEditorUtils::AddRow(UDataTable * DataTable,FName RowName)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123389)

<a id="sym-1137204"></a>

## FDataTableEditorUtils::DuplicateRow

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 88 · prototype

```
uint8 * FDataTableEditorUtils::DuplicateRow(UDataTable * DataTable,FName SourceRowName,FName RowName)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123392)

<a id="sym-1137205"></a>

## FDataTableEditorUtils::RenameRow

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 89 · prototype

```
bool FDataTableEditorUtils::RenameRow(UDataTable * DataTable,FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123393)

<a id="sym-1137206"></a>

## FDataTableEditorUtils::MoveRow

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 90 · prototype

```
bool FDataTableEditorUtils::MoveRow(UDataTable * DataTable,FName RowName,ERowMoveDirection Direction,int32 NumRowsToMoveBy=1)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123394)

<a id="sym-1137207"></a>

## FDataTableEditorUtils::SelectRow

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 91 · prototype

```
bool FDataTableEditorUtils::SelectRow(const UDataTable * DataTable,FName RowName)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123396)

<a id="sym-1137208"></a>

## FDataTableEditorUtils::DiffersFromDefault

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 92 · prototype

```
bool FDataTableEditorUtils::DiffersFromDefault(UDataTable * DataTable,FName RowName)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123397)

<a id="sym-1137209"></a>

## FDataTableEditorUtils::ResetToDefault

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 93 · prototype

```
bool FDataTableEditorUtils::ResetToDefault(UDataTable * DataTable,FName RowName)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123398)

<a id="sym-1137210"></a>

## FDataTableEditorUtils::AddRowAboveOrBelowSelection

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 95 · prototype

```
uint8 * FDataTableEditorUtils::AddRowAboveOrBelowSelection(UDataTable * DataTable,const FName & RowName,const FName & NewRowName,ERowInsertionPosition InsertPosition)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123390)

<a id="sym-1137211"></a>

## FDataTableEditorUtils::BroadcastPreChange

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 97 · prototype

```
void FDataTableEditorUtils::BroadcastPreChange(UDataTable * DataTable,EDataTableChangeInfo Info)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123399)

<a id="sym-1137212"></a>

## FDataTableEditorUtils::BroadcastPostChange

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 98 · prototype

```
void FDataTableEditorUtils::BroadcastPostChange(UDataTable * DataTable,EDataTableChangeInfo Info)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123400)

<a id="sym-1137213"></a>

## FDataTableEditorUtils::CacheDataTableForEditing

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 101 · prototype

```
void FDataTableEditorUtils::CacheDataTableForEditing(const UDataTable * DataTable,TArray<FDataTableEditorColumnHeaderDataPtr> & OutAvailableColumns,TArray<FDataTableEditorRowListViewDataPtr> & OutAvailableRows)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123401)

Комментарий исходника

```
Reads a data table and parses out editable copies of rows and columns
```

<a id="sym-1137214"></a>

## FDataTableEditorUtils::CacheDataForEditing

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 104 · prototype

```
void FDataTableEditorUtils::CacheDataForEditing(const UScriptStruct * RowStruct,const TMap<FName,uint8 * > & RowMap,TArray<FDataTableEditorColumnHeaderDataPtr> & OutAvailableColumns,TArray<FDataTableEditorRowListViewDataPtr> & OutAvailableRows)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123402)

Комментарий исходника

```
Generic version that works with any datatable-like structure
```

<a id="sym-1137215"></a>

## FDataTableEditorUtils::GetPossibleStructs

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 107 · prototype

```
TArray<UScriptStruct * > FDataTableEditorUtils::GetPossibleStructs()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123403)

Комментарий исходника

```
Returns all script structs that can be used as a data table row. This only includes loaded ones
```

<a id="sym-1137216"></a>

## FDataTableEditorUtils::GetPossibleStructAssetData

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 110 · prototype

```
void FDataTableEditorUtils::GetPossibleStructAssetData(TArray<FAssetData> & StructAssets)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123404)

Комментарий исходника

```
Fills in an array with all possible DataTable structs, unloaded and loaded
```

<a id="sym-1137217"></a>

## FDataTableEditorUtils::IsValidTableStruct

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 113 · prototype

```
bool FDataTableEditorUtils::IsValidTableStruct(const UScriptStruct * Struct)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123406)

Комментарий исходника

```
Utility function which verifies that the specified struct type is viable for data tables
```

<a id="sym-1137218"></a>

## FDataTableEditorUtils::AddSearchForReferencesContextMenu

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 116 · prototype

```
void FDataTableEditorUtils::AddSearchForReferencesContextMenu(class FDetailWidgetRow & RowNameDetailWidget,FExecuteAction SearchForReferencesAction)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123407)

Комментарий исходника

```
Add a UI action for search for references, useful for customizations
```

<a id="sym-1137219"></a>

## FDataTableEditorUtils::GetHandleShortDescription

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 119 · prototype

```
FText FDataTableEditorUtils::GetHandleShortDescription(const UObject * TableAsset,FName RowName)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123408)

Комментарий исходника

```
Short description for a data or curve handle
```

<a id="sym-1137220"></a>

## FDataTableEditorUtils::GetRowTypeInfoTooltipText

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 122 · prototype

```
FText FDataTableEditorUtils::GetRowTypeInfoTooltipText(FDataTableEditorColumnHeaderDataPtr ColumnHeaderDataPtr)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123409)

Комментарий исходника

```
Tooltip text for the data table row type
```

<a id="sym-1137221"></a>

## FDataTableEditorUtils::GetRowTypeTooltipDocExcerptName

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 125 · prototype

```
FString FDataTableEditorUtils::GetRowTypeTooltipDocExcerptName(FDataTableEditorColumnHeaderDataPtr ColumnHeaderDataPtr)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123410)

Комментарий исходника

```
Doc excerpt name for the data table row type
```

<a id="sym-1137222"></a>

## FDataTableEditorUtils::DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 131 · prototype

```
FDataTableEditorUtils::DECLARE_DELEGATE_OneParam(FOnDataTableStructSelected,UScriptStruct *)
```

Явное объявление · строки 131–131

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDataTableStructSelected,UScriptStruct *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137223"></a>

## FDataTableEditorUtils::MakeRowStructureComboBox

Source/Editor/UnrealEd/Public/DataTableEditorUtils.h, строка 134 · prototype

```
TSharedRef<SWidget> FDataTableEditorUtils::MakeRowStructureComboBox(FOnDataTableStructSelected OnSelected)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123386)

Комментарий исходника

```
Creates a combo box that allows selecting from the list of possible row structures
```

<a id="sym-1137224"></a>

## FDebugToolExec::EditObject

Source/Editor/UnrealEd/Public/DebugToolExec.h, строка 24 · prototype

```
void FDebugToolExec::EditObject(UObject * Object,bool bShouldShowNonEditable)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123411)

Комментарий исходника

```
Brings up a property window to edit the passed in object.

@param Object	property to edit
@param bShouldShowNonEditable	whether to show properties that are normally not editable under "None"
```

<a id="sym-1137225"></a>

## FDebugToolExec::Exec_Editor

Source/Editor/UnrealEd/Public/DebugToolExec.h, строка 27 · prototype

```
bool FDebugToolExec::Exec_Editor(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123413)

Комментарий исходника

```
~ Begin Exec Interface
```

<a id="sym-1137226"></a>

## OpenMsgDlgInt

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 25 · prototype

```
EAppReturnType::Type OpenMsgDlgInt(EAppMsgType::Type InMessageType,const FText & InMessage,const FText & InTitle)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123533)

Комментарий исходника

```
Opens a modal/blocking message box dialog (with an additional 'copy message text' button), and returns the result immediately
Internal use only. Call FMessageDialog::Open instead.

@param InMessageType		The type of message box to display (e.g. 'ok', or 'yes'/'no' etc.)
@param InMessage			The message to display in the message box
@param InTitle			The title to display for the message box
@return					Returns the result of the user input
```

<a id="sym-1137227"></a>

## OpenMsgDlgInt

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 38 · prototype

```
EAppReturnType::Type OpenMsgDlgInt(EAppMsgType::Type InMessageType,EAppReturnType::Type InDefaultValue,const FText & InMessage,const FText & InTitle)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123534)

Комментарий исходника

```
Opens a modal/blocking message box dialog (with an additional 'copy message text' button), and returns the result immediately
Internal use only. Call FMessageDialog::Open instead.

@param InMessageType		The type of message box to display (e.g. 'ok', or 'yes'/'no' etc.)
@param InDefaultValue	If the application is Unattended, the function will log and return DefaultValue
@param InMessage			The message to display in the message box
@param InTitle			The title to display for the message box
@return					Returns the result of the user input
```

<a id="sym-1137228"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 40 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnMsgDlgResult,const TSharedRef<SWindow> &,EAppReturnType::Type)
```

Явное объявление · строки 40–40

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMsgDlgResult,const TSharedRef<SWindow> &,EAppReturnType::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1137229"></a>

## OpenMsgDlgInt_NonModal

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 52 · prototype

```
TSharedRef<SWindow> OpenMsgDlgInt_NonModal(EAppMsgType::Type InMessageType,const FText & InMessage,const FText & InTitle,FOnMsgDlgResult ResultCallback)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123535)

Комментарий исходника

```
Opens a non-modal/non-blocking message box, which returns its result through a delegate/callback,
using a reference to the created window, to identify which dialog has returned a result (in case there are multiple dialog windows)

@param InMessageType		The type of message box to display (e.g. 'ok', or 'yes'/'no' etc.)
@param InMessage			The message to display in the message box
@param InTitle			The title to display for the message box
@param ResultCallback	The delegate/callback instance, where results should be returned
@return					Returns the dialog window reference, which the calling code should store, to identify which dialog returned
```

<a id="sym-1137230"></a>

## FDragDropConfirmation::OpenDialog

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 68 · prototype

```
EResult FDragDropConfirmation::OpenDialog(const FString & ConfirmationTitle,const FString & Message,const FString & FolderOption,const FString & ContentsOption,const FString & CancelOption)
```

Реализация для этой записи пока не установлена.

<a id="sym-1137231"></a>

## FSuppressableWarningDialog::FSetupInfo::FSetupInfo

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 148 · function

```
FSuppressableWarningDialog::FSetupInfo::FSetupInfo(const FText & InMessage,const FText & InTitle,const FString & InIniSettingName,const FString & InIniSettingFileName=GEditorPerProjectIni)
```

AST · строки 148–162

```
149 Инициализирует — : Message(InMessage) , Title(InTitle) , IniSettingName(InIniSettingName) , IniSettingFileName(InIniSettingFileName) , bDefaultToSuppressInTheFuture(false) , bDontPersistSuppressionAcrossSessions(false) , DialogMode(EMode::Default) , WrapMessageAt(512.0f) , ConfirmText() , CancelText() , CheckBoxText(NSLOCTEXT("ModalDialogs", "DefaultCheckBoxMessage", "Don't show this again")) , Image(NULL)
161 Пустое тело функции.
```

<a id="sym-1137232"></a>

## FSuppressableWarningDialog::FSuppressableWarningDialog

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 178 · prototype

```
FSuppressableWarningDialog::FSuppressableWarningDialog(const FSuppressableWarningDialog::FSetupInfo & Info)
```

Комментарий исходника

```
Constructs FSuppressableWarningDialog

@param FSetupInfo Info - struct used to initialize the dialog.
```

<a id="sym-1137233"></a>

## FSuppressableWarningDialog::ShowModal

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 181 · prototype

```
EResult FSuppressableWarningDialog::ShowModal() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123559)

Комментарий исходника

```
Launches warning window, returns user response or suppressed
```

<a id="sym-1137234"></a>

## SGenericDialogWidget::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 214 · function

```
SGenericDialogWidget::SLATE_BEGIN_ARGS(SGenericDialogWidget)
```

AST · строки 214–218

```
215 Инициализирует — : _UseScrollBox(true) , _ScrollBoxMaxHeight(300)
217 Пустое тело функции.
```

<a id="sym-1137235"></a>

## SGenericDialogWidget::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 221 · prototype

```
SGenericDialogWidget::SLATE_ARGUMENT(bool,UseScrollBox)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Should this dialog use a scroll box for over-sized content? (default: true)
```

<a id="sym-1137236"></a>

## SGenericDialogWidget::SetWindow

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 237 · function

```
void SGenericDialogWidget::SetWindow(TSharedPtr<SWindow> InWindow)
```

Выполняет присваивание MyWindow из InWindow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 237–240

```
239 Записывает в MyWindow значение InWindow
```

<a id="sym-1137237"></a>

## SGenericDialogWidget::OpenDialog

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 242 · prototype

```
void SGenericDialogWidget::OpenDialog(const FText & InDialogTitle,const TSharedRef<SWidget> & DisplayContent,const FArguments & InArgs=FArguments (),bool bAsModalDialog=false)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123564)

<a id="sym-1137238"></a>

## SGenericDialogWidget::OnOK_Clicked

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 245 · prototype

```
FReply SGenericDialogWidget::OnOK_Clicked(void)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123565)

<a id="sym-1137239"></a>

## UE::Private::CreateModalDialogWindow

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 256 · prototype

```
TSharedRef<SWindow> UE::Private::CreateModalDialogWindow(const FText & InTitle,TSharedRef<SWidget> Contents,ESizingRule Sizing,FVector2D MinDimensions)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123566)

<a id="sym-1137240"></a>

## UE::Private::ShowModalDialogWindow

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 257 · prototype

```
void UE::Private::ShowModalDialogWindow(TSharedRef<SWindow> Window)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123567)

<a id="sym-1137241"></a>

## UE::Private::ShowNonModalDialogWindow

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 258 · prototype

```
void UE::Private::ShowNonModalDialogWindow(TSharedRef<SWindow> Window)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123568)

<a id="sym-1137242"></a>

## SModalEditorDialog::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 268 · function

```
SModalEditorDialog::SLATE_BEGIN_ARGS(SGenericDialogWidget)
```

AST · строки 268–270

```
269 Пустое тело функции.
```

<a id="sym-1137243"></a>

## SModalEditorDialog::SLATE_END_ARGS

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 271 · function

```
SModalEditorDialog::SLATE_END_ARGS()
```

Границы Ctags · строки 271–281

```
275 Записывает в Window значение UE::Private::CreateModalDialogWindow(InTitle, AsShared(), Sizing, MinDimensions)
276 Вызывает Window->SetWidgetToFocusOnActivate(GetWidgetToFocusOnActivate())
277 Объявляет — TOptional<ResultType> Result;
278 Вызывает OnFinished.BindLambda([&Result](ResultType InResult) { Result.Emplace(MoveTemp(InResult)); })
279 Вызывает UE::Private::ShowModalDialogWindow(Window.ToSharedRef())
280 Возвращает MoveTemp(Result.GetValue())
```

<a id="sym-1137244"></a>

## SModalEditorDialog::SLATE_END_ARGS::__anon688dc1330102

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 278 · function

```
SModalEditorDialog::SLATE_END_ARGS::__anon688dc1330102(ResultType InResult)
```

Лямбда AST · строки 278–278

```
278 Захват лямбды — [&Result]
278 Вызывает Result.Emplace(MoveTemp(InResult))
```

<a id="sym-1137245"></a>

## SModalEditorDialog::ShowNonModal

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 283 · function

```
void SModalEditorDialog::ShowNonModal(const FText & InTitle,TDelegate<void (ResultType)> InOnFinished)
```

AST · строки 283–289

```
285 Записывает в Window значение UE::Private::CreateModalDialogWindow(InTitle, AsShared(), Sizing, MinDimensions)
286 Вызывает Window->SetWidgetToFocusOnActivate(GetWidgetToFocusOnActivate())
287 Записывает в OnFinished значение InOnFinished
288 Вызывает UE::Private::ShowNonModalDialogWindow(Window.ToSharedRef())
```

<a id="sym-1137246"></a>

## SModalEditorDialog::ShowNonModal

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 292 · function

```
void SModalEditorDialog::ShowNonModal(const FText & InTitle,CallbackType InOnFinished)
```

AST · строки 292–298

```
294 Записывает в Window значение UE::Private::CreateModalDialogWindow(InTitle, AsShared(), Sizing, MinDimensions)
295 Вызывает Window->SetWidgetToFocusOnActivate(GetWidgetToFocusOnActivate())
296 Вызывает OnFinished.BindLambda(InOnFinished)
297 Вызывает UE::Private::ShowNonModalDialogWindow(Window.ToSharedRef())
```

<a id="sym-1137247"></a>

## SModalEditorDialog::ProvideResult

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 302 · function

```
void SModalEditorDialog::ProvideResult(ResultType InResult)
```

AST · строки 302–308

```
304 Вызывает Window->RequestDestroyWindow()
305 Вызывает Window.Reset()
306 Вызывает OnFinished.ExecuteIfBound(MoveTemp(InResult))
307 Записывает в OnFinished значение {}
```

<a id="sym-1137248"></a>

## SModalEditorDialog::GetWidgetToFocusOnActivate

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 310 · function

```
TSharedPtr<SWidget> SModalEditorDialog::GetWidgetToFocusOnActivate()
```

AST · строки 310–313

```
312 Возвращает {}
```

<a id="sym-1137249"></a>

## PromptUserIfExistingObject

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 325 · prototype

```
bool PromptUserIfExistingObject(const FString & Name,const FString & Package,const FString & Group,class UPackage * & Pkg)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123561)

<a id="sym-1137250"></a>

## PromptUserIfExistingObject

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 327 · prototype

```
bool PromptUserIfExistingObject(const FString & Name,const FString & Package,class UPackage * & Pkg)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123562)

<a id="sym-1137251"></a>

## PromptUserForDirectory

Source/Editor/UnrealEd/Public/Dialogs/Dialogs.h, строка 338 · prototype

```
bool PromptUserForDirectory(FString & OutDirectory,const FString & Message,const FString & DefaultPath)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123560)

Комментарий исходника

```
Helper method for popping up a directory dialog for the user.  OutDirectory will be 
set to the empty string if the user did not select the OK button.

@param	OutDirectory	[out] The resulting path.
@param	Message			A message to display in the directory dialog.
@param	DefaultPath		An optional default path.
@return					true if the user selected the OK button, false otherwise.
```

<a id="sym-1137252"></a>

## FDlgMoveAsset::FDlgMoveAsset

Source/Editor/UnrealEd/Public/Dialogs/DlgMoveAssets.h, строка 32 · prototype

```
FDlgMoveAsset::FDlgMoveAsset(bool bInLegacyOrMapPackage,const FString & InPackage,const FString & InGroup,const FString & InName,const FText & InTitle)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123584)

Комментарий исходника

```
Constructs A move Asset Dialog

@param bInLegacyOrMapPackage		-	Used to handle moving into or out of map packages, or legacy packages.
@param InPackage					-	Package information of the current asset
@param InGroup					-	Group information of the current asset
@param InName					-	Name information of the current asset
```

<a id="sym-1137253"></a>

## FDlgMoveAsset::ShowModal

Source/Editor/UnrealEd/Public/Dialogs/DlgMoveAssets.h, строка 47 · prototype

```
EResult FDlgMoveAsset::ShowModal()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123585)

Комментарий исходника

```
Displays the dialog in a blocking fashion

returns User response in EResult form.
```

<a id="sym-1137254"></a>

## FDlgMoveAsset::GetNewPackage

Source/Editor/UnrealEd/Public/Dialogs/DlgMoveAssets.h, строка 50 · prototype

```
FString FDlgMoveAsset::GetNewPackage() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123586)

Комментарий исходника

```
Accesses the NewPackage value
```

<a id="sym-1137255"></a>

## FDlgMoveAsset::GetNewGroup

Source/Editor/UnrealEd/Public/Dialogs/DlgMoveAssets.h, строка 53 · prototype

```
FString FDlgMoveAsset::GetNewGroup() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123587)

Комментарий исходника

```
Accesses the NewGroup value
```

<a id="sym-1137256"></a>

## FDlgMoveAsset::GetNewName

Source/Editor/UnrealEd/Public/Dialogs/DlgMoveAssets.h, строка 56 · prototype

```
FString FDlgMoveAsset::GetNewName() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123588)

Комментарий исходника

```
Accesses the NewName value
```

<a id="sym-1137257"></a>

## SDlgPickAssetPath::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/Dialogs/DlgPickAssetPath.h, строка 15 · function

```
SDlgPickAssetPath::SLATE_BEGIN_ARGS(SDlgPickAssetPath)
```

AST · строки 15–19

```
16 Инициализирует — : _AllowReadOnlyFolders(true) , _CanShowDevelopersFolder(true) , _ShowViewOptions(true)
19 Пустое тело функции.
```

<a id="sym-1137258"></a>

## SDlgPickAssetPath::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/Dialogs/DlgPickAssetPath.h, строка 21 · function

```
SDlgPickAssetPath::SLATE_ARGUMENT(FText,Title)
```

Границы Ctags · строки 21–34

```
33 Пустое тело функции.
```

<a id="sym-1137259"></a>

## SDlgPickAssetPath::Construct

Source/Editor/UnrealEd/Public/Dialogs/DlgPickAssetPath.h, строка 36 · prototype

```
void SDlgPickAssetPath::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123589)

<a id="sym-1137260"></a>

## SDlgPickAssetPath::ShowModal

Source/Editor/UnrealEd/Public/Dialogs/DlgPickAssetPath.h, строка 39 · prototype

```
EAppReturnType::Type SDlgPickAssetPath::ShowModal()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123594)

Комментарий исходника

```
Displays the dialog in a blocking fashion
```

<a id="sym-1137261"></a>

## SDlgPickAssetPath::GetAssetPath

Source/Editor/UnrealEd/Public/Dialogs/DlgPickAssetPath.h, строка 42 · prototype

```
const FText & SDlgPickAssetPath::GetAssetPath()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123595)

Комментарий исходника

```
Gets the resulting asset path
```

<a id="sym-1137262"></a>

## SDlgPickAssetPath::GetAssetName

Source/Editor/UnrealEd/Public/Dialogs/DlgPickAssetPath.h, строка 45 · prototype

```
const FText & SDlgPickAssetPath::GetAssetName()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123596)

Комментарий исходника

```
Gets the resulting asset name
```

<a id="sym-1137263"></a>

## SDlgPickAssetPath::GetFullAssetPath

Source/Editor/UnrealEd/Public/Dialogs/DlgPickAssetPath.h, строка 48 · prototype

```
FText SDlgPickAssetPath::GetFullAssetPath()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123597)

Комментарий исходника

```
Gets the resulting full asset path (path+'/'+name)
```

<a id="sym-1137264"></a>

## SDlgPickAssetPath::OnPathChange

Source/Editor/UnrealEd/Public/Dialogs/DlgPickAssetPath.h, строка 51 · prototype

```
void SDlgPickAssetPath::OnPathChange(const FString & NewPath)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123591)

<a id="sym-1137265"></a>

## SDlgPickAssetPath::OnNameChange

Source/Editor/UnrealEd/Public/Dialogs/DlgPickAssetPath.h, строка 52 · prototype

```
void SDlgPickAssetPath::OnNameChange(const FText & NewName,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123590)

<a id="sym-1137266"></a>

## SDlgPickAssetPath::OnButtonClick

Source/Editor/UnrealEd/Public/Dialogs/DlgPickAssetPath.h, строка 53 · prototype

```
FReply SDlgPickAssetPath::OnButtonClick(EAppReturnType::Type ButtonID)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123592)

<a id="sym-1137267"></a>

## SDlgPickAssetPath::ValidatePackage

Source/Editor/UnrealEd/Public/Dialogs/DlgPickAssetPath.h, строка 55 · prototype

```
bool SDlgPickAssetPath::ValidatePackage()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123593)

<a id="sym-1137268"></a>

## SDlgPickPath::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/Dialogs/DlgPickPath.h, строка 15 · function

```
SDlgPickPath::SLATE_BEGIN_ARGS(SDlgPickPath)
```

AST · строки 15–19

```
16 Инициализирует — : _AllowReadOnlyFolders(true) , _CanShowDevelopersFolder(true) , _ShowViewOptions(true)
19 Пустое тело функции.
```

<a id="sym-1137269"></a>

## SDlgPickPath::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/Dialogs/DlgPickPath.h, строка 21 · function

```
SDlgPickPath::SLATE_ARGUMENT(FText,Title)
```

Границы Ctags · строки 21–34

```
33 Пустое тело функции.
```

<a id="sym-1137270"></a>

## SDlgPickPath::Construct

Source/Editor/UnrealEd/Public/Dialogs/DlgPickPath.h, строка 36 · prototype

```
void SDlgPickPath::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123598)

<a id="sym-1137271"></a>

## SDlgPickPath::ShowModal

Source/Editor/UnrealEd/Public/Dialogs/DlgPickPath.h, строка 39 · prototype

```
EAppReturnType::Type SDlgPickPath::ShowModal()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123602)

Комментарий исходника

```
Displays the dialog in a blocking fashion
```

<a id="sym-1137272"></a>

## SDlgPickPath::GetPath

Source/Editor/UnrealEd/Public/Dialogs/DlgPickPath.h, строка 42 · prototype

```
const FText & SDlgPickPath::GetPath()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123603)

Комментарий исходника

```
Gets the resulting asset path
```

<a id="sym-1137273"></a>

## SDlgPickPath::OnPathChange

Source/Editor/UnrealEd/Public/Dialogs/DlgPickPath.h, строка 45 · prototype

```
void SDlgPickPath::OnPathChange(const FString & NewPath)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123599)

<a id="sym-1137274"></a>

## SDlgPickPath::OnButtonClick

Source/Editor/UnrealEd/Public/Dialogs/DlgPickPath.h, строка 46 · prototype

```
FReply SDlgPickPath::OnButtonClick(EAppReturnType::Type ButtonID)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123600)

<a id="sym-1137275"></a>

## SDlgPickPath::ValidatePath

Source/Editor/UnrealEd/Public/Dialogs/DlgPickPath.h, строка 48 · prototype

```
bool SDlgPickPath::ValidatePath()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123601)

<a id="sym-1137276"></a>

## FReferenceGraphNode::FReferenceGraphNode

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 35 · function

```
FReferenceGraphNode::FReferenceGraphNode(UObject * InObject)
```

AST · строки 35–39

```
36 Инициализирует — : Object( InObject ), bVisited(false)
38 Пустое тело функции.
```

<a id="sym-1137277"></a>

## FReferenceGraphNode::GetObjectToDisplay

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 46 · function

```
UObject * FReferenceGraphNode::GetObjectToDisplay(bool bShowScriptReferences)
```

AST · строки 46–91

```
48 Объявляет — UObject* ObjectToDisplay = NULL;
50 Объявляет — UActorComponent* Comp = Cast<UActorComponent>( Object );
51 Если ( Comp )
53   Если ( Comp->GetOwner() )
56     Записывает в ObjectToDisplay значение Comp->GetOwner()
58   Иначе
58     Если ( Comp->GetOuter() && Comp->GetOuter()->IsA( AActor::StaticClass() ) )
61       Записывает в ObjectToDisplay значение Comp->GetOuter()
64 Иначе
64   Если ( Object->IsA( UPolys::StaticClass() ) )
68     Объявляет — UObject* PossibleModel = Object->GetOuter();
69     Если ( PossibleModel && PossibleModel->IsA( UModel::StaticClass() ))
71       Объявляет — UObject* PossibleBrush = PossibleModel->GetOuter();
73       Если (PossibleBrush && PossibleBrush->IsA( ABrush::StaticClass() ) )
75         Записывает в ObjectToDisplay значение PossibleBrush
79   Иначе
81     Записывает в ObjectToDisplay значение Object
84 Если ( ObjectToDisplay && ObjectToDisplay->HasAnyFlags( RF_ClassDefaultObject ) && !bShowScriptReferences )
87   Записывает в ObjectToDisplay значение NULL
90 Возвращает ObjectToDisplay
```

<a id="sym-1137278"></a>

## FArchiveGenerateReferenceGraph::FArchiveGenerateReferenceGraph

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 102 · prototype

```
FArchiveGenerateReferenceGraph::FArchiveGenerateReferenceGraph(FReferenceGraph & OutGraph)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123604)

<a id="sym-1137279"></a>

## FArchiveGenerateReferenceGraph::operator <<

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 103 · prototype

```
FArchive & FArchiveGenerateReferenceGraph::operator <<(UObject * & Object)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123605)

<a id="sym-1137280"></a>

## SReferenceTree::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 120 · function

```
SReferenceTree::SLATE_BEGIN_ARGS(SReferenceTree)
```

AST · строки 120–122

```
121 Инициализирует — : _Object(NULL)
122 Пустое тело функции.
```

<a id="sym-1137281"></a>

## SReferenceTree::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 123 · prototype

```
SReferenceTree::SLATE_ARGUMENT(UObject *,Object)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1137282"></a>

## SReferenceTree::~SReferenceTree

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 128 · prototype

```
SReferenceTree::~SReferenceTree()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123614)

<a id="sym-1137283"></a>

## SReferenceTree::OpenDialog

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 131 · prototype

```
void SReferenceTree::OpenDialog(UObject * InObject)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123612)

<a id="sym-1137284"></a>

## SReferenceTree::OnGenerateRowForReferenceTree

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 135 · prototype

```
TSharedRef<ITableRow> SReferenceTree::OnGenerateRowForReferenceTree(FReferenceTreeItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123629)

Комментарий исходника

```
Generates a row for the tree.
```

<a id="sym-1137285"></a>

## SReferenceTree::PopulateTree

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 143 · prototype

```
void SReferenceTree::PopulateTree(UObject * RootObject)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123615)

Комментарий исходника

```
Populates the tree, for a specific root object

@param InRootObject			The root object to find the references of.
```

<a id="sym-1137286"></a>

## SReferenceTree::PopulateTreeRecursive

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 153 · prototype

```
bool SReferenceTree::PopulateTreeRecursive(FReferenceGraphNode & InNode,FReferenceTreeItemPtr InParentNode)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123616)

Комментарий исходника

```
Helper function for recursively generating the reference tree

@param InNode				The node to find all references of.
@param InParentNode			The generated tree node to parent all references to.

@return						true if any references were found.
```

<a id="sym-1137287"></a>

## SReferenceTree::OnGetChildrenForReferenceTree

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 156 · prototype

```
void SReferenceTree::OnGetChildrenForReferenceTree(FReferenceTreeItemPtr InParent,TArray<FReferenceTreeItemPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123617)

Комментарий исходника

```
Retrieves the children for a node in the tree.
```

<a id="sym-1137288"></a>

## SReferenceTree::BuildMenuWidget

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 159 · prototype

```
TSharedPtr<SWidget> SReferenceTree::BuildMenuWidget()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123618)

Комментарий исходника

```
Builds the context menu widget.
```

<a id="sym-1137289"></a>

## SReferenceTree::FillViewEntries

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 162 · prototype

```
void SReferenceTree::FillViewEntries(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123619)

Комментарий исходника

```
Fills the top menu for the window.
```

<a id="sym-1137290"></a>

## SReferenceTree::FillOptionsEntries

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 163 · prototype

```
void SReferenceTree::FillOptionsEntries(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123620)

<a id="sym-1137291"></a>

## SReferenceTree::SetAllExpansionStates

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 170 · prototype

```
void SReferenceTree::SetAllExpansionStates(bool bInExpansionState)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123621)

Комментарий исходника

```
Sets expansions states for every item in the tree.

@param bInExpandItems		true if items should be expanded, false if they should be collapsed.
```

<a id="sym-1137292"></a>

## SReferenceTree::SetAllExpansionStates_Helper

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 178 · prototype

```
void SReferenceTree::SetAllExpansionStates_Helper(FReferenceTreeItemPtr InNode,bool bInExpansionState)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123622)

Комментарий исходника

```
Helper function for recursion to set expansions states for every item in the tree.

@param InNode				The node to recurse into.
@param bInExpandItems		true if items should be expanded, false if they should be collapsed.
```

<a id="sym-1137293"></a>

## SReferenceTree::OnEditorMapChange

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 181 · prototype

```
void SReferenceTree::OnEditorMapChange(uint32 InMapChangeFlags)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123623)

Комментарий исходника

```
Callback when the editor's map changes.
```

<a id="sym-1137294"></a>

## SReferenceTree::DestroyGraphAndTree

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 184 · prototype

```
void SReferenceTree::DestroyGraphAndTree()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123624)

Комментарий исходника

```
Cleans up the tree for a refresh.
```

<a id="sym-1137295"></a>

## SReferenceTree::OnMenuViewProperties

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 187 · prototype

```
void SReferenceTree::OnMenuViewProperties(AActor * InActor)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123625)

Комментарий исходника

```
Called when the view properties menu option is chosen.
```

<a id="sym-1137296"></a>

## SReferenceTree::OnMenuShowEditor

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 190 · prototype

```
void SReferenceTree::OnMenuShowEditor(UObject * InObject)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123626)

Комментарий исходника

```
Called when the show object in editor menu option is chosen.
```

<a id="sym-1137297"></a>

## SReferenceTree::OnShowScriptReferences

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 193 · prototype

```
void SReferenceTree::OnShowScriptReferences()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123627)

Комментарий исходника

```
Toggles show script references and refreshes the tree.
```

<a id="sym-1137298"></a>

## SReferenceTree::OnShowScriptReferences_Checked

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 196 · function

```
bool SReferenceTree::OnShowScriptReferences_Checked() const
```

AST · строки 196–199

```
198 Возвращает bShowScriptRefs
```

<a id="sym-1137299"></a>

## SReferenceTree::OnOK_Clicked

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 202 · prototype

```
FReply SReferenceTree::OnOK_Clicked(void)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123628)

Комментарий исходника

```
Callback when the OK button is clicked.
```

<a id="sym-1137300"></a>

## SReferenceTree::SetWindow

Source/Editor/UnrealEd/Public/Dialogs/DlgReferenceTree.h, строка 205 · function

```
void SReferenceTree::SetWindow(TSharedPtr<SWindow> InWindow)
```

Выполняет присваивание MyWindow из InWindow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 205–208

```
207 Записывает в MyWindow значение InWindow
```

<a id="sym-1137301"></a>

## SBuildProgressWidget::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/Dialogs/SBuildProgress.h, строка 17 · function

```
SBuildProgressWidget::SLATE_BEGIN_ARGS(SBuildProgressWidget)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1137302"></a>

## SBuildProgressWidget::SBuildProgressWidget

Source/Editor/UnrealEd/Public/Dialogs/SBuildProgress.h, строка 20 · prototype

```
SLATE_END_ARGS () SBuildProgressWidget::SBuildProgressWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-1137303"></a>

## SBuildProgressWidget::~SBuildProgressWidget

Source/Editor/UnrealEd/Public/Dialogs/SBuildProgress.h, строка 21 · prototype

```
SBuildProgressWidget::~SBuildProgressWidget()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123631)

<a id="sym-1137304"></a>

## SBuildProgressWidget::Construct

Source/Editor/UnrealEd/Public/Dialogs/SBuildProgress.h, строка 22 · prototype

```
void SBuildProgressWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123632)

<a id="sym-1137305"></a>

## SBuildProgressWidget::OnGetProgressText

Source/Editor/UnrealEd/Public/Dialogs/SBuildProgress.h, строка 27 · prototype

```
FText SBuildProgressWidget::OnGetProgressText() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123633)

Комментарий исходника

```
Progress Control Callbacks
```

<a id="sym-1137306"></a>

## SBuildProgressWidget::OnGetBuildTimeText

Source/Editor/UnrealEd/Public/Dialogs/SBuildProgress.h, строка 28 · prototype

```
FText SBuildProgressWidget::OnGetBuildTimeText() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123635)

<a id="sym-1137307"></a>

## SBuildProgressWidget::OnGetProgressFraction

Source/Editor/UnrealEd/Public/Dialogs/SBuildProgress.h, строка 29 · prototype

```
TOptional<float> SBuildProgressWidget::OnGetProgressFraction() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123636)

<a id="sym-1137308"></a>

## SBuildProgressWidget::SetBuildType

Source/Editor/UnrealEd/Public/Dialogs/SBuildProgress.h, строка 72 · prototype

```
void SBuildProgressWidget::SetBuildType(EBuildType InBuildType)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123637)

Комментарий исходника

```
Sets the current build type.
@param	InBuildType		The build that is occurring.
```

<a id="sym-1137309"></a>

## SBuildProgressWidget::UpdateTime

Source/Editor/UnrealEd/Public/Dialogs/SBuildProgress.h, строка 77 · prototype

```
void SBuildProgressWidget::UpdateTime()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123639)

Комментарий исходника

```
Updates the label displaying the current time.
```

<a id="sym-1137310"></a>

## SBuildProgressWidget::UpdateProgressText

Source/Editor/UnrealEd/Public/Dialogs/SBuildProgress.h, строка 79 · prototype

```
void SBuildProgressWidget::UpdateProgressText()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123634)

<a id="sym-1137311"></a>

## SBuildProgressWidget::SetBuildStatusText

Source/Editor/UnrealEd/Public/Dialogs/SBuildProgress.h, строка 86 · prototype

```
void SBuildProgressWidget::SetBuildStatusText(const FText & StatusText)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123640)

Комментарий исходника

```
Sets the text that describes what part of the build we are currently on.

@param StatusText	Text to set the status label to.
```

<a id="sym-1137312"></a>

## SBuildProgressWidget::SetBuildProgressPercent

Source/Editor/UnrealEd/Public/Dialogs/SBuildProgress.h, строка 94 · prototype

```
void SBuildProgressWidget::SetBuildProgressPercent(int32 InProgressNumerator,int32 InProgressDenominator)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123641)

Комментарий исходника

```
Sets the build progress bar percentage.

@param ProgressNumerator		Numerator for the progress meter (its current value).
@param ProgressDenominitator	Denominiator for the progress meter (its range).
```

<a id="sym-1137313"></a>

## SBuildProgressWidget::MarkBuildStartTime

Source/Editor/UnrealEd/Public/Dialogs/SBuildProgress.h, строка 99 · prototype

```
void SBuildProgressWidget::MarkBuildStartTime()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123642)

Комментарий исходника

```
Records the application time in seconds; used in display of elapsed build time.
```

<a id="sym-1137314"></a>

## SBuildProgressWidget::BuildElapsedTimeText

Source/Editor/UnrealEd/Public/Dialogs/SBuildProgress.h, строка 104 · prototype

```
FText SBuildProgressWidget::BuildElapsedTimeText() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123638)

Комментарий исходника

```
Assembles the text containing the elapsed build time.
```

<a id="sym-1137315"></a>

## SBuildProgressWidget::OnStopBuild

Source/Editor/UnrealEd/Public/Dialogs/SBuildProgress.h, строка 110 · prototype

```
FReply SBuildProgressWidget::OnStopBuild()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123643)

Комментарий исходника

```
Callback for the Stop Build button, stops the current build.
```

<a id="sym-1137316"></a>

## SDeleteAssetsDialog::DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 40 · prototype

```
SDeleteAssetsDialog::DECLARE_DELEGATE_OneParam(FOnDialogClosed,EResult)
```

Явное объявление · строки 40–40

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDialogClosed,EResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137317"></a>

## SDeleteAssetsDialog::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 42 · function

```
SDeleteAssetsDialog::SLATE_BEGIN_ARGS(SDeleteAssetsDialog)
```

AST · строки 42–45

```
43 Инициализирует — : _Style(TEXT("DeleteAssetsDialog")) , _WidthOverride(FOptionalSize())
45 Пустое тело функции.
```

<a id="sym-1137318"></a>

## SDeleteAssetsDialog::~SDeleteAssetsDialog

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 64 · prototype

```
SDeleteAssetsDialog::~SDeleteAssetsDialog()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123650)

<a id="sym-1137319"></a>

## SDeleteAssetsDialog::Construct

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 67 · prototype

```
void SDeleteAssetsDialog::Construct(const FArguments & InArgs,TSharedRef<FAssetDeleteModel> InDeleteModel)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123651)

Комментарий исходника

```
Construct a SContentReference
```

<a id="sym-1137320"></a>

## SDeleteAssetsDialog::OnKeyDown

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 69 · prototype

```
FReply SDeleteAssetsDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123660)

<a id="sym-1137321"></a>

## SDeleteAssetsDialog::OnCancelHotkeyPressed

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 72 · prototype

```
void SDeleteAssetsDialog::OnCancelHotkeyPressed()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123661)

Комментарий исходника

```
Function to be hooked up to the Cancel hotkey (Escape) for the dialog window
```

<a id="sym-1137322"></a>

## SDeleteAssetsDialog::OnConfirmHotkeyPressed

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 75 · prototype

```
void SDeleteAssetsDialog::OnConfirmHotkeyPressed()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123662)

Комментарий исходника

```
Function to be hooked up to the Confirm hotkey (Enter) for the dialog window
```

<a id="sym-1137323"></a>

## SDeleteAssetsDialog::GetWidgetToFocusOnActivate

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 78 · prototype

```
TSharedPtr<SWidget> SDeleteAssetsDialog::GetWidgetToFocusOnActivate()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123663)

Комментарий исходника

```
Function to get the appropriate widget to focus when the parent window is activated
```

<a id="sym-1137324"></a>

## SDeleteAssetsDialog::CreateThumbnailWidget

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 81 · prototype

```
TSharedRef<SWidget> SDeleteAssetsDialog::CreateThumbnailWidget()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123668)

<a id="sym-1137325"></a>

## SDeleteAssetsDialog::MakeAssetViewForReferencerAssets

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 82 · prototype

```
TSharedRef<SWidget> SDeleteAssetsDialog::MakeAssetViewForReferencerAssets()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123679)

<a id="sym-1137326"></a>

## SDeleteAssetsDialog::MakeConsolidationAssetPicker

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 83 · prototype

```
TSharedRef<SWidget> SDeleteAssetsDialog::MakeConsolidationAssetPicker()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123680)

<a id="sym-1137327"></a>

## SDeleteAssetsDialog::BuildCantUseReplaceReferencesWidget

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 84 · prototype

```
TSharedRef<SWidget> SDeleteAssetsDialog::BuildCantUseReplaceReferencesWidget()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123657)

<a id="sym-1137328"></a>

## SDeleteAssetsDialog::BuildReplaceReferencesWidget

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 85 · prototype

```
TSharedRef<SWidget> SDeleteAssetsDialog::BuildReplaceReferencesWidget()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123658)

<a id="sym-1137329"></a>

## SDeleteAssetsDialog::BuildForceDeleteWidget

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 86 · prototype

```
TSharedRef<SWidget> SDeleteAssetsDialog::BuildForceDeleteWidget()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123659)

<a id="sym-1137330"></a>

## SDeleteAssetsDialog::BuildProgressDialog

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 87 · prototype

```
TSharedRef<SWidget> SDeleteAssetsDialog::BuildProgressDialog()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123652)

<a id="sym-1137331"></a>

## SDeleteAssetsDialog::BuildDeleteDialog

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 88 · prototype

```
TSharedRef<SWidget> SDeleteAssetsDialog::BuildDeleteDialog()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123653)

<a id="sym-1137332"></a>

## SDeleteAssetsDialog::TickDeleteModel

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 92 · prototype

```
EActiveTimerReturnType SDeleteAssetsDialog::TickDeleteModel(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123664)

Комментарий исходника

```
Active timer to tick the delete model until it reaches a "Finished" state
```

<a id="sym-1137333"></a>

## SDeleteAssetsDialog::HandleDeleteModelStateChanged

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 94 · prototype

```
void SDeleteAssetsDialog::HandleDeleteModelStateChanged(FAssetDeleteModel::EState NewState)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123665)

<a id="sym-1137334"></a>

## SDeleteAssetsDialog::OnGetAssetContextMenu

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 97 · prototype

```
TSharedPtr<SWidget> SDeleteAssetsDialog::OnGetAssetContextMenu(const TArray<FAssetData> & SelectedAssets)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123691)

Комментарий исходника

```
Handler for when an asset context menu has been requested.
```

<a id="sym-1137335"></a>

## SDeleteAssetsDialog::OnShouldConsolidationFilterAsset

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 99 · prototype

```
bool SDeleteAssetsDialog::OnShouldConsolidationFilterAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123690)

<a id="sym-1137336"></a>

## SDeleteAssetsDialog::OnShouldFilterAsset

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 100 · prototype

```
bool SDeleteAssetsDialog::OnShouldFilterAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123694)

<a id="sym-1137337"></a>

## SDeleteAssetsDialog::OnAssetSelectedFromConsolidationPicker

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 101 · prototype

```
void SDeleteAssetsDialog::OnAssetSelectedFromConsolidationPicker(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123695)

<a id="sym-1137338"></a>

## SDeleteAssetsDialog::CanExecuteDeleteReferencers

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 103 · prototype

```
bool SDeleteAssetsDialog::CanExecuteDeleteReferencers() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123692)

<a id="sym-1137339"></a>

## SDeleteAssetsDialog::ExecuteDeleteReferencers

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 104 · prototype

```
void SDeleteAssetsDialog::ExecuteDeleteReferencers()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123693)

<a id="sym-1137340"></a>

## SDeleteAssetsDialog::OnAssetsActivated

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 107 · prototype

```
void SDeleteAssetsDialog::OnAssetsActivated(const TArray<FAssetData> & ActivatedAssets,EAssetTypeActivationMethod::Type ActivationMethod)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123682)

Комментарий исходника

```
Handler for when the user double clicks, presses enter, or presses space on an asset
```

<a id="sym-1137341"></a>

## SDeleteAssetsDialog::Delete

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 109 · prototype

```
FReply SDeleteAssetsDialog::Delete()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123674)

<a id="sym-1137342"></a>

## SDeleteAssetsDialog::Cancel

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 110 · prototype

```
FReply SDeleteAssetsDialog::Cancel()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123675)

<a id="sym-1137343"></a>

## SDeleteAssetsDialog::ForceDelete

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 111 · prototype

```
FReply SDeleteAssetsDialog::ForceDelete()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123676)

<a id="sym-1137344"></a>

## SDeleteAssetsDialog::ReplaceReferences

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 112 · prototype

```
FReply SDeleteAssetsDialog::ReplaceReferences()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123678)

<a id="sym-1137345"></a>

## SDeleteAssetsDialog::DeleteRelevantSourceContent

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 113 · prototype

```
void SDeleteAssetsDialog::DeleteRelevantSourceContent()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123673)

<a id="sym-1137346"></a>

## SDeleteAssetsDialog::GetReferencingAssetsEmptyText

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 116 · prototype

```
FText SDeleteAssetsDialog::GetReferencingAssetsEmptyText() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123681)

Комментарий исходника

```
Gets the text to display in the on disk referencing assets section when it is empty.
```

<a id="sym-1137347"></a>

## SDeleteAssetsDialog::GetConsolidateAssetName

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 119 · prototype

```
FText SDeleteAssetsDialog::GetConsolidateAssetName() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123677)

Комментарий исходника

```
Gets the text to display for the asset being used to replace references / consolidate.
```

<a id="sym-1137348"></a>

## SDeleteAssetsDialog::GetHandleText

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 122 · prototype

```
FText SDeleteAssetsDialog::GetHandleText() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123654)

Комментарий исходника

```
Gets the text to display in the header for the 'how to proceed' section
```

<a id="sym-1137349"></a>

## SDeleteAssetsDialog::GetDeleteSourceContentTooltip

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 125 · prototype

```
FText SDeleteAssetsDialog::GetDeleteSourceContentTooltip() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123655)

Комментарий исходника

```
Get the text for the delete source content files tooltip
```

<a id="sym-1137350"></a>

## SDeleteAssetsDialog::GetAssetReferencesVisiblity

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 128 · prototype

```
EVisibility SDeleteAssetsDialog::GetAssetReferencesVisiblity() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123656)

Комментарий исходника

```
Returns the visibility of the section showing asset references on disk.
```

<a id="sym-1137351"></a>

## SDeleteAssetsDialog::GetReplaceReferencesVisibility

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 131 · prototype

```
EVisibility SDeleteAssetsDialog::GetReplaceReferencesVisibility() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123683)

Комментарий исходника

```
Returns the visibility of the 'Replace References' option
```

<a id="sym-1137352"></a>

## SDeleteAssetsDialog::GetForceDeleteVisibility

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 134 · prototype

```
EVisibility SDeleteAssetsDialog::GetForceDeleteVisibility() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123684)

Комментарий исходника

```
Returns the visibility of the 'Force Delete' option
```

<a id="sym-1137353"></a>

## SDeleteAssetsDialog::GetDeleteVisibility

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 137 · prototype

```
EVisibility SDeleteAssetsDialog::GetDeleteVisibility() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123685)

Комментарий исходника

```
Returns the visibility of the 'Delete' option
```

<a id="sym-1137354"></a>

## SDeleteAssetsDialog::GetDeleteSourceFilesVisibility

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 140 · prototype

```
EVisibility SDeleteAssetsDialog::GetDeleteSourceFilesVisibility() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123686)

Комментарий исходника

```
Returns the visibility of the 'Delete source content files' option
```

<a id="sym-1137355"></a>

## SDeleteAssetsDialog::CanReplaceReferences

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 143 · prototype

```
bool SDeleteAssetsDialog::CanReplaceReferences() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123687)

Комментарий исходника

```
Returns if the 'Replace References' option should be available.
```

<a id="sym-1137356"></a>

## SDeleteAssetsDialog::CanForceDelete

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 146 · prototype

```
bool SDeleteAssetsDialog::CanForceDelete() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123688)

Комментарий исходника

```
Returns if the 'Force Delete' option should be available.
```

<a id="sym-1137357"></a>

## SDeleteAssetsDialog::CanDelete

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 149 · prototype

```
bool SDeleteAssetsDialog::CanDelete() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123689)

Комментарий исходника

```
Returns if the 'Delete' option should be available.
```

<a id="sym-1137358"></a>

## SDeleteAssetsDialog::ScanningText

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 152 · prototype

```
FText SDeleteAssetsDialog::ScanningText() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123666)

Комментарий исходника

```
Gets the scanning text to display for the progress bar.
```

<a id="sym-1137359"></a>

## SDeleteAssetsDialog::ScanningProgressFraction

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 155 · prototype

```
TOptional<float> SDeleteAssetsDialog::ScanningProgressFraction() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123667)

Комментарий исходника

```
Gets the scanning progress for the progress bar
```

<a id="sym-1137360"></a>

## SDeleteAssetsDialog::GetReferencesVisiblity

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 158 · prototype

```
EVisibility SDeleteAssetsDialog::GetReferencesVisiblity() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123669)

Комментарий исходника

```
Gets the visibility of the memory references warning message
```

<a id="sym-1137361"></a>

## SDeleteAssetsDialog::GetUndoVisiblity

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 161 · prototype

```
EVisibility SDeleteAssetsDialog::GetUndoVisiblity() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123670)

Комментарий исходника

```
Gets the visibility of the undo warning message
```

<a id="sym-1137362"></a>

## SDeleteAssetsDialog::HandleGenerateAssetRow

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 163 · prototype

```
TSharedRef<ITableRow> SDeleteAssetsDialog::HandleGenerateAssetRow(TSharedPtr<FPendingDelete> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123671)

<a id="sym-1137363"></a>

## SDeleteAssetsDialog::HandleGenerateFolderRow

Source/Editor/UnrealEd/Public/Dialogs/SDeleteAssetsDialog.h, строка 165 · prototype

```
TSharedRef<ITableRow> SDeleteAssetsDialog::HandleGenerateFolderRow(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123672)

<a id="sym-1137364"></a>

## SOutputLogDialog::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/Dialogs/SOutputLogDialog.h, строка 15 · function

```
SOutputLogDialog::SLATE_BEGIN_ARGS(SOutputLogDialog)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1137365"></a>

## SOutputLogDialog::SLATE_ATTRIBUTE

Source/Editor/UnrealEd/Public/Dialogs/SOutputLogDialog.h, строка 16 · prototype

```
SOutputLogDialog::SLATE_ATTRIBUTE(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1137366"></a>

## SOutputLogDialog::Open

Source/Editor/UnrealEd/Public/Dialogs/SOutputLogDialog.h, строка 27 · prototype

```
int32 SOutputLogDialog::Open(const FText & InTitle,const FText & InHeader,const FText & InLog,const FText & InFooter,const TArray<FText> & InButtons)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123697)

Комментарий исходника

```
Displays the modal dialog box with a custom set of buttons
```

<a id="sym-1137367"></a>

## SOutputLogDialog::Construct

Source/Editor/UnrealEd/Public/Dialogs/SOutputLogDialog.h, строка 30 · prototype

```
void SOutputLogDialog::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
Constructs the dialog
```

<a id="sym-1137368"></a>

## SOutputLogDialog::OnKeyDown

Source/Editor/UnrealEd/Public/Dialogs/SOutputLogDialog.h, строка 33 · prototype

```
FReply SOutputLogDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Комментарий исходника

```
Override behavior when a key is pressed
```

<a id="sym-1137369"></a>

## SOutputLogDialog::SupportsKeyboardFocus

Source/Editor/UnrealEd/Public/Dialogs/SOutputLogDialog.h, строка 36 · prototype

```
bool SOutputLogDialog::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123700)

Комментарий исходника

```
Override the base method to allow for keyboard focus
```

<a id="sym-1137370"></a>

## SOutputLogDialog::ComputeDesiredSize

Source/Editor/UnrealEd/Public/Dialogs/SOutputLogDialog.h, строка 39 · prototype

```
FVector2D SOutputLogDialog::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123701)

Комментарий исходника

```
Compute the desired size for this dialog
```

<a id="sym-1137371"></a>

## SOutputLogDialog::CopyMessageToClipboard

Source/Editor/UnrealEd/Public/Dialogs/SOutputLogDialog.h, строка 43 · prototype

```
void SOutputLogDialog::CopyMessageToClipboard()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123702)

Комментарий исходника

```
Copies the message text to the clipboard.
```

<a id="sym-1137372"></a>

## SOutputLogDialog::HandleButtonClicked

Source/Editor/UnrealEd/Public/Dialogs/SOutputLogDialog.h, строка 47 · prototype

```
FReply SOutputLogDialog::HandleButtonClicked(int32)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123703)

Комментарий исходника

```
Handles clicking a message box button.
```

<a id="sym-1137373"></a>

## SOutputLogDialog::HandleCopyMessageButtonClicked

Source/Editor/UnrealEd/Public/Dialogs/SOutputLogDialog.h, строка 50 · prototype

```
FReply SOutputLogDialog::HandleCopyMessageButtonClicked()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123704)

Комментарий исходника

```
Handles clicking the 'Copy Message' button.
```

<a id="sym-1137374"></a>

## SPrivateAssetsDialog::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/Dialogs/SPrivateAssetsDialog.h, строка 22 · function

```
SPrivateAssetsDialog::SLATE_BEGIN_ARGS(SPrivateAssetsDialog)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-1137375"></a>

## SPrivateAssetsDialog::~SPrivateAssetsDialog

Source/Editor/UnrealEd/Public/Dialogs/SPrivateAssetsDialog.h, строка 30 · prototype

```
SPrivateAssetsDialog::~SPrivateAssetsDialog()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123708)

<a id="sym-1137376"></a>

## SPrivateAssetsDialog::Construct

Source/Editor/UnrealEd/Public/Dialogs/SPrivateAssetsDialog.h, строка 32 · prototype

```
void SPrivateAssetsDialog::Construct(const FArguments & InArgs,const TSharedRef<FAssetPrivatizeModel> InPrivatizeModel)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123709)

<a id="sym-1137377"></a>

## SPrivateAssetsDialog::OnKeyDown

Source/Editor/UnrealEd/Public/Dialogs/SPrivateAssetsDialog.h, строка 34 · prototype

```
FReply SPrivateAssetsDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123710)

<a id="sym-1137378"></a>

## SPrivateAssetsDialog::BuildProgressDialog

Source/Editor/UnrealEd/Public/Dialogs/SPrivateAssetsDialog.h, строка 38 · prototype

```
TSharedRef<SWidget> SPrivateAssetsDialog::BuildProgressDialog()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123711)

<a id="sym-1137379"></a>

## SPrivateAssetsDialog::BuildPrivatizeDialog

Source/Editor/UnrealEd/Public/Dialogs/SPrivateAssetsDialog.h, строка 39 · prototype

```
TSharedRef<SWidget> SPrivateAssetsDialog::BuildPrivatizeDialog()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123712)

<a id="sym-1137380"></a>

## SPrivateAssetsDialog::BuildAssetViewForReferencerAssets

Source/Editor/UnrealEd/Public/Dialogs/SPrivateAssetsDialog.h, строка 40 · prototype

```
TSharedRef<SWidget> SPrivateAssetsDialog::BuildAssetViewForReferencerAssets()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123713)

<a id="sym-1137381"></a>

## SPrivateAssetsDialog::TickPrivatizeModel

Source/Editor/UnrealEd/Public/Dialogs/SPrivateAssetsDialog.h, строка 44 · prototype

```
EActiveTimerReturnType SPrivateAssetsDialog::TickPrivatizeModel(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123714)

Комментарий исходника

```
Active timer to tick the privatize model until it reaches a "Finished" state
```

<a id="sym-1137382"></a>

## SPrivateAssetsDialog::HandlePrivatizeModelStateChanged

Source/Editor/UnrealEd/Public/Dialogs/SPrivateAssetsDialog.h, строка 47 · prototype

```
void SPrivateAssetsDialog::HandlePrivatizeModelStateChanged(FAssetPrivatizeModel::EState NewState)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123715)

Комментарий исходника

```
Bound to the privatize model state change event
```

<a id="sym-1137383"></a>

## SPrivateAssetsDialog::OnShouldFilterAsset

Source/Editor/UnrealEd/Public/Dialogs/SPrivateAssetsDialog.h, строка 50 · prototype

```
bool SPrivateAssetsDialog::OnShouldFilterAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123716)

Комментарий исходника

```
Handles filtering the asset picker to only show the references affected by the operation
```

<a id="sym-1137384"></a>

## SPrivateAssetsDialog::Privatize

Source/Editor/UnrealEd/Public/Dialogs/SPrivateAssetsDialog.h, строка 52 · prototype

```
FReply SPrivateAssetsDialog::Privatize()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123717)

<a id="sym-1137385"></a>

## SPrivateAssetsDialog::ForcePrivatize

Source/Editor/UnrealEd/Public/Dialogs/SPrivateAssetsDialog.h, строка 53 · prototype

```
FReply SPrivateAssetsDialog::ForcePrivatize()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123718)

<a id="sym-1137386"></a>

## SPrivateAssetsDialog::Cancel

Source/Editor/UnrealEd/Public/Dialogs/SPrivateAssetsDialog.h, строка 54 · prototype

```
FReply SPrivateAssetsDialog::Cancel()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123719)

<a id="sym-1137387"></a>

## SPrivateAssetsDialog::GetWarningText

Source/Editor/UnrealEd/Public/Dialogs/SPrivateAssetsDialog.h, строка 56 · prototype

```
FText SPrivateAssetsDialog::GetWarningText() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123720)

<a id="sym-1137388"></a>

## SPrivateAssetsDialog::GetWarningTextVisibility

Source/Editor/UnrealEd/Public/Dialogs/SPrivateAssetsDialog.h, строка 59 · prototype

```
EVisibility SPrivateAssetsDialog::GetWarningTextVisibility() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123721)

Комментарий исходника

```
Gets the visibility of any warning text to show at the bottom of the dialog
```

<a id="sym-1137389"></a>

## SPrivateAssetsDialog::GetAssetReferencesVisibility

Source/Editor/UnrealEd/Public/Dialogs/SPrivateAssetsDialog.h, строка 62 · prototype

```
EVisibility SPrivateAssetsDialog::GetAssetReferencesVisibility() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123722)

Комментарий исходника

```
Gets the visibility of if there are any on disk assets to show
```

<a id="sym-1137390"></a>

## SPrivateAssetsDialog::ScanningText

Source/Editor/UnrealEd/Public/Dialogs/SPrivateAssetsDialog.h, строка 65 · prototype

```
FText SPrivateAssetsDialog::ScanningText() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123723)

Комментарий исходника

```
Gets the scanning text to display for the progress bar
```

<a id="sym-1137391"></a>

## SPrivateAssetsDialog::ScanningProgressFraction

Source/Editor/UnrealEd/Public/Dialogs/SPrivateAssetsDialog.h, строка 68 · prototype

```
TOptional<float> SPrivateAssetsDialog::ScanningProgressFraction() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123724)

Комментарий исходника

```
Gets the scanning progress for the progress bar
```

<a id="sym-1137392"></a>

## SPrivateAssetsDialog::HandleGenerateAssetRow

Source/Editor/UnrealEd/Public/Dialogs/SPrivateAssetsDialog.h, строка 71 · prototype

```
TSharedRef<ITableRow> SPrivateAssetsDialog::HandleGenerateAssetRow(TSharedPtr<FPendingPrivateAsset> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123725)

Комментарий исходника

```
Handles generating the columns per pending private asset
```

<a id="sym-1137393"></a>

## FResolvedProperty::FResolvedProperty

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 35 · function

```
FResolvedProperty::FResolvedProperty()
```

AST · строки 35–39

```
36 Инициализирует — : Object(nullptr) , Property(nullptr)
38 Пустое тело функции.
```

<a id="sym-1137394"></a>

## FResolvedProperty::FResolvedProperty

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 41 · function

```
FResolvedProperty::FResolvedProperty(const void * InObject,const FProperty * InProperty)
```

AST · строки 41–45

```
42 Инициализирует — : Object(InObject) , Property(InProperty)
44 Пустое тело функции.
```

<a id="sym-1137395"></a>

## FResolvedProperty::operator ==

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 47 · function

```
bool FResolvedProperty::operator ==(const FResolvedProperty & RHS) const
```

AST · строки 47–50

```
49 Возвращает Object == RHS.Object && Property == RHS.Property
```

<a id="sym-1137396"></a>

## FResolvedProperty::operator !=

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 52 · function

```
bool FResolvedProperty::operator !=(const FResolvedProperty & RHS) const
```

AST · строки 52–52

```
52 Возвращает !(*this == RHS)
```

<a id="sym-1137397"></a>

## FPropertySoftPath::FPropertySoftPath

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 65 · prototype

```
FPropertySoftPath::FPropertySoftPath()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123736)

<a id="sym-1137398"></a>

## FPropertySoftPath::FPropertySoftPath

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 66 · prototype

```
FPropertySoftPath::FPropertySoftPath(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123737)

<a id="sym-1137399"></a>

## FPropertySoftPath::FPropertySoftPath

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 67 · prototype

```
FPropertySoftPath::FPropertySoftPath(TArray<FName> InPropertyChain)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123738)

<a id="sym-1137400"></a>

## FPropertySoftPath::FPropertySoftPath

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 68 · prototype

```
FPropertySoftPath::FPropertySoftPath(FPropertyPath InPropertyPath)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123739)

<a id="sym-1137401"></a>

## FPropertySoftPath::FPropertySoftPath

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 69 · prototype

```
FPropertySoftPath::FPropertySoftPath(const FPropertySoftPath & MainPropertyPath,const FPropertySoftPath & SubPropertyPath)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123740)

<a id="sym-1137402"></a>

## FPropertySoftPath::FPropertySoftPath

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 70 · prototype

```
FPropertySoftPath::FPropertySoftPath(const FPropertySoftPath & SubPropertyPath,const FProperty * LeafProperty)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123741)

<a id="sym-1137403"></a>

## FPropertySoftPath::FPropertySoftPath

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 71 · prototype

```
FPropertySoftPath::FPropertySoftPath(const FPropertySoftPath & SubPropertyPath,int32 ContainerIndex)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123742)

<a id="sym-1137404"></a>

## FPropertySoftPath::Resolve

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 73 · prototype

```
FResolvedProperty FPropertySoftPath::Resolve(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123743)

<a id="sym-1137405"></a>

## FPropertySoftPath::Resolve

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 74 · prototype

```
FResolvedProperty FPropertySoftPath::Resolve(const UStruct * Struct,const void * StructData) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123745)

<a id="sym-1137406"></a>

## FPropertySoftPath::ResolvePath

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 75 · prototype

```
FPropertyPath FPropertySoftPath::ResolvePath(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123746)

<a id="sym-1137407"></a>

## FPropertySoftPath::GetRootProperty

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 77 · prototype

```
FPropertySoftPath FPropertySoftPath::GetRootProperty(int32 Depth) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123749)

<a id="sym-1137408"></a>

## FPropertySoftPath::TryReadIndex

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 78 · prototype

```
int32 FPropertySoftPath::TryReadIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123750)

<a id="sym-1137409"></a>

## FPropertySoftPath::ToDisplayName

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 86 · prototype

```
FString FPropertySoftPath::ToDisplayName(const int32 NumberOfElements=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123748)

Комментарий исходника

```
Provides a string of all elements in the property chain using the following format
e.g., "X[3] Y Z"
@param NumberOfElements Optional argument to return a string containing only the last 'NumberOfElements' elements of the path
@return String of all elements in the property chain
```

<a id="sym-1137410"></a>

## FPropertySoftPath::IsSubPropertyMatch

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 93 · function

```
bool FPropertySoftPath::IsSubPropertyMatch(const FPropertySoftPath & PotentialBasePropertyPath) const
```

AST · строки 93–109

```
95 Если (PropertyChain.Num() <= PotentialBasePropertyPath.PropertyChain.Num())
97   Возвращает false
100 Цикл — for (int32 CurChainElement = 0; CurChainElement < PotentialBasePropertyPath.PropertyChain.Num(); CurChainElement++)
102   Если (PotentialBasePropertyPath.PropertyChain[CurChainElement] != PropertyChain[CurChainElement])
104     Возвращает false
108 Возвращает true
```

<a id="sym-1137411"></a>

## FPropertySoftPath::IsSubPropertyMatch

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 116 · function

```
bool FPropertySoftPath::IsSubPropertyMatch(TConstArrayView<FName> PotentialBasePropertyNameArray) const
```

AST · строки 116–132

```
118 Если (PropertyChain.Num() <= PotentialBasePropertyNameArray.Num())
120   Возвращает false
123 Цикл — for (int32 CurChainElement = 0; CurChainElement < PotentialBasePropertyNameArray.Num(); CurChainElement++)
125   Если (PotentialBasePropertyNameArray[CurChainElement] != PropertyChain[CurChainElement].PropertyName)
127     Возвращает false
131 Возвращает true
```

<a id="sym-1137412"></a>

## FPropertySoftPath::IsSubPropertyMatch

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 139 · function

```
bool FPropertySoftPath::IsSubPropertyMatch(const FName PotentialBasePropertyName) const
```

AST · строки 139–142

```
141 Возвращает IsSubPropertyMatch(MakeArrayView({PotentialBasePropertyName}))
```

<a id="sym-1137413"></a>

## FPropertySoftPath::operator ==

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 144 · function

```
bool FPropertySoftPath::operator ==(FPropertySoftPath const & RHS) const
```

Результат определяет оператор == для левого операнда PropertyChain и правого операнда RHS.PropertyChain.

AST · строки 144–147

```
146 Возвращает PropertyChain == RHS.PropertyChain
```

<a id="sym-1137414"></a>

## FPropertySoftPath::operator !=

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 149 · function

```
bool FPropertySoftPath::operator !=(FPropertySoftPath const & RHS) const
```

AST · строки 149–152

```
151 Возвращает !(*this == RHS)
```

<a id="sym-1137415"></a>

## FPropertySoftPath::operator +=

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 154 · function

```
FPropertySoftPath & FPropertySoftPath::operator +=(FPropertySoftPath const & RHS)
```

Границы Ctags · строки 154–158

```
156 Вызывает PropertyChain.Append(RHS.PropertyChain)
157 Возвращает *this
```

<a id="sym-1137416"></a>

## FPropertySoftPath::FChainElement::FChainElement

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 169 · function

```
FPropertySoftPath::FChainElement::FChainElement(FName InPropertyName,const FString & InDisplayString=FString ())
```

AST · строки 169–177

```
170 Инициализирует — : PropertyName(InPropertyName) , DisplayString(InDisplayString)
173 Если (DisplayString.IsEmpty())
175   Записывает в DisplayString значение PropertyName.ToString()
```

<a id="sym-1137417"></a>

## FPropertySoftPath::FChainElement::FChainElement

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 179 · function

```
FPropertySoftPath::FChainElement::FChainElement(const FProperty * Property)
```

AST · строки 179–186

```
181 Если (Property)
183   Записывает в PropertyName значение Property->GetFName()
184   Записывает в DisplayString значение Property->GetAuthoredName()
```

<a id="sym-1137418"></a>

## FPropertySoftPath::FChainElement::operator ==

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 188 · function

```
bool FPropertySoftPath::FChainElement::operator ==(FChainElement const & RHS) const
```

Результат определяет оператор == для левого операнда PropertyName и правого операнда RHS.PropertyName.

AST · строки 188–191

```
190 Возвращает PropertyName == RHS.PropertyName
```

<a id="sym-1137419"></a>

## FPropertySoftPath::FChainElement::operator !=

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 193 · function

```
bool FPropertySoftPath::FChainElement::operator !=(FChainElement const & RHS) const
```

AST · строки 193–196

```
195 Возвращает !(*this == RHS)
```

<a id="sym-1137420"></a>

## FPropertySoftPath::TryReadIndex

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 198 · prototype

```
int32 FPropertySoftPath::TryReadIndex(const TArray<FChainElement> & LocalPropertyChain,int32 & OutIndex)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123744)

<a id="sym-1137421"></a>

## operator ==

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 217 · function

```
bool operator ==(const FSCSIdentifier & A,const FSCSIdentifier & B)
```

AST · строки 217–220

```
219 Возвращает A.Name == B.Name && A.TreeLocation == B.TreeLocation
```

<a id="sym-1137422"></a>

## operator !=

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 222 · function

```
bool operator !=(const FSCSIdentifier & A,const FSCSIdentifier & B)
```

AST · строки 222–225

```
224 Возвращает !(A == B)
```

<a id="sym-1137423"></a>

## GetTypeHash

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 227 · function

```
uint32 GetTypeHash(FPropertySoftPath const & Path)
```

AST · строки 227–235

```
229 Объявляет — uint32 Ret = 0;
230 Перебор — for (const FPropertySoftPath::FChainElement& PropertyElement : Path.PropertyChain)
232   Записывает в Ret значение Ret ^ GetTypeHash(PropertyElement.PropertyName)
234 Возвращает Ret
```

<a id="sym-1137424"></a>

## FSingleObjectDiffEntry::FSingleObjectDiffEntry

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 254 · function

```
FSingleObjectDiffEntry::FSingleObjectDiffEntry()
```

AST · строки 254–258

```
255 Инициализирует — : Identifier() , DiffType(EPropertyDiffType::Invalid)
257 Пустое тело функции.
```

<a id="sym-1137425"></a>

## FSingleObjectDiffEntry::FSingleObjectDiffEntry

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 260 · function

```
FSingleObjectDiffEntry::FSingleObjectDiffEntry(const FPropertySoftPath & InIdentifier,EPropertyDiffType::Type InDiffType)
```

AST · строки 260–264

```
261 Инициализирует — : Identifier(InIdentifier) , DiffType(InDiffType)
263 Пустое тело функции.
```

<a id="sym-1137426"></a>

## FSCSDiffEntry::FSCSDiffEntry

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 287 · function

```
FSCSDiffEntry::FSCSDiffEntry(const FSCSIdentifier & InIdentifier,ETreeDiffType::Type InDiffType,const FSingleObjectDiffEntry & InPropertyDiff)
```

AST · строки 287–292

```
288 Инициализирует — : TreeIdentifier(InIdentifier) , DiffType(InDiffType) , PropertyDiff(InPropertyDiff)
291 Пустое тело функции.
```

<a id="sym-1137427"></a>

## DiffUtils::FDiffParameters::FDiffParameters

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 317 · prototype

```
DiffUtils::FDiffParameters::FDiffParameters()
```

Явное объявление · строки 317–317

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1137428"></a>

## DiffUtils::FDiffParameters::FDiffParameters

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 318 · function

```
DiffUtils::FDiffParameters::FDiffParameters(const FPropertySoftPath & RootPath)
```

AST · строки 318–321

```
319 Инициализирует — : RootPath(RootPath)
320 Пустое тело функции.
```

<a id="sym-1137429"></a>

## DiffUtils::GetCDO

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 332 · prototype

```
const UObject * DiffUtils::GetCDO(const UBlueprint * ForBlueprint)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123751)

<a id="sym-1137430"></a>

## DiffUtils::CompareUnrelatedStructs

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 334 · prototype

```
void DiffUtils::CompareUnrelatedStructs(const UStruct * StructA,const void * A,const UStruct * StructB,const void * B,TArray<FSingleObjectDiffEntry> & OutDifferingProperties)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123752)

<a id="sym-1137431"></a>

## DiffUtils::CompareUnrelatedStructs

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 335 · prototype

```
void DiffUtils::CompareUnrelatedStructs(const UStruct * StructA,const void * A,const UObject * OwningOuterA,const UStruct * StructB,const void * B,const UObject * OwningOuterB,TArray<FSingleObjectDiffEntry> & OutDifferingProperties)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123753)

<a id="sym-1137432"></a>

## DiffUtils::CompareUnrelatedObjects

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 337 · prototype

```
void DiffUtils::CompareUnrelatedObjects(const UObject * A,const UObject * B,TArray<FSingleObjectDiffEntry> & OutDifferingProperties)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123754)

<a id="sym-1137433"></a>

## DiffUtils::CompareUnrelatedSCS

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 338 · prototype

```
void DiffUtils::CompareUnrelatedSCS(const UBlueprint * Old,const TArray<FSCSResolvedIdentifier> & OldHierarchy,const UBlueprint * New,const TArray<FSCSResolvedIdentifier> & NewHierarchy,FSCSDiffRoot & OutDifferingEntries)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123755)

<a id="sym-1137434"></a>

## DiffUtils::Identical

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 341 · prototype

```
bool DiffUtils::Identical(const FResolvedProperty & AProp,const FResolvedProperty & BProp,const FPropertySoftPath & RootPath,TArray<FPropertySoftPath> & DifferingProperties)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123758)

<a id="sym-1137435"></a>

## DiffUtils::Identical

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 344 · prototype

```
bool DiffUtils::Identical(const FResolvedProperty & AProp,const FResolvedProperty & BProp,const UObject * OwningOuterA,const UObject * OwningOuterB,const FPropertySoftPath & RootPath,TArray<FPropertySoftPath> & DifferingProperties)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123760)

<a id="sym-1137436"></a>

## DiffUtils::Identical

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 351 · prototype

```
bool DiffUtils::Identical(const FResolvedProperty & AProp,const FResolvedProperty & BProp,const UObject * OwningOuterA,const UObject * OwningOuterB)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123759)

Комментарий исходника

```
DiffUtils now requires root objects so that object topology can be meaningfully compared.
DiffUtils::Identical works similar to FProperty::Identical except when a UObject is found, that is in OwningOuter*,
it's compared by topology instead. This allows sub-objects to diff correctly.
```

<a id="sym-1137437"></a>

## DiffUtils::Identical

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 352 · prototype

```
bool DiffUtils::Identical(const FResolvedProperty & AProp,const FResolvedProperty & BProp,const UObject * OwningOuterA,const UObject * OwningOuterB,FDiffParameters DiffParameters,TArray<FPropertySoftPath> & DifferingProperties)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123761)

<a id="sym-1137438"></a>

## DiffUtils::Identical

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 353 · prototype

```
bool DiffUtils::Identical(const TSharedPtr<IPropertyHandle> & PropertyHandleA,const TSharedPtr<IPropertyHandle> & PropertyHandleB,const TArray<TWeakObjectPtr<UObject>> & OwningOutersA={},const TArray<TWeakObjectPtr<UObject>> & OwningOutersB={})
```

[Разбор связанной реализации](symbols-1124.md#sym-1123762)

<a id="sym-1137439"></a>

## DiffUtils::Identical

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 354 · prototype

```
bool DiffUtils::Identical(TArray<FPropertySoftPath> & OutDifferingProperties,const TSharedPtr<IPropertyHandle> & PropertyHandleA,const TSharedPtr<IPropertyHandle> & PropertyHandleB,const TArray<TWeakObjectPtr<UObject>> & OwningOutersA={},const TArray<TWeakObjectPtr<UObject>> & OwningOutersB={})
```

[Разбор связанной реализации](symbols-1124.md#sym-1123763)

<a id="sym-1137440"></a>

## DiffUtils::GetVisiblePropertiesInOrderDeclared

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 355 · prototype

```
TArray<FPropertySoftPath> DiffUtils::GetVisiblePropertiesInOrderDeclared(const UStruct * ForStruct,const FPropertySoftPath & Scope=FPropertySoftPath ())
```

[Разбор связанной реализации](symbols-1124.md#sym-1123765)

<a id="sym-1137441"></a>

## DiffUtils::ResolveAll

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 357 · prototype

```
TArray<FPropertyPath> DiffUtils::ResolveAll(const UObject * Object,const TArray<FPropertySoftPath> & InSoftProperties)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123766)

<a id="sym-1137442"></a>

## DiffUtils::ResolveAll

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 358 · prototype

```
TArray<FPropertyPath> DiffUtils::ResolveAll(const UObject * Object,const TArray<FSingleObjectDiffEntry> & InDifferences)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123767)

<a id="sym-1137443"></a>

## DiffUtils::LoadPackageForDiff

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 365 · prototype

```
UPackage * DiffUtils::LoadPackageForDiff(const FPackagePath & InTempPackagePath,const FPackagePath & InOriginalPackagePath)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123768)

Комментарий исходника

```
@param InTempPackagePath		- filepath of the temporary uasset version (likely in /Saved/Temp/SourceControl)
@param InOriginalPackagePath	- filepath of the original uasset in the content directory. Strictly speaking most assets don't need this parameter set
							  but it's needed to instantiate OFPA Actors properly.
```

<a id="sym-1137444"></a>

## DiffUtils::LoadPackageForDiff

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 366 · prototype

```
UPackage * DiffUtils::LoadPackageForDiff(TSharedPtr<ISourceControlRevision> Revision)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123769)

<a id="sym-1137445"></a>

## DECLARE_DELEGATE

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 369 · prototype

```
DECLARE_DELEGATE(FOnDiffEntryFocused)
```

Явное объявление · строки 369–369

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDiffEntryFocused). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1137446"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 370 · prototype

```
DECLARE_DELEGATE_RetVal(TSharedRef<SWidget>,FGenerateDiffEntryWidget)
```

Явное объявление · строки 370–370

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FGenerateDiffEntryWidget). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1137447"></a>

## FBlueprintDifferenceTreeEntry::FBlueprintDifferenceTreeEntry

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 375 · function

```
FBlueprintDifferenceTreeEntry::FBlueprintDifferenceTreeEntry(FOnDiffEntryFocused InOnFocus,FGenerateDiffEntryWidget InGenerateWidget,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> InChildren=TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> ())
```

AST · строки 375–381

```
376 Инициализирует — : OnFocus(InOnFocus) , GenerateWidget(InGenerateWidget) , Children(InChildren)
380 Вызывает check( InGenerateWidget.IsBound() )
```

<a id="sym-1137448"></a>

## FBlueprintDifferenceTreeEntry::~FBlueprintDifferenceTreeEntry

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 383 · prototype

```
FBlueprintDifferenceTreeEntry::~FBlueprintDifferenceTreeEntry()
```

Явное объявление · строки 383–383

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1137449"></a>

## FBlueprintDifferenceTreeEntry::NoDifferencesEntry

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 386 · prototype

```
TSharedPtr<FBlueprintDifferenceTreeEntry> FBlueprintDifferenceTreeEntry::NoDifferencesEntry()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123770)

Комментарий исходника

```
Displays message to user saying there are no differences
```

<a id="sym-1137450"></a>

## FBlueprintDifferenceTreeEntry::UnknownDifferencesEntry

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 389 · prototype

```
TSharedPtr<FBlueprintDifferenceTreeEntry> FBlueprintDifferenceTreeEntry::UnknownDifferencesEntry()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123772)

Комментарий исходника

```
Displays message to user warning that there may be undetected differences
```

<a id="sym-1137451"></a>

## FBlueprintDifferenceTreeEntry::CreateCategoryEntry

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 392 · prototype

```
TSharedPtr<FBlueprintDifferenceTreeEntry> FBlueprintDifferenceTreeEntry::CreateCategoryEntry(const FText & LabelText,const FText & ToolTipText,FOnDiffEntryFocused FocusCallback,const TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & Children,bool bHasDifferences)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123774)

Комментарий исходника

```
Create category message for the diff UI
```

<a id="sym-1137452"></a>

## FBlueprintDifferenceTreeEntry::CreateCategoryEntryForMerge

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 395 · prototype

```
TSharedPtr<FBlueprintDifferenceTreeEntry> FBlueprintDifferenceTreeEntry::CreateCategoryEntryForMerge(const FText & LabelText,const FText & ToolTipText,FOnDiffEntryFocused FocusCallback,const TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & Children,bool bHasRemoteDifferences,bool bHasLocalDifferences,bool bHasConflicts)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123776)

Комментарий исходника

```
Create category message for the merge UI
```

<a id="sym-1137453"></a>

## DiffTreeView::CreateTreeView

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 404 · prototype

```
TSharedRef<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> DiffTreeView::CreateTreeView(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> * DifferencesList)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123778)

<a id="sym-1137454"></a>

## DiffTreeView::CurrentDifference

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 405 · prototype

```
int32 DiffTreeView::CurrentDifference(TSharedRef<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView,const TArray<TSharedPtr<class FBlueprintDifferenceTreeEntry>> & Differences)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123782)

<a id="sym-1137455"></a>

## DiffTreeView::HighlightNextDifference

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 406 · prototype

```
void DiffTreeView::HighlightNextDifference(TSharedRef<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView,const TArray<TSharedPtr<class FBlueprintDifferenceTreeEntry>> & Differences,const TArray<TSharedPtr<class FBlueprintDifferenceTreeEntry>> & RootDifferences)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123783)

<a id="sym-1137456"></a>

## DiffTreeView::HighlightPrevDifference

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 407 · prototype

```
void DiffTreeView::HighlightPrevDifference(TSharedRef<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView,const TArray<TSharedPtr<class FBlueprintDifferenceTreeEntry>> & Differences,const TArray<TSharedPtr<class FBlueprintDifferenceTreeEntry>> & RootDifferences)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123784)

<a id="sym-1137457"></a>

## DiffTreeView::HasNextDifference

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 408 · prototype

```
bool DiffTreeView::HasNextDifference(TSharedRef<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView,const TArray<TSharedPtr<class FBlueprintDifferenceTreeEntry>> & Differences)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123785)

<a id="sym-1137458"></a>

## DiffTreeView::HasPrevDifference

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 409 · prototype

```
bool DiffTreeView::HasPrevDifference(TSharedRef<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView,const TArray<TSharedPtr<class FBlueprintDifferenceTreeEntry>> & Differences)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123786)

<a id="sym-1137459"></a>

## DiffViewUtils::LookupColor

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 416 · prototype

```
FLinearColor DiffViewUtils::LookupColor(bool bDiffers,bool bConflicts=false)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123787)

<a id="sym-1137460"></a>

## DiffViewUtils::Differs

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 417 · prototype

```
FLinearColor DiffViewUtils::Differs()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123788)

<a id="sym-1137461"></a>

## DiffViewUtils::Identical

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 418 · prototype

```
FLinearColor DiffViewUtils::Identical()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123789)

<a id="sym-1137462"></a>

## DiffViewUtils::Missing

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 419 · prototype

```
FLinearColor DiffViewUtils::Missing()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123790)

<a id="sym-1137463"></a>

## DiffViewUtils::Conflicting

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 420 · prototype

```
FLinearColor DiffViewUtils::Conflicting()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123791)

<a id="sym-1137464"></a>

## DiffViewUtils::PropertyDiffMessage

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 422 · prototype

```
FText DiffViewUtils::PropertyDiffMessage(FSingleObjectDiffEntry Difference,FText ObjectName)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123792)

<a id="sym-1137465"></a>

## DiffViewUtils::SCSDiffMessage

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 423 · prototype

```
FText DiffViewUtils::SCSDiffMessage(const FSCSDiffEntry & Difference,FText ObjectName)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123793)

<a id="sym-1137466"></a>

## DiffViewUtils::GetPanelLabel

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 424 · prototype

```
FText DiffViewUtils::GetPanelLabel(const UObject * Asset,const FRevisionInfo & Revision,FText Label)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123794)

<a id="sym-1137467"></a>

## DiffViewUtils::Box

Source/Editor/UnrealEd/Public/DiffUtils.h, строка 426 · prototype

```
SHorizontalBox::FSlot::FSlotArguments DiffViewUtils::Box(bool bIsPresent,FLinearColor Color)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123795)

<a id="sym-1137468"></a>

## FActorDragDropGraphEdOp::SetToolTip

Source/Editor/UnrealEd/Public/DragAndDrop/ActorDragDropGraphEdOp.h, строка 32 · function

```
void FActorDragDropGraphEdOp::SetToolTip(ToolTipTextType TextType,FText ParamText=FText::GetEmpty ())
```

AST · строки 32–97

```
34 Выбор ветви — switch( TextType )
36   Ветка ToolTip_Compatible
38     Записывает в CurrentHoverText значение FText::Format( LOCTEXT("ToolTipCompatible", "'{0}' is compatible to replace object reference"), FText::FromString(Actors[0].Get()->GetActorLabel()) )
39     Записывает в CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"))
40     Выходит из ближайшего цикла или switch — break;
42   Ветка ToolTip_Incompatible
44     Записывает в CurrentHoverText значение FText::Format( LOCTEXT("ToolTipIncompatible", "'{0}' is not compatible to replace object reference"), FText::FromString(Actors[0].Get()->GetActorLabel()) )
45     Записывает в CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
46     Выходит из ближайшего цикла или switch — break;
48   Ветка ToolTip_MultipleSelection_Incompatible
50     Записывает в CurrentHoverText значение LOCTEXT("ToolTipMultipleSelectionIncompatible", "Cannot replace object reference when multiple objects are selected")
51     Записывает в CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
52     Выходит из ближайшего цикла или switch — break;
54   Ветка ToolTip_CompatibleAttach
56     Записывает в CurrentHoverText значение FText::Format( LOCTEXT("ToolTipCompatibleAttach", "Attach {0} to {1}"), FText::FromString(Actors[0].Get()->GetActorLabel()), ParamText)
57     Записывает в CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"))
58     Выходит из ближайшего цикла или switch — break;
60   Ветка ToolTip_IncompatibleGeneric
62     Записывает в CurrentHoverText значение ParamText
63     Записывает в CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
64     Выходит из ближайшего цикла или switch — break;
66   Ветка ToolTip_CompatibleGeneric
68     Записывает в CurrentHoverText значение ParamText
69     Записывает в CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"))
70     Выходит из ближайшего цикла или switch — break;
72   Ветка ToolTip_CompatibleMultipleAttach
74     Записывает в CurrentHoverText значение FText::Format( LOCTEXT("ToolTipCompatibleMultipleAttach", "Attach multiple objects to {0}"), ParamText)
75     Записывает в CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"))
76     Выходит из ближайшего цикла или switch — break;
78   Ветка ToolTip_IncompatibleMultipleAttach
80     Записывает в CurrentHoverText значение FText::Format( LOCTEXT("ToolTipIncompatibleMultipleAttach", "Cannot attach multiple objects to {0}"), ParamText)
81     Записывает в CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
82     Выходит из ближайшего цикла или switch — break;
84   Ветка ToolTip_CompatibleDetach
86     Записывает в CurrentHoverText значение FText::Format( LOCTEXT("ToolTipCompatibleDetach", "Detach {0} from {1}"), FText::FromString(Actors[0].Get()->GetActorLabel()), ParamText)
87     Записывает в CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"))
88     Выходит из ближайшего цикла или switch — break;
90   Ветка ToolTip_CompatibleMultipleDetach
92     Записывает в CurrentHoverText значение FText::Format( LOCTEXT("ToolTipCompatibleDetachMultiple", "Detach multiple objects from {0}"), ParamText)
93     Записывает в CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"))
94     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1137469"></a>

## FActorDragDropGraphEdOp::New

Source/Editor/UnrealEd/Public/DragAndDrop/ActorDragDropGraphEdOp.h, строка 99 · function

```
TSharedRef<FActorDragDropGraphEdOp> FActorDragDropGraphEdOp::New(const TArray<TWeakObjectPtr<AActor>> & InActors)
```

AST · строки 99–108

```
101 Объявляет — TSharedRef<FActorDragDropGraphEdOp> Operation = MakeShareable(new FActorDragDropGraphEdOp);
103 Вызывает Operation->Init(InActors)
104 Вызывает Operation->SetupDefaults()
106 Вызывает Operation->Construct()
107 Возвращает Operation
```

<a id="sym-1137470"></a>

## FActorDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/UnrealEd/Public/DragAndDrop/ActorDragDropOp.h, строка 14 · prototype

```
FActorDragDropOp::DRAG_DROP_OPERATOR_TYPE(FActorDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1137471"></a>

## FActorDragDropOp::Init

Source/Editor/UnrealEd/Public/DragAndDrop/ActorDragDropOp.h, строка 19 · function

```
void FActorDragDropOp::Init(const TArray<TWeakObjectPtr<AActor>> & InActors)
```

AST · строки 19–48

```
21 Цикл — for(int32 i=0; i<InActors.Num(); i++)
23   Если ( InActors[i].IsValid() )
25     Вызывает Actors.Add( InActors[i] )
30 Объявляет — UClass* CommonSelClass = NULL;
31 Записывает в CurrentIconBrush значение FClassIconFinder::FindIconForActors(Actors, CommonSelClass)
32 Если (Actors.Num() == 0)
34   Записывает в CurrentHoverText значение NSLOCTEXT("FActorDragDropOp", "None", "None")
36 Иначе
36   Если (Actors.Num() == 1)
39     Объявляет — const AActor* TheActor = Actors[0].Get();
40     Записывает в CurrentHoverText значение FText::FromString(TheActor->GetActorLabel())
42   Иначе
44     Записывает в CurrentHoverText значение FText::Format(NSLOCTEXT("FActorDragDropOp", "FormatActors", "{0} Actors"), FText::AsNumber(InActors.Num()))
47 Вызывает SetupDefaults()
```

<a id="sym-1137472"></a>

## FAssetDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 20 · prototype

```
FAssetDragDropOp::DRAG_DROP_OPERATOR_TYPE(FAssetDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1137473"></a>

## FAssetDragDropOp::New

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 25 · prototype

```
TSharedRef<FAssetDragDropOp> FAssetDragDropOp::New(TArray<FAssetData> InAssetData,TScriptInterface<IAssetFactoryInterface> Factory=nullptr)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123797)

<a id="sym-1137474"></a>

## FAssetDragDropOp::New

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 28 · prototype

```
TSharedRef<FAssetDragDropOp> FAssetDragDropOp::New(FString InAssetPath)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123798)

<a id="sym-1137475"></a>

## FAssetDragDropOp::New

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 30 · prototype

```
TSharedRef<FAssetDragDropOp> FAssetDragDropOp::New(TArray<FString> InAssetPaths)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123799)

<a id="sym-1137476"></a>

## FAssetDragDropOp::New

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 32 · prototype

```
TSharedRef<FAssetDragDropOp> FAssetDragDropOp::New(TArray<FAssetData> InAssetData,TArray<FString> InAssetPaths,TScriptInterface<IAssetFactoryInterface> Factory=nullptr)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123800)

<a id="sym-1137477"></a>

## FAssetDragDropOp::New

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 37 · prototype

```
TSharedRef<FAssetDragDropOp> FAssetDragDropOp::New(const FAssetData & InAssetData,UActorFactory * ActorFactory)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123801)

Комментарий исходника

```
~ These overloads are redundant to the ones that use TScriptInterface<IAssetFactoryInterface>, but
~ we keep them temporarily in case a user just forward declared UActorFactory.
```

<a id="sym-1137478"></a>

## FAssetDragDropOp::New

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 38 · prototype

```
TSharedRef<FAssetDragDropOp> FAssetDragDropOp::New(TArray<FAssetData> InAssetData,UActorFactory * ActorFactory)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123802)

<a id="sym-1137479"></a>

## FAssetDragDropOp::New

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 39 · prototype

```
TSharedRef<FAssetDragDropOp> FAssetDragDropOp::New(TArray<FAssetData> InAssetData,TArray<FString> InAssetPaths,UActorFactory * ActorFactory)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123803)

<a id="sym-1137480"></a>

## FAssetDragDropOp::HasAssets

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 42 · function

```
bool FAssetDragDropOp::HasAssets() const
```

AST · строки 42–45

```
44 Возвращает AssetData.Num() > 0
```

<a id="sym-1137481"></a>

## FAssetDragDropOp::HasAssetPaths

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 48 · function

```
bool FAssetDragDropOp::HasAssetPaths() const
```

AST · строки 48–51

```
50 Возвращает AssetPaths.Num() > 0
```

<a id="sym-1137482"></a>

## FAssetDragDropOp::GetAssets

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 54 · function

```
const TArray<FAssetData> & FAssetDragDropOp::GetAssets() const
```

Границы Ctags · строки 54–57

```
56 Возвращает AssetData
```

<a id="sym-1137483"></a>

## FAssetDragDropOp::GetAssetPaths

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 60 · function

```
const TArray<FString> & FAssetDragDropOp::GetAssetPaths() const
```

Границы Ctags · строки 60–63

```
62 Возвращает AssetPaths
```

<a id="sym-1137484"></a>

## FAssetDragDropOp::GetActorFactory

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 66 · prototype

```
UActorFactory * FAssetDragDropOp::GetActorFactory() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123804)

Комментарий исходника

```
~ TODO: UE_DEPRECATED(5.4, "Use GetAssetFactory instead.")
```

<a id="sym-1137485"></a>

## FAssetDragDropOp::GetAssetFactory

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 69 · prototype

```
TScriptInterface<IAssetFactoryInterface> FAssetDragDropOp::GetAssetFactory() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123805)

Комментарий исходника

```
@return The asset factory to use if converting this asset to an actor
```

<a id="sym-1137486"></a>

## FAssetDragDropOp::~FAssetDragDropOp

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 72 · prototype

```
FAssetDragDropOp::~FAssetDragDropOp()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123806)

<a id="sym-1137487"></a>

## FAssetDragDropOp::GetDefaultDecorator

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 74 · prototype

```
TSharedPtr<SWidget> FAssetDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123807)

<a id="sym-1137488"></a>

## FAssetDragDropOp::GetDecoratorText

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 76 · prototype

```
FText FAssetDragDropOp::GetDecoratorText() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123808)

<a id="sym-1137489"></a>

## FAssetDragDropOp::Init

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 79 · prototype

```
void FAssetDragDropOp::Init(TArray<FAssetData> InAssetData,TArray<FString> InAssetPaths,TScriptInterface<IAssetFactoryInterface> InAssetFactory)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123809)

<a id="sym-1137490"></a>

## FAssetDragDropOp::Init

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 81 · prototype

```
void FAssetDragDropOp::Init(TArray<FAssetData> InAssetData,TArray<FString> InAssetPaths,UActorFactory * InActorFactory)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123810)

Комментарий исходника

```
TODO: Would be nice to remove this, but users could have just forward declared UActorFactory...
```

<a id="sym-1137491"></a>

## FAssetDragDropOp::InitThumbnail

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 82 · prototype

```
void FAssetDragDropOp::InitThumbnail()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123811)

<a id="sym-1137492"></a>

## FAssetDragDropOp::HasFiles

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 84 · prototype

```
bool FAssetDragDropOp::HasFiles() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123812)

<a id="sym-1137493"></a>

## FAssetDragDropOp::HasFolders

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 85 · prototype

```
bool FAssetDragDropOp::HasFolders() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123813)

<a id="sym-1137494"></a>

## FAssetDragDropOp::GetTotalCount

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 87 · prototype

```
int32 FAssetDragDropOp::GetTotalCount() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123814)

<a id="sym-1137495"></a>

## FAssetDragDropOp::GetFirstItemText

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 88 · prototype

```
FText FAssetDragDropOp::GetFirstItemText() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123815)

<a id="sym-1137496"></a>

## FAssetDragDropOp::SetCustomThumbnailWidget

Source/Editor/UnrealEd/Public/DragAndDrop/AssetDragDropOp.h, строка 91 · prototype

```
void FAssetDragDropOp::SetCustomThumbnailWidget(const TSharedRef<SWidget> & InNewThumbnailWidget)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123816)

Комментарий исходника

```
Set a custom thumbnail widget to use instead of the default one
```

<a id="sym-1137497"></a>

## FBrushBuilderDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/UnrealEd/Public/DragAndDrop/BrushBuilderDragDropOp.h, строка 20 · function

```
FBrushBuilderDragDropOp::DRAG_DROP_OPERATOR_TYPE(FBrushBuilderDragDropOp,FDragDropOperation)
```

Границы Ctags · строки 20–30

```
24 Объявляет — TSharedRef<FBrushBuilderDragDropOp> Operation = MakeShareable(new FBrushBuilderDragDropOp(InBrushBuilder, InIconBrush, bInIsAddtive));
26 Записывает в Operation->MouseCursor значение EMouseCursor::GrabHandClosed
28 Вызывает Operation->Construct()
29 Возвращает Operation
```

<a id="sym-1137498"></a>

## FBrushBuilderDragDropOp::~FBrushBuilderDragDropOp

Source/Editor/UnrealEd/Public/DragAndDrop/BrushBuilderDragDropOp.h, строка 32 · function

```
FBrushBuilderDragDropOp::~FBrushBuilderDragDropOp()
```

AST · строки 32–40

```
34 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
35 Если ((World != nullptr) && (World->GetDefaultBrush() != nullptr))
38   Вызывает World->GetDefaultBrush()->SetIsTemporarilyHiddenInEditor(true)
```

<a id="sym-1137499"></a>

## FBrushBuilderDragDropOp::OnDrop

Source/Editor/UnrealEd/Public/DragAndDrop/BrushBuilderDragDropOp.h, строка 42 · function

```
void FBrushBuilderDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 42–64

```
44 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
45 Если ( (World != nullptr) && (World->GetDefaultBrush() != nullptr))
47   Объявляет — ULevel* CurrentLevel = World->GetCurrentLevel();
48   Если (CurrentLevel != nullptr && !FLevelUtils::IsLevelLocked(CurrentLevel))
51     Если (bDropWasHandled)
53       Записывает в World->GetDefaultBrush()->BrushBuilder значение DuplicateObject<UBrushBuilder>(BrushBuilder.Get(), World->GetDefaultBrush()->GetOuter())
54       Объявляет — const TCHAR* Command = bIsAdditive ? TEXT("BRUSH ADD SELECTNEWBRUSH") : TEXT("BRUSH SUBTRACT SELECTNEWBRUSH");
55       Вызывает GEditor->Exec(World, Command)
59     Вызывает World->GetDefaultBrush()->SetIsTemporarilyHiddenInEditor(true)
63 Вызывает FDragDropOperation::OnDrop( bDropWasHandled, MouseEvent )
```

<a id="sym-1137500"></a>

## FBrushBuilderDragDropOp::OnDragged

Source/Editor/UnrealEd/Public/DragAndDrop/BrushBuilderDragDropOp.h, строка 66 · function

```
void FBrushBuilderDragDropOp::OnDragged(const FDragDropEvent & DragDropEvent)
```

AST · строки 66–79

```
68 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
69 Если ((World != nullptr) && (World->GetDefaultBrush() != nullptr))
71   Если (CursorDecoratorWindow->IsVisible() && !World->GetDefaultBrush()->IsTemporarilyHiddenInEditor())
74     Вызывает World->GetDefaultBrush()->SetIsTemporarilyHiddenInEditor(true)
78 Вызывает FDragDropOperation::OnDragged(DragDropEvent)
```

<a id="sym-1137501"></a>

## FBrushBuilderDragDropOp::GetDefaultDecorator

Source/Editor/UnrealEd/Public/DragAndDrop/BrushBuilderDragDropOp.h, строка 81 · function

```
TSharedPtr<class SWidget> FBrushBuilderDragDropOp::GetDefaultDecorator() const
```

AST · строки 81–96

```
83 Возвращает SNew(SBox) .WidthOverride(100.0f) .HeightOverride(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("AssetThumbnail.ClassBackground")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(IconBrush) ] ]
```

<a id="sym-1137502"></a>

## FBrushBuilderDragDropOp::GetBrushBuilder

Source/Editor/UnrealEd/Public/DragAndDrop/BrushBuilderDragDropOp.h, строка 98 · function

```
TWeakObjectPtr<UBrushBuilder> FBrushBuilderDragDropOp::GetBrushBuilder() const
```

AST · строки 98–101

```
100 Возвращает BrushBuilder
```

<a id="sym-1137503"></a>

## FBrushBuilderDragDropOp::FBrushBuilderDragDropOp

Source/Editor/UnrealEd/Public/DragAndDrop/BrushBuilderDragDropOp.h, строка 104 · function

```
FBrushBuilderDragDropOp::FBrushBuilderDragDropOp(TWeakObjectPtr<UBrushBuilder> InBrushBuilder,const FSlateBrush * InIconBrush,bool bInIsAdditive)
```

AST · строки 104–115

```
105 Инициализирует — : BrushBuilder(InBrushBuilder) , IconBrush(InIconBrush) , bIsAdditive(bInIsAdditive)
110 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
111 Если ((World != nullptr) && (World->GetDefaultBrush() != nullptr))
113   Вызывает World->GetDefaultBrush()->SetIsTemporarilyHiddenInEditor(false)
```

<a id="sym-1137504"></a>

## FClassDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/UnrealEd/Public/DragAndDrop/ClassDragDropOp.h, строка 17 · prototype

```
FClassDragDropOp::DRAG_DROP_OPERATOR_TYPE(FClassDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1137505"></a>

## FClassDragDropOp::GetDefaultDecorator

Source/Editor/UnrealEd/Public/DragAndDrop/ClassDragDropOp.h, строка 23 · function

```
TSharedPtr<SWidget> FClassDragDropOp::GetDefaultDecorator() const
```

AST · строки 23–65

```
26 Объявляет — const FSlateBrush* ClassIcon = FSlateIconFinder::FindIconBrushForClass( ClassesToDrop[0].Get() );
29 Если (ClassIcon)
31   Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.ConnectorFeedback.Border")) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew( SImage ) .Image( ClassIcon ) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text( FText::FromString(ClassesToDrop[0]->GetName()) ) ] ]
53 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.ConnectorFeedback.Border")) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text( FText::FromString(ClassesToDrop[0]->GetName()) ) ] ]
```

<a id="sym-1137506"></a>

## FClassDragDropOp::New

Source/Editor/UnrealEd/Public/DragAndDrop/ClassDragDropOp.h, строка 67 · function

```
TSharedRef<FClassDragDropOp> FClassDragDropOp::New(TWeakObjectPtr<UClass> ClassToDrop)
```

AST · строки 67–73

```
69 Объявляет — TSharedRef<FClassDragDropOp> Operation = MakeShareable(new FClassDragDropOp);
70 Вызывает Operation->ClassesToDrop.Add(ClassToDrop)
71 Вызывает Operation->Construct()
72 Возвращает Operation
```

<a id="sym-1137507"></a>

## FCollectionDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/UnrealEd/Public/DragAndDrop/CollectionDragDropOp.h, строка 27 · prototype

```
FCollectionDragDropOp::DRAG_DROP_OPERATOR_TYPE(FCollectionDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1137508"></a>

## FCollectionDragDropOp::New

Source/Editor/UnrealEd/Public/DragAndDrop/CollectionDragDropOp.h, строка 35 · prototype

```
TSharedRef<FCollectionDragDropOp> FCollectionDragDropOp::New(TArray<FCollectionRef> InCollectionRefs,const EAssetTagItemViewMode InAssetTagViewMode=EAssetTagItemViewMode::Standard)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123817)

<a id="sym-1137509"></a>

## FCollectionDragDropOp::New

Source/Editor/UnrealEd/Public/DragAndDrop/CollectionDragDropOp.h, строка 38 · prototype

```
TSharedRef<FCollectionDragDropOp> FCollectionDragDropOp::New(TArray<FCollectionNameType> InCollections,const EAssetTagItemViewMode InAssetTagViewMode=EAssetTagItemViewMode::Standard)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123820)

<a id="sym-1137510"></a>

## FCollectionDragDropOp::GetAssets

Source/Editor/UnrealEd/Public/DragAndDrop/CollectionDragDropOp.h, строка 42 · prototype

```
TArray<FAssetData> FCollectionDragDropOp::GetAssets() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123822)

Комментарий исходника

```
@return The assets from this drag operation
```

<a id="sym-1137511"></a>

## FCollectionDragDropOp::GetDefaultDecorator

Source/Editor/UnrealEd/Public/DragAndDrop/CollectionDragDropOp.h, строка 44 · prototype

```
TSharedPtr<SWidget> FCollectionDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123823)

<a id="sym-1137512"></a>

## FCollectionDragDropOp::GetDecoratorText

Source/Editor/UnrealEd/Public/DragAndDrop/CollectionDragDropOp.h, строка 47 · prototype

```
FText FCollectionDragDropOp::GetDecoratorText() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123824)

<a id="sym-1137513"></a>

## FCompositeDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/UnrealEd/Public/DragAndDrop/CompositeDragDropOp.h, строка 12 · function

```
FCompositeDragDropOp::DRAG_DROP_OPERATOR_TYPE(FCompositeDragDropOp,FDecoratedDragDropOp)
```

Границы Ctags · строки 12–14

```
14 Пустое тело функции.
```

<a id="sym-1137514"></a>

## FCompositeDragDropOp::AddSubOp

Source/Editor/UnrealEd/Public/DragAndDrop/CompositeDragDropOp.h, строка 16 · function

```
void FCompositeDragDropOp::AddSubOp(const TSharedPtr<FDragDropOperation> & SubOp)
```

AST · строки 16–20

```
18 Вызывает check(!SubOp->IsOfType<FCompositeDragDropOp>())
19 Вызывает SubOps.Add(SubOp)
```

<a id="sym-1137515"></a>

## FCompositeDragDropOp::HasSubOp

Source/Editor/UnrealEd/Public/DragAndDrop/CompositeDragDropOp.h, строка 23 · function

```
bool FCompositeDragDropOp::HasSubOp()
```

AST · строки 23–33

```
25 Перебор — for (auto& SubOp : SubOps)
27   Если (SubOp->IsOfType<T>())
29     Возвращает true
32 Возвращает false
```

<a id="sym-1137516"></a>

## FCompositeDragDropOp::GetSubOp

Source/Editor/UnrealEd/Public/DragAndDrop/CompositeDragDropOp.h, строка 36 · function

```
TSharedPtr<T> FCompositeDragDropOp::GetSubOp()
```

AST · строки 36–46

```
38 Перебор — for (auto& SubOp : SubOps)
40   Если (SubOp->IsOfType<T>())
42     Возвращает StaticCastSharedPtr<T>(SubOp)
45 Возвращает nullptr
```

<a id="sym-1137517"></a>

## FCompositeDragDropOp::GetSubOp

Source/Editor/UnrealEd/Public/DragAndDrop/CompositeDragDropOp.h, строка 49 · function

```
const TSharedPtr<const T> FCompositeDragDropOp::GetSubOp() const
```

AST · строки 49–59

```
51 Перебор — for (const auto& SubOp : SubOps)
53   Если (SubOp->IsOfType<T>())
55     Возвращает StaticCastSharedPtr<const T>(SubOp)
58 Возвращает nullptr
```

<a id="sym-1137518"></a>

## FCompositeDragDropOp::ResetToDefaultToolTip

Source/Editor/UnrealEd/Public/DragAndDrop/CompositeDragDropOp.h, строка 61 · function

```
void FCompositeDragDropOp::ResetToDefaultToolTip()
```

AST · строки 61–76

```
63 Вызывает FDecoratedDragDropOp::ResetToDefaultToolTip()
65 Перебор — for (const auto& SubOp : SubOps)
67   Если (SubOp->IsOfType<FDecoratedDragDropOp>())
69     Объявляет — auto DecoratedSubOp = StaticCastSharedPtr<FDecoratedDragDropOp>(SubOp);
70     Если (DecoratedSubOp.IsValid())
72       Вызывает DecoratedSubOp->ResetToDefaultToolTip()
```

<a id="sym-1137519"></a>

## FCompositeDragDropOp::GetSubOpPtr

Source/Editor/UnrealEd/Public/DragAndDrop/CompositeDragDropOp.h, строка 78 · function

```
TSharedPtr<FDragDropOperation> FCompositeDragDropOp::GetSubOpPtr(const FString & TypeId) const
```

AST · строки 78–88

```
80 Перебор — for (const auto& SubOp : SubOps)
82   Если (SubOp->IsOfTypeImpl(TypeId))
84     Возвращает SubOp
87 Возвращает nullptr
```

<a id="sym-1137520"></a>

## FDecoratedDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/UnrealEd/Public/DragAndDrop/DecoratedDragDropOp.h, строка 17 · prototype

```
FDecoratedDragDropOp::DRAG_DROP_OPERATOR_TYPE(FDecoratedDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1137521"></a>

## FDecoratedDragDropOp::FDecoratedDragDropOp

Source/Editor/UnrealEd/Public/DragAndDrop/DecoratedDragDropOp.h, строка 28 · function

```
FDecoratedDragDropOp::FDecoratedDragDropOp()
```

AST · строки 28–33

```
29 Инициализирует — : CurrentIconBrush(nullptr) , CurrentIconColorAndOpacity(FLinearColor::White) , DefaultHoverIcon(nullptr) , DefaultHoverIconColorAndOpacity(FLinearColor::White)
33 Пустое тело функции.
```

<a id="sym-1137522"></a>

## FDecoratedDragDropOp::Construct

Source/Editor/UnrealEd/Public/DragAndDrop/DecoratedDragDropOp.h, строка 36 · function

```
void FDecoratedDragDropOp::Construct()
```

Передаёт управление FDragDropOperation::Construct без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает FDragDropOperation::Construct()
```

<a id="sym-1137523"></a>

## FDecoratedDragDropOp::ResetToDefaultToolTip

Source/Editor/UnrealEd/Public/DragAndDrop/DecoratedDragDropOp.h, строка 42 · function

```
void FDecoratedDragDropOp::ResetToDefaultToolTip()
```

AST · строки 42–47

```
44 Записывает в CurrentHoverText значение DefaultHoverText
45 Записывает в CurrentIconBrush значение DefaultHoverIcon
46 Записывает в CurrentIconColorAndOpacity значение DefaultHoverIconColorAndOpacity
```

<a id="sym-1137524"></a>

## FDecoratedDragDropOp::GetDefaultDecorator

Source/Editor/UnrealEd/Public/DragAndDrop/DecoratedDragDropOp.h, строка 50 · function

```
TSharedPtr<SWidget> FDecoratedDragDropOp::GetDefaultDecorator() const
```

AST · строки 50–77

```
53 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.ConnectorFeedback.Border")) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding( 0.0f, 0.0f, 3.0f, 0.0f ) .VAlign( VAlign_Center ) [ SNew( SImage ) .Image( this, &FDecoratedDragDropOp::GetIcon ) .ColorAndOpacity( this, &FDecoratedDragDropOp::GetIconColorAndOpacity) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign( VAlign_Center ) [ SNew(STextBlock) .Text( this, &FDecoratedDragDropOp::GetHoverText ) ] ]
```

<a id="sym-1137525"></a>

## FDecoratedDragDropOp::GetHoverText

Source/Editor/UnrealEd/Public/DragAndDrop/DecoratedDragDropOp.h, строка 79 · function

```
FText FDecoratedDragDropOp::GetHoverText() const
```

AST · строки 79–82

```
81 Возвращает CurrentHoverText
```

<a id="sym-1137526"></a>

## FDecoratedDragDropOp::GetIcon

Source/Editor/UnrealEd/Public/DragAndDrop/DecoratedDragDropOp.h, строка 84 · function

```
const FSlateBrush * FDecoratedDragDropOp::GetIcon() const
```

AST · строки 84–87

```
86 Возвращает CurrentIconBrush
```

<a id="sym-1137527"></a>

## FDecoratedDragDropOp::GetIconColorAndOpacity

Source/Editor/UnrealEd/Public/DragAndDrop/DecoratedDragDropOp.h, строка 89 · function

```
FSlateColor FDecoratedDragDropOp::GetIconColorAndOpacity() const
```

AST · строки 89–92

```
91 Возвращает CurrentIconColorAndOpacity
```

<a id="sym-1137528"></a>

## FDecoratedDragDropOp::SetToolTip

Source/Editor/UnrealEd/Public/DragAndDrop/DecoratedDragDropOp.h, строка 95 · function

```
void FDecoratedDragDropOp::SetToolTip(const FText & Text,const FSlateBrush * Icon)
```

AST · строки 95–99

```
97 Записывает в CurrentHoverText значение Text
98 Записывает в CurrentIconBrush значение Icon
```

<a id="sym-1137529"></a>

## FDecoratedDragDropOp::SetupDefaults

Source/Editor/UnrealEd/Public/DragAndDrop/DecoratedDragDropOp.h, строка 102 · function

```
void FDecoratedDragDropOp::SetupDefaults()
```

AST · строки 102–107

```
104 Записывает в DefaultHoverText значение CurrentHoverText
105 Записывает в DefaultHoverIcon значение CurrentIconBrush
106 Записывает в DefaultHoverIconColorAndOpacity значение CurrentIconColorAndOpacity
```

<a id="sym-1137530"></a>

## FDecoratedDragDropOp::GetDefaultHoverText

Source/Editor/UnrealEd/Public/DragAndDrop/DecoratedDragDropOp.h, строка 110 · function

```
FText FDecoratedDragDropOp::GetDefaultHoverText() const
```

AST · строки 110–113

```
112 Возвращает DefaultHoverText
```

<a id="sym-1137531"></a>

## FExportTextDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/UnrealEd/Public/DragAndDrop/ExportTextDragDropOp.h, строка 19 · prototype

```
FExportTextDragDropOp::DRAG_DROP_OPERATOR_TYPE(FExportTextDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1137532"></a>

## FExportTextDragDropOp::New

Source/Editor/UnrealEd/Public/DragAndDrop/ExportTextDragDropOp.h, строка 24 · function

```
TSharedRef<FExportTextDragDropOp> FExportTextDragDropOp::New(const TArray<AActor * > & InActors)
```

AST · строки 24–37

```
26 Объявляет — TSharedRef<FExportTextDragDropOp> Operation = MakeShareable(new FExportTextDragDropOp);
28 Объявляет — FStringOutputDevice Ar;
29 Объявляет — const FSelectedActorExportObjectInnerContext Context(InActors);
30 Вызывает UExporter::ExportToOutputDevice( &Context, GWorld, NULL, Ar, TEXT("copy"), 0, PPF_DeepCompareInstances | PPF_ExportsNotFullyQualified)
31 Записывает в Operation->ActorExportText значение Ar
32 Записывает в Operation->NumActors значение InActors.Num()
34 Вызывает Operation->Construct()
36 Возвращает Operation
```

<a id="sym-1137533"></a>

## FExternalContentDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/UnrealEd/Public/DragAndDrop/ExternalContentDragDropOp.h, строка 12 · function

```
FExternalContentDragDropOp::DRAG_DROP_OPERATOR_TYPE(FExternalContentDragDropOp,FAssetDragDropOp)
```

Границы Ctags · строки 12–14

```
14 Пустое тело функции.
```

<a id="sym-1137534"></a>

## FExternalContentDragDropOp::~FExternalContentDragDropOp

Source/Editor/UnrealEd/Public/DragAndDrop/ExternalContentDragDropOp.h, строка 15 · prototype

```
FExternalContentDragDropOp::~FExternalContentDragDropOp()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1137535"></a>

## FExternalContentDragDropOp::GetGuid

Source/Editor/UnrealEd/Public/DragAndDrop/ExternalContentDragDropOp.h, строка 17 · function

```
const FGuid & FExternalContentDragDropOp::GetGuid() const
```

Границы Ctags · строки 17–17

```
17 Возвращает Guid
```

<a id="sym-1137536"></a>

## FFolderDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/UnrealEd/Public/DragAndDrop/FolderDragDropOp.h, строка 16 · prototype

```
FFolderDragDropOp::DRAG_DROP_OPERATOR_TYPE(FFolderDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1137537"></a>

## FFolderDragDropOp::Init

Source/Editor/UnrealEd/Public/DragAndDrop/FolderDragDropOp.h, строка 25 · function

```
void FFolderDragDropOp::Init(TArray<FName> InFolders,UWorld * InWorld,const FFolder::FRootObject & InRootObject=FFolder::GetInvalidRootObject ())
```

AST · строки 25–43

```
27 Вызывает check(InWorld != nullptr)
28 Записывает в Folders значение MoveTemp(InFolders)
29 Записывает в World значение InWorld
30 Записывает в RootObject значение InRootObject
32 Записывает в CurrentIconBrush значение FAppStyle::Get().GetBrush(TEXT("SceneOutliner.FolderClosed"))
33 Если (Folders.Num() == 1)
35   Записывает в CurrentHoverText значение FText::FromName(FEditorFolderUtils::GetLeafName(Folders[0]))
37 Иначе
39   Записывает в CurrentHoverText значение FText::Format(NSLOCTEXT("FFolderDragDropOp", "FormatFolders", "{0} Folders"), FText::AsNumber(Folders.Num()))
42 Вызывает SetupDefaults()
```

<a id="sym-1137538"></a>

## FLevelDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/UnrealEd/Public/DragAndDrop/LevelDragDropOp.h, строка 18 · prototype

```
FLevelDragDropOp::DRAG_DROP_OPERATOR_TYPE(FLevelDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1137539"></a>

## FLevelDragDropOp::Init

Source/Editor/UnrealEd/Public/DragAndDrop/LevelDragDropOp.h, строка 30 · function

```
void FLevelDragDropOp::Init()
```

AST · строки 30–48

```
32 Объявляет — FString DefaultLevel(TEXT("None"));
34 Если (LevelsToDrop.Num() > 0 && LevelsToDrop[0].IsValid())
36   Записывает в DefaultLevel значение LevelsToDrop[0]->GetOutermost()->GetName()
38 Иначе
38   Если (StreamingLevelsToDrop.Num() > 0 && StreamingLevelsToDrop[0].IsValid())
40     Записывает в DefaultLevel значение StreamingLevelsToDrop[0]->GetWorldAssetPackageName()
43 Записывает в CurrentHoverText значение FText::FromString(DefaultLevel)
45 Записывает в bGoodToDrop значение LevelsToDrop.Num() > 0 || StreamingLevelsToDrop.Num() > 0
47 Вызывает SetupDefaults()
```

<a id="sym-1137540"></a>

## FLevelDragDropOp::GetDefaultDecorator

Source/Editor/UnrealEd/Public/DragAndDrop/LevelDragDropOp.h, строка 51 · function

```
TSharedPtr<SWidget> FLevelDragDropOp::GetDefaultDecorator() const
```

AST · строки 51–65

```
53 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.ConnectorFeedback.Border")) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text( this, &FDecoratedDragDropOp::GetHoverText ) ] ]
```

<a id="sym-1137541"></a>

## FLevelDragDropOp::New

Source/Editor/UnrealEd/Public/DragAndDrop/LevelDragDropOp.h, строка 67 · function

```
TSharedRef<FLevelDragDropOp> FLevelDragDropOp::New(const TArray<TWeakObjectPtr<ULevelStreaming>> & LevelsToDrop)
```

AST · строки 67–74

```
69 Объявляет — TSharedRef<FLevelDragDropOp> Operation = MakeShareable(new FLevelDragDropOp);
70 Вызывает Operation->StreamingLevelsToDrop.Append(LevelsToDrop)
71 Вызывает Operation->Init()
72 Вызывает Operation->Construct()
73 Возвращает Operation
```

<a id="sym-1137542"></a>

## FLevelDragDropOp::New

Source/Editor/UnrealEd/Public/DragAndDrop/LevelDragDropOp.h, строка 76 · function

```
TSharedRef<FLevelDragDropOp> FLevelDragDropOp::New(const TArray<TWeakObjectPtr<ULevel>> & LevelsToDrop)
```

AST · строки 76–83

```
78 Объявляет — TSharedRef<FLevelDragDropOp> Operation = MakeShareable(new FLevelDragDropOp);
79 Вызывает Operation->LevelsToDrop.Append(LevelsToDrop)
80 Вызывает Operation->Init()
81 Вызывает Operation->Construct()
82 Возвращает Operation
```

<a id="sym-1137543"></a>

## FDragTool_ActorBoxSelect::FDragTool_ActorBoxSelect

Source/Editor/UnrealEd/Public/DragTool_BoxSelect.h, строка 20 · function

```
FDragTool_ActorBoxSelect::FDragTool_ActorBoxSelect(FLevelEditorViewportClient * InLevelViewportClient)
```

AST · строки 20–24

```
21 Инициализирует — : FDragTool(InLevelViewportClient->GetModeTools()) , LevelViewportClient( InLevelViewportClient ) , EditorViewportClient( InLevelViewportClient)
24 Пустое тело функции.
```

<a id="sym-1137544"></a>

## FDragTool_ActorBoxSelect::FDragTool_ActorBoxSelect

Source/Editor/UnrealEd/Public/DragTool_BoxSelect.h, строка 26 · function

```
FDragTool_ActorBoxSelect::FDragTool_ActorBoxSelect(FEditorViewportClient * InEditorViewportClient)
```

AST · строки 26–30

```
27 Инициализирует — : FDragTool(InEditorViewportClient->GetModeTools()) , LevelViewportClient( nullptr) , EditorViewportClient( InEditorViewportClient )
30 Пустое тело функции.
```

<a id="sym-1137545"></a>

## FDragTool_ActorBoxSelect::StartDrag

Source/Editor/UnrealEd/Public/DragTool_BoxSelect.h, строка 38 · prototype

```
void FDragTool_ActorBoxSelect::StartDrag(FEditorViewportClient * InViewportClient,const FVector & InStart,const FVector2D & InStartScreen)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123826)

Комментарий исходника

```
Starts a mouse drag behavior.  The start location is snapped to the editor constraints if bUseSnapping is true.

@param	InViewportClient	The viewport client in which the drag event occurred.
@param	InStart				Where the mouse was when the drag started.
```

<a id="sym-1137546"></a>

## FDragTool_ActorBoxSelect::AddDelta

Source/Editor/UnrealEd/Public/DragTool_BoxSelect.h, строка 45 · prototype

```
void FDragTool_ActorBoxSelect::AddDelta(const FVector & InDelta)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123827)

Комментарий исходника

```
Updates the drag tool's end location with the specified delta.  The end location is
snapped to the editor constraints if bUseSnapping is true.

@param	InDelta		A delta of mouse movement.
```

<a id="sym-1137547"></a>

## FDragTool_ActorBoxSelect::EndDrag

Source/Editor/UnrealEd/Public/DragTool_BoxSelect.h, строка 50 · prototype

```
void FDragTool_ActorBoxSelect::EndDrag()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123828)

Комментарий исходника

```
Ends a mouse drag behavior (the user has let go of the mouse button).
```

<a id="sym-1137548"></a>

## FDragTool_ActorBoxSelect::Render

Source/Editor/UnrealEd/Public/DragTool_BoxSelect.h, строка 51 · prototype

```
void FDragTool_ActorBoxSelect::Render(const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123829)

<a id="sym-1137549"></a>

## FDragTool_ActorBoxSelect::CalculateBox

Source/Editor/UnrealEd/Public/DragTool_BoxSelect.h, строка 59 · prototype

```
void FDragTool_ActorBoxSelect::CalculateBox(FBox & OutBox)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123830)

Комментарий исходника

```
Calculates a box to check actors against 

@param OutBox	The created box.
```

<a id="sym-1137550"></a>

## FDragTool_ActorBoxSelect::IntersectsBox

Source/Editor/UnrealEd/Public/DragTool_BoxSelect.h, строка 69 · prototype

```
bool FDragTool_ActorBoxSelect::IntersectsBox(const UModel & InModel,int32 NodeIndex,const FBox & InBox,bool bUseStrictSelection) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123831)

Комментарий исходника

```
Returns true if the provided BSP node intersects with the provided frustum 

@param InModel				The model containing BSP nodes to check
@param NodeIndex				The index to a BSP node in the model.  This node is used for the bounds check.
@param InFrustum				The frustum to check against.
@param bUseStrictSelection	true if the node must be entirely within the frustum
```

<a id="sym-1137551"></a>

## FDragTool_ActorBoxSelect::AddHoverEffect

Source/Editor/UnrealEd/Public/DragTool_BoxSelect.h, строка 72 · prototype

```
void FDragTool_ActorBoxSelect::AddHoverEffect(AActor & InActor)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123832)

Комментарий исходника

```
Adds a hover effect to the passed in actor
```

<a id="sym-1137552"></a>

## FDragTool_ActorBoxSelect::AddHoverEffect

Source/Editor/UnrealEd/Public/DragTool_BoxSelect.h, строка 75 · prototype

```
void FDragTool_ActorBoxSelect::AddHoverEffect(UModel & InModel,int32 SurfIndex)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123834)

Комментарий исходника

```
Adds a hover effect to the passed in bsp surface
```

<a id="sym-1137553"></a>

## FDragTool_ActorBoxSelect::RemoveHoverEffect

Source/Editor/UnrealEd/Public/DragTool_BoxSelect.h, строка 78 · prototype

```
void FDragTool_ActorBoxSelect::RemoveHoverEffect(AActor & InActor)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123833)

Комментарий исходника

```
Removes a hover effect from the passed in actor
```

<a id="sym-1137554"></a>

## FDragTool_ActorBoxSelect::RemoveHoverEffect

Source/Editor/UnrealEd/Public/DragTool_BoxSelect.h, строка 81 · prototype

```
void FDragTool_ActorBoxSelect::RemoveHoverEffect(UModel & InModel,int32 SurfIndex)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123835)

Комментарий исходника

```
Removes a hover effect from the passed in bsp surface
```

<a id="sym-1137555"></a>

## FDragTool_ActorFrustumSelect::FDragTool_ActorFrustumSelect

Source/Editor/UnrealEd/Public/DragTool_FrustumSelect.h, строка 20 · function

```
FDragTool_ActorFrustumSelect::FDragTool_ActorFrustumSelect(FLevelEditorViewportClient * InLevelViewportClient)
```

AST · строки 20–24

```
21 Инициализирует — : FDragTool(InLevelViewportClient->GetModeTools()) , LevelViewportClient( InLevelViewportClient ) , EditorViewportClient( InLevelViewportClient)
24 Пустое тело функции.
```

<a id="sym-1137556"></a>

## FDragTool_ActorFrustumSelect::FDragTool_ActorFrustumSelect

Source/Editor/UnrealEd/Public/DragTool_FrustumSelect.h, строка 26 · function

```
FDragTool_ActorFrustumSelect::FDragTool_ActorFrustumSelect(FEditorViewportClient * InEditorViewportClient)
```

AST · строки 26–30

```
27 Инициализирует — : FDragTool(InEditorViewportClient->GetModeTools()) , LevelViewportClient( nullptr ) , EditorViewportClient( InEditorViewportClient)
30 Пустое тело функции.
```

<a id="sym-1137557"></a>

## FDragTool_ActorFrustumSelect::AddDelta

Source/Editor/UnrealEd/Public/DragTool_FrustumSelect.h, строка 37 · prototype

```
void FDragTool_ActorFrustumSelect::AddDelta(const FVector & InDelta)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123837)

Комментарий исходника

```
Updates the drag tool's end location with the specified delta.  The end location is
snapped to the editor constraints if bUseSnapping is true.

@param	InDelta		A delta of mouse movement.
```

<a id="sym-1137558"></a>

## FDragTool_ActorFrustumSelect::StartDrag

Source/Editor/UnrealEd/Public/DragTool_FrustumSelect.h, строка 45 · prototype

```
void FDragTool_ActorFrustumSelect::StartDrag(FEditorViewportClient * InViewportClient,const FVector & InStart,const FVector2D & InStartScreen)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123838)

Комментарий исходника

```
Starts a mouse drag behavior.  The start location is snapped to the editor constraints if bUseSnapping is true.

@param	InViewportClient	The viewport client in which the drag event occurred.
@param	InStart				Where the mouse was when the drag started.
```

<a id="sym-1137559"></a>

## FDragTool_ActorFrustumSelect::EndDrag

Source/Editor/UnrealEd/Public/DragTool_FrustumSelect.h, строка 50 · prototype

```
void FDragTool_ActorFrustumSelect::EndDrag()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123839)

Комментарий исходника

```
Ends a mouse drag behavior (the user has let go of the mouse button).
```

<a id="sym-1137560"></a>

## FDragTool_ActorFrustumSelect::Render

Source/Editor/UnrealEd/Public/DragTool_FrustumSelect.h, строка 51 · prototype

```
void FDragTool_ActorFrustumSelect::Render(const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123842)

<a id="sym-1137561"></a>

## FDragTool_ActorFrustumSelect::CalculateFrustum

Source/Editor/UnrealEd/Public/DragTool_FrustumSelect.h, строка 61 · prototype

```
void FDragTool_ActorFrustumSelect::CalculateFrustum(const FSceneView * InView,FConvexVolume & OutFrustum,bool bUseBoxFrustum) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123844)

Комментарий исходника

```
Calculates a frustum to check actors against 

@param InView			Information about scene projection
@param OutFrustum		The created frustum
@param bUseBoxFrustum	If true a frustum out of the current dragged box will be created.  false will use the view frustum.
```

<a id="sym-1137562"></a>

## FDragTool_ActorFrustumSelect::IntersectsFrustum

Source/Editor/UnrealEd/Public/DragTool_FrustumSelect.h, строка 71 · prototype

```
bool FDragTool_ActorFrustumSelect::IntersectsFrustum(const UModel & InModel,int32 NodeIndex,const FConvexVolume & InFrustum,bool bUseStrictSelection) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123843)

Комментарий исходника

```
Returns true if the provided BSP node intersects with the provided frustum 

@param InModel				The model containing BSP nodes to check
@param NodeIndex				The index to a BSP node in the model.  This node is used for the bounds check.
@param InFrustum				The frustum to check against.
@param bUseStrictSelection	true if the node must be entirely within the frustum
```

<a id="sym-1137563"></a>

## FDragTool_ActorFrustumSelect::AddHoverEffect

Source/Editor/UnrealEd/Public/DragTool_FrustumSelect.h, строка 74 · prototype

```
void FDragTool_ActorFrustumSelect::AddHoverEffect(AActor & InActor)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123845)

Комментарий исходника

```
Adds a hover effect to the passed in actor
```

<a id="sym-1137564"></a>

## FDragTool_ActorFrustumSelect::AddHoverEffect

Source/Editor/UnrealEd/Public/DragTool_FrustumSelect.h, строка 77 · prototype

```
void FDragTool_ActorFrustumSelect::AddHoverEffect(UModel & InModel,int32 SurfIndex)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123847)

Комментарий исходника

```
Adds a hover effect to the passed in bsp surface
```

<a id="sym-1137565"></a>

## FDragTool_ActorFrustumSelect::RemoveHoverEffect

Source/Editor/UnrealEd/Public/DragTool_FrustumSelect.h, строка 80 · prototype

```
void FDragTool_ActorFrustumSelect::RemoveHoverEffect(AActor & InActor)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123846)

Комментарий исходника

```
Removes a hover effect from the passed in actor
```

<a id="sym-1137566"></a>

## FDragTool_ActorFrustumSelect::RemoveHoverEffect

Source/Editor/UnrealEd/Public/DragTool_FrustumSelect.h, строка 83 · prototype

```
void FDragTool_ActorFrustumSelect::RemoveHoverEffect(UModel & InModel,int32 SurfIndex)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123848)

Комментарий исходника

```
Removes a hover effect from the passed in bsp surface
```

<a id="sym-1137567"></a>

## FDragTool_Measure::FDragTool_Measure

Source/Editor/UnrealEd/Public/DragTool_Measure.h, строка 19 · prototype

```
FDragTool_Measure::FDragTool_Measure(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123849)

<a id="sym-1137568"></a>

## FDragTool_Measure::StartDrag

Source/Editor/UnrealEd/Public/DragTool_Measure.h, строка 28 · prototype

```
void FDragTool_Measure::StartDrag(FEditorViewportClient * InViewportClient,const FVector & InStart,const FVector2D & InStartScreen)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123851)

Комментарий исходника

```
Starts a mouse drag behavior.  The start location is snapped to the editor constraints if bUseSnapping is true.

@param	InViewportClient	The viewport client in which the drag event occurred.
@param	InStart				Where the mouse was when the drag started (world space).
@param	InStartScreen		Where the mouse was when the drag started (screen space).
```

<a id="sym-1137569"></a>

## FDragTool_Measure::AddDelta

Source/Editor/UnrealEd/Public/DragTool_Measure.h, строка 35 · prototype

```
void FDragTool_Measure::AddDelta(const FVector & InDelta)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123852)

Комментарий исходника

```
Updates the drag tool's end location with the specified delta.  The end location is
snapped to the editor constraints if bUseSnapping is true.

@param	InDelta		A delta of mouse movement.
```

<a id="sym-1137570"></a>

## FDragTool_Measure::Render

Source/Editor/UnrealEd/Public/DragTool_Measure.h, строка 37 · prototype

```
void FDragTool_Measure::Render(const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123853)

<a id="sym-1137571"></a>

## FDragTool_Measure::GetSnappedPixelPos

Source/Editor/UnrealEd/Public/DragTool_Measure.h, строка 43 · prototype

```
FVector2D FDragTool_Measure::GetSnappedPixelPos(FVector2D PixelPos)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123850)

Комментарий исходника

```
Gets the world-space snapped position of the specified pixel position
```

<a id="sym-1137572"></a>

## FDragTool_ViewportChange::FDragTool_ViewportChange

Source/Editor/UnrealEd/Public/DragTool_ViewportChange.h, строка 20 · prototype

```
FDragTool_ViewportChange::FDragTool_ViewportChange(FLevelEditorViewportClient * InviewportClient)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123854)

<a id="sym-1137573"></a>

## FDragTool_ViewportChange::StartDrag

Source/Editor/UnrealEd/Public/DragTool_ViewportChange.h, строка 29 · prototype

```
void FDragTool_ViewportChange::StartDrag(FEditorViewportClient * InViewportClient,const FVector & InStart,const FVector2D & InStartScreen)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123855)

Комментарий исходника

```
Starts a mouse drag behavior.  The start location is snapped to the editor constraints if bUseSnapping is true.

@param	InViewportClient	The viewport client in which the drag event occurred.
@param	InStart				Where the mouse was when the drag started (world space).
@param	InStartScreen		Where the mouse was when the drag started (screen space).
```

<a id="sym-1137574"></a>

## FDragTool_ViewportChange::EndDrag

Source/Editor/UnrealEd/Public/DragTool_ViewportChange.h, строка 34 · prototype

```
void FDragTool_ViewportChange::EndDrag()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123856)

Комментарий исходника

```
Ends a mouse drag behavior (the user has let go of the mouse button).
```

<a id="sym-1137575"></a>

## FDragTool_ViewportChange::AddDelta

Source/Editor/UnrealEd/Public/DragTool_ViewportChange.h, строка 41 · prototype

```
void FDragTool_ViewportChange::AddDelta(const FVector & InDelta)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123857)

Комментарий исходника

```
Updates the drag tool's end location with the specified delta.  The end location is
snapped to the editor constraints if bUseSnapping is true.

@param	InDelta		A delta of mouse movement.
```

<a id="sym-1137576"></a>

## FDragTool_ViewportChange::Render

Source/Editor/UnrealEd/Public/DragTool_ViewportChange.h, строка 43 · prototype

```
void FDragTool_ViewportChange::Render(const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123858)

<a id="sym-1137577"></a>

## UEdGraphNode_Comment::UEdGraphNode_Comment

Source/Editor/UnrealEd/Public/EdGraphNode_Comment.h, строка 51 · prototype

```
UEdGraphNode_Comment::UEdGraphNode_Comment(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1124.md#sym-1123860)

<a id="sym-1137578"></a>

## UEdGraphNode_Comment::AddReferencedObjects

Source/Editor/UnrealEd/Public/EdGraphNode_Comment.h, строка 84 · prototype

```
void UEdGraphNode_Comment::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123861)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1137579"></a>

## UEdGraphNode_Comment::PostEditChangeProperty

Source/Editor/UnrealEd/Public/EdGraphNode_Comment.h, строка 85 · prototype

```
void UEdGraphNode_Comment::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123862)

<a id="sym-1137580"></a>

## UEdGraphNode_Comment::IsSelectedInEditor

Source/Editor/UnrealEd/Public/EdGraphNode_Comment.h, строка 86 · prototype

```
bool UEdGraphNode_Comment::IsSelectedInEditor() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123878)

<a id="sym-1137581"></a>

## UEdGraphNode_Comment::AllocateDefaultPins

Source/Editor/UnrealEd/Public/EdGraphNode_Comment.h, строка 90 · function

```
void UEdGraphNode_Comment::AllocateDefaultPins()
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1137582"></a>

## UEdGraphNode_Comment::GetTooltipText

Source/Editor/UnrealEd/Public/EdGraphNode_Comment.h, строка 91 · prototype

```
FText UEdGraphNode_Comment::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123864)

<a id="sym-1137583"></a>

## UEdGraphNode_Comment::GetNodeCommentColor

Source/Editor/UnrealEd/Public/EdGraphNode_Comment.h, строка 92 · prototype

```
FLinearColor UEdGraphNode_Comment::GetNodeCommentColor() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123870)

<a id="sym-1137584"></a>

## UEdGraphNode_Comment::GetNodeTitle

Source/Editor/UnrealEd/Public/EdGraphNode_Comment.h, строка 93 · prototype

```
FText UEdGraphNode_Comment::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123868)

<a id="sym-1137585"></a>

## UEdGraphNode_Comment::ShouldOverridePinNames

Source/Editor/UnrealEd/Public/EdGraphNode_Comment.h, строка 94 · function

```
bool UEdGraphNode_Comment::ShouldOverridePinNames() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–94

```
94 Возвращает true
```

<a id="sym-1137586"></a>

## UEdGraphNode_Comment::GetPinNameOverride

Source/Editor/UnrealEd/Public/EdGraphNode_Comment.h, строка 95 · prototype

```
FText UEdGraphNode_Comment::GetPinNameOverride(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123869)

<a id="sym-1137587"></a>

## UEdGraphNode_Comment::ResizeNode

Source/Editor/UnrealEd/Public/EdGraphNode_Comment.h, строка 96 · prototype

```
void UEdGraphNode_Comment::ResizeNode(const FVector2f & NewSize)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123871)

<a id="sym-1137588"></a>

## UEdGraphNode_Comment::PostPlacedNewNode

Source/Editor/UnrealEd/Public/EdGraphNode_Comment.h, строка 97 · prototype

```
void UEdGraphNode_Comment::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123863)

<a id="sym-1137589"></a>

## UEdGraphNode_Comment::OnRenameNode

Source/Editor/UnrealEd/Public/EdGraphNode_Comment.h, строка 98 · prototype

```
void UEdGraphNode_Comment::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123876)

<a id="sym-1137590"></a>

## UEdGraphNode_Comment::MakeNameValidator

Source/Editor/UnrealEd/Public/EdGraphNode_Comment.h, строка 99 · prototype

```
TSharedPtr<class INameValidatorInterface> UEdGraphNode_Comment::MakeNameValidator() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123877)

<a id="sym-1137591"></a>

## UEdGraphNode_Comment::GetDocumentationLink

Source/Editor/UnrealEd/Public/EdGraphNode_Comment.h, строка 100 · prototype

```
FString UEdGraphNode_Comment::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123865)

<a id="sym-1137592"></a>

## UEdGraphNode_Comment::GetDocumentationExcerptName

Source/Editor/UnrealEd/Public/EdGraphNode_Comment.h, строка 101 · prototype

```
FString UEdGraphNode_Comment::GetDocumentationExcerptName() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123866)

<a id="sym-1137593"></a>

## UEdGraphNode_Comment::GetIconAndTint

Source/Editor/UnrealEd/Public/EdGraphNode_Comment.h, строка 102 · prototype

```
FSlateIcon UEdGraphNode_Comment::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123867)

<a id="sym-1137594"></a>

## UEdGraphNode_Comment::AddNodeUnderComment

Source/Editor/UnrealEd/Public/EdGraphNode_Comment.h, строка 106 · prototype

```
void UEdGraphNode_Comment::AddNodeUnderComment(UObject * Object)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123872)

Комментарий исходника

```
Add a node that will be dragged when this comment is dragged
```

<a id="sym-1137595"></a>

## UEdGraphNode_Comment::ClearNodesUnderComment

Source/Editor/UnrealEd/Public/EdGraphNode_Comment.h, строка 109 · prototype

```
void UEdGraphNode_Comment::ClearNodesUnderComment()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123873)

Комментарий исходника

```
Clear all of the nodes which are currently being dragged with this comment
```

<a id="sym-1137596"></a>

## UEdGraphNode_Comment::SetBounds

Source/Editor/UnrealEd/Public/EdGraphNode_Comment.h, строка 112 · prototype

```
void UEdGraphNode_Comment::SetBounds(const class FSlateRect & Rect)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123874)

Комментарий исходника

```
Set the Bounds for the comment node
```

<a id="sym-1137597"></a>

## UEdGraphNode_Comment::GetNodesUnderComment

Source/Editor/UnrealEd/Public/EdGraphNode_Comment.h, строка 115 · prototype

```
const FCommentNodeSet & UEdGraphNode_Comment::GetNodesUnderComment() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123875)

Комментарий исходника

```
Return the set of nodes underneath the comment
```

<a id="sym-1137598"></a>

## UEdGraphNode_Comment::GetFontSize

Source/Editor/UnrealEd/Public/EdGraphNode_Comment.h, строка 118 · function

```
int32 UEdGraphNode_Comment::GetFontSize() const
```

AST · строки 118–118

```
118 Возвращает FontSize
```

<a id="sym-1137599"></a>

## UEdGraphNode_Comment::SetSelectionState

Source/Editor/UnrealEd/Public/EdGraphNode_Comment.h, строка 122 · prototype

```
void UEdGraphNode_Comment::SetSelectionState(const ESelectionState InSelectionState)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123879)

<a id="sym-1137600"></a>

## FEdGraphToken::Create

Source/Editor/UnrealEd/Public/EdGraphToken.h, строка 24 · prototype

```
void FEdGraphToken::Create(const UObject * InObject,FCompilerResultsLog * Log,FTokenizedMessage & OutMessage,TArray<UEdGraphNode * > & OutSourceNodes)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123880)

Комментарий исходника

```
Factory method, tokens can only be constructed as shared refs
```

<a id="sym-1137601"></a>

## FEdGraphToken::Create

Source/Editor/UnrealEd/Public/EdGraphToken.h, строка 25 · prototype

```
void FEdGraphToken::Create(const UEdGraphPin * InPin,FCompilerResultsLog * Log,FTokenizedMessage & OutMessage,TArray<UEdGraphNode * > & OutSourceNodes)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123881)

<a id="sym-1137602"></a>

## FEdGraphToken::Create

Source/Editor/UnrealEd/Public/EdGraphToken.h, строка 26 · prototype

```
void FEdGraphToken::Create(const TCHAR * String,FCompilerResultsLog * Log,FTokenizedMessage & OutMessage,TArray<UEdGraphNode * > & OutSourceNodes)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123882)

<a id="sym-1137603"></a>

## FEdGraphToken::Create

Source/Editor/UnrealEd/Public/EdGraphToken.h, строка 27 · prototype

```
void FEdGraphToken::Create(const FField * InField,FCompilerResultsLog * Log,FTokenizedMessage & OutMessage,TArray<UEdGraphNode * > & OutSourceNodes)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123883)

<a id="sym-1137604"></a>

## FEdGraphToken::GetType

Source/Editor/UnrealEd/Public/EdGraphToken.h, строка 30 · function

```
EMessageToken::Type FEdGraphToken::GetType() const
```

AST · строки 30–33

```
32 Возвращает EMessageToken::EdGraph
```

<a id="sym-1137605"></a>

## FEdGraphToken::GetPin

Source/Editor/UnrealEd/Public/EdGraphToken.h, строка 35 · prototype

```
const UEdGraphPin * FEdGraphToken::GetPin() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123884)

<a id="sym-1137606"></a>

## FEdGraphToken::GetGraphObject

Source/Editor/UnrealEd/Public/EdGraphToken.h, строка 36 · prototype

```
const UObject * FEdGraphToken::GetGraphObject() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123885)

<a id="sym-1137607"></a>

## FEdGraphToken::FEdGraphToken

Source/Editor/UnrealEd/Public/EdGraphToken.h, строка 40 · prototype

```
FEdGraphToken::FEdGraphToken(const UObject * InObject,const UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123886)

Комментарий исходника

```
Private constructor
```

<a id="sym-1137608"></a>

## FEdGraphToken::CreateInternal

Source/Editor/UnrealEd/Public/EdGraphToken.h, строка 42 · prototype

```
void FEdGraphToken::CreateInternal(const UObject * InObject,FCompilerResultsLog * Log,FTokenizedMessage & OutMessage,TArray<UEdGraphNode * > & OutSourceNodes,const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123887)

Комментарий исходника

```
Helper to facilitate code reuse between ::Create overloads
```

<a id="sym-1137609"></a>

## FGraphPanelNodeFactory::~FGraphPanelNodeFactory

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 31 · prototype

```
FGraphPanelNodeFactory::~FGraphPanelNodeFactory()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1137610"></a>

## FGraphPanelNodeFactory::CreateNode

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 32 · function

```
TSharedPtr<class SGraphNode> FGraphPanelNodeFactory::CreateNode(class UEdGraphNode * Node) const
```

AST · строки 32–32

```
32 Возвращает NULL
```

<a id="sym-1137611"></a>

## FGraphPanelPinFactory::~FGraphPanelPinFactory

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 40 · prototype

```
FGraphPanelPinFactory::~FGraphPanelPinFactory()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1137612"></a>

## FGraphPanelPinFactory::CreatePin

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 41 · function

```
TSharedPtr<class SGraphPin> FGraphPanelPinFactory::CreatePin(class UEdGraphPin * Pin) const
```

AST · строки 41–41

```
41 Возвращает NULL
```

<a id="sym-1137613"></a>

## FGraphPanelPinConnectionFactory::~FGraphPanelPinConnectionFactory

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 49 · prototype

```
FGraphPanelPinConnectionFactory::~FGraphPanelPinConnectionFactory()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1137614"></a>

## FGraphPanelPinConnectionFactory::CreateConnectionPolicy

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 50 · function

```
class:FConnectionDrawingPolicy * FGraphPanelPinConnectionFactory::CreateConnectionPolicy(const class UEdGraphSchema * Schema,int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const class FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 50–50

```
50 Возвращает nullptr
```

<a id="sym-1137615"></a>

## FEdGraphUtilities::RegisterVisualNodeFactory

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 58 · prototype

```
void FEdGraphUtilities::RegisterVisualNodeFactory(TSharedPtr<FGraphPanelNodeFactory> NewFactory)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123914)

<a id="sym-1137616"></a>

## FEdGraphUtilities::UnregisterVisualNodeFactory

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 59 · prototype

```
void FEdGraphUtilities::UnregisterVisualNodeFactory(TSharedPtr<FGraphPanelNodeFactory> OldFactory)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123915)

<a id="sym-1137617"></a>

## FEdGraphUtilities::RegisterVisualPinFactory

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 61 · prototype

```
void FEdGraphUtilities::RegisterVisualPinFactory(TSharedPtr<FGraphPanelPinFactory> NewFactory)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123916)

<a id="sym-1137618"></a>

## FEdGraphUtilities::UnregisterVisualPinFactory

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 62 · prototype

```
void FEdGraphUtilities::UnregisterVisualPinFactory(TSharedPtr<FGraphPanelPinFactory> OldFactory)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123917)

<a id="sym-1137619"></a>

## FEdGraphUtilities::RegisterVisualPinConnectionFactory

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 64 · prototype

```
void FEdGraphUtilities::RegisterVisualPinConnectionFactory(TSharedPtr<FGraphPanelPinConnectionFactory> NewFactory)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123918)

<a id="sym-1137620"></a>

## FEdGraphUtilities::UnregisterVisualPinConnectionFactory

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 65 · prototype

```
void FEdGraphUtilities::UnregisterVisualPinConnectionFactory(TSharedPtr<FGraphPanelPinConnectionFactory> OldFactory)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123919)

<a id="sym-1137621"></a>

## FEdGraphUtilities::PostProcessPastedNodes

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 68 · prototype

```
void FEdGraphUtilities::PostProcessPastedNodes(TSet<class UEdGraphNode * > & SpawnedNodes)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123893)

Комментарий исходника

```
After pasting nodes, need to perform some fixup for pins etc.
```

<a id="sym-1137622"></a>

## FEdGraphUtilities::GetNetFromPin

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 71 · prototype

```
UEdGraphPin * FEdGraphUtilities::GetNetFromPin(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123894)

Комментарий исходника

```
Finds the net associated with a particular pin
```

<a id="sym-1137623"></a>

## FEdGraphUtilities::CloneGraph

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 77 · prototype

```
UEdGraph * FEdGraphUtilities::CloneGraph(UEdGraph * Source,UObject * NewOuter,FCompilerResultsLog * MessageLog=NULL,bool bCloningForCompile=false)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123895)

Комментарий исходника

```
Clones (deep copies) a UEdGraph, including all of it's nodes and pins and their links, maintaining a mapping from the clone to the source nodes (even across multiple clonings) 
A NewOuter of NULL indicates the transient package
```

<a id="sym-1137624"></a>

## FEdGraphUtilities::CloneAndMergeGraphIn

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 92 · prototype

```
void FEdGraphUtilities::CloneAndMergeGraphIn(UEdGraph * MergeTarget,UEdGraph * SourceGraph,FCompilerResultsLog & MessageLog,bool bRequireSchemaMatch,bool bInIsCompiling=false,TArray<UEdGraphNode * > * OutClonedNodes=NULL)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123896)

Комментарий исходника

```
Clones the content from SourceGraph and merges it into MergeTarget;
including merging/flattening all of the children from the SourceGraph into MergeTarget

Also optionally populates *OutClonedNodes with the list of cloned objects.

@param MergeTarget				The graph to merge the source graph into
@param SourceGraph				Graph to merge from
@param MessageLog				MessageLog to report errors and warnings to
@param bRequireSchemaMatch		TRUE if the graphs must have the same schema for the merge to occur
@param OutClonedNodes			Will populate with a full list of cloned nodes if provided
@param bInIsCompiling			TRUE if the function is being called during compilation, this will eliminate some nodes that will not be compiled
```

<a id="sym-1137625"></a>

## FEdGraphUtilities::MergeChildrenGraphsIn

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 98 · prototype

```
void FEdGraphUtilities::MergeChildrenGraphsIn(UEdGraph * MergeTarget,UEdGraph * ParentGraph,bool bRequireSchemaMatch,bool bInIsCompiling=false,FCompilerResultsLog * MessageLog=nullptr)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123897)

Комментарий исходника

```
Moves the contents of all of the children graphs of ParentGraph (recursively) into the MergeTarget graph.
This does not clone, it's destructive to the ParentGraph
```

<a id="sym-1137626"></a>

## FEdGraphUtilities::RenameGraphCloseToName

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 101 · prototype

```
void FEdGraphUtilities::RenameGraphCloseToName(UEdGraph * Graph,const FString & BaseName,int32 StartIndex=1)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123898)

Комментарий исходника

```
Tries to rename the graph to have a name similar to BaseName
```

<a id="sym-1137627"></a>

## FEdGraphUtilities::RenameGraphToNameOrCloseToName

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 102 · prototype

```
void FEdGraphUtilities::RenameGraphToNameOrCloseToName(UEdGraph * Graph,const FString & DesiredName)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123899)

<a id="sym-1137628"></a>

## FEdGraphUtilities::ExportNodesToText

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 110 · prototype

```
void FEdGraphUtilities::ExportNodesToText(TSet<UObject * > NodesToExport,FString & ExportedText)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123900)

Комментарий исходника

```
Exports a set of nodes to text

@param	NodesToExport		Set of nodes to export, all nodes must be in the same graph
@param	[out] ExportedText	The text representation will be stored here
```

<a id="sym-1137629"></a>

## FEdGraphUtilities::ImportNodesFromText

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 119 · prototype

```
void FEdGraphUtilities::ImportNodesFromText(UEdGraph * DestinationGraph,const FString & TextToImport,TSet<UEdGraphNode * > & ImportedNodeSet)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123901)

Комментарий исходника

```
Imports a set of previously exported nodes into a graph

@param	DestinationGraph		The target graph to place the imported nodes in
@param	TextToImport			The text representation of the nodes to import
@param	[out] ImportedNodeSet	The set of nodes that were imported
```

<a id="sym-1137630"></a>

## FEdGraphUtilities::CanImportNodesFromText

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 127 · prototype

```
bool FEdGraphUtilities::CanImportNodesFromText(const UEdGraph * DestinationGraph,const FString & TextToImport)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123902)

Комментарий исходника

```
Can we import nodes from this text ?

@param	DestinationGraph		The target graph to place the imported nodes in
@param	TextToImport			The text representation of the nodes to import
```

<a id="sym-1137631"></a>

## FEdGraphUtilities::CalculateApproximateNodeBoundaries

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 130 · prototype

```
FIntRect FEdGraphUtilities::CalculateApproximateNodeBoundaries(const TArray<UEdGraphNode * > & Nodes)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123903)

Комментарий исходника

```
Calculates an approximate bounding box for the specified nodes
```

<a id="sym-1137632"></a>

## FEdGraphUtilities::CopyCommonState

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 133 · prototype

```
void FEdGraphUtilities::CopyCommonState(UEdGraphNode * OldNode,UEdGraphNode * NewNode)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123904)

Комментарий исходника

```
Copy Common State of data from OldNode to NewNode *
```

<a id="sym-1137633"></a>

## FEdGraphUtilities::FNodeVisitor::TouchNode

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 139 · function

```
void FEdGraphUtilities::FNodeVisitor::TouchNode(UEdGraphNode * Node)
```

AST · строки 139–141

```
140 Пустое тело функции.
```

<a id="sym-1137634"></a>

## FEdGraphUtilities::FNodeVisitor::TraverseNodes

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 143 · prototype

```
void FEdGraphUtilities::FNodeVisitor::TraverseNodes(UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123923)

<a id="sym-1137635"></a>

## FEdGraphUtilities::IsSetParam

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 147 · prototype

```
bool FEdGraphUtilities::IsSetParam(const UFunction * Function,const FName ParameterName)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123905)

Комментарий исходника

```
returns true if the ParameterName is marked as a SetParam in the relevant Function
```

<a id="sym-1137636"></a>

## FEdGraphUtilities::IsMapParam

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 150 · prototype

```
bool FEdGraphUtilities::IsMapParam(const UFunction * Function,const FName ParameterName)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123906)

Комментарий исходника

```
returns true if the ParameterName is marked as a MapParam, MapKeyParam, or MapValueParam in the relevant Function
```

<a id="sym-1137637"></a>

## FEdGraphUtilities::IsArrayDependentParam

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 153 · prototype

```
bool FEdGraphUtilities::IsArrayDependentParam(const UFunction * Function,const FName ParameterName)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123908)

Комментарий исходника

```
returns true if the ParameterName is marked as ArrayTypeDependentParams
```

<a id="sym-1137638"></a>

## FEdGraphUtilities::IsDynamicContainerParam

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 156 · prototype

```
bool FEdGraphUtilities::IsDynamicContainerParam(const UFunction * Function,const FName ParameterName)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123909)

Комментарий исходника

```
returns true if the ParamaterName is marked as a Set, Map, or array param in the relevant function
```

<a id="sym-1137639"></a>

## FEdGraphUtilities::FindArrayParamPin

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 159 · prototype

```
UEdGraphPin * FEdGraphUtilities::FindArrayParamPin(const UFunction * Function,const UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123910)

Комментарий исходника

```
returns the first pin marked as an ArrayParam, usually returning nullptr
```

<a id="sym-1137640"></a>

## FEdGraphUtilities::FindSetParamPin

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 162 · prototype

```
UEdGraphPin * FEdGraphUtilities::FindSetParamPin(const UFunction * Function,const UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123911)

Комментарий исходника

```
returns the first pin marked as an SetParam, usually returning nullptr
```

<a id="sym-1137641"></a>

## FEdGraphUtilities::FindMapParamPin

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 165 · prototype

```
UEdGraphPin * FEdGraphUtilities::FindMapParamPin(const UFunction * Function,const UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123912)

Комментарий исходника

```
returns the first pin marked as an MapParam, usually returning nullptr
```

<a id="sym-1137642"></a>

## FEdGraphUtilities::FindPinFromMetaData

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 168 · prototype

```
UEdGraphPin * FEdGraphUtilities::FindPinFromMetaData(const UFunction * Function,const UEdGraphNode * Node,FName MetaData)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123913)

Комментарий исходника

```
returns the first pin referred to in a , and | delineated list of pin names
```

<a id="sym-1137643"></a>

## FEdGraphUtilities::GetPinConnectionMap

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 176 · prototype

```
void FEdGraphUtilities::GetPinConnectionMap(const UEdGraphNode * Node,TMap<FString,TSet<UEdGraphPin * >> & OutPinConnections)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123921)

Комментарий исходника

```
Output a map of pin names to a set of connections given a function entry pin

@param Node				The entry pin to gather connections from
@param OutPinConnections	Output map of connection data
```

<a id="sym-1137644"></a>

## FEdGraphUtilities::ReconnectPinMap

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 184 · prototype

```
void FEdGraphUtilities::ReconnectPinMap(UEdGraphNode * Node,const TMap<FString,TSet<UEdGraphPin * >> & PinConnections)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123922)

Комментарий исходника

```
Reconnect the pin map to the given node

@param Node				The node to connect pins to
@param PinConnections		Map of pin connections to set
```

<a id="sym-1137645"></a>

## FEdGraphUtilities::CopyPinDefaults

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 187 · prototype

```
void FEdGraphUtilities::CopyPinDefaults(const UEdGraphNode * NodeFrom,UEdGraphNode * NodeTo)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123920)

Комментарий исходника

```
Copy pin default values between nodes for any pins with matching names
```

<a id="sym-1137646"></a>

## FEdGraphUtilities::FEdGraphUtilities

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 196 · function

```
FEdGraphUtilities::FEdGraphUtilities()
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-1137647"></a>

## FWeakGraphPinPtr::FWeakGraphPinPtr

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 205 · function

```
FWeakGraphPinPtr::FWeakGraphPinPtr()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает Reset()
```

<a id="sym-1137648"></a>

## FWeakGraphPinPtr::FWeakGraphPinPtr

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 211 · function

```
FWeakGraphPinPtr::FWeakGraphPinPtr(const FWeakGraphPinPtr & OtherPinPtr)
```

AST · строки 211–214

```
213 Записывает в (*this) значение OtherPinPtr
```

<a id="sym-1137649"></a>

## FWeakGraphPinPtr::FWeakGraphPinPtr

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 217 · function

```
FWeakGraphPinPtr::FWeakGraphPinPtr(const class UEdGraphPin * Pin)
```

AST · строки 217–220

```
219 Записывает в (*this) значение Pin
```

<a id="sym-1137650"></a>

## FWeakGraphPinPtr::Reset

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 223 · function

```
void FWeakGraphPinPtr::Reset()
```

AST · строки 223–228

```
225 Записывает в PinName значение TEXT("")
226 Записывает в PinReference значение FEdGraphPinReference()
227 Вызывает NodeObjectPtr.Reset()
```

<a id="sym-1137651"></a>

## FWeakGraphPinPtr::operator =

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 231 · function

```
void FWeakGraphPinPtr::operator =(const FWeakGraphPinPtr & OtherPinPtr)
```

AST · строки 231–236

```
233 Записывает в PinName значение OtherPinPtr.PinName
234 Записывает в PinReference значение OtherPinPtr.PinReference
235 Записывает в NodeObjectPtr значение OtherPinPtr.NodeObjectPtr
```

<a id="sym-1137652"></a>

## FWeakGraphPinPtr::operator =

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 239 · prototype

```
void FWeakGraphPinPtr::operator =(const class UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123924)

Комментарий исходника

```
Assign from a UEdGraphPin object pointer
```

<a id="sym-1137653"></a>

## FWeakGraphPinPtr::operator ==

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 242 · function

```
bool FWeakGraphPinPtr::operator ==(const FWeakGraphPinPtr & OtherPinPtr) const
```

AST · строки 242–247

```
244 Возвращает PinName == OtherPinPtr.PinName && PinReference == OtherPinPtr.PinReference && NodeObjectPtr == OtherPinPtr.NodeObjectPtr
```

<a id="sym-1137654"></a>

## FWeakGraphPinPtr::operator !=

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 250 · function

```
bool FWeakGraphPinPtr::operator !=(const FWeakGraphPinPtr & OtherPinPtr) const
```

AST · строки 250–255

```
252 Возвращает PinName != OtherPinPtr.PinName || PinReference.Get() != OtherPinPtr.PinReference.Get() || NodeObjectPtr != OtherPinPtr.NodeObjectPtr
```

<a id="sym-1137655"></a>

## FWeakGraphPinPtr::Get

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 258 · prototype

```
class:UEdGraphPin * FWeakGraphPinPtr::Get()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123925)

Комментарий исходника

```
Method to obtain the actual object reference from the weak pointer. Will attempt to fix up the pin object reference if it's no longer valid, otherwise returns NULL
```

<a id="sym-1137656"></a>

## FWeakGraphPinPtr::operator class UEdGraphPin*

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 261 · function

```
FWeakGraphPinPtr::operator class UEdGraphPin*()
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 261–264

```
263 Возвращает Get()
```

<a id="sym-1137657"></a>

## FWeakGraphPinPtr::operator ->

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 267 · function

```
class:UEdGraphPin * FWeakGraphPinPtr::operator ->()
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает Get()
```

<a id="sym-1137658"></a>

## FWeakGraphPinPtr::IsValid

Source/Editor/UnrealEd/Public/EdGraphUtilities.h, строка 273 · function

```
bool FWeakGraphPinPtr::IsValid()
```

AST · строки 273–276

```
275 Возвращает Get() != NULL
```

<a id="sym-1137659"></a>

## FEdMode::FEdMode

Source/Editor/UnrealEd/Public/EdMode.h, строка 50 · prototype

```
FEdMode::FEdMode()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123926)

<a id="sym-1137660"></a>

## FEdMode::~FEdMode

Source/Editor/UnrealEd/Public/EdMode.h, строка 51 · prototype

```
FEdMode::~FEdMode()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123927)

<a id="sym-1137661"></a>

## FEdMode::Initialize

Source/Editor/UnrealEd/Public/EdMode.h, строка 53 · function

```
void FEdMode::Initialize()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1137662"></a>

## FEdMode::MouseEnter

Source/Editor/UnrealEd/Public/EdMode.h, строка 55 · prototype

```
bool FEdMode::MouseEnter(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123929)

<a id="sym-1137663"></a>

## FEdMode::MouseLeave

Source/Editor/UnrealEd/Public/EdMode.h, строка 57 · prototype

```
bool FEdMode::MouseLeave(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123930)

<a id="sym-1137664"></a>

## FEdMode::MouseMove

Source/Editor/UnrealEd/Public/EdMode.h, строка 59 · prototype

```
bool FEdMode::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123931)

<a id="sym-1137665"></a>

## FEdMode::ReceivedFocus

Source/Editor/UnrealEd/Public/EdMode.h, строка 61 · prototype

```
bool FEdMode::ReceivedFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123932)

<a id="sym-1137666"></a>

## FEdMode::LostFocus

Source/Editor/UnrealEd/Public/EdMode.h, строка 63 · prototype

```
bool FEdMode::LostFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123933)

<a id="sym-1137667"></a>

## FEdMode::CapturedMouseMove

Source/Editor/UnrealEd/Public/EdMode.h, строка 75 · prototype

```
bool FEdMode::CapturedMouseMove(FEditorViewportClient * InViewportClient,FViewport * InViewport,int32 InMouseX,int32 InMouseY)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123934)

Комментарий исходника

```
Called when the mouse is moved while a window input capture is in effect

@param	InViewportClient	Level editor viewport client that captured the mouse input
@param	InViewport			Viewport that captured the mouse input
@param	InMouseX			New mouse cursor X coordinate
@param	InMouseY			New mouse cursor Y coordinate

@return	true if input was handled
```

<a id="sym-1137668"></a>

## FEdMode::ProcessCapturedMouseMoves

Source/Editor/UnrealEd/Public/EdMode.h, строка 78 · function

```
bool FEdMode::ProcessCapturedMouseMoves(FEditorViewportClient * InViewportClient,FViewport * InViewport,const TArrayView<FIntPoint> & CapturedMouseMoves)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–78

```
78 Возвращает false
```

<a id="sym-1137669"></a>

## FEdMode::InputKey

Source/Editor/UnrealEd/Public/EdMode.h, строка 80 · prototype

```
bool FEdMode::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123935)

<a id="sym-1137670"></a>

## FEdMode::InputAxis

Source/Editor/UnrealEd/Public/EdMode.h, строка 81 · prototype

```
bool FEdMode::InputAxis(FEditorViewportClient * InViewportClient,FViewport * Viewport,int32 ControllerId,FKey Key,float Delta,float DeltaTime)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123936)

<a id="sym-1137671"></a>

## FEdMode::InputDelta

Source/Editor/UnrealEd/Public/EdMode.h, строка 82 · prototype

```
bool FEdMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123937)

<a id="sym-1137672"></a>

## FEdMode::StartTracking

Source/Editor/UnrealEd/Public/EdMode.h, строка 83 · prototype

```
bool FEdMode::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123958)

<a id="sym-1137673"></a>

## FEdMode::EndTracking

Source/Editor/UnrealEd/Public/EdMode.h, строка 84 · prototype

```
bool FEdMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123959)

<a id="sym-1137674"></a>

## FEdMode::GetActionEditDuplicate

Source/Editor/UnrealEd/Public/EdMode.h, строка 86 · function

```
EEditAction::Type FEdMode::GetActionEditDuplicate()
```

AST · строки 86–86

```
86 Возвращает EEditAction::Skip
```

<a id="sym-1137675"></a>

## FEdMode::GetActionEditDelete

Source/Editor/UnrealEd/Public/EdMode.h, строка 87 · function

```
EEditAction::Type FEdMode::GetActionEditDelete()
```

AST · строки 87–87

```
87 Возвращает EEditAction::Skip
```

<a id="sym-1137676"></a>

## FEdMode::GetActionEditCut

Source/Editor/UnrealEd/Public/EdMode.h, строка 88 · function

```
EEditAction::Type FEdMode::GetActionEditCut()
```

AST · строки 88–88

```
88 Возвращает EEditAction::Skip
```

<a id="sym-1137677"></a>

## FEdMode::GetActionEditCopy

Source/Editor/UnrealEd/Public/EdMode.h, строка 89 · function

```
EEditAction::Type FEdMode::GetActionEditCopy()
```

AST · строки 89–89

```
89 Возвращает EEditAction::Skip
```

<a id="sym-1137678"></a>

## FEdMode::GetActionEditPaste

Source/Editor/UnrealEd/Public/EdMode.h, строка 90 · function

```
EEditAction::Type FEdMode::GetActionEditPaste()
```

AST · строки 90–90

```
90 Возвращает EEditAction::Skip
```

<a id="sym-1137679"></a>

## FEdMode::GetActionDragDuplicate

Source/Editor/UnrealEd/Public/EdMode.h, строка 91 · function

```
EEditAction::Type FEdMode::GetActionDragDuplicate()
```

Возвращает результат GetActionEditDuplicate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает GetActionEditDuplicate()
```

<a id="sym-1137680"></a>

## FEdMode::ProcessEditDuplicate

Source/Editor/UnrealEd/Public/EdMode.h, строка 92 · function

```
bool FEdMode::ProcessEditDuplicate()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–92

```
92 Возвращает false
```

<a id="sym-1137681"></a>

## FEdMode::ProcessEditDelete

Source/Editor/UnrealEd/Public/EdMode.h, строка 93 · function

```
bool FEdMode::ProcessEditDelete()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 93–93

```
93 Возвращает false
```

<a id="sym-1137682"></a>

## FEdMode::ProcessEditCut

Source/Editor/UnrealEd/Public/EdMode.h, строка 94 · function

```
bool FEdMode::ProcessEditCut()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 94–94

```
94 Возвращает false
```

<a id="sym-1137683"></a>

## FEdMode::ProcessEditCopy

Source/Editor/UnrealEd/Public/EdMode.h, строка 95 · function

```
bool FEdMode::ProcessEditCopy()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 95–95

```
95 Возвращает false
```

<a id="sym-1137684"></a>

## FEdMode::ProcessEditPaste

Source/Editor/UnrealEd/Public/EdMode.h, строка 96 · function

```
bool FEdMode::ProcessEditPaste()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–96

```
96 Возвращает false
```

<a id="sym-1137685"></a>

## FEdMode::BeginTransform

Source/Editor/UnrealEd/Public/EdMode.h, строка 98 · function

```
bool FEdMode::BeginTransform(const FGizmoState & InState)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–98

```
98 Возвращает false
```

<a id="sym-1137686"></a>

## FEdMode::EndTransform

Source/Editor/UnrealEd/Public/EdMode.h, строка 99 · function

```
bool FEdMode::EndTransform(const FGizmoState & InState)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 99–99

```
99 Возвращает false
```

<a id="sym-1137687"></a>

## FEdMode::Tick

Source/Editor/UnrealEd/Public/EdMode.h, строка 101 · prototype

```
void FEdMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123944)

<a id="sym-1137688"></a>

## FEdMode::IsCompatibleWith

Source/Editor/UnrealEd/Public/EdMode.h, строка 103 · function

```
bool FEdMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 103–103

```
103 Возвращает false
```

<a id="sym-1137689"></a>

## FEdMode::ActorMoveNotify

Source/Editor/UnrealEd/Public/EdMode.h, строка 104 · function

```
void FEdMode::ActorMoveNotify()
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1137690"></a>

## FEdMode::ActorsDuplicatedNotify

Source/Editor/UnrealEd/Public/EdMode.h, строка 105 · function

```
void FEdMode::ActorsDuplicatedNotify(TArray<AActor * > & PreDuplicateSelection,TArray<AActor * > & PostDuplicateSelection,bool bOffsetLocations)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-1137691"></a>

## FEdMode::ActorPropChangeNotify

Source/Editor/UnrealEd/Public/EdMode.h, строка 106 · function

```
void FEdMode::ActorPropChangeNotify()
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1137692"></a>

## FEdMode::MapChangeNotify

Source/Editor/UnrealEd/Public/EdMode.h, строка 107 · function

```
void FEdMode::MapChangeNotify()
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-1137693"></a>

## FEdMode::DisallowMouseDeltaTracking

Source/Editor/UnrealEd/Public/EdMode.h, строка 110 · function

```
bool FEdMode::DisallowMouseDeltaTracking() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 110–110

```
110 Возвращает false
```

<a id="sym-1137694"></a>

## FEdMode::GetPivotForOrbit

Source/Editor/UnrealEd/Public/EdMode.h, строка 117 · function

```
bool FEdMode::GetPivotForOrbit(FVector & OutPivot) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 117–117

```
117 Возвращает false
```

<a id="sym-1137695"></a>

## FEdMode::GetCursor

Source/Editor/UnrealEd/Public/EdMode.h, строка 123 · function

```
bool FEdMode::GetCursor(EMouseCursor::Type & OutCursor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 123–123

```
123 Возвращает false
```

<a id="sym-1137696"></a>

## FEdMode::GetOverrideCursorVisibility

Source/Editor/UnrealEd/Public/EdMode.h, строка 126 · function

```
bool FEdMode::GetOverrideCursorVisibility(bool & bWantsOverride,bool & bHardwareCursorVisible,bool bSoftwareCursorVisible) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 126–126

```
126 Возвращает false
```

<a id="sym-1137697"></a>

## FEdMode::PreConvertMouseMovement

Source/Editor/UnrealEd/Public/EdMode.h, строка 129 · function

```
bool FEdMode::PreConvertMouseMovement(FEditorViewportClient * InViewportClient)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 129–129

```
129 Возвращает false
```

<a id="sym-1137698"></a>

## FEdMode::PostConvertMouseMovement

Source/Editor/UnrealEd/Public/EdMode.h, строка 132 · function

```
bool FEdMode::PostConvertMouseMovement(FEditorViewportClient * InViewportClient)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 132–132

```
132 Возвращает false
```

<a id="sym-1137699"></a>

## FEdMode::ShouldDrawBrushWireframe

Source/Editor/UnrealEd/Public/EdMode.h, строка 134 · function

```
bool FEdMode::ShouldDrawBrushWireframe(AActor * InActor) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 134–134

```
134 Возвращает true
```

<a id="sym-1137700"></a>

## FEdMode::IsSnapRotationEnabled

Source/Editor/UnrealEd/Public/EdMode.h, строка 137 · prototype

```
bool FEdMode::IsSnapRotationEnabled()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123960)

Комментарий исходника

```
If Rotation Snap should be enabled for this mode
```

<a id="sym-1137701"></a>

## FEdMode::SnapRotatorToGridOverride

Source/Editor/UnrealEd/Public/EdMode.h, строка 144 · function

```
bool FEdMode::SnapRotatorToGridOverride(FRotator & Rotation)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 144–144

```
144 Возвращает false
```

<a id="sym-1137702"></a>

## FEdMode::UpdateInternalData

Source/Editor/UnrealEd/Public/EdMode.h, строка 145 · function

```
void FEdMode::UpdateInternalData()
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-1137703"></a>

## FEdMode::AddReferencedObjects

Source/Editor/UnrealEd/Public/EdMode.h, строка 147 · function

```
void FEdMode::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-1137704"></a>

## FEdMode::GetReferencerName

Source/Editor/UnrealEd/Public/EdMode.h, строка 148 · function

```
FString FEdMode::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FEdMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает TEXT("FEdMode")
```

<a id="sym-1137705"></a>

## FEdMode::Enter

Source/Editor/UnrealEd/Public/EdMode.h, строка 153 · prototype

```
void FEdMode::Enter()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123946)

<a id="sym-1137706"></a>

## FEdMode::Exit

Source/Editor/UnrealEd/Public/EdMode.h, строка 154 · prototype

```
void FEdMode::Exit()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123947)

<a id="sym-1137707"></a>

## FEdMode::GetVertexTexture

Source/Editor/UnrealEd/Public/EdMode.h, строка 155 · prototype

```
UTexture2D * FEdMode::GetVertexTexture()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123948)

<a id="sym-1137708"></a>

## FEdMode::UsesTransformWidget

Source/Editor/UnrealEd/Public/EdMode.h, строка 161 · prototype

```
bool FEdMode::UsesTransformWidget() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123938)

Комментарий исходника

```
Lets each tool determine if it wants to use the editor widget or not.  If the tool doesn't want to use it,
it will be fed raw mouse delta information (not snapped or altered in any way).
```

<a id="sym-1137709"></a>

## FEdMode::UsesTransformWidget

Source/Editor/UnrealEd/Public/EdMode.h, строка 162 · prototype

```
bool FEdMode::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123939)

<a id="sym-1137710"></a>

## FEdMode::UsesPropertyWidgets

Source/Editor/UnrealEd/Public/EdMode.h, строка 163 · prototype

```
bool FEdMode::UsesPropertyWidgets() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123940)

<a id="sym-1137711"></a>

## FEdMode::PostUndo

Source/Editor/UnrealEd/Public/EdMode.h, строка 165 · function

```
void FEdMode::PostUndo()
```

AST · строки 165–165

```
165 Пустое тело функции.
```

<a id="sym-1137712"></a>

## FEdMode::CanAutoSave

Source/Editor/UnrealEd/Public/EdMode.h, строка 171 · function

```
bool FEdMode::CanAutoSave() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 171–171

```
171 Возвращает true
```

<a id="sym-1137713"></a>

## FEdMode::BoxSelect

Source/Editor/UnrealEd/Public/EdMode.h, строка 179 · prototype

```
bool FEdMode::BoxSelect(FBox & InBox,bool InSelect=true)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123941)

Комментарий исходника

```
Lets each mode/tool handle box selection in its own way.

@param	InBox	The selection box to use, in worldspace coordinates.
@return		true if something was selected/deselected, false otherwise.
```

<a id="sym-1137714"></a>

## FEdMode::FrustumSelect

Source/Editor/UnrealEd/Public/EdMode.h, строка 187 · prototype

```
bool FEdMode::FrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,bool InSelect=true)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123942)

Комментарий исходника

```
Lets each mode/tool handle frustum selection in its own way.

@param	InFrustum	The selection box to use, in worldspace coordinates.
@return	true if something was selected/deselected, false otherwise.
```

<a id="sym-1137715"></a>

## FEdMode::SelectNone

Source/Editor/UnrealEd/Public/EdMode.h, строка 189 · prototype

```
void FEdMode::SelectNone()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123943)

<a id="sym-1137716"></a>

## FEdMode::SelectionChanged

Source/Editor/UnrealEd/Public/EdMode.h, строка 190 · function

```
void FEdMode::SelectionChanged()
```

AST · строки 190–190

```
190 Пустое тело функции.
```

<a id="sym-1137717"></a>

## FEdMode::HandleClick

Source/Editor/UnrealEd/Public/EdMode.h, строка 192 · prototype

```
bool FEdMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123945)

<a id="sym-1137718"></a>

## FEdMode::ComputeBoundingBoxForViewportFocus

Source/Editor/UnrealEd/Public/EdMode.h, строка 202 · function

```
bool FEdMode::ComputeBoundingBoxForViewportFocus(AActor * Actor,UPrimitiveComponent * PrimitiveComponent,FBox & InOutBox) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 202–202

```
202 Возвращает false
```

<a id="sym-1137719"></a>

## FEdMode::Select

Source/Editor/UnrealEd/Public/EdMode.h, строка 205 · function

```
bool FEdMode::Select(AActor * InActor,bool bInSelected)
```

AST · строки 205–205

```
205 Возвращает 0
```

<a id="sym-1137720"></a>

## FEdMode::IsSelectionAllowed

Source/Editor/UnrealEd/Public/EdMode.h, строка 208 · function

```
bool FEdMode::IsSelectionAllowed(AActor * InActor,bool bInSelection) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 208–208

```
208 Возвращает true
```

<a id="sym-1137721"></a>

## FEdMode::GetID

Source/Editor/UnrealEd/Public/EdMode.h, строка 211 · function

```
FEditorModeID FEdMode::GetID() const
```

AST · строки 211–211

```
211 Возвращает Info.ID
```

<a id="sym-1137722"></a>

## FEdMode::GetModeInfo

Source/Editor/UnrealEd/Public/EdMode.h, строка 214 · function

```
const FEditorModeInfo & FEdMode::GetModeInfo() const
```

Границы Ctags · строки 214–214

```
214 Возвращает Info
```

<a id="sym-1137723"></a>

## FEdMode::SetCurrentTool

Source/Editor/UnrealEd/Public/EdMode.h, строка 218 · prototype

```
void FEdMode::SetCurrentTool(EModeTools InID)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123949)

<a id="sym-1137724"></a>

## FEdMode::SetCurrentTool

Source/Editor/UnrealEd/Public/EdMode.h, строка 219 · prototype

```
void FEdMode::SetCurrentTool(FModeTool * InModeTool)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123950)

<a id="sym-1137725"></a>

## FEdMode::FindTool

Source/Editor/UnrealEd/Public/EdMode.h, строка 220 · prototype

```
FModeTool * FEdMode::FindTool(EModeTools InID)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123951)

<a id="sym-1137726"></a>

## FEdMode::GetTools

Source/Editor/UnrealEd/Public/EdMode.h, строка 222 · function

```
const TArray<FModeTool * > & FEdMode::GetTools() const
```

Границы Ctags · строки 222–222

```
222 Возвращает Tools
```

<a id="sym-1137727"></a>

## FEdMode::CurrentToolChanged

Source/Editor/UnrealEd/Public/EdMode.h, строка 224 · function

```
void FEdMode::CurrentToolChanged()
```

AST · строки 224–224

```
224 Пустое тело функции.
```

<a id="sym-1137728"></a>

## FEdMode::GetCurrentTool

Source/Editor/UnrealEd/Public/EdMode.h, строка 228 · function

```
FModeTool * FEdMode::GetCurrentTool()
```

AST · строки 228–228

```
228 Возвращает CurrentTool
```

<a id="sym-1137729"></a>

## FEdMode::GetCurrentTool

Source/Editor/UnrealEd/Public/EdMode.h, строка 229 · function

```
const FModeTool * FEdMode::GetCurrentTool() const
```

AST · строки 229–229

```
229 Возвращает CurrentTool
```

<a id="sym-1137730"></a>

## FEdMode::Render

Source/Editor/UnrealEd/Public/EdMode.h, строка 235 · prototype

```
void FEdMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123952)

Комментарий исходника

```
Draws translucent polygons on brushes and volumes.
```

<a id="sym-1137731"></a>

## FEdMode::DrawHUD

Source/Editor/UnrealEd/Public/EdMode.h, строка 239 · prototype

```
void FEdMode::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123953)

Комментарий исходника

```
Overlays the editor hud (brushes, drag tools, static mesh vertices, etc*.
```

<a id="sym-1137732"></a>

## FEdMode::HandleDragDuplicate

Source/Editor/UnrealEd/Public/EdMode.h, строка 246 · function

```
bool FEdMode::HandleDragDuplicate()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 246–246

```
246 Возвращает false
```

<a id="sym-1137733"></a>

## FEdMode::UsesToolkits

Source/Editor/UnrealEd/Public/EdMode.h, строка 249 · prototype

```
bool FEdMode::UsesToolkits() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123954)

Комментарий исходника

```
True if this mode uses a toolkit mode (eventually they all should)
```

<a id="sym-1137734"></a>

## FEdMode::GetToolkit

Source/Editor/UnrealEd/Public/EdMode.h, строка 252 · function

```
TSharedPtr<FModeToolkit> FEdMode::GetToolkit()
```

AST · строки 252–252

```
252 Возвращает Toolkit
```

<a id="sym-1137735"></a>

## FEdMode::GetWorld

Source/Editor/UnrealEd/Public/EdMode.h, строка 255 · prototype

```
UWorld * FEdMode::GetWorld() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123955)

Комментарий исходника

```
Returns the world this toolkit is editing
```

<a id="sym-1137736"></a>

## FEdMode::GetModeManager

Source/Editor/UnrealEd/Public/EdMode.h, строка 258 · prototype

```
class:FEditorModeTools * FEdMode::GetModeManager() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123956)

Комментарий исходника

```
Returns the owning mode manager for this mode
```

<a id="sym-1137737"></a>

## FEdMode::BuildModeToolbar

Source/Editor/UnrealEd/Public/EdMode.h, строка 265 · function

```
void FEdMode::BuildModeToolbar(class FToolBarBuilder & ToolbarBuilder)
```

AST · строки 265–265

```
265 Пустое тело функции.
```

<a id="sym-1137738"></a>

## FEdMode::RequestDeletion

Source/Editor/UnrealEd/Public/EdMode.h, строка 277 · prototype

```
void FEdMode::RequestDeletion()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123957)

Комментарий исходника

```
Request that this mode be deleted at the next convenient opportunity (FEditorModeTools::Tick)
```

<a id="sym-1137739"></a>

## FEdMode::OnModeUnregistered

Source/Editor/UnrealEd/Public/EdMode.h, строка 281 · prototype

```
void FEdMode::OnModeUnregistered(FEditorModeID ModeID)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123928)

Комментарий исходника

```
Called whenever a mode type is unregistered
```

<a id="sym-1137740"></a>

## GetEditorResourcesDir

Source/Editor/UnrealEd/Public/Editor.h, строка 41 · prototype

```
const FString GetEditorResourcesDir()
```

Комментарий исходника

```
Returns the path to the engine's editor resources directory (e.g. "/../../Engine/Editor/")
```

<a id="sym-1137741"></a>

## FCanDeleteAssetResult::FCanDeleteAssetResult

Source/Editor/UnrealEd/Public/Editor.h, строка 49 · function

```
FCanDeleteAssetResult::FCanDeleteAssetResult()
```

AST · строки 49–49

```
49 Инициализирует — : bResult(true)
49 Пустое тело функции.
```

<a id="sym-1137742"></a>

## FCanDeleteAssetResult::FCanDeleteAssetResult

Source/Editor/UnrealEd/Public/Editor.h, строка 50 · prototype

```
FCanDeleteAssetResult::FCanDeleteAssetResult(const FCanDeleteAssetResult &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1137743"></a>

## FCanDeleteAssetResult::FCanDeleteAssetResult

Source/Editor/UnrealEd/Public/Editor.h, строка 51 · prototype

```
FCanDeleteAssetResult::FCanDeleteAssetResult(FCanDeleteAssetResult &&)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1137744"></a>

## FCanDeleteAssetResult::Set

Source/Editor/UnrealEd/Public/Editor.h, строка 53 · function

```
void FCanDeleteAssetResult::Set(const bool InValue)
```

AST · строки 53–53

```
53 Обновляет bResult операцией &= с InValue
```

<a id="sym-1137745"></a>

## FCanDeleteAssetResult::Get

Source/Editor/UnrealEd/Public/Editor.h, строка 54 · function

```
bool FCanDeleteAssetResult::Get() const
```

AST · строки 54–54

```
54 Возвращает bResult
```

<a id="sym-1137746"></a>

## FCanLoadMap::FCanLoadMap

Source/Editor/UnrealEd/Public/Editor.h, строка 65 · function

```
FCanLoadMap::FCanLoadMap()
```

AST · строки 65–65

```
65 Инициализирует — : bResult(true)
65 Пустое тело функции.
```

<a id="sym-1137747"></a>

## FCanLoadMap::FCanLoadMap

Source/Editor/UnrealEd/Public/Editor.h, строка 66 · prototype

```
FCanLoadMap::FCanLoadMap(const FCanLoadMap &)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1137748"></a>

## FCanLoadMap::FCanLoadMap

Source/Editor/UnrealEd/Public/Editor.h, строка 67 · prototype

```
FCanLoadMap::FCanLoadMap(FCanLoadMap &&)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1137749"></a>

## FCanLoadMap::SetFalse

Source/Editor/UnrealEd/Public/Editor.h, строка 69 · function

```
void FCanLoadMap::SetFalse()
```

Выполняет присваивание bResult из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–69

```
69 Записывает в bResult значение false
```

<a id="sym-1137750"></a>

## FCanLoadMap::Get

Source/Editor/UnrealEd/Public/Editor.h, строка 70 · function

```
bool FCanLoadMap::Get() const
```

AST · строки 70–70

```
70 Возвращает bResult
```

<a id="sym-1137751"></a>

## FOnPreDestructiveAssetActionArgs::FOnPreDestructiveAssetActionArgs

Source/Editor/UnrealEd/Public/Editor.h, строка 81 · function

```
FOnPreDestructiveAssetActionArgs::FOnPreDestructiveAssetActionArgs(const TArray<UObject * > & InObjects,const EDestructiveAssetActions InAction)
```

AST · строки 81–86

```
81 Инициализирует — : Objects(InObjects), Action(InAction)
85 Записывает в Result.bSuccess значение true
```

<a id="sym-1137752"></a>

## FOnPreDestructiveAssetActionArgs::FOnPreDestructiveAssetActionArgs

Source/Editor/UnrealEd/Public/Editor.h, строка 88 · function

```
FOnPreDestructiveAssetActionArgs::FOnPreDestructiveAssetActionArgs(const TArray<UObject * > & InObjects,const EDestructiveAssetActions InAction,TArrayView<const FTopLevelAssetPath> InDestinations)
```

AST · строки 88–94

```
88 Инициализирует — : Objects(InObjects), Action(InAction), Destinations(InDestinations)
93 Записывает в Result.bSuccess значение true
```

<a id="sym-1137753"></a>

## FOnPreDestructiveAssetActionArgs::FOnPreDestructiveAssetActionArgs

Source/Editor/UnrealEd/Public/Editor.h, строка 96 · prototype

```
FOnPreDestructiveAssetActionArgs::FOnPreDestructiveAssetActionArgs(const FOnPreDestructiveAssetActionArgs &)
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1137754"></a>

## FOnPreDestructiveAssetActionArgs::FOnPreDestructiveAssetActionArgs

Source/Editor/UnrealEd/Public/Editor.h, строка 97 · prototype

```
FOnPreDestructiveAssetActionArgs::FOnPreDestructiveAssetActionArgs(FOnPreDestructiveAssetActionArgs &&)
```

Явное объявление · строки 97–97

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1137755"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 115 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnMapChanged,uint32)
```

Явное объявление · строки 115–115

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMapChanged,uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137756"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 117 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnModeChanged,FEditorModeID)
```

Явное объявление · строки 117–117

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnModeChanged,FEditorModeID). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137757"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Editor/UnrealEd/Public/Editor.h, строка 119 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_FourParams(FOnEditorCameraMoved,const FVector &,const FRotator &,ELevelViewportType,int32)
```

Явное объявление · строки 119–119

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditorCameraMoved,const FVector &,const FRotator &,ELevelViewportType,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1137758"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Editor.h, строка 121 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnDollyPerspectiveCamera,const FVector &,int32)
```

Явное объявление · строки 121–121

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDollyPerspectiveCamera,const FVector &,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1137759"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Editor.h, строка 123 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPreSaveWorldWithContext,class UWorld *,FObjectPreSaveContext)
```

Явное объявление · строки 123–123

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreSaveWorldWithContext,class UWorld *,FObjectPreSaveContext). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1137760"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Editor.h, строка 125 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPostSaveWorldWithContext,class UWorld *,FObjectPostSaveContext)
```

Явное объявление · строки 125–125

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostSaveWorldWithContext,class UWorld *,FObjectPostSaveContext). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1137761"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 127 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPreSaveExternalActors,class UWorld *)
```

Явное объявление · строки 127–127

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreSaveExternalActors,class UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137762"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 129 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPostSaveExternalActors,class UWorld *)
```

Явное объявление · строки 129–129

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostSaveExternalActors,class UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137763"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 131 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPIEEvent,const bool)
```

Явное объявление · строки 131–131

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPIEEvent,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137764"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 133 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnStandaloneLocalPlayEvent,const uint32)
```

Явное объявление · строки 133–133

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStandaloneLocalPlayEvent,const uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137765"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 135 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNewAssetCreation,UFactory *)
```

Явное объявление · строки 135–135

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNewAssetCreation,UFactory *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137766"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Editor/UnrealEd/Public/Editor.h, строка 137 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnPreDestructiveAssetAction,const TArray<UObject * > &,EDestructiveAssetActions,FResultMessage &)
```

Явное объявление · строки 137–137

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreDestructiveAssetAction,const TArray<UObject * > &,EDestructiveAssetActions,FResultMessage &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1137767"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 139 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPreDestructiveAssetActionWithArgs,FOnPreDestructiveAssetActionArgs &)
```

Явное объявление · строки 139–139

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreDestructiveAssetActionWithArgs,FOnPreDestructiveAssetActionArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137768"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_FiveParams

Source/Editor/UnrealEd/Public/Editor.h, строка 141 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_FiveParams(FOnAssetPreImport,UFactory *,UClass *,UObject *,const FName &,const TCHAR *)
```

Явное объявление · строки 141–141

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetPreImport,UFactory *,UClass *,UObject *,const FName &,const TCHAR *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:85  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-1137769"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Editor.h, строка 143 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAssetPostImport,UFactory *,UObject *)
```

Явное объявление · строки 143–143

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetPostImport,UFactory *,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1137770"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 145 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAssetReimport,UObject *)
```

Явное объявление · строки 145–145

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetReimport,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137771"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 147 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnFinishPickingBlueprintClass,UClass *)
```

Явное объявление · строки 147–147

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFinishPickingBlueprintClass,UClass *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137772"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Editor.h, строка 149 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnNewActorsDropped,const TArray<UObject * > &,const TArray<AActor * > &)
```

Явное объявление · строки 149–149

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNewActorsDropped,const TArray<UObject * > &,const TArray<AActor * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1137773"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Editor.h, строка 151 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnNewActorsPlaced,UObject *,const TArray<AActor * > &)
```

Явное объявление · строки 151–151

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNewActorsPlaced,UObject *,const TArray<AActor * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1137774"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Editor.h, строка 153 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnEditorActorReplaced,AActor *,AActor *)
```

Явное объявление · строки 153–153

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditorActorReplaced,AActor *,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1137775"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Editor.h, строка 155 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnApplyObjectToActor,UObject *,AActor *)
```

Явное объявление · строки 155–155

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnApplyObjectToActor,UObject *,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1137776"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Editor.h, строка 157 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnGridSnappingChanged,bool,float)
```

Явное объявление · строки 157–157

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGridSnappingChanged,bool,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1137777"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 159 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnFocusViewportOnActors,const TArray<AActor * > &)
```

Явное объявление · строки 159–159

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFocusViewportOnActors,const TArray<AActor * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137778"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Editor.h, строка 161 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMapLoad,const FString &,FCanLoadMap &)
```

Явное объявление · строки 161–161

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMapLoad,const FString &,FCanLoadMap &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1137779"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Editor.h, строка 163 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMapOpened,const FString &,bool)
```

Явное объявление · строки 163–163

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMapOpened,const FString &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1137780"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 165 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnEditorModeTransitioned,FEdMode *)
```

Явное объявление · строки 165–165

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditorModeTransitioned,FEdMode *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137781"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 167 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnEditorModeIDTransitioned,const FEditorModeID &)
```

Явное объявление · строки 167–167

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditorModeIDTransitioned,const FEditorModeID &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137782"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Editor.h, строка 169 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAssetsCanDelete,const TArray<UObject * > &,FCanDeleteAssetResult &)
```

Явное объявление · строки 169–169

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetsCanDelete,const TArray<UObject * > &,FCanDeleteAssetResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1137783"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 171 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPackageDeleted,UPackage *)
```

Явное объявление · строки 171–171

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPackageDeleted,UPackage *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137784"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 174 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAssetsAddExtraObjectsToDelete,TArray<UObject * > &)
```

Явное объявление · строки 174–174

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetsAddExtraObjectsToDelete,TArray<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137785"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Editor.h, строка 176 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAddExtraObjectsToDelete,const TArray<UObject * > &,TSet<UObject * > &)
```

Явное объявление · строки 176–176

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAddExtraObjectsToDelete,const TArray<UObject * > &,TSet<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1137786"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 179 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAssetsPreDelete,const TArray<UObject * > &)
```

Явное объявление · строки 179–179

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetsPreDelete,const TArray<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137787"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 181 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPreForceDeleteObjects,const TArray<UObject * > &)
```

Явное объявление · строки 181–181

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreForceDeleteObjects,const TArray<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137788"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 183 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAssetsDeleted,const TArray<UClass * > &)
```

Явное объявление · строки 183–183

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetsDeleted,const TArray<UClass * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137789"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Editor.h, строка 185 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAssetDragStarted,const TArray<FAssetData> &,class UActorFactory *)
```

Явное объявление · строки 185–185

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetDragStarted,const TArray<FAssetData> &,class UActorFactory *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1137790"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 187 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAddLevelToWorld,ULevel *)
```

Явное объявление · строки 187–187

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAddLevelToWorld,ULevel *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137791"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 189 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnFitTextureToSurface,UWorld *)
```

Явное объявление · строки 189–189

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFitTextureToSurface,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137792"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/Editor.h, строка 191 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE(FOnEditCutActorsBegin)
```

Явное объявление · строки 191–191

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditCutActorsBegin). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1137793"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/Editor.h, строка 193 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE(FOnEditCutActorsEnd)
```

Явное объявление · строки 193–193

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditCutActorsEnd). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1137794"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/Editor.h, строка 195 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE(FOnEditCopyActorsBegin)
```

Явное объявление · строки 195–195

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditCopyActorsBegin). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1137795"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/Editor.h, строка 197 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE(FOnEditCopyActorsEnd)
```

Явное объявление · строки 197–197

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditCopyActorsEnd). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1137796"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/Editor.h, строка 199 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE(FOnEditPasteActorsBegin)
```

Явное объявление · строки 199–199

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditPasteActorsBegin). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1137797"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/Editor.h, строка 201 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE(FOnEditPasteActorsEnd)
```

Явное объявление · строки 201–201

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditPasteActorsEnd). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1137798"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/Editor.h, строка 203 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE(FOnDuplicateActorsBegin)
```

Явное объявление · строки 203–203

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDuplicateActorsBegin). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1137799"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/Editor.h, строка 205 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE(FOnDuplicateActorsEnd)
```

Явное объявление · строки 205–205

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDuplicateActorsEnd). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1137800"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/Editor.h, строка 207 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE(FOnDeleteActorsBegin)
```

Явное объявление · строки 207–207

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDeleteActorsBegin). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1137801"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Public/Editor.h, строка 209 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE(FOnDeleteActorsEnd)
```

Явное объявление · строки 209–209

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDeleteActorsEnd). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1137802"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 211 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnViewAssetIdentifiers,TArray<FAssetIdentifier>)
```

Явное объявление · строки 211–211

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnViewAssetIdentifiers,TArray<FAssetIdentifier>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137803"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/Editor.h, строка 213 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnOpenReferenceViewer,const TArray<FAssetIdentifier>,const FReferenceViewerParams)
```

Явное объявление · строки 213–213

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOpenReferenceViewer,const TArray<FAssetIdentifier>,const FReferenceViewerParams). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1137804"></a>

## FEditorDelegates::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 215 · prototype

```
FEditorDelegates::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnRestartRequested,const FString &)
```

Явное объявление · строки 215–215

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnRestartRequested,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1137805"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 217 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnEditorBoot,double Duration)
```

Явное объявление · строки 217–217

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditorBoot,double Duration). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137806"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 219 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnEditorLoadDefaultStartupMap,FCanLoadMap &)
```

Явное объявление · строки 219–219

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditorLoadDefaultStartupMap,FCanLoadMap &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137807"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 221 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnEditorInitialized,double Duration)
```

Явное объявление · строки 221–221

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditorInitialized,double Duration). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137808"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Editor/UnrealEd/Public/Editor.h, строка 223 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnExternalContentResolved,const FGuid &,const FAssetData &,const FAssetData &)
```

Явное объявление · строки 223–223

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExternalContentResolved,const FGuid &,const FAssetData &,const FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1137809"></a>

## FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Editor.h, строка 225 · prototype

```
FEditorDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnWorldGenerationProcess,UWorld *)
```

Явное объявление · строки 225–225

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorldGenerationProcess,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1137810"></a>

## FScopedObjectMovement::FScopedObjectMovement

Source/Editor/UnrealEd/Public/Editor.h, строка 500 · function

```
FScopedObjectMovement::FScopedObjectMovement(UObject * InObject)
```

AST · строки 500–507

```
501 Инициализирует — : Object( InObject )
503 Если ( GEditor && Object.IsValid() )
505   Вызывает GEditor->BroadcastBeginObjectMovement( *Object )
```

<a id="sym-1137811"></a>

## FScopedObjectMovement::~FScopedObjectMovement

Source/Editor/UnrealEd/Public/Editor.h, строка 512 · function

```
FScopedObjectMovement::~FScopedObjectMovement()
```

AST · строки 512–518

```
514 Если ( GEditor && Object.IsValid() )
516   Вызывает GEditor->BroadcastEndObjectMovement( *Object )
```

<a id="sym-1137812"></a>

## ImportObjectProperties

Source/Editor/UnrealEd/Public/Editor.h, строка 587 · prototype

```
const TCHAR * ImportObjectProperties(FImportObjectParams & InParams)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125715)

Комментарий исходника

```
Parse and import text as property values for the object specified.

@param	InParams	Parameters for object import; see declaration of FImportObjectParams.

@return	NULL if the default values couldn't be imported
```

<a id="sym-1137813"></a>

## ImportObjectProperties

Source/Editor/UnrealEd/Public/Editor.h, строка 608 · prototype

```
const TCHAR * ImportObjectProperties(uint8 * DestData,const TCHAR * SourceText,UStruct * ObjectStruct,UObject * SubobjectRoot,UObject * SubobjectOuter,FFeedbackContext * Warn,int32 Depth,int32 LineNumber=INDEX_NONE,FObjectInstancingGraph * InstanceGraph=nullptr,TMap<FSoftObjectPath,UObject * > * ObjectRemapper=nullptr)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125716)

Комментарий исходника

```
Parse and import text as property values for the object specified.

@param	DestData			the location to import the property values to
@param	SourceText			pointer to a buffer containing the values that should be parsed and imported
@param	ObjectStruct		the struct for the data we're importing
@param	SubobjectRoot		the original object that ImportObjectProperties was called for.
							if SubobjectOuter is a subobject, corresponds to the first object in SubobjectOuter's Outer chain that is not a subobject itself.
							if SubobjectOuter is not a subobject, should normally be the same value as SubobjectOuter
@param	SubobjectOuter		the object corresponding to DestData; this is the object that will used as the outer when creating subobjects from definitions contained in SourceText
@param	Warn				output device to use for log messages
@param	Depth				current nesting level
@param	LineNumber			used when importing defaults during script compilation for tracking which line the defaultproperties block begins on
@param	InstanceGraph		contains the mappings of instanced objects and components to their templates; used when recursively calling ImportObjectProperties; generally
							not necessary to specify a value when calling this function from other code
@param	ObjectRemapper		used when duplicating objects, typically actors, to remap references from a source object to the duplicated object

@return	NULL if the default values couldn't be imported
```

<a id="sym-1137814"></a>

## CreateStaticMesh

Source/Editor/UnrealEd/Public/Editor.h, строка 630 · prototype

```
UStaticMesh * CreateStaticMesh(struct FMeshDescription & RawMesh,TArray<FStaticMaterial> & Materials,UObject * Outer,FName Name)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133587)

Комментарий исходника

```

Creating a static mesh from an array of triangles.
```

<a id="sym-1137815"></a>

## FMergeStaticMeshParams::FMergeStaticMeshParams

Source/Editor/UnrealEd/Public/Editor.h, строка 637 · prototype

```
FMergeStaticMeshParams::FMergeStaticMeshParams()
```

[Разбор связанной реализации](symbols-1134.md#sym-1133588)

Комментарий исходника

```
Constructor, setting all values to usable defaults
```

<a id="sym-1137816"></a>

## MergeStaticMesh

Source/Editor/UnrealEd/Public/Editor.h, строка 672 · prototype

```
void MergeStaticMesh(UStaticMesh * DestMesh,UStaticMesh * SourceMesh,const FMergeStaticMeshParams & Params)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133589)

Комментарий исходника

```
Merges SourceMesh into DestMesh, applying transforms along the way

@param DestMesh The static mesh that will have SourceMesh merged into
@param SourceMesh The static mesh to merge in to DestMesh
@param Params Settings for the merge
```

<a id="sym-1137817"></a>

## GetBrushMesh

Source/Editor/UnrealEd/Public/Editor.h, строка 677 · prototype

```
void GetBrushMesh(ABrush * Brush,UModel * Model,struct FMeshDescription & OutMesh,TArray<FStaticMaterial> & OutMaterials)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133591)

Комментарий исходника

```

Converting models to static meshes.
```

<a id="sym-1137818"></a>

## CreateStaticMeshFromBrush

Source/Editor/UnrealEd/Public/Editor.h, строка 678 · prototype

```
UStaticMesh * CreateStaticMeshFromBrush(UObject * Outer,FName Name,ABrush * Brush,UModel * Model)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133592)

<a id="sym-1137819"></a>

## CreateModelFromStaticMesh

Source/Editor/UnrealEd/Public/Editor.h, строка 686 · prototype

```
void CreateModelFromStaticMesh(UModel * Model,AStaticMeshActor * StaticMeshActor)
```

[Разбор связанной реализации](symbols-1134.md#sym-1133594)

Комментарий исходника

```
Converts a static mesh to a brush.

@param	Model					[out] The target brush.  Must be non-NULL.
@param	StaticMeshActor			The source static mesh.  Must be non-NULL.
```

<a id="sym-1137820"></a>

## SetPlayInEditorWorld

Source/Editor/UnrealEd/Public/Editor.h, строка 696 · prototype

```
UWorld * SetPlayInEditorWorld(UWorld * PlayInEditorWorld)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123987)

Комментарий исходника

```
Sets GWorld to the passed in PlayWorld and sets a global flag indicating that we are playing
in the Editor.

@param	PlayInEditorWorld		PlayWorld
@return	the original GWorld
```

<a id="sym-1137821"></a>

## RestoreEditorWorld

Source/Editor/UnrealEd/Public/Editor.h, строка 704 · prototype

```
void RestoreEditorWorld(UWorld * EditorWorld)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123988)

Комментарий исходника

```
Restores GWorld to the passed in one and reset the global flag indicating whether we are a PIE
world or not.

@param EditorWorld	original world being edited
```

<a id="sym-1137822"></a>

## GetFVECTOR

Source/Editor/UnrealEd/Public/Editor.h, строка 711 · prototype

```
bool GetFVECTOR(const TCHAR * Stream,const TCHAR * Match,FVector & Value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 412](symbols-1126.md#sym-1125713)

<a id="sym-1137823"></a>

## GetFVECTOR

Source/Editor/UnrealEd/Public/Editor.h, строка 712 · prototype

```
bool GetFVECTOR(const TCHAR * Stream,FVector & Value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 412](symbols-1126.md#sym-1125713)

<a id="sym-1137824"></a>

## GetFVECTORSpaceDelimited

Source/Editor/UnrealEd/Public/Editor.h, строка 713 · prototype

```
const TCHAR * GetFVECTORSpaceDelimited(const TCHAR * Stream,FVector & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1137825"></a>

## GetFROTATOR

Source/Editor/UnrealEd/Public/Editor.h, строка 714 · prototype

```
bool GetFROTATOR(const TCHAR * Stream,const TCHAR * Match,FRotator & Rotation,int32 ScaleFactor)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 417](symbols-1126.md#sym-1125713)

<a id="sym-1137826"></a>

## GetFROTATOR

Source/Editor/UnrealEd/Public/Editor.h, строка 715 · prototype

```
bool GetFROTATOR(const TCHAR * Stream,FRotator & Rotation,int ScaleFactor)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 417](symbols-1126.md#sym-1125713)

<a id="sym-1137827"></a>

## GetFROTATORSpaceDelimited

Source/Editor/UnrealEd/Public/Editor.h, строка 716 · prototype

```
const TCHAR * GetFROTATORSpaceDelimited(const TCHAR * Stream,FRotator & Rotation,int32 ScaleFactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1137828"></a>

## GetBEGIN

Source/Editor/UnrealEd/Public/Editor.h, строка 717 · prototype

```
bool GetBEGIN(const TCHAR ** Stream,const TCHAR * Match)
```

Реализация для этой записи пока не установлена.

<a id="sym-1137829"></a>

## GetEND

Source/Editor/UnrealEd/Public/Editor.h, строка 718 · prototype

```
bool GetEND(const TCHAR ** Stream,const TCHAR * Match)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 229](symbols-1126.md#sym-1125712)

<a id="sym-1137830"></a>

## GetREMOVE

Source/Editor/UnrealEd/Public/Editor.h, строка 719 · prototype

```
bool GetREMOVE(const TCHAR ** Stream,const TCHAR * Match)
```

Реализация для этой записи пока не установлена.

<a id="sym-1137831"></a>

## GetSUBSTRING

Source/Editor/UnrealEd/Public/Editor.h, строка 720 · prototype

```
bool GetSUBSTRING(const TCHAR * Stream,const TCHAR * Match,TCHAR * Value,int32 MaxLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1137832"></a>

## SetFVECTOR

Source/Editor/UnrealEd/Public/Editor.h, строка 721 · prototype

```
TCHAR * SetFVECTOR(TCHAR * Dest,const FVector * Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1137833"></a>

## IsUniqueObjectName

Source/Editor/UnrealEd/Public/Editor.h, строка 733 · prototype

```
bool IsUniqueObjectName(const FName & InName,UObject * Outer,FText * InReason=nullptr)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123989)

<a id="sym-1137834"></a>

## IsGloballyUniqueObjectName

Source/Editor/UnrealEd/Public/Editor.h, строка 743 · prototype

```
bool IsGloballyUniqueObjectName(const FName & InName,FText * InReason=nullptr)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123990)

Комментарий исходника

```
Takes an FName and checks to see that it is unique among all loaded objects in all packages.

@param	InName		The name to check
@param	InReason	If the check fails, this string is filled in with the reason why.

@return	true if the name is valid
```

<a id="sym-1137835"></a>

## IsUniqueObjectName

Source/Editor/UnrealEd/Public/Editor.h, строка 755 · prototype

```
bool IsUniqueObjectName(const FName & InName,UObject * Outer,FText & InReason)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123991)

<a id="sym-1137836"></a>

## GLevelEditorModeTools

Source/Editor/UnrealEd/Public/Editor.h, строка 761 · prototype

```
class:FEditorModeTools & GLevelEditorModeTools()
```

Комментарий исходника

```
Provides access to the FEditorModeTools for the level editor
```

<a id="sym-1137837"></a>

## GLevelEditorModeToolsIsValid

Source/Editor/UnrealEd/Public/Editor.h, строка 767 · prototype

```
bool GLevelEditorModeToolsIsValid()
```

Комментарий исходника

```
Checks if FEditorModeTools is valid
```

<a id="sym-1137838"></a>

## EditorUtilities::GetEditorWorldCounterpartActor

Source/Editor/UnrealEd/Public/Editor.h, строка 778 · prototype

```
AActor * EditorUtilities::GetEditorWorldCounterpartActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123992)

Комментарий исходника

```
Given an actor in a Simulation or PIE world, tries to find a counterpart actor in the editor world

@param	Actor	The simulation world actor that we want to find a counterpart for

@return	The found editor world actor, or NULL if we couldn't find a counterpart
```

<a id="sym-1137839"></a>

## EditorUtilities::GetSimWorldCounterpartActor

Source/Editor/UnrealEd/Public/Editor.h, строка 787 · prototype

```
AActor * EditorUtilities::GetSimWorldCounterpartActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123993)

Комментарий исходника

```
Given an actor in the editor world, tries to find a counterpart actor in a Simulation or PIE world

@param	Actor	The editor world actor that we want to find a counterpart for

@return	The found Simulation or PIE world actor, or NULL if we couldn't find a counterpart
```

<a id="sym-1137840"></a>

## EditorUtilities::FindMatchingComponentInstance

Source/Editor/UnrealEd/Public/Editor.h, строка 798 · prototype

```
UActorComponent * EditorUtilities::FindMatchingComponentInstance(UActorComponent * SourceComponent,AActor * TargetActor)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123995)

Комментарий исходника

```
Guiven an actor in the editor world, and SourceComponent from Simulation or PIE world
find the matching component in the Editor World

@param	SourceComponent	SouceCompoent in SIM world
@param	TargetActor		TargetActor in editor world

@return	the sound editor component or NULL if we couldn't find
```

<a id="sym-1137841"></a>

## EditorUtilities::FCopyOptions::FCopyOptions

Source/Editor/UnrealEd/Public/Editor.h, строка 836 · function

```
EditorUtilities::FCopyOptions::FCopyOptions(const ECopyOptions::Type InFlags,TFunction<bool (FProperty &,UObject &)> InPropertyFilter=TFunction<bool (FProperty &,UObject &)> ())
```

AST · строки 836–839

```
837 Инициализирует — : Flags(InFlags) , PropertyFilter(InPropertyFilter)
839 Пустое тело функции.
```

<a id="sym-1137842"></a>

## EditorUtilities::FCopyOptions::CanCopyProperty

Source/Editor/UnrealEd/Public/Editor.h, строка 842 · function

```
bool EditorUtilities::FCopyOptions::CanCopyProperty(FProperty & Property,UObject & Object) const
```

AST · строки 842–845

```
844 Возвращает !PropertyFilter || PropertyFilter(Property, Object)
```

<a id="sym-1137843"></a>

## EditorUtilities::CopySingleProperty

Source/Editor/UnrealEd/Public/Editor.h, строка 855 · prototype

```
void EditorUtilities::CopySingleProperty(const UObject * const InSourceObject,UObject * const InTargetObject,FProperty * const InProperty)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123996)

Комментарий исходника

```
Helper function for CopyActorProperties(). Copies a single property form a source object to a target object.
```

<a id="sym-1137844"></a>

## EditorUtilities::CopyActorProperties

Source/Editor/UnrealEd/Public/Editor.h, строка 868 · prototype

```
int32 EditorUtilities::CopyActorProperties(AActor * SourceActor,AActor * TargetActor,const FCopyOptions & Options=FCopyOptions (ECopyOptions::Default))
```

[Разбор связанной реализации](symbols-1124.md#sym-1123999)

Комментарий исходника

```
Copies properties from one actor to another.  Designed for propagating changes made to PIE actors back to their EditorWorld
counterpart, or pushing spawned actor changes back to a Blueprint CDO object.  You can pass the 'PreviewOnly' option to
count the properties that would be copied instead of actually copying them.

@param	SourceActor		Actor to copy properties from
@param	TargetActor		Actor that will be modified with properties propagated from the source actor
@param	Options			Optional options for this copy action (see ECopyOptions::Type)

@return	The number of properties that were copied over (properties that were filtered out, or were already identical, are not counted.)
```

<a id="sym-1137845"></a>

## EditorUtilities::ImportCreateObjectsStep

Source/Editor/UnrealEd/Public/Editor.h, строка 932 · prototype

```
const TCHAR * EditorUtilities::ImportCreateObjectsStep(FMultiStepsImportObjectParams & InParams)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125719)

Комментарий исходника

```
Parse text and create the objects for the object specified.
See ImportObjectPropertiesStep for the next step of the multi steps object import

@param	InParams	Parameters for object the multistep object import; see declaration of FMultiStepsImportObjectParams.

@return	nullptr if the objects couldn't be imported
```

<a id="sym-1137846"></a>

## EditorUtilities::ImportObjectsPropertiesStep

Source/Editor/UnrealEd/Public/Editor.h, строка 942 · prototype

```
const TCHAR * EditorUtilities::ImportObjectsPropertiesStep(FMultiStepsImportObjectParams & InParams)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125720)

Комментарий исходника

```
Parse text and import the properties for the object specified and its subobjects.
Call ImportCreateObjectsStep before calling this function to create the subobjects

@param	InParams	Parameters for object the multistep object import; see declaration of FMultiStepsImportObjectParams.

@return	nullptr if the values couldn't be imported
```

<a id="sym-1137847"></a>

## FPositioningData::FPositioningData

Source/Editor/UnrealEd/Public/Editor/ActorPositioning.h, строка 17 · function

```
FPositioningData::FPositioningData(const FVector & InSurfaceLocation,const FVector & InSurfaceNormal)
```

AST · строки 17–27

```
18 Инициализирует — : SurfaceLocation(InSurfaceLocation) , SurfaceNormal(InSurfaceNormal) , PlacementExtent(0.f) , StartTransform(FTransform::Identity) , ActorFactory(nullptr) , bAlignRotation(false)
25 Объявляет — auto& Settings = GetDefault<ULevelEditorViewportSettings>()->SnapToSurface;
26 Записывает в bAlignRotation значение Settings.bEnabled && Settings.bSnapRotation
```

<a id="sym-1137848"></a>

## FPositioningData::UsePlacementExtent

Source/Editor/UnrealEd/Public/Editor/ActorPositioning.h, строка 36 · function

```
FPositioningData & FPositioningData::UsePlacementExtent(const FVector & InPlacementExtent)
```

Границы Ctags · строки 36–36

```
36 Записывает в PlacementExtent значение InPlacementExtent
36 Возвращает *this
```

<a id="sym-1137849"></a>

## FPositioningData::UseStartTransform

Source/Editor/UnrealEd/Public/Editor/ActorPositioning.h, строка 40 · function

```
FPositioningData & FPositioningData::UseStartTransform(const FTransform & InStartTransform)
```

Границы Ctags · строки 40–40

```
40 Записывает в StartTransform значение InStartTransform
40 Возвращает *this
```

<a id="sym-1137850"></a>

## FPositioningData::UseFactory

Source/Editor/UnrealEd/Public/Editor/ActorPositioning.h, строка 44 · function

```
FPositioningData & FPositioningData::UseFactory(const UActorFactory * InActorFactory)
```

Границы Ctags · строки 44–44

```
44 Записывает в ActorFactory значение InActorFactory
44 Возвращает *this
```

<a id="sym-1137851"></a>

## FPositioningData::AlignToSurfaceRotation

Source/Editor/UnrealEd/Public/Editor/ActorPositioning.h, строка 48 · function

```
FPositioningData & FPositioningData::AlignToSurfaceRotation(bool bInAlignRotation)
```

Границы Ctags · строки 48–48

```
48 Записывает в bAlignRotation значение bInAlignRotation
48 Возвращает *this
```

<a id="sym-1137852"></a>

## FSnappedPositioningData::FSnappedPositioningData

Source/Editor/UnrealEd/Public/Editor/ActorPositioning.h, строка 55 · function

```
FSnappedPositioningData::FSnappedPositioningData(FLevelEditorViewportClient * InLevelViewportClient,const FVector & InSurfaceLocation,const FVector & InSurfaceNormal)
```

AST · строки 55–59

```
56 Инициализирует — : FPositioningData(InSurfaceLocation, InSurfaceNormal) , LevelViewportClient(InLevelViewportClient) , bDrawSnapHelpers(false)
59 Пустое тело функции.
```

<a id="sym-1137853"></a>

## FSnappedPositioningData::DrawSnapHelpers

Source/Editor/UnrealEd/Public/Editor/ActorPositioning.h, строка 65 · function

```
FSnappedPositioningData & FSnappedPositioningData::DrawSnapHelpers(bool bInDrawSnapHelpers)
```

Границы Ctags · строки 65–65

```
65 Записывает в bDrawSnapHelpers значение bInDrawSnapHelpers
65 Возвращает *this
```

<a id="sym-1137854"></a>

## FSnappedPositioningData::UsePlacementExtent

Source/Editor/UnrealEd/Public/Editor/ActorPositioning.h, строка 69 · function

```
FSnappedPositioningData & FSnappedPositioningData::UsePlacementExtent(const FVector & InPlacementExtent)
```

Границы Ctags · строки 69–69

```
69 Записывает в PlacementExtent значение InPlacementExtent
69 Возвращает *this
```

<a id="sym-1137855"></a>

## FSnappedPositioningData::UseStartTransform

Source/Editor/UnrealEd/Public/Editor/ActorPositioning.h, строка 70 · function

```
FSnappedPositioningData & FSnappedPositioningData::UseStartTransform(const FTransform & InStartTransform)
```

Границы Ctags · строки 70–70

```
70 Записывает в StartTransform значение InStartTransform
70 Возвращает *this
```

<a id="sym-1137856"></a>

## FSnappedPositioningData::UseFactory

Source/Editor/UnrealEd/Public/Editor/ActorPositioning.h, строка 71 · function

```
FSnappedPositioningData & FSnappedPositioningData::UseFactory(const UActorFactory * InActorFactory)
```

Границы Ctags · строки 71–71

```
71 Записывает в ActorFactory значение InActorFactory
71 Возвращает *this
```

<a id="sym-1137857"></a>

## FSnappedPositioningData::AlignToSurfaceRotation

Source/Editor/UnrealEd/Public/Editor/ActorPositioning.h, строка 72 · function

```
FSnappedPositioningData & FSnappedPositioningData::AlignToSurfaceRotation(bool bInAlignRotation)
```

Границы Ctags · строки 72–72

```
72 Записывает в bAlignRotation значение bInAlignRotation
72 Возвращает *this
```

<a id="sym-1137858"></a>

## FActorPositionTraceResult::FActorPositionTraceResult

Source/Editor/UnrealEd/Public/Editor/ActorPositioning.h, строка 89 · function

```
FActorPositionTraceResult::FActorPositionTraceResult()
```

AST · строки 89–89

```
89 Инициализирует — : State(Failed), Location(0.f), SurfaceNormal(0.f, 0.f, 1.f)
89 Пустое тело функции.
```

<a id="sym-1137859"></a>

## FActorPositioning::TraceWorldForPositionWithDefault

Source/Editor/UnrealEd/Public/Editor/ActorPositioning.h, строка 114 · prototype

```
FActorPositionTraceResult FActorPositioning::TraceWorldForPositionWithDefault(const FViewportCursorLocation & Cursor,const FSceneView & View,const TArray<AActor * > * IgnoreActors=nullptr)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124008)

Комментарий исходника

```
Trace the specified world to find a position to snap actors to

@param	Cursor			The cursor position and direction to trace at
@param	View			The scene view that we are tracing on
@param	IgnoreActors	Optional array of actors to exclude from the trace

@return	Result structure containing the location and normal of a trace hit, or a default position in front of the camera on failure
```

<a id="sym-1137860"></a>

## FActorPositioning::TraceWorldForPosition

Source/Editor/UnrealEd/Public/Editor/ActorPositioning.h, строка 124 · prototype

```
FActorPositionTraceResult FActorPositioning::TraceWorldForPosition(const FViewportCursorLocation & Cursor,const FSceneView & View,const TArray<AActor * > * IgnoreActors=nullptr)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124009)

Комментарий исходника

```
Trace the specified world to find a position to snap actors to

@param	Cursor			The cursor position and direction to trace at
@param	View			The scene view that we are tracing on
@param	IgnoreActors	Optional array of actors to exclude from the trace

@return	Result structure containing the location and normal of a trace hit, or empty on failure
```

<a id="sym-1137861"></a>

## FActorPositioning::TraceWorldForPosition

Source/Editor/UnrealEd/Public/Editor/ActorPositioning.h, строка 136 · prototype

```
FActorPositionTraceResult FActorPositioning::TraceWorldForPosition(const UWorld & InWorld,const FSceneView & InSceneView,const FVector & RayStart,const FVector & RayEnd,const TArray<AActor * > * IgnoreActors=nullptr)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124010)

Комментарий исходника

```
Trace the specified world to find a position to snap actors to

@param	World			The world to trace
@param	InSceneView		The scene view that we are tracing on
@param	RayStart		The start of the ray in world space
@param	RayEnd			The end of the ray in world space
@param	IgnoreActors	Optional array of actors to exclude from the trace

@return	Result structure containing the location and normal of a trace hit, or empty on failure
```

<a id="sym-1137862"></a>

## FActorPositioning::GetCurrentViewportPlacementTransform

Source/Editor/UnrealEd/Public/Editor/ActorPositioning.h, строка 146 · prototype

```
FTransform FActorPositioning::GetCurrentViewportPlacementTransform(const AActor & Actor,bool bSnap=true,const FViewportCursorLocation * InCursor=nullptr)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124011)

Комментарий исходника

```
Get a transform that should be used to spawn the specified actor using the global editor click location and plane

@param	Actor			The actor to spawn
@param	bSnap			Whether to perform snapping on the placement transform or not (defaults to true)
@param	InCursor		Optional pre-calculated cursor location

@return	The expected transform for the specified actor
```

<a id="sym-1137863"></a>

## FActorPositioning::GetActorPositionInFrontOfCamera

Source/Editor/UnrealEd/Public/Editor/ActorPositioning.h, строка 156 · prototype

```
FVector FActorPositioning::GetActorPositionInFrontOfCamera(const AActor & InActor,const FVector & InCameraOrigin,const FVector & InCameraDirection)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124012)

Комментарий исходника

```
Get a default actor position in front of the camera

@param	InActor				The actor
@param	InCameraOrigin		The location of the camera
@param	InCameraDirection	The view direction of the camera

@return	The expected transform for the specified actor
```

<a id="sym-1137864"></a>

## FActorPositioning::GetSnappedSurfaceAlignedTransform

Source/Editor/UnrealEd/Public/Editor/ActorPositioning.h, строка 165 · prototype

```
FTransform FActorPositioning::GetSnappedSurfaceAlignedTransform(const FSnappedPositioningData & PositioningData)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124014)

Комментарий исходника

```
Get the snapped position and rotation transform for an actor to snap it to the specified surface. This will potentially align the actor to the specified surface normal, and offset it based on factory settings

@param	PositioningData			Positioning data used to calculate the transformation

@return	The expected transform for the specified actor
```

<a id="sym-1137865"></a>

## FActorPositioning::GetSurfaceAlignedTransform

Source/Editor/UnrealEd/Public/Editor/ActorPositioning.h, строка 174 · prototype

```
FTransform FActorPositioning::GetSurfaceAlignedTransform(const FPositioningData & PositioningData)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124013)

Комментарий исходника

```
Get the position and rotation transform for an actor to snap it to the specified surface. This will potentially align the actor to the specified surface normal, and offset it.

@param	PositioningData			Positioning data used to calculate the transformation

@return	The expected transform for the specified actor
```

<a id="sym-1137866"></a>

## UE::Positioning::FObjectPositioningTraceResult::FObjectPositioningTraceResult

Source/Editor/UnrealEd/Public/Editor/ObjectPositioning.h, строка 29 · function

```
UE::Positioning::FObjectPositioningTraceResult::FObjectPositioningTraceResult()
```

AST · строки 29–29

```
29 Инициализирует — : State(Failed), Location(0.f), SurfaceNormal(0.f, 0.f, 1.f)
29 Пустое тело функции.
```

<a id="sym-1137867"></a>

## UE::Positioning::TraceWorldForPositionWithDefault

Source/Editor/UnrealEd/Public/Editor/ObjectPositioning.h, строка 59 · prototype

```
FObjectPositioningTraceResult UE::Positioning::TraceWorldForPositionWithDefault(const FViewportCursorLocation & Cursor,const FSceneView & View,FCollisionQueryParams * CollisionQueryParams)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124018)

Комментарий исходника

```
Trace the specified world to find a position to place an object. If nothing is hit, use a default
position in front of the camera (determined by ULevelEditorViewportSettings::BackgroundDropDistance)

@param	Cursor			The cursor position and direction to trace at
@param	View			The scene view that we are tracing on
@param	CollisionQueryParams	Optional existing collision query parameters to 
   use, except for TraceTag and bTraceComplex, which are overriden by the function.

@return	Result structure containing the location and normal of a trace hit, or a default position in front of the camera on failure
```

<a id="sym-1137868"></a>

## UE::Positioning::TraceWorldForPosition

Source/Editor/UnrealEd/Public/Editor/ObjectPositioning.h, строка 71 · prototype

```
FObjectPositioningTraceResult UE::Positioning::TraceWorldForPosition(const FViewportCursorLocation & Cursor,const FSceneView & View,FCollisionQueryParams * CollisionQueryParams)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124019)

Комментарий исходника

```
Trace the specified world to find a position to place an object.

@param	Cursor			The cursor position and direction to trace at
@param	View			The scene view that we are tracing on
@param	CollisionQueryParams	Optional existing collision query parameters to 
   use, except for TraceTag and bTraceComplex, which are overriden by the function.

@return	Result structure containing the location and normal of a trace hit, or empty on failure
```

<a id="sym-1137869"></a>

## UE::Positioning::TraceWorldForPosition

Source/Editor/UnrealEd/Public/Editor/ObjectPositioning.h, строка 85 · prototype

```
FObjectPositioningTraceResult UE::Positioning::TraceWorldForPosition(const UWorld & InWorld,const FSceneView & InSceneView,const FVector & RayStart,const FVector & RayEnd,FCollisionQueryParams * CollisionQueryParams)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124020)

Комментарий исходника

```
Trace the specified world to find a position to place an object.

@param	World			The world to trace
@param	InSceneView		The scene view that we are tracing on
@param	RayStart		The start of the ray in world space
@param	RayEnd			The end of the ray in world space
@param	CollisionQueryParams	Optional existing collision query parameters to 
   use, except for TraceTag and bTraceComplex, which are overriden by the function.

@return	Result structure containing the location and normal of a trace hit, or empty on failure
```

<a id="sym-1137870"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 24 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnActorFolderCreate,UWorld &,FName)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActorFolderCreate,UWorld &,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1137871"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 25 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnActorFolderDelete,UWorld &,FName)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActorFolderDelete,UWorld &,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1137872"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 26 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnActorFolderMove,UWorld &,FName,FName)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActorFolderMove,UWorld &,FName,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1137873"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 29 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnActorFolderCreated,UWorld &,const FFolder &)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActorFolderCreated,UWorld &,const FFolder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1137874"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 30 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnActorFolderDeleted,UWorld &,const FFolder &)
```

Явное объявление · строки 30–30

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActorFolderDeleted,UWorld &,const FFolder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1137875"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 31 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnActorFolderMoved,UWorld &,const FFolder &,const FFolder &)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActorFolderMoved,UWorld &,const FFolder &,const FFolder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1137876"></a>

## FActorFolders::FActorFolders

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 47 · prototype

```
FActorFolders::FActorFolders()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124107)

<a id="sym-1137877"></a>

## FActorFolders::~FActorFolders

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 48 · prototype

```
FActorFolders::~FActorFolders()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124108)

<a id="sym-1137878"></a>

## FActorFolders::AddReferencedObjects

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 51 · prototype

```
void FActorFolders::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124109)

Комментарий исходника

```
FGCObject Interface
```

<a id="sym-1137879"></a>

## FActorFolders::GetReferencerName

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 52 · function

```
FString FActorFolders::GetReferencerName() const
```

AST · строки 52–55

```
54 Возвращает "FActorFolders"
```

<a id="sym-1137880"></a>

## FActorFolders::Get

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 59 · prototype

```
FActorFolders & FActorFolders::Get()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124110)

Комментарий исходника

```
Singleton access
```

<a id="sym-1137881"></a>

## FActorFolders::GetActorDescInstanceFolder

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 66 · prototype

```
FFolder FActorFolders::GetActorDescInstanceFolder(UWorld & InWorld,const FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124153)

<a id="sym-1137882"></a>

## FActorFolders::ForEachActorDescInstanceInFolders

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 69 · prototype

```
void FActorFolders::ForEachActorDescInstanceInFolders(UWorld & InWorld,const TSet<FName> & InPaths,TFunctionRef<bool (const FWorldPartitionActorDescInstance *)> Operation,const FFolder::FRootObject & InFolderRootObject=FFolder::GetInvalidRootObject ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124154)

<a id="sym-1137883"></a>

## FActorFolders::ForEachActorInFolders

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 72 · prototype

```
void FActorFolders::ForEachActorInFolders(UWorld & InWorld,const TArray<FName> & InPaths,TFunctionRef<bool (AActor *)> Operation,const FFolder::FRootObject & InFolderRootObject=FFolder::GetInvalidRootObject ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124156)

Комментарий исходника

```
Apply an operation to each actor in the given list of folders. Will stop when operation returns false.
```

<a id="sym-1137884"></a>

## FActorFolders::ForEachActorInFolders

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 73 · prototype

```
void FActorFolders::ForEachActorInFolders(UWorld & InWorld,const TSet<FName> & InPaths,TFunctionRef<bool (AActor *)> Operation,const FFolder::FRootObject & InFolderRootObject=FFolder::GetInvalidRootObject ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124157)

<a id="sym-1137885"></a>

## FActorFolders::GetActorsFromFolders

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 76 · prototype

```
void FActorFolders::GetActorsFromFolders(UWorld & InWorld,const TArray<FName> & InPaths,TArray<AActor * > & OutActors,const FFolder::FRootObject & InFolderRootObject=FFolder::GetInvalidRootObject ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124158)

Комментарий исходника

```
Get an array of actors from a list of folders
```

<a id="sym-1137886"></a>

## FActorFolders::GetActorsFromFolders

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 77 · prototype

```
void FActorFolders::GetActorsFromFolders(UWorld & InWorld,const TSet<FName> & InPaths,TArray<AActor * > & OutActors,const FFolder::FRootObject & InFolderRootObject=FFolder::GetInvalidRootObject ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124159)

<a id="sym-1137887"></a>

## FActorFolders::GetWeakActorsFromFolders

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 80 · prototype

```
void FActorFolders::GetWeakActorsFromFolders(UWorld & InWorld,const TArray<FName> & InPaths,TArray<TWeakObjectPtr<AActor>> & OutActors,const FFolder::FRootObject & InFolderRootObject=FFolder::GetInvalidRootObject ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124161)

Комментарий исходника

```
Get an array of weak actor pointers from a list of folders
```

<a id="sym-1137888"></a>

## FActorFolders::GetWeakActorsFromFolders

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 81 · prototype

```
void FActorFolders::GetWeakActorsFromFolders(UWorld & InWorld,const TSet<FName> & InPaths,TArray<TWeakObjectPtr<AActor>> & OutActors,const FFolder::FRootObject & InFolderRootObject=FFolder::GetInvalidRootObject ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124162)

<a id="sym-1137889"></a>

## FActorFolders::IsInitializedForWorld

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 84 · prototype

```
bool FActorFolders::IsInitializedForWorld(UWorld & InWorld) const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124118)

Комментарий исходника

```
Tests whether a folder container exists for the specified world
```

<a id="sym-1137890"></a>

## FActorFolders::InitializeForWorld

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 87 · prototype

```
void FActorFolders::InitializeForWorld(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124119)

Комментарий исходника

```
Initialize a folder container for the specified world
```

<a id="sym-1137891"></a>

## FActorFolders::GetDefaultFolderName

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 90 · prototype

```
FFolder FActorFolders::GetDefaultFolderName(UWorld & InWorld,const FFolder & InParentFolder)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124128)

Комментарий исходника

```
Get a default folder name under the specified parent path
```

<a id="sym-1137892"></a>

## FActorFolders::GetDefaultFolderForSelection

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 93 · prototype

```
FFolder FActorFolders::GetDefaultFolderForSelection(UWorld & InWorld,TArray<FFolder> * InSelectedFolders=nullptr)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124124)

Комментарий исходника

```
Get a new default folder name that would apply to the current selection
```

<a id="sym-1137893"></a>

## FActorFolders::GetFolderName

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 96 · prototype

```
FFolder FActorFolders::GetFolderName(UWorld & InWorld,const FFolder & InParentFolder,const FName & InLeafName)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124126)

Комментарий исходника

```
Get folder name that is unique under specified parent path
```

<a id="sym-1137894"></a>

## FActorFolders::CreateFolder

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 99 · prototype

```
bool FActorFolders::CreateFolder(UWorld & InWorld,const FFolder & InFolder)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124131)

Комментарий исходника

```
Create a new folder in the specified world, of the specified path
```

<a id="sym-1137895"></a>

## FActorFolders::CreateFolderContainingSelection

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 102 · prototype

```
void FActorFolders::CreateFolderContainingSelection(UWorld & InWorld,const FFolder & InFolder)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124129)

Комментарий исходника

```
Same as CreateFolder, but moves the current actor selection into the new folder as well
```

<a id="sym-1137896"></a>

## FActorFolders::SetSelectedFolderPath

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 105 · prototype

```
void FActorFolders::SetSelectedFolderPath(const FFolder & InFolder) const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124130)

Комментарий исходника

```
Sets the folder path for all the selected actors
```

<a id="sym-1137897"></a>

## FActorFolders::DeleteFolder

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 108 · prototype

```
void FActorFolders::DeleteFolder(UWorld & InWorld,const FFolder & InFolderToDelete)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124135)

Комментарий исходника

```
Delete the specified folder in the world
```

<a id="sym-1137898"></a>

## FActorFolders::RenameFolderInWorld

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 111 · prototype

```
bool FActorFolders::RenameFolderInWorld(UWorld & InWorld,const FFolder & OldPath,const FFolder & NewPath)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124136)

Комментарий исходника

```
Rename the specified path to a new name
```

<a id="sym-1137899"></a>

## FActorFolders::OnFolderRootObjectRemoved

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 114 · prototype

```
void FActorFolders::OnFolderRootObjectRemoved(UWorld & InWorld,const FFolder::FRootObject & InFolderRootObject)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124133)

Комментарий исходника

```
Notify that a root object has been removed. Cleanup of existing folders with with root object.
```

<a id="sym-1137900"></a>

## FActorFolders::ContainsFolder

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 117 · prototype

```
bool FActorFolders::ContainsFolder(UWorld & InWorld,const FFolder & InFolder)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124139)

Комментарий исходника

```
Return if folder exists
```

<a id="sym-1137901"></a>

## FActorFolders::IsFolderExpanded

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 120 · prototype

```
bool FActorFolders::IsFolderExpanded(UWorld & InWorld,const FFolder & InFolder)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124140)

Комментарий исходника

```
Return the folder expansion state
```

<a id="sym-1137902"></a>

## FActorFolders::SetIsFolderExpanded

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 123 · prototype

```
void FActorFolders::SetIsFolderExpanded(UWorld & InWorld,const FFolder & InFolder,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124141)

Комментарий исходника

```
Set the folder expansion state
```

<a id="sym-1137903"></a>

## FActorFolders::ForEachFolder

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 126 · prototype

```
void FActorFolders::ForEachFolder(UWorld & InWorld,TFunctionRef<bool (const FFolder &)> Operation)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124150)

Комментарий исходника

```
Iterate on all folders of a world and pass it to the provided operation.
```

<a id="sym-1137904"></a>

## FActorFolders::ForEachFolderWithRootObject

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 129 · prototype

```
void FActorFolders::ForEachFolderWithRootObject(UWorld & InWorld,const FFolder::FRootObject & InFolderRootObject,TFunctionRef<bool (const FFolder &)> Operation)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124152)

Комментарий исходника

```
Iterate on all world's folders with the given root object and pass it to the provided operation.
```

<a id="sym-1137905"></a>

## FActorFolders::GetFolderProperties

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 132 · prototype

```
FActorFolderProps * FActorFolders::GetFolderProperties(UWorld & InWorld,const FFolder & InFolder)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124122)

Комментарий исходника

```
Get the folder properties for the specified path. Returns nullptr if no properties exist
```

<a id="sym-1137906"></a>

## FActorFolders::OnExecuteActorEditorContextAction

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 135 · prototype

```
void FActorFolders::OnExecuteActorEditorContextAction(UWorld * InWorld,const EActorEditorContextAction & InType,class AActor * InActor=nullptr)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124144)

Комментарий исходника

```
~ Begin IActorEditorContextClient interface
```

<a id="sym-1137907"></a>

## FActorFolders::CaptureActorEditorContextState

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 136 · prototype

```
void FActorFolders::CaptureActorEditorContextState(UWorld * InWorld,UActorEditorContextStateCollection * InStateCollection) const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124145)

<a id="sym-1137908"></a>

## FActorFolders::RestoreActorEditorContextState

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 137 · prototype

```
void FActorFolders::RestoreActorEditorContextState(UWorld * InWorld,const UActorEditorContextStateCollection * InStateCollection)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124146)

<a id="sym-1137909"></a>

## FActorFolders::GetActorEditorContextDisplayInfo

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 138 · prototype

```
bool FActorFolders::GetActorEditorContextDisplayInfo(UWorld * InWorld,FActorEditorContextClientDisplayInfo & OutDiplayInfo) const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124147)

<a id="sym-1137910"></a>

## FActorFolders::CanResetContext

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 139 · function

```
bool FActorFolders::CanResetContext(UWorld * InWorld) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 139–139

```
139 Возвращает true
```

<a id="sym-1137911"></a>

## FActorFolders::GetActorEditorContextWidget

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 140 · prototype

```
TSharedRef<SWidget> FActorFolders::GetActorEditorContextWidget(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124148)

<a id="sym-1137912"></a>

## FActorFolders::GetOnActorEditorContextClientChanged

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 141 · function

```
FOnActorEditorContextClientChanged & FActorFolders::GetOnActorEditorContextClientChanged()
```

Границы Ctags · строки 141–141

```
141 Возвращает ActorEditorContextClientChanged
```

<a id="sym-1137913"></a>

## FActorFolders::GetActorEditorContextFolder

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 143 · prototype

```
FFolder FActorFolders::GetActorEditorContextFolder(UWorld & InWorld,bool bMustMatchCurrentLevel=true) const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124142)

Комментарий исходника

```
~ End IActorEditorContextClient interface
```

<a id="sym-1137914"></a>

## FActorFolders::SetActorEditorContextFolder

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 144 · prototype

```
void FActorFolders::SetActorEditorContextFolder(UWorld & InWorld,const FFolder & InFolder)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124143)

<a id="sym-1137915"></a>

## FActorFolders::GetWorldFolderRootObject

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 148 · prototype

```
FFolder::FRootObject FActorFolders::GetWorldFolderRootObject(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124151)

<a id="sym-1137916"></a>

## FActorFolders::BroadcastOnActorFolderCreated

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 151 · prototype

```
void FActorFolders::BroadcastOnActorFolderCreated(UWorld & InWorld,const FFolder & InFolder)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124112)

Комментарий исходника

```
Broadcast when actor folder is created.
```

<a id="sym-1137917"></a>

## FActorFolders::BroadcastOnActorFolderDeleted

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 154 · prototype

```
void FActorFolders::BroadcastOnActorFolderDeleted(UWorld & InWorld,const FFolder & InFolder)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124113)

Комментарий исходника

```
Broadcast when actor folder is deleted.
```

<a id="sym-1137918"></a>

## FActorFolders::BroadcastOnActorFolderMoved

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 157 · prototype

```
void FActorFolders::BroadcastOnActorFolderMoved(UWorld & InWorld,const FFolder & InSrcFolder,const FFolder & InDstFolder)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124114)

Комментарий исходника

```
Broadcast when actor folder has moved.
```

<a id="sym-1137919"></a>

## FActorFolders::GetOrCreateWorldFolders

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 160 · prototype

```
UWorldFolders & FActorFolders::GetOrCreateWorldFolders(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124120)

Комментарий исходника

```
Get or create a folder container for the specified world
```

<a id="sym-1137920"></a>

## FActorFolders::CreateWorldFolders

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 163 · prototype

```
UWorldFolders & FActorFolders::CreateWorldFolders(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124123)

Комментарий исходника

```
Create and update a folder container for the specified world
```

<a id="sym-1137921"></a>

## FActorFolders::OnActorFolderChanged

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 166 · prototype

```
void FActorFolders::OnActorFolderChanged(const AActor * InActor,FName OldPath)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124121)

Комментарий исходника

```
Called when an actor's folder has changed
```

<a id="sym-1137922"></a>

## FActorFolders::OnActorFolderAdded

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 169 · prototype

```
void FActorFolders::OnActorFolderAdded(UActorFolder * InActorFolder)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124132)

Комментарий исходника

```
Called when an actor folder is added
```

<a id="sym-1137923"></a>

## FActorFolders::OnWorldSaved

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 172 · prototype

```
void FActorFolders::OnWorldSaved(UWorld * World,FObjectPostSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124116)

Комментарий исходника

```
Called after a world has been saved
```

<a id="sym-1137924"></a>

## FActorFolders::SaveWorldFoldersState

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 175 · prototype

```
void FActorFolders::SaveWorldFoldersState(UWorld * World)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124117)

Комментарий исходника

```
Attempt to save the folders state
```

<a id="sym-1137925"></a>

## FActorFolders::Housekeeping

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 178 · prototype

```
void FActorFolders::Housekeeping()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124111)

Комментарий исходника

```
Remove any references to folder arrays for dead worlds
```

<a id="sym-1137926"></a>

## FActorFolders::AddFolderToWorld

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 181 · prototype

```
bool FActorFolders::AddFolderToWorld(UWorld & InWorld,const FFolder & InFolder)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124137)

Комментарий исходника

```
Add a folder to the folder map for the specified world. Does not trigger any events.
```

<a id="sym-1137927"></a>

## FActorFolders::RemoveFoldersFromWorld

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 184 · prototype

```
void FActorFolders::RemoveFoldersFromWorld(UWorld & InWorld,const TArray<FFolder> & InFolders,bool bBroadcastDelete)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124138)

Комментарий исходника

```
Removed folders from specified world. Can optionally trigger delete events.
```

<a id="sym-1137928"></a>

## FActorFolders::BroadcastOnActorEditorContextClientChanged

Source/Editor/UnrealEd/Public/EditorActorFolders.h, строка 190 · prototype

```
void FActorFolders::BroadcastOnActorEditorContextClientChanged(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124149)

Комментарий исходника

```
Called when ActorEditorContextClient changed.
```

<a id="sym-1137929"></a>

## FEditorAnalytics::ReportEvent

Source/Editor/UnrealEd/Public/EditorAnalytics.h, строка 83 · prototype

```
void FEditorAnalytics::ReportEvent(FString EventName,FString PlatformName,bool bHasCode)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116234)

Комментарий исходника

```
Reports an event to the analytics system if it is enabled

@param EventName - name of the event
@param PlatformName - name of the platform being used
```

<a id="sym-1137930"></a>

## FEditorAnalytics::ReportEvent

Source/Editor/UnrealEd/Public/EditorAnalytics.h, строка 92 · prototype

```
void FEditorAnalytics::ReportEvent(FString EventName,FString PlatformName,bool bHasCode,const TArray<FAnalyticsEventAttribute> & ExtraParams)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116235)

Комментарий исходника

```
Reports an event to the analytics system if it is enabled with some extra parameters

@param EventName - name of the event
@param PlatformName - name of the platform being used
@param ExtraParams - extra data needed by the event
```

<a id="sym-1137931"></a>

## FEditorAnalytics::ReportEvent

Source/Editor/UnrealEd/Public/EditorAnalytics.h, строка 102 · prototype

```
void FEditorAnalytics::ReportEvent(FString EventName,FString PlatformName,bool bHasCode,int32 ErrorCode,TArray<FAnalyticsEventAttribute> & ExtraParams)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116236)

Комментарий исходника

```
Reports an event to the analytics system if it is enabled with some extra parameters with an error code

@param EventName - name of the event
@param PlatformName - name of the platform being used
@param ErrorCode - error code of the event
@param ExtraParams - extra data needed by the event
```

<a id="sym-1137932"></a>

## FEditorAnalytics::ReportBuildRequirementsFailure

Source/Editor/UnrealEd/Public/EditorAnalytics.h, строка 111 · prototype

```
void FEditorAnalytics::ReportBuildRequirementsFailure(FString EventName,FString PlatformName,bool bHasCode,int32 Requirements)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116239)

Комментарий исходника

```
Reports an event to the analytics system of a build requirements failure

@param EventName - name of the event
@param PlatformName - name of the platform being used
@param Requirements - requirements that didn't pass
```

<a id="sym-1137933"></a>

## FEditorAnalytics::TranslateErrorCode

Source/Editor/UnrealEd/Public/EditorAnalytics.h, строка 116 · prototype

```
FString FEditorAnalytics::TranslateErrorCode(int32 ErrorCode)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116237)

Комментарий исходника

```
Translates the error code to something human readable
```

<a id="sym-1137934"></a>

## FEditorAnalytics::ShouldElevateMessageThroughDialog

Source/Editor/UnrealEd/Public/EditorAnalytics.h, строка 119 · prototype

```
bool FEditorAnalytics::ShouldElevateMessageThroughDialog(const int32 ErrorCode)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116238)

Комментарий исходника

```
Determine whether the error code should cause the reporter to display the message in a dialog.
```

<a id="sym-1137935"></a>

## EditorAnimUtils::FNameDuplicationRule::FNameDuplicationRule

Source/Editor/UnrealEd/Public/EditorAnimUtils.h, строка 26 · function

```
EditorAnimUtils::FNameDuplicationRule::FNameDuplicationRule()
```

AST · строки 26–28

```
27 Инициализирует — : Prefix(), Suffix(), ReplaceFrom(), ReplaceTo(), FolderPath(TEXT("/Game"))
28 Пустое тело функции.
```

<a id="sym-1137936"></a>

## EditorAnimUtils::FNameDuplicationRule::Rename

Source/Editor/UnrealEd/Public/EditorAnimUtils.h, строка 30 · prototype

```
FString EditorAnimUtils::FNameDuplicationRule::Rename(const UObject * Asset) const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124188)

<a id="sym-1137937"></a>

## EditorAnimUtils::FAnimationRetargetContext::FAnimationRetargetContext

Source/Editor/UnrealEd/Public/EditorAnimUtils.h, строка 36 · prototype

```
EditorAnimUtils::FAnimationRetargetContext::FAnimationRetargetContext(const TArray<FAssetData> & AssetsToRetarget,bool bRetargetReferredAssets,bool bInConvertAnimationDataInComponentSpaces,const FNameDuplicationRule & NameRule=FNameDuplicationRule ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124167)

<a id="sym-1137938"></a>

## EditorAnimUtils::FAnimationRetargetContext::FAnimationRetargetContext

Source/Editor/UnrealEd/Public/EditorAnimUtils.h, строка 37 · prototype

```
EditorAnimUtils::FAnimationRetargetContext::FAnimationRetargetContext(TArray<TWeakObjectPtr<UObject>> AssetsToRetarget,bool bRetargetReferredAssets,bool bInConvertAnimationDataInComponentSpaces,const FNameDuplicationRule & NameRule=FNameDuplicationRule ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124168)

<a id="sym-1137939"></a>

## EditorAnimUtils::FAnimationRetargetContext::HasAssetsToRetarget

Source/Editor/UnrealEd/Public/EditorAnimUtils.h, строка 40 · prototype

```
bool EditorAnimUtils::FAnimationRetargetContext::HasAssetsToRetarget() const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124170)

Комментарий исходника

```
Were we supplied anything that we can retarget
```

<a id="sym-1137940"></a>

## EditorAnimUtils::FAnimationRetargetContext::HasDuplicates

Source/Editor/UnrealEd/Public/EditorAnimUtils.h, строка 43 · prototype

```
bool EditorAnimUtils::FAnimationRetargetContext::HasDuplicates() const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124171)

Комментарий исходника

```
Did we duplicate any assets
```

<a id="sym-1137941"></a>

## EditorAnimUtils::FAnimationRetargetContext::GetSingleTargetObject

Source/Editor/UnrealEd/Public/EditorAnimUtils.h, строка 46 · prototype

```
UObject * EditorAnimUtils::FAnimationRetargetContext::GetSingleTargetObject() const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124173)

Комментарий исходника

```
Returns the UObject that was chosen to retarget if there was only one in the first place
```

<a id="sym-1137942"></a>

## EditorAnimUtils::FAnimationRetargetContext::GetDuplicate

Source/Editor/UnrealEd/Public/EditorAnimUtils.h, строка 49 · prototype

```
UObject * EditorAnimUtils::FAnimationRetargetContext::GetDuplicate(const UObject * OriginalObject) const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124174)

Комментарий исходника

```
Returns the duplicate of the supplied object if there is one, otherwise NULL
```

<a id="sym-1137943"></a>

## EditorAnimUtils::FAnimationRetargetContext::GetAllDuplicates

Source/Editor/UnrealEd/Public/EditorAnimUtils.h, строка 52 · prototype

```
TArray<UObject * > EditorAnimUtils::FAnimationRetargetContext::GetAllDuplicates() const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124172)

Комментарий исходника

```
return all duplicates
```

<a id="sym-1137944"></a>

## EditorAnimUtils::FAnimationRetargetContext::DuplicateAssetsToRetarget

Source/Editor/UnrealEd/Public/EditorAnimUtils.h, строка 55 · prototype

```
void EditorAnimUtils::FAnimationRetargetContext::DuplicateAssetsToRetarget(UPackage * DestinationPackage,const FNameDuplicationRule * NameRule)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124175)

Комментарий исходника

```
Duplicates the assets stored for retargetting, populating maps of original assets to new asset
```

<a id="sym-1137945"></a>

## EditorAnimUtils::FAnimationRetargetContext::RetargetAnimations

Source/Editor/UnrealEd/Public/EditorAnimUtils.h, строка 58 · prototype

```
void EditorAnimUtils::FAnimationRetargetContext::RetargetAnimations(USkeleton * OldSkeleton,USkeleton * NewSkeleton)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124176)

Комментарий исходника

```
Retarget the contained assets
```

<a id="sym-1137946"></a>

## EditorAnimUtils::FAnimationRetargetContext::AddRemappedAsset

Source/Editor/UnrealEd/Public/EditorAnimUtils.h, строка 60 · prototype

```
void EditorAnimUtils::FAnimationRetargetContext::AddRemappedAsset(UAnimationAsset * OriginalAsset,UAnimationAsset * NewAsset)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124177)

<a id="sym-1137947"></a>

## EditorAnimUtils::FAnimationRetargetContext::Initialize

Source/Editor/UnrealEd/Public/EditorAnimUtils.h, строка 80 · prototype

```
void EditorAnimUtils::FAnimationRetargetContext::Initialize(TArray<TWeakObjectPtr<UObject>> AssetsToRetarget,bool bRetargetReferredAssets)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124169)

Комментарий исходника

```
Initialize the object, only to be called by constructors
```

<a id="sym-1137948"></a>

## EditorAnimUtils::RetargetAnimations

Source/Editor/UnrealEd/Public/EditorAnimUtils.h, строка 92 · prototype

```
UObject * EditorAnimUtils::RetargetAnimations(USkeleton * OldSkeleton,USkeleton * NewSkeleton,TArray<TWeakObjectPtr<UObject>> AssetsToRetarget,bool bRetargetReferredAssets,const FNameDuplicationRule * NameRule,bool bConvertSpace)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124179)

Комментарий исходника

```
Retargets the supplied UObjects (as long as they are an animation asset), optionally duplicating them and retargeting their reference assets too

@param NewSkeleton						The skeleton the supplied assets should be retargeted to
@param AssetsToRetarget					The animation assets to copy/retarget
@param bRetargetReferredAssets			If true retargets any assets referred to by assets in AssetsToRetarget. If false then the references are cleared.
@param bDuplicatedAssetsBeforeRetarget	If true the assets are duplicated and then the duplicates are retargeted
@param bConvertSpace						Do the conversion in component space of the animation to match new target
```

<a id="sym-1137949"></a>

## EditorAnimUtils::RetargetAnimations

Source/Editor/UnrealEd/Public/EditorAnimUtils.h, строка 103 · prototype

```
UObject * EditorAnimUtils::RetargetAnimations(USkeleton * OldSkeleton,USkeleton * NewSkeleton,const TArray<FAssetData> & AssetsToRetarget,bool bRetargetReferredAssets,const FNameDuplicationRule * NameRule,bool bConvertSpace)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124180)

Комментарий исходника

```
Retargets the supplied FAssetDatas (as long as they are an animation asset), optionally duplicating them and retargetting their reference assets too

@param NewSkeleton						The skeleton the supplied assets should be retargeted to
@param AssetsToRetarget					The animation assets to copy/retarget
@param bRetargetReferredAssets			If true retargets any assets referred to by assets in AssetsToRetarget. If false then the references are cleared.
@param bDuplicatedAssetsBeforeRetarget	If true the assets are duplicated and then the duplicates are retargeted
@param bConvertSpace						Do the conversion in component space of the animation to match new target
```

<a id="sym-1137950"></a>

## EditorAnimUtils::RetargetAnimations

Source/Editor/UnrealEd/Public/EditorAnimUtils.h, строка 114 · prototype

```
UObject * EditorAnimUtils::RetargetAnimations(USkeleton * OldSkeleton,USkeleton * NewSkeleton,FAnimationRetargetContext & RetargetContext,bool bRetargetReferredAssets,const FNameDuplicationRule * NameRule)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124181)

Комментарий исходника

```
Retargets the supplied FAnimationRetargetContext, optionally duplicating the assets and retargeting the assets reference assets too. Is called by other overloads of RetargetAnimations

@param NewSkeleton						The skeleton the supplied assets should be retargeted to
@param AssetsToRetarget					The animation assets to copy/retarget
@param bRetargetReferredAssets			If true retargets any assets referred to by assets in AssetsToRetarget. If false then the references are cleared.
@param bDuplicatedAssetsBeforeRetarget	If true the assets are duplicated and then the duplicates are retargeted
@param bConvertSpace						Do the conversion in component space of the animation to match new target
```

<a id="sym-1137951"></a>

## EditorAnimUtils::GetAllAnimationSequencesReferredInBlueprint

Source/Editor/UnrealEd/Public/EditorAnimUtils.h, строка 117 · prototype

```
void EditorAnimUtils::GetAllAnimationSequencesReferredInBlueprint(UAnimBlueprint * AnimBlueprint,TArray<UAnimationAsset * > & AnimationAsset)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124184)

Комментарий исходника

```
Populates the supplied TArrays with any animation assets that this blueprint refers too
```

<a id="sym-1137952"></a>

## EditorAnimUtils::ReplaceReferredAnimationsInBlueprint

Source/Editor/UnrealEd/Public/EditorAnimUtils.h, строка 120 · prototype

```
void EditorAnimUtils::ReplaceReferredAnimationsInBlueprint(UAnimBlueprint * AnimBlueprint,const TMap<UAnimationAsset *,UAnimationAsset * > & AnimAssetReplacementMap)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124186)

Комментарий исходника

```
Replaces references to any animations found with the match animation from the map
```

<a id="sym-1137953"></a>

## EditorAnimUtils::DuplicateAssetsInternal

Source/Editor/UnrealEd/Public/EditorAnimUtils.h, строка 131 · prototype

```
TMap<UObject *,UObject * > EditorAnimUtils::DuplicateAssetsInternal(const TArray<UObject * > & AssetsToDuplicate,UPackage * DestinationPackage,const FNameDuplicationRule * NameRule)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124183)

Комментарий исходника

```
Duplicates the supplied AssetsToDuplicate and returns a map of original asset to duplicate

@param	AssetsToDuplicate	The animations to duplicate
@param	DestinationPackage	The package that the duplicates should be placed in
@param	NameRule			Options for renaming the file, adding prefix/suffix or search/replace

@return	TMap of original animation to duplicate
```

<a id="sym-1137954"></a>

## EditorAnimUtils::DuplicateAssets

Source/Editor/UnrealEd/Public/EditorAnimUtils.h, строка 143 · function

```
TMap<AssetType *,AssetType * > EditorAnimUtils::DuplicateAssets(const TArray<AssetType * > & AssetsToDuplicate,UPackage * DestinationPackage,const FNameDuplicationRule * NameRule)
```

AST · строки 143–159

```
145 Объявляет — TArray<UObject*> Assets;
146 Цикл — for(auto Iter = AssetsToDuplicate.CreateConstIterator(); Iter; ++Iter)
148   Вызывает Assets.Add(*Iter)
151 Объявляет — TMap<UObject*, UObject*> AssetMap = DuplicateAssetsInternal(Assets, DestinationPackage, NameRule);
153 Объявляет — TMap<AssetType*, AssetType*> ReturnMap;
154 Цикл — for(auto Iter = AssetMap.CreateIterator(); Iter; ++Iter)
156   Вызывает ReturnMap.Add(Cast<AssetType>(Iter->Key), Cast<AssetType>(Iter->Value))
158 Возвращает ReturnMap
```

<a id="sym-1137955"></a>

## EditorAnimUtils::GetAssetsFromProperties

Source/Editor/UnrealEd/Public/EditorAnimUtils.h, строка 162 · function

```
void EditorAnimUtils::GetAssetsFromProperties(TArray<FProperty * > InProperties,UObject * Scope,TArray<AssetType * > & OutAssets)
```

AST · строки 162–210

```
164 Вызывает check(Scope)
166 Вызывает OutAssets.Empty()
167 Перебор — for(FProperty* Prop : InProperties)
169   Если (Prop)
171     Если (FArrayProperty* ArrayProp = CastField<FArrayProperty>(Prop))
174       Объявляет — FScriptArrayHelper Helper(ArrayProp, Prop->ContainerPtrToValuePtr<uint8>(Scope));
175       Объявляет — const int32 ArrayNum = Helper.Num();
176       Цикл — for(int32 Idx = 0; Idx < ArrayNum; ++Idx)
179         Объявляет — UObject** Object = (UObject**)Helper.GetRawPtr(Idx);
180         Если (AssetType* Asset = Cast<AssetType>(*Object))
182           Вызывает OutAssets.Add(Asset)
186     Иначе
186       Если (Prop->ArrayDim > 1)
189         Цикл — for(int32 Idx = 0; Idx < Prop->ArrayDim; ++Idx)
191           Если (UObject** ResolvedObject = Prop->ContainerPtrToValuePtr<UObject*>(Scope, Idx))
193             Если (AssetType* Asset = Cast<AssetType>(*ResolvedObject))
195               Вызывает OutAssets.Add(Asset)
200       Иначе
200         Если (UObject** ResolvedObject = Prop->ContainerPtrToValuePtr<UObject*>(Scope))
203           Если (AssetType* Asset = Cast<AssetType>(*ResolvedObject))
205             Вызывает OutAssets.Add(Asset)
```

<a id="sym-1137956"></a>

## EditorAnimUtils::CopyAnimCurves

Source/Editor/UnrealEd/Public/EditorAnimUtils.h, строка 214 · prototype

```
void EditorAnimUtils::CopyAnimCurves(USkeleton * OldSkeleton,USkeleton * NewSkeleton,UAnimSequenceBase * SequenceBase,const FName ContainerName,ERawCurveTrackTypes CurveType)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124187)

Комментарий исходника

```
utility functions
```

<a id="sym-1137957"></a>

## FEditorAxisDisplayInfo::FEditorAxisDisplayInfo

Source/Editor/UnrealEd/Public/EditorAxisDisplayInfo.h, строка 13 · prototype

```
UE_API FEditorAxisDisplayInfo::FEditorAxisDisplayInfo()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124189)

<a id="sym-1137958"></a>

## FEditorAxisDisplayInfo::~FEditorAxisDisplayInfo

Source/Editor/UnrealEd/Public/EditorAxisDisplayInfo.h, строка 14 · prototype

```
FEditorAxisDisplayInfo::~FEditorAxisDisplayInfo()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1137959"></a>

## FEditorAxisDisplayInfo::GetAxisDisplayCoordinateSystem

Source/Editor/UnrealEd/Public/EditorAxisDisplayInfo.h, строка 16 · prototype

```
UE_API EAxisList::Type FEditorAxisDisplayInfo::GetAxisDisplayCoordinateSystem() const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124190)

<a id="sym-1137960"></a>

## FEditorAxisDisplayInfo::GetAxisToolTip

Source/Editor/UnrealEd/Public/EditorAxisDisplayInfo.h, строка 18 · prototype

```
UE_API FText FEditorAxisDisplayInfo::GetAxisToolTip(EAxisList::Type Axis) const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124191)

<a id="sym-1137961"></a>

## FEditorAxisDisplayInfo::GetAxisDisplayName

Source/Editor/UnrealEd/Public/EditorAxisDisplayInfo.h, строка 19 · prototype

```
UE_API FText FEditorAxisDisplayInfo::GetAxisDisplayName(EAxisList::Type Axis)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124192)

<a id="sym-1137962"></a>

## FEditorAxisDisplayInfo::GetAxisDisplayNameShort

Source/Editor/UnrealEd/Public/EditorAxisDisplayInfo.h, строка 20 · prototype

```
UE_API FText FEditorAxisDisplayInfo::GetAxisDisplayNameShort(EAxisList::Type Axis)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124193)

<a id="sym-1137963"></a>

## FEditorAxisDisplayInfo::GetAxisColor

Source/Editor/UnrealEd/Public/EditorAxisDisplayInfo.h, строка 23 · prototype

```
UE_API FLinearColor FEditorAxisDisplayInfo::GetAxisColor(EAxisList::Type Axis)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124194)

<a id="sym-1137964"></a>

## FEditorAxisDisplayInfo::UseForwardRightUpDisplayNames

Source/Editor/UnrealEd/Public/EditorAxisDisplayInfo.h, строка 25 · prototype

```
UE_API bool FEditorAxisDisplayInfo::UseForwardRightUpDisplayNames()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124196)

<a id="sym-1137965"></a>

## FEditorAxisDisplayInfo::GetRotationAxisToolTip

Source/Editor/UnrealEd/Public/EditorAxisDisplayInfo.h, строка 27 · prototype

```
UE_API FText FEditorAxisDisplayInfo::GetRotationAxisToolTip(EAxisList::Type Axis) const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124197)

<a id="sym-1137966"></a>

## FEditorAxisDisplayInfo::GetRotationAxisName

Source/Editor/UnrealEd/Public/EditorAxisDisplayInfo.h, строка 28 · prototype

```
UE_API FText FEditorAxisDisplayInfo::GetRotationAxisName(EAxisList::Type Axis)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124198)

<a id="sym-1137967"></a>

## FEditorAxisDisplayInfo::GetRotationAxisNameShort

Source/Editor/UnrealEd/Public/EditorAxisDisplayInfo.h, строка 29 · prototype

```
UE_API FText FEditorAxisDisplayInfo::GetRotationAxisNameShort(EAxisList::Type Axis)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124199)

<a id="sym-1137968"></a>

## FEditorAxisDisplayInfo::DefaultAxisComponentDisplaySwizzle

Source/Editor/UnrealEd/Public/EditorAxisDisplayInfo.h, строка 31 · prototype

```
UE_API FIntVector4 FEditorAxisDisplayInfo::DefaultAxisComponentDisplaySwizzle() const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124195)

<a id="sym-1137969"></a>

## FEditorAxisDisplayInfo::MapAxis

Source/Editor/UnrealEd/Public/EditorAxisDisplayInfo.h, строка 35 · prototype

```
UE_API EAxisList::Type FEditorAxisDisplayInfo::MapAxis(EAxisList::Type Axis) const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124200)

Комментарий исходника

```
Maps the given axis from FLU -> XYZ if the AxisDisplayCoordinateSystem is XYZ
```

<a id="sym-1137970"></a>

## FEditorAxisDisplayInfo::InitSettingsInfo

Source/Editor/UnrealEd/Public/EditorAxisDisplayInfo.h, строка 38 · prototype

```
UE_API void FEditorAxisDisplayInfo::InitSettingsInfo(double EditorStartupTime)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124201)

Комментарий исходника

```
Inits info stored in settings, like the axis colors
```

<a id="sym-1137971"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 66 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FCanDoEditorBuildDelegate,const UWorld *,FName)
```

Явное объявление · строки 66–66

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanDoEditorBuildDelegate,const UWorld *,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1137972"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 74 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(EEditorBuildResult,FDoEditorBuildDelegate,UWorld *,FName)
```

Явное объявление · строки 74–74

```
Объявляет одноадресный делегат. Аргументы объявления — (EEditorBuildResult,FDoEditorBuildDelegate,UWorld *,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1137973"></a>

## FEditorBuildUtils::FEditorAutomatedBuildSettings::FEditorAutomatedBuildSettings

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 92 · prototype

```
FEditorBuildUtils::FEditorAutomatedBuildSettings::FEditorAutomatedBuildSettings()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124272)

Комментарий исходника

```
Constructor
```

<a id="sym-1137974"></a>

## FEditorBuildUtils::EditorAutomatedBuildAndSubmit

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 134 · prototype

```
bool FEditorBuildUtils::EditorAutomatedBuildAndSubmit(const FEditorAutomatedBuildSettings & BuildSettings,FText & OutErrorMessages)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124273)

Комментарий исходника

```
Start an automated build of all current maps in the editor. Upon successful conclusion of the build, the newly
built maps will be submitted to source control.

@param	BuildSettings		Build settings used to dictate the behavior of the automated build
@param	OutErrorMessages	Error messages accumulated during the build process, if any

@return	true if the build/submission process executed successfully; false if it did not
```

<a id="sym-1137975"></a>

## FEditorBuildUtils::EditorCanBuild

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 142 · prototype

```
bool FEditorBuildUtils::EditorCanBuild(UWorld * InWorld,FName Id)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124275)

Комментарий исходника

```
Validate if the editor build matching the specified id can be executed.
@param	InWorld				WorldContext
@param	Id					Action Id specifying what kind of build is requested
@return	true if the build can be executed for the provided world
```

<a id="sym-1137976"></a>

## FEditorBuildUtils::EditorBuild

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 153 · prototype

```
bool FEditorBuildUtils::EditorBuild(UWorld * InWorld,FName Id,const bool bAllowLightingDialog=true)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124276)

Комментарий исходника

```
Perform an editor build with behavior dependent upon the specified id

@param	InWorld				WorldContext
@param	Id					Action Id specifying what kind of build is requested
@param	bAllowLightingDialog True if the build lighting dialog should be displayed if we're building lighting only

@return	true if the build completed successfully; false if it did not (or was manually canceled)
```

<a id="sym-1137977"></a>

## FEditorBuildUtils::UpdateTextureStreamingMaterialBindings

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 160 · prototype

```
void FEditorBuildUtils::UpdateTextureStreamingMaterialBindings(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124302)

Комментарий исходника

```
Update every used material texture binding (see FMaterialTextureInfo::TextureIndex)

@param	InWorld				WorldContext
```

<a id="sym-1137978"></a>

## FEditorBuildUtils::EditorBuildTextureStreaming

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 170 · prototype

```
bool FEditorBuildUtils::EditorBuildTextureStreaming(UWorld * InWorld,EViewModeIndex SelectedViewMode=VMI_Unknown)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124303)

Комментарий исходника

```
Perform an editor build for texture streaming

@param	InWorld				WorldContext
@param	SelectedViewMode	The viewmode to build the data for. Unkown when running the full build.

@return	true if the build completed successfully; false if it did not (or was manually canceled)
```

<a id="sym-1137979"></a>

## FEditorBuildUtils::EditorBuildMaterialTextureStreamingData

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 180 · prototype

```
bool FEditorBuildUtils::EditorBuildMaterialTextureStreamingData(UPackage * Package)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124305)

Комментарий исходника

```
Similar to EditorBuildTextureStreaming, but attempts to rebuild TextureStreamingData for all materials in loaded package(s).

@param	Package				If non-NULL, only looks at materials under the specified package.

@return	true if any packages were dirtied in the process.
```

<a id="sym-1137980"></a>

## FEditorBuildUtils::EditorBuildVirtualTexture

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 189 · prototype

```
bool FEditorBuildUtils::EditorBuildVirtualTexture(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124306)

Комментарий исходника

```
Perform an editor build for virtual textures

@param	InWorld				WorldContext

@return	true if the build completed successfully; false if it did not (or was manually canceled)
```

<a id="sym-1137981"></a>

## FEditorBuildUtils::EditorBuildAllLandscape

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 195 · prototype

```
void FEditorBuildUtils::EditorBuildAllLandscape(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124307)

Комментарий исходника

```
Perform an editor build for All Landscape Data
@param	InWorld				WorldContext
```

<a id="sym-1137982"></a>

## FEditorBuildUtils::IsBuildingNavigationFromUserRequest

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 202 · function

```
bool FEditorBuildUtils::IsBuildingNavigationFromUserRequest()
```

AST · строки 202–202

```
202 Возвращает bBuildingNavigationFromUserRequest
```

<a id="sym-1137983"></a>

## FEditorBuildUtils::PathBuildingFinished

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 207 · function

```
void FEditorBuildUtils::PathBuildingFinished()
```

Выполняет присваивание bBuildingNavigationFromUserRequest из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 207–207

```
207 Записывает в bBuildingNavigationFromUserRequest значение false
```

<a id="sym-1137984"></a>

## FEditorBuildUtils::AsyncBuildCompleted

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 212 · prototype

```
void FEditorBuildUtils::AsyncBuildCompleted()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124284)

Комментарий исходника

```
Call this when an async custom build step has completed (successfully or not).
```

<a id="sym-1137985"></a>

## FEditorBuildUtils::IsBuildCurrentlyRunning

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 217 · prototype

```
bool FEditorBuildUtils::IsBuildCurrentlyRunning()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124285)

Комментарий исходника

```
Is there currently an (async) build in progress?
```

<a id="sym-1137986"></a>

## FEditorBuildUtils::RegisterCustomBuildType

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 228 · prototype

```
void FEditorBuildUtils::RegisterCustomBuildType(const FName Id,const FDoEditorBuildDelegate & DoBuild,const FName BuildAllExtensionPoint,const FText & MenuEntryLabel=FText::GetEmpty (),const FText & MenuSectionLabel=FText::GetEmpty (),bool bExternalProcess=false)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124286)

Комментарий исходника

```
Register a custom build type.
@param Id The identifier to use for this build type.
@param DoBuild The delegate to execute to run this build.
@param BuildAllExtensionPoint If a valid name, run this build *before* running the build with this id when performing a Build All.
@param MenuEntryLabel If non empty, will be used as label for the command in the menu. Otherwise `Build {FText::FromName(Id)}` will be used.
@param MenuSectionLabel If non empty, will be used a label for a new submenu for this build type. Otherwise the entry will be created under `External Types`.
@param bExternalProcess If build spawns an external process.
```

<a id="sym-1137987"></a>

## FEditorBuildUtils::RegisterCustomBuildType

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 246 · prototype

```
void FEditorBuildUtils::RegisterCustomBuildType(const FName Id,const FCanDoEditorBuildDelegate & CanDoBuild,const FDoEditorBuildDelegate & DoBuild,const FName BuildAllExtensionPoint,const FText & MenuEntryLabel=FText::GetEmpty (),const FText & MenuSectionLabel=FText::GetEmpty (),bool bExternalProcess=false)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124287)

Комментарий исходника

```
Register a custom build type.
@param Id The identifier to use for this build type.
@param CanDoBuild The delegate to validate if a given build could be executed.
@param DoBuild The delegate to execute to run this build.
@param BuildAllExtensionPoint If a valid name, run this build *before* running the build with this id when performing a Build All.
@param MenuEntryLabel If non empty, will be used as label for the command in the menu. Otherwise `Build {FText::FromName(Id)}` will be used.
@param MenuSectionLabel If non empty, will be used a label for a new submenu for this build type. Otherwise the entry will be created under `External Types`.
@param bExternalProcess If build spawns an external process.
```

<a id="sym-1137988"></a>

## FEditorBuildUtils::UnregisterCustomBuildType

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 260 · prototype

```
void FEditorBuildUtils::UnregisterCustomBuildType(FName Id)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124288)

Комментарий исходника

```
Unregister a custom build type.
@param Id The identifier of the build type to unregister.
```

<a id="sym-1137989"></a>

## FEditorBuildUtils::GetBuildTypes

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 266 · prototype

```
void FEditorBuildUtils::GetBuildTypes(TArray<FName> & RegisteredBuildTypes)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124289)

Комментарий исходника

```
Fills `RegisteredBuildTypes` with the names of all build types registered by 'RegisterCustomBuildType'.
@param RegisteredBuildTypes Names of all registered build types.
```

<a id="sym-1137990"></a>

## FEditorBuildUtils::GetBuildTypesLocalizedLabels

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 273 · prototype

```
void FEditorBuildUtils::GetBuildTypesLocalizedLabels(TArray<FText> & RegisteredBuildTypesEntryLabels,TArray<FText> & RegisteredBuildTypesSectionLabels)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124290)

Комментарий исходника

```
Fills provided arrays with localized menu entry and section labels.
@param RegisteredBuildTypesEntryLabels Labels for each registered build types. Can be empty.
@param RegisteredBuildTypesSectionLabels Labels for each registered build types section where the entry should reside. Can be empty.
```

<a id="sym-1137991"></a>

## FEditorBuildUtils::RunWorldPartitionBuilder

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 287 · prototype

```
bool FEditorBuildUtils::RunWorldPartitionBuilder(const FString & MapToLoad,const FText & ProgressText,const FText & CancelledText,const FText & FailureText,const FString & CommandLineArguments,TFunction<void (FScopedSlowTask &)> UpdateSlowTask=TFunction<void (FScopedSlowTask &)> ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124283)

Комментарий исходника

```
Runs another instance of the current executable with the provided command line arguments.
On success the current level will be unloaded. Using `MapToLoad` allows to reload that specific level to reflect the changes.
@param MapToLoad Map to load after successfully run the process
@param ProgressText Message used by the progress dialog
@param CancelledText Message shown to the user after cancelling the task 
@param FailureText Message shown to the user if the process returned an error code
@param CommandLineArguments Arguments passed to the other instance commandline
@param OnProcRunningTick Function that will be called periodically while the builder process is running (can be used to update progress).

@return True if process completed without returning any error code.
```

<a id="sym-1137992"></a>

## FEditorBuildUtils::LogErrorMessage

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 303 · prototype

```
void FEditorBuildUtils::LogErrorMessage(const FText & InErrorMessage,FText & OutAccumulatedErrors)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124277)

Комментарий исходника

```
Private helper method to log an error both to GWarn and to the build's list of accumulated errors

@param	InErrorMessage			Message to log to GWarn/add to list of errors
@param	OutAccumulatedErrors	List of errors accumulated during a build process so far
```

<a id="sym-1137993"></a>

## FEditorBuildUtils::ProcessAutomatedBuildBehavior

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 320 · prototype

```
bool FEditorBuildUtils::ProcessAutomatedBuildBehavior(EAutomatedBuildBehavior InBehavior,const FText & InErrorMsg,FText & OutAccumulatedErrors)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124278)

Комментарий исходника

```
Helper method to handle automated build behavior in the event of an error. Depending on the specified behavior, one of three
results are possible:
a) User is prompted on whether to proceed with the automated build or not,
b) The error is regarded as a build-stopper and the method returns failure,
or
c) The error is acknowledged but not regarded as a build-stopper, and the method returns success.
In any event, the error is logged for the user's information.

@param	InBehavior				Behavior to use to respond to the error
@param	InErrorMsg				Error to log
@param	OutAccumulatedErrors	List of errors accumulated from the build process so far; InErrorMsg will be added to the list

@return	true if the build should proceed after processing the error behavior; false if it should not
```

<a id="sym-1137994"></a>

## FEditorBuildUtils::PrepForAutomatedBuild

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 331 · prototype

```
bool FEditorBuildUtils::PrepForAutomatedBuild(const FEditorAutomatedBuildSettings & BuildSettings,TSet<UPackage * > & OutPkgsToSubmit,FText & OutErrorMessages)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124279)

Комментарий исходника

```
Helper method designed to perform the necessary preparations required to complete an automated editor build

@param	BuildSettings		Build settings that will be used for the editor build
@param	OutPkgsToSubmit		Set of packages that need to be saved and submitted after a successful build
@param	OutErrorMessages	Errors that resulted from the preparation (may or may not force the build to stop, depending on build settings)

@return	true if the preparation was successful and the build should continue; false if the preparation failed and the build should be aborted
```

<a id="sym-1137995"></a>

## FEditorBuildUtils::SubmitPackagesForAutomatedBuild

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 339 · prototype

```
void FEditorBuildUtils::SubmitPackagesForAutomatedBuild(const TSet<UPackage * > & InPkgsToSubmit,const FEditorAutomatedBuildSettings & BuildSettings)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124280)

Комментарий исходника

```
Helper method to submit packages to source control as part of the automated build process

@param	InPkgsToSubmit	Set of packages which should be submitted to source control
@param	BuildSettings	Build settings used during the automated build
```

<a id="sym-1137996"></a>

## FEditorBuildUtils::TriggerNavigationBuilder

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 347 · prototype

```
void FEditorBuildUtils::TriggerNavigationBuilder(UWorld * & InOutWorld,FName Id)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124281)

Комментарий исходника

```
Trigger navigation builder to (re)generate NavMesh 

@param	InOutWorld		WorldContext
@param	Id	Build options requested
```

<a id="sym-1137997"></a>

## FEditorBuildUtils::WorldPartitionBuildNavigation

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 349 · prototype

```
bool FEditorBuildUtils::WorldPartitionBuildNavigation(const FString & InLongPackageName)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124282)

<a id="sym-1137998"></a>

## FEditorBuildUtils::TriggerHierarchicalLODBuilder

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 356 · prototype

```
void FEditorBuildUtils::TriggerHierarchicalLODBuilder(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124298)

Комментарий исходника

```
Trigger HLOD builder to (re)generate HLOD actors

@param	InWorld			WorldContext
```

<a id="sym-1137999"></a>

## FEditorBuildUtils::TriggerMinimapBuilder

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 363 · prototype

```
void FEditorBuildUtils::TriggerMinimapBuilder(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124299)

Комментарий исходника

```
Trigger minimap builder to (re)generate minimap

@param	InWorld			WorldContext
```

<a id="sym-1138000"></a>

## FEditorBuildUtils::TriggerLandscapeSplineMeshesBuilder

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 370 · prototype

```
void FEditorBuildUtils::TriggerLandscapeSplineMeshesBuilder(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124300)

Комментарий исходника

```
Trigger LandscapeSplineMeshes builder to (re)generate landscape spline meshes actors

@param	InWorld			WorldContext
```

