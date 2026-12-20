# Записи 414001–415000

[По модулям](README.md) · [Предыдущий том](symbols-0414.md) · [Следующий том](symbols-0416.md)

<a id="sym-414001"></a>

## UInterchangeSkeletalMeshFactory::BeginImportAsset_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeSkeletalMeshFactory.h, строка 115 · prototype

```
UE_API FImportAssetResult UInterchangeSkeletalMeshFactory::BeginImportAsset_GameThread(const FImportAssetObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413281)

<a id="sym-414002"></a>

## UInterchangeSkeletalMeshFactory::ImportAsset_Async

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeSkeletalMeshFactory.h, строка 116 · prototype

```
UE_API FImportAssetResult UInterchangeSkeletalMeshFactory::ImportAsset_Async(const FImportAssetObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413282)

<a id="sym-414003"></a>

## UInterchangeSkeletalMeshFactory::EndImportAsset_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeSkeletalMeshFactory.h, строка 117 · prototype

```
UE_API FImportAssetResult UInterchangeSkeletalMeshFactory::EndImportAsset_GameThread(const FImportAssetObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413284)

<a id="sym-414004"></a>

## UInterchangeSkeletalMeshFactory::Cancel

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeSkeletalMeshFactory.h, строка 118 · prototype

```
UE_API void UInterchangeSkeletalMeshFactory::Cancel()
```

[Разбор связанной реализации](symbols-0414.md#sym-413286)

<a id="sym-414005"></a>

## UInterchangeSkeletalMeshFactory::SetupObject_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeSkeletalMeshFactory.h, строка 119 · prototype

```
UE_API void UInterchangeSkeletalMeshFactory::SetupObject_GameThread(const FSetupObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413287)

<a id="sym-414006"></a>

## UInterchangeSkeletalMeshFactory::BuildObject_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeSkeletalMeshFactory.h, строка 120 · prototype

```
UE_API void UInterchangeSkeletalMeshFactory::BuildObject_GameThread(const FSetupObjectParams & Arguments,bool & OutPostEditchangeCalled)
```

[Разбор связанной реализации](symbols-0414.md#sym-413293)

<a id="sym-414007"></a>

## UInterchangeSkeletalMeshFactory::FinalizeObject_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeSkeletalMeshFactory.h, строка 121 · prototype

```
UE_API void UInterchangeSkeletalMeshFactory::FinalizeObject_GameThread(const FSetupObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413294)

<a id="sym-414008"></a>

## UInterchangeSkeletalMeshFactory::GetSourceFilenames

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeSkeletalMeshFactory.h, строка 122 · prototype

```
UE_API bool UInterchangeSkeletalMeshFactory::GetSourceFilenames(const UObject * Object,TArray<FString> & OutSourceFilenames) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413295)

<a id="sym-414009"></a>

## UInterchangeSkeletalMeshFactory::SetSourceFilename

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeSkeletalMeshFactory.h, строка 123 · prototype

```
UE_API bool UInterchangeSkeletalMeshFactory::SetSourceFilename(const UObject * Object,const FString & SourceFilename,int32 SourceIndex) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413296)

<a id="sym-414010"></a>

## UInterchangeSkeletalMeshFactory::SetReimportSourceIndex

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeSkeletalMeshFactory.h, строка 124 · prototype

```
UE_API bool UInterchangeSkeletalMeshFactory::SetReimportSourceIndex(const UObject * Object,int32 SourceIndex) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413300)

<a id="sym-414011"></a>

## UInterchangeSkeletalMeshFactory::BackupSourceData

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeSkeletalMeshFactory.h, строка 125 · prototype

```
UE_API void UInterchangeSkeletalMeshFactory::BackupSourceData(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413297)

<a id="sym-414012"></a>

## UInterchangeSkeletalMeshFactory::ReinstateSourceData

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeSkeletalMeshFactory.h, строка 126 · prototype

```
UE_API void UInterchangeSkeletalMeshFactory::ReinstateSourceData(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413298)

<a id="sym-414013"></a>

## UInterchangeSkeletalMeshFactory::ClearBackupSourceData

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeSkeletalMeshFactory.h, строка 127 · prototype

```
UE_API void UInterchangeSkeletalMeshFactory::ClearBackupSourceData(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413299)

<a id="sym-414014"></a>

## UInterchangeSkeletonFactory::GetFactoryClass

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeSkeletonFactory.h, строка 23 · prototype

```
UE_API UClass * UInterchangeSkeletonFactory::GetFactoryClass() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413302)

<a id="sym-414015"></a>

## UInterchangeSkeletonFactory::GetFactoryAssetType

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeSkeletonFactory.h, строка 24 · function

```
EInterchangeFactoryAssetType UInterchangeSkeletonFactory::GetFactoryAssetType()
```

AST · строки 24–24

```
24 Возвращает EInterchangeFactoryAssetType::Meshes
```

<a id="sym-414016"></a>

## UInterchangeSkeletonFactory::BeginImportAsset_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeSkeletonFactory.h, строка 25 · prototype

```
UE_API FImportAssetResult UInterchangeSkeletonFactory::BeginImportAsset_GameThread(const FImportAssetObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413303)

<a id="sym-414017"></a>

## UInterchangeSkeletonFactory::GetObjectToReimport

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeSkeletonFactory.h, строка 27 · prototype

```
UE_API UObject * UInterchangeSkeletonFactory::GetObjectToReimport(UObject * ReimportObject,const UInterchangeFactoryBaseNode & FactoryNode,const FString & PackageName,const FString & AssetName,const FString & SubPathString)
```

[Разбор связанной реализации](symbols-0414.md#sym-413304)

<a id="sym-414018"></a>

## UInterchangeStaticMeshFactory::GetFactoryClass

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeStaticMeshFactory.h, строка 35 · prototype

```
UE_API UClass * UInterchangeStaticMeshFactory::GetFactoryClass() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413317)

<a id="sym-414019"></a>

## UInterchangeStaticMeshFactory::GetFactoryAssetType

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeStaticMeshFactory.h, строка 36 · function

```
EInterchangeFactoryAssetType UInterchangeStaticMeshFactory::GetFactoryAssetType()
```

AST · строки 36–36

```
36 Возвращает EInterchangeFactoryAssetType::Meshes
```

<a id="sym-414020"></a>

## UInterchangeStaticMeshFactory::CreatePayloadTasks

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeStaticMeshFactory.h, строка 37 · prototype

```
UE_API void UInterchangeStaticMeshFactory::CreatePayloadTasks(const FImportAssetObjectParams & Arguments,bool bAsync,TArray<TSharedPtr<UE::Interchange::FInterchangeTaskBase>> & PayloadTasks)
```

[Разбор связанной реализации](symbols-0414.md#sym-413318)

<a id="sym-414021"></a>

## UInterchangeStaticMeshFactory::BeginImportAsset_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeStaticMeshFactory.h, строка 38 · prototype

```
UE_API FImportAssetResult UInterchangeStaticMeshFactory::BeginImportAsset_GameThread(const FImportAssetObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413321)

<a id="sym-414022"></a>

## UInterchangeStaticMeshFactory::ImportAsset_Async

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeStaticMeshFactory.h, строка 39 · prototype

```
UE_API FImportAssetResult UInterchangeStaticMeshFactory::ImportAsset_Async(const FImportAssetObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413322)

<a id="sym-414023"></a>

## UInterchangeStaticMeshFactory::EndImportAsset_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeStaticMeshFactory.h, строка 40 · prototype

```
UE_API FImportAssetResult UInterchangeStaticMeshFactory::EndImportAsset_GameThread(const FImportAssetObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413324)

<a id="sym-414024"></a>

## UInterchangeStaticMeshFactory::SetupObject_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeStaticMeshFactory.h, строка 41 · prototype

```
UE_API void UInterchangeStaticMeshFactory::SetupObject_GameThread(const FSetupObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413328)

<a id="sym-414025"></a>

## UInterchangeStaticMeshFactory::BuildObject_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeStaticMeshFactory.h, строка 42 · prototype

```
UE_API void UInterchangeStaticMeshFactory::BuildObject_GameThread(const FSetupObjectParams & Arguments,bool & OutPostEditchangeCalled)
```

[Разбор связанной реализации](symbols-0414.md#sym-413332)

<a id="sym-414026"></a>

## UInterchangeStaticMeshFactory::GetSourceFilenames

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeStaticMeshFactory.h, строка 43 · prototype

```
UE_API bool UInterchangeStaticMeshFactory::GetSourceFilenames(const UObject * Object,TArray<FString> & OutSourceFilenames) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413333)

<a id="sym-414027"></a>

## UInterchangeStaticMeshFactory::SetSourceFilename

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeStaticMeshFactory.h, строка 44 · prototype

```
UE_API bool UInterchangeStaticMeshFactory::SetSourceFilename(const UObject * Object,const FString & SourceFilename,int32 SourceIndex) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413334)

<a id="sym-414028"></a>

## UInterchangeStaticMeshFactory::BackupSourceData

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeStaticMeshFactory.h, строка 45 · prototype

```
UE_API void UInterchangeStaticMeshFactory::BackupSourceData(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413335)

<a id="sym-414029"></a>

## UInterchangeStaticMeshFactory::ReinstateSourceData

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeStaticMeshFactory.h, строка 46 · prototype

```
UE_API void UInterchangeStaticMeshFactory::ReinstateSourceData(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413336)

<a id="sym-414030"></a>

## UInterchangeStaticMeshFactory::ClearBackupSourceData

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeStaticMeshFactory.h, строка 47 · prototype

```
UE_API void UInterchangeStaticMeshFactory::ClearBackupSourceData(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413337)

<a id="sym-414031"></a>

## UInterchangeStaticMeshFactory::CommitMeshDescriptions

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeStaticMeshFactory.h, строка 64 · prototype

```
UE_API void UInterchangeStaticMeshFactory::CommitMeshDescriptions(UStaticMesh & StaticMesh)
```

[Разбор связанной реализации](symbols-0414.md#sym-413325)

<a id="sym-414032"></a>

## UInterchangeStaticMeshFactory::BuildFromMeshDescriptions

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeStaticMeshFactory.h, строка 65 · prototype

```
UE_API void UInterchangeStaticMeshFactory::BuildFromMeshDescriptions(UStaticMesh & StaticMesh)
```

[Разбор связанной реализации](symbols-0414.md#sym-413326)

<a id="sym-414033"></a>

## UInterchangeStaticMeshFactory::SetupSourceModelsSettings

Plugins/Interchange/Runtime/Source/Import/Public/Mesh/InterchangeStaticMeshFactory.h, строка 68 · prototype

```
UE_API void UInterchangeStaticMeshFactory::SetupSourceModelsSettings(UStaticMesh & StaticMesh,const TArray<FMeshDescription> & LodMeshDescriptions,bool bAutoComputeLODScreenSizes,const TArray<float> & LodScreenSizes,int32 PreviousLodCount,int32 FinalLodCount,bool bIsAReimport)
```

[Разбор связанной реализации](symbols-0414.md#sym-413327)

<a id="sym-414034"></a>

## UInterchangeActorFactory::GetFactoryClass

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeActorFactory.h, строка 29 · prototype

```
UE_API UClass * UInterchangeActorFactory::GetFactoryClass() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413338)

<a id="sym-414035"></a>

## UInterchangeActorFactory::ExecuteResetObjectProperties

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeActorFactory.h, строка 32 · prototype

```
UE_API void UInterchangeActorFactory::ExecuteResetObjectProperties(const UInterchangeBaseNodeContainer * BaseNodeContainer,UInterchangeFactoryBaseNode * FactoryNode,UObject * ImportedObject)
```

[Разбор связанной реализации](symbols-0414.md#sym-413339)

<a id="sym-414036"></a>

## UInterchangeActorFactory::ImportSceneObject_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeActorFactory.h, строка 34 · prototype

```
UE_API UObject * UInterchangeActorFactory::ImportSceneObject_GameThread(const UInterchangeFactoryBase::FImportSceneObjectsParams & CreateSceneObjectsParams)
```

[Разбор связанной реализации](symbols-0414.md#sym-413344)

<a id="sym-414037"></a>

## UInterchangeActorFactory::ProcessTags

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeActorFactory.h, строка 39 · prototype

```
UE_API void UInterchangeActorFactory::ProcessTags(UInterchangeActorFactoryNode * FactoryNode,AActor * SpawnedActor)
```

[Разбор связанной реализации](symbols-0414.md#sym-413346)

<a id="sym-414038"></a>

## UInterchangeActorFactory::ProcessLayerNames

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeActorFactory.h, строка 40 · prototype

```
UE_API void UInterchangeActorFactory::ProcessLayerNames(UInterchangeActorFactoryNode * FactoryNode,AActor * SpawnedActor)
```

[Разбор связанной реализации](symbols-0414.md#sym-413347)

<a id="sym-414039"></a>

## UInterchangeActorFactory::AddUniqueLayersToWorld

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeActorFactory.h, строка 42 · prototype

```
UE_API void UInterchangeActorFactory::AddUniqueLayersToWorld(UWorld * World,const TSet<FString> & LayerNames)
```

[Разбор связанной реализации](symbols-0414.md#sym-413348)

<a id="sym-414040"></a>

## UInterchangeActorFactory::ProcessActor

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeActorFactory.h, строка 51 · prototype

```
UE_API UObject * UInterchangeActorFactory::ProcessActor(AActor & SpawnedActor,const UInterchangeActorFactoryNode & FactoryNode,const UInterchangeBaseNodeContainer & NodeContainer,const FImportSceneObjectsParams & Params)
```

[Разбор связанной реализации](symbols-0414.md#sym-413345)

Комментарий исходника

```
Method called in UInterchangeActorFactory::ImportSceneObject_GameThread to allow
child class to complete the creation of the actor.
This method is expected to return the UOBject to apply the factory node's custom attributes to.
```

<a id="sym-414041"></a>

## UInterchangeActorFactory::ApplyAllCustomAttributesToObject

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeActorFactory.h, строка 58 · prototype

```
UE_API void UInterchangeActorFactory::ApplyAllCustomAttributesToObject(const UInterchangeFactoryBase::FImportSceneObjectsParams & CreateSceneObjectsParams,AActor & SpawnedActor,UObject * ObjectToUpdate)
```

[Разбор связанной реализации](symbols-0414.md#sym-413349)

Комментарий исходника

```
Method used to apply all the custom attributes to the Actor or its sub components.
Base class method will simply use ActorHelper to apply all the custom attributes to the object.
```

<a id="sym-414042"></a>

## UInterchangeActorFactory::LogMessage

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeActorFactory.h, строка 61 · function

```
void UInterchangeActorFactory::LogMessage(const FImportSceneObjectsParams & Params,const FText & Message,const FString & ActorLabel)
```

AST · строки 61–65

```
63 Объявляет — T* Item = /*Super::*/AddMessage<T>();
64 Вызывает FillMessage(Params, Message, ActorLabel, *Item)
```

<a id="sym-414043"></a>

## UInterchangeActorFactory::FillMessage

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeActorFactory.h, строка 68 · function

```
void UInterchangeActorFactory::FillMessage(const FImportSceneObjectsParams & Params,const FText & Message,const FString & ActorLabel,T & Result)
```

AST · строки 68–79

```
70 Записывает в Result.SourceAssetName значение Params.SourceData ? Params.SourceData->GetFilename() : TEXT("Unknown file")
71 Записывает в Result.DestinationAssetName значение Params.ObjectName
72 Записывает в Result.AssetType значение GetFactoryClass()
73 Записывает в Result.Text значение Message
75 Если (!ActorLabel.IsEmpty())
77   Записывает в Result.AssetFriendlyName значение ActorLabel
```

<a id="sym-414044"></a>

## UE::Interchange::ActorHelper::GetSpawnedParentActor

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeActorHelper.h, строка 26 · prototype

```
UE_API AActor * UE::Interchange::ActorHelper::GetSpawnedParentActor(const UInterchangeBaseNodeContainer * NodeContainer,const UInterchangeActorFactoryNode * FactoryNode)
```

[Разбор связанной реализации](symbols-0414.md#sym-413350)

Комментарий исходника

```
Returns the parent actor of the actor described by the FactoryNode using the node hierarchy.
```

<a id="sym-414045"></a>

## UE::Interchange::ActorHelper::SpawnFactoryActor

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeActorHelper.h, строка 32 · prototype

```
UE_API AActor * UE::Interchange::ActorHelper::SpawnFactoryActor(const UInterchangeFactoryBase::FImportSceneObjectsParams & CreateSceneObjectsParams,FText & OutReason)
```

[Разбор связанной реализации](symbols-0414.md#sym-413351)

Комментарий исходника

```
Spawns and return a AAActor using the given SceneObjectsParam.
The actor's parent will be determine by the node hierarchy and its type by the factory node's ObjectClass.
```

<a id="sym-414046"></a>

## UE::Interchange::ActorHelper::SpawnFactoryActor

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeActorHelper.h, строка 33 · prototype

```
UE_API AActor * UE::Interchange::ActorHelper::SpawnFactoryActor(const UInterchangeFactoryBase::FImportSceneObjectsParams & CreateSceneObjectsParams)
```

[Разбор связанной реализации](symbols-0414.md#sym-413353)

<a id="sym-414047"></a>

## UE::Interchange::ActorHelper::FindAssetInstanceFactoryNode

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeActorHelper.h, строка 38 · prototype

```
UE_API const UInterchangeFactoryBaseNode * UE::Interchange::ActorHelper::FindAssetInstanceFactoryNode(const UInterchangeBaseNodeContainer * NodeContainer,const UInterchangeFactoryBaseNode * ActorFactoryNode)
```

[Разбор связанной реализации](symbols-0414.md#sym-413354)

Комментарий исходника

```
Returns the factory node of the asset instanced by ActorFactoryNode.
```

<a id="sym-414048"></a>

## UE::Interchange::ActorHelper::ApplySlotMaterialDependencies

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeActorHelper.h, строка 46 · prototype

```
UE_API void UE::Interchange::ActorHelper::ApplySlotMaterialDependencies(const UInterchangeBaseNodeContainer & NodeContainer,const UInterchangeMeshActorFactoryNode & ActorFactoryNode,UMeshComponent & MeshComponent,const UInterchangeMeshActorFactoryNode * PreviousActorFactoryNode=nullptr)
```

[Разбор связанной реализации](symbols-0414.md#sym-413355)

Комментарий исходника

```
Applies material slot dependencies stored in ActorFactoryNode to MeshComponent.
In case of a reimport, PreviousActorFactoryNode is used to determine which slots should be updated
according to the requested import strategy associated with ActorFactoryNode, i.e. do nothing, apply imported slots,
apply imported slots while preserving changes made after the last import or reimport.
```

<a id="sym-414049"></a>

## UE::Interchange::ActorHelper::ApplyAllCustomAttributes

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeActorHelper.h, строка 52 · prototype

```
UE_API void UE::Interchange::ActorHelper::ApplyAllCustomAttributes(const UInterchangeFactoryBase::FImportSceneObjectsParams & CreateSceneObjectsParams,UObject & ObjectToUpdate)
```

[Разбор связанной реализации](symbols-0414.md#sym-413357)

Комментарий исходника

```
Applies custom attributes from to ObjectToUpdate based on content of CreateSceneObjectsParams
Reimport policies will be applied if applicable
```

<a id="sym-414050"></a>

## UE::Interchange::ActorHelper::AddInterchangeAssetUserDataToActor

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeActorHelper.h, строка 57 · prototype

```
UE_API void UE::Interchange::ActorHelper::AddInterchangeAssetUserDataToActor(AActor * Actor,const UInterchangeSceneImportAsset * SceneImportAsset,const UInterchangeFactoryBaseNode * FactoryNode)
```

[Разбор связанной реализации](symbols-0414.md#sym-413358)

Комментарий исходника

```
Adds metadata to Actor via UInterchangeAssetUserData
```

<a id="sym-414051"></a>

## UE::Interchange::ActorHelper::AddInterchangeLevelAssetUserDataToWorld

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeActorHelper.h, строка 62 · prototype

```
UE_API void UE::Interchange::ActorHelper::AddInterchangeLevelAssetUserDataToWorld(UWorld * World,const UInterchangeSceneImportAsset * SceneImportAsset)
```

[Разбор связанной реализации](symbols-0414.md#sym-413359)

Комментарий исходника

```
Adds metadata to Actor via UInterchangeAssetUserData
```

<a id="sym-414052"></a>

## UInterchangeCineCameraActorFactory::GetFactoryClass

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeCameraActorFactory.h, строка 23 · prototype

```
UE_API UClass * UInterchangeCineCameraActorFactory::GetFactoryClass() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413361)

<a id="sym-414053"></a>

## UInterchangeCineCameraActorFactory::ProcessActor

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeCameraActorFactory.h, строка 31 · prototype

```
UE_API UObject * UInterchangeCineCameraActorFactory::ProcessActor(class AActor & SpawnedActor,const UInterchangeActorFactoryNode & FactoryNode,const UInterchangeBaseNodeContainer & NodeContainer,const FImportSceneObjectsParams & Params)
```

[Разбор связанной реализации](symbols-0414.md#sym-413362)

<a id="sym-414054"></a>

## UInterchangeCineCameraActorFactory::ApplyAllCustomAttributesToObject

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeCameraActorFactory.h, строка 33 · prototype

```
UE_API void UInterchangeCineCameraActorFactory::ApplyAllCustomAttributesToObject(const UInterchangeFactoryBase::FImportSceneObjectsParams & CreateSceneObjectsParams,AActor & SpawnedActor,UObject * ObjectToUpdate)
```

[Разбор связанной реализации](symbols-0414.md#sym-413363)

<a id="sym-414055"></a>

## UInterchangeCameraActorFactory::GetFactoryClass

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeCameraActorFactory.h, строка 48 · prototype

```
UE_API UClass * UInterchangeCameraActorFactory::GetFactoryClass() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413364)

<a id="sym-414056"></a>

## UInterchangeCameraActorFactory::ProcessActor

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeCameraActorFactory.h, строка 56 · prototype

```
UE_API UObject * UInterchangeCameraActorFactory::ProcessActor(class AActor & SpawnedActor,const UInterchangeActorFactoryNode & FactoryNode,const UInterchangeBaseNodeContainer & NodeContainer,const FImportSceneObjectsParams & Params)
```

[Разбор связанной реализации](symbols-0414.md#sym-413365)

<a id="sym-414057"></a>

## UInterchangeCameraActorFactory::ApplyAllCustomAttributesToObject

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeCameraActorFactory.h, строка 58 · prototype

```
UE_API void UInterchangeCameraActorFactory::ApplyAllCustomAttributesToObject(const UInterchangeFactoryBase::FImportSceneObjectsParams & CreateSceneObjectsParams,AActor & SpawnedActor,UObject * ObjectToUpdate)
```

[Разбор связанной реализации](symbols-0414.md#sym-413366)

<a id="sym-414058"></a>

## UInterchangeDecalActorFactory::GetFactoryClass

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeDecalActorFactory.h, строка 22 · prototype

```
UE_API UClass * UInterchangeDecalActorFactory::GetFactoryClass() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413367)

<a id="sym-414059"></a>

## UInterchangeDecalActorFactory::ProcessActor

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeDecalActorFactory.h, строка 30 · prototype

```
UE_API UObject * UInterchangeDecalActorFactory::ProcessActor(class AActor & SpawnedActor,const UInterchangeActorFactoryNode & FactoryNode,const UInterchangeBaseNodeContainer & NodeContainer,const FImportSceneObjectsParams & Params)
```

[Разбор связанной реализации](symbols-0414.md#sym-413368)

<a id="sym-414060"></a>

## UInterchangeGeometryCacheActorFactory::GetFactoryClass

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeGeometryCacheActorFactory.h, строка 29 · prototype

```
UE_API UClass * UInterchangeGeometryCacheActorFactory::GetFactoryClass() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413369)

<a id="sym-414061"></a>

## UInterchangeGeometryCacheActorFactory::SetupObject_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeGeometryCacheActorFactory.h, строка 31 · prototype

```
UE_API void UInterchangeGeometryCacheActorFactory::SetupObject_GameThread(const FSetupObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413371)

<a id="sym-414062"></a>

## UInterchangeGeometryCacheActorFactory::ImportSceneObject_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeGeometryCacheActorFactory.h, строка 33 · prototype

```
UObject * UInterchangeGeometryCacheActorFactory::ImportSceneObject_GameThread(const UInterchangeFactoryBase::FImportSceneObjectsParams & CreateSceneObjectsParams)
```

[Разбор связанной реализации](symbols-0414.md#sym-413372)

<a id="sym-414063"></a>

## UInterchangeGeometryCacheActorFactory::ProcessActor

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeGeometryCacheActorFactory.h, строка 42 · prototype

```
UE_API UObject * UInterchangeGeometryCacheActorFactory::ProcessActor(class AActor & SpawnedActor,const UInterchangeActorFactoryNode & FactoryNode,const UInterchangeBaseNodeContainer & NodeContainer,const FImportSceneObjectsParams & Params)
```

[Разбор связанной реализации](symbols-0414.md#sym-413370)

<a id="sym-414064"></a>

## UInterchangeGeometryCacheActorFactory::ExecuteResetObjectProperties

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeGeometryCacheActorFactory.h, строка 45 · prototype

```
UE_API void UInterchangeGeometryCacheActorFactory::ExecuteResetObjectProperties(const UInterchangeBaseNodeContainer * BaseNodeContainer,UInterchangeFactoryBaseNode * FactoryNode,UObject * ImportedObject)
```

[Разбор связанной реализации](symbols-0414.md#sym-413373)

<a id="sym-414065"></a>

## UInterchangeGeometryCacheActorFactory::ApplyGeometryCacheToComponent

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeGeometryCacheActorFactory.h, строка 52 · prototype

```
void UInterchangeGeometryCacheActorFactory::ApplyGeometryCacheToComponent(const UInterchangeFactoryBaseNode * MeshNode,UGeometryCacheComponent * GeometryCacheComponent,const UInterchangeBaseNodeContainer & NodeContainer,const UInterchangeMeshActorFactoryNode * MeshFactoryNode)
```

[Разбор связанной реализации](symbols-0414.md#sym-413374)

Комментарий исходника

```
Helper function to assign a static mesh to its component while checking for other settings like navigation bounds and material dependencies.
```

<a id="sym-414066"></a>

## UInterchangeHeterogeneousVolumeActorFactory::GetFactoryClass

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeHeterogeneousVolumeActorFactory.h, строка 20 · prototype

```
UE_API UClass * UInterchangeHeterogeneousVolumeActorFactory::GetFactoryClass() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413375)

<a id="sym-414067"></a>

## UInterchangeHeterogeneousVolumeActorFactory::ProcessActor

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeHeterogeneousVolumeActorFactory.h, строка 29 · prototype

```
UE_API UObject * UInterchangeHeterogeneousVolumeActorFactory::ProcessActor(class AActor & SpawnedActor,const UInterchangeActorFactoryNode & FactoryNode,const UInterchangeBaseNodeContainer & NodeContainer,const FImportSceneObjectsParams & Params)
```

[Разбор связанной реализации](symbols-0414.md#sym-413376)

<a id="sym-414068"></a>

## UInterchangeLevelFactory::GetFactoryClass

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeLevelFactory.h, строка 23 · prototype

```
UE_API UClass * UInterchangeLevelFactory::GetFactoryClass() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413380)

<a id="sym-414069"></a>

## UInterchangeLevelFactory::GetFactoryAssetType

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeLevelFactory.h, строка 24 · function

```
EInterchangeFactoryAssetType UInterchangeLevelFactory::GetFactoryAssetType()
```

AST · строки 24–24

```
24 Возвращает EInterchangeFactoryAssetType::Levels
```

<a id="sym-414070"></a>

## UInterchangeLevelFactory::BeginImportAsset_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeLevelFactory.h, строка 25 · prototype

```
UE_API FImportAssetResult UInterchangeLevelFactory::BeginImportAsset_GameThread(const FImportAssetObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413382)

<a id="sym-414071"></a>

## UInterchangeLevelFactory::SetupObject_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeLevelFactory.h, строка 26 · prototype

```
UE_API void UInterchangeLevelFactory::SetupObject_GameThread(const FSetupObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413383)

<a id="sym-414072"></a>

## UInterchangeLevelFactory::GetObjectToReimport

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeLevelFactory.h, строка 28 · prototype

```
UE_API UObject * UInterchangeLevelFactory::GetObjectToReimport(UObject * ReimportObject,const UInterchangeFactoryBaseNode & FactoryNode,const FString & PackageName,const FString & AssetName,const FString & SubPathString)
```

[Разбор связанной реализации](symbols-0414.md#sym-413381)

Комментарий исходника

```
For a level reimport, returns the level created on the previous import if found
```

<a id="sym-414073"></a>

## UInterchangeLevelInstanceActorFactory::GetFactoryClass

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeLevelInstanceActorFactory.h, строка 27 · prototype

```
UE_API UClass * UInterchangeLevelInstanceActorFactory::GetFactoryClass() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413384)

<a id="sym-414074"></a>

## UInterchangeLevelInstanceActorFactory::ImportSceneObject_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeLevelInstanceActorFactory.h, строка 28 · prototype

```
UE_API UObject * UInterchangeLevelInstanceActorFactory::ImportSceneObject_GameThread(const UInterchangeFactoryBase::FImportSceneObjectsParams & CreateSceneObjectsParams)
```

[Разбор связанной реализации](symbols-0414.md#sym-413386)

<a id="sym-414075"></a>

## UInterchangeLevelInstanceActorFactory::GetObjectToReimport

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeLevelInstanceActorFactory.h, строка 30 · prototype

```
UE_API UObject * UInterchangeLevelInstanceActorFactory::GetObjectToReimport(UObject * ReimportObject,const UInterchangeFactoryBaseNode & FactoryNode,const FString & PackageName,const FString & AssetName,const FString & SubPathString)
```

[Разбор связанной реализации](symbols-0414.md#sym-413385)

Комментарий исходника

```
For a level reimport, returns the LevelInstance actor created on the previous import if found
```

<a id="sym-414076"></a>

## UInterchangeLightActorFactory::GetFactoryClass

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeLightActorFactory.h, строка 20 · prototype

```
UE_API UClass * UInterchangeLightActorFactory::GetFactoryClass() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413387)

<a id="sym-414077"></a>

## UInterchangeLightActorFactory::ProcessActor

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeLightActorFactory.h, строка 29 · prototype

```
UE_API UObject * UInterchangeLightActorFactory::ProcessActor(class AActor & SpawnedActor,const UInterchangeActorFactoryNode & FactoryNode,const UInterchangeBaseNodeContainer & NodeContainer,const FImportSceneObjectsParams & Params)
```

[Разбор связанной реализации](symbols-0414.md#sym-413388)

<a id="sym-414078"></a>

## UInterchangeSceneImportAssetFactory::GetFactoryClass

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeSceneImportAssetFactory.h, строка 23 · prototype

```
UE_API UClass * UInterchangeSceneImportAssetFactory::GetFactoryClass() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413391)

<a id="sym-414079"></a>

## UInterchangeSceneImportAssetFactory::GetFactoryAssetType

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeSceneImportAssetFactory.h, строка 25 · function

```
EInterchangeFactoryAssetType UInterchangeSceneImportAssetFactory::GetFactoryAssetType()
```

AST · строки 25–25

```
25 Возвращает EInterchangeFactoryAssetType::Custom
```

<a id="sym-414080"></a>

## UInterchangeSceneImportAssetFactory::BeginImportAsset_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeSceneImportAssetFactory.h, строка 27 · prototype

```
UE_API FImportAssetResult UInterchangeSceneImportAssetFactory::BeginImportAsset_GameThread(const FImportAssetObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413397)

<a id="sym-414081"></a>

## UInterchangeSceneImportAssetFactory::SetupObject_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeSceneImportAssetFactory.h, строка 28 · prototype

```
UE_API void UInterchangeSceneImportAssetFactory::SetupObject_GameThread(const FSetupObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413398)

<a id="sym-414082"></a>

## UInterchangeSceneImportAssetFactory::FinalizeObject_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeSceneImportAssetFactory.h, строка 29 · prototype

```
UE_API void UInterchangeSceneImportAssetFactory::FinalizeObject_GameThread(const FSetupObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413399)

<a id="sym-414083"></a>

## UInterchangeSceneImportAssetFactory::GetSourceFilenames

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeSceneImportAssetFactory.h, строка 30 · prototype

```
UE_API bool UInterchangeSceneImportAssetFactory::GetSourceFilenames(const UObject * Object,TArray<FString> & OutSourceFilenames) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413392)

<a id="sym-414084"></a>

## UInterchangeSceneImportAssetFactory::SetSourceFilename

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeSceneImportAssetFactory.h, строка 31 · prototype

```
UE_API bool UInterchangeSceneImportAssetFactory::SetSourceFilename(const UObject * Object,const FString & SourceFilename,int32 SourceIndex) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413393)

<a id="sym-414085"></a>

## UInterchangeSceneImportAssetFactory::BackupSourceData

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeSceneImportAssetFactory.h, строка 32 · prototype

```
UE_API void UInterchangeSceneImportAssetFactory::BackupSourceData(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413394)

<a id="sym-414086"></a>

## UInterchangeSceneImportAssetFactory::ReinstateSourceData

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeSceneImportAssetFactory.h, строка 33 · prototype

```
UE_API void UInterchangeSceneImportAssetFactory::ReinstateSourceData(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413395)

<a id="sym-414087"></a>

## UInterchangeSceneImportAssetFactory::ClearBackupSourceData

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeSceneImportAssetFactory.h, строка 34 · prototype

```
UE_API void UInterchangeSceneImportAssetFactory::ClearBackupSourceData(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413396)

<a id="sym-414088"></a>

## UInterchangeSceneVariantSetsFactory::GetFactoryClass

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeSceneVariantSetsFactory.h, строка 28 · prototype

```
UE_API UClass * UInterchangeSceneVariantSetsFactory::GetFactoryClass() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413414)

<a id="sym-414089"></a>

## UInterchangeSceneVariantSetsFactory::GetFactoryAssetType

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeSceneVariantSetsFactory.h, строка 29 · function

```
EInterchangeFactoryAssetType UInterchangeSceneVariantSetsFactory::GetFactoryAssetType()
```

AST · строки 29–29

```
29 Возвращает EInterchangeFactoryAssetType::Variants
```

<a id="sym-414090"></a>

## UInterchangeSceneVariantSetsFactory::BeginImportAsset_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeSceneVariantSetsFactory.h, строка 31 · prototype

```
UE_API FImportAssetResult UInterchangeSceneVariantSetsFactory::BeginImportAsset_GameThread(const FImportAssetObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413415)

<a id="sym-414091"></a>

## UInterchangeSceneVariantSetsFactory::SetupObject_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeSceneVariantSetsFactory.h, строка 32 · prototype

```
UE_API void UInterchangeSceneVariantSetsFactory::SetupObject_GameThread(const FSetupObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413418)

<a id="sym-414092"></a>

## UInterchangeSceneVariantSetsFactory::ImportObjectSourceData

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeSceneVariantSetsFactory.h, строка 38 · prototype

```
UObject * UInterchangeSceneVariantSetsFactory::ImportObjectSourceData(const FImportAssetObjectParams & Arguments,ULevelVariantSets * LevelVariantSets)
```

[Разбор связанной реализации](symbols-0414.md#sym-413417)

<a id="sym-414093"></a>

## UInterchangeSkeletalMeshActorFactory::GetFactoryClass

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeSkeletalMeshActorFactory.h, строка 27 · prototype

```
UE_API UClass * UInterchangeSkeletalMeshActorFactory::GetFactoryClass() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413421)

<a id="sym-414094"></a>

## UInterchangeSkeletalMeshActorFactory::ImportSceneObject_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeSkeletalMeshActorFactory.h, строка 29 · function

```
UObject * UInterchangeSkeletalMeshActorFactory::ImportSceneObject_GameThread(const UInterchangeFactoryBase::FImportSceneObjectsParams & CreateSceneObjectsParams)
```

AST · строки 29–34

```
32 Записывает в PreviousFactoryNode значение CreateSceneObjectsParams.bIsReimport ? CreateSceneObjectsParams.ReimportFactoryNode : nullptr
33 Возвращает Super::ImportSceneObject_GameThread(CreateSceneObjectsParams)
```

<a id="sym-414095"></a>

## UInterchangeSkeletalMeshActorFactory::SetupObject_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeSkeletalMeshActorFactory.h, строка 36 · prototype

```
UE_API void UInterchangeSkeletalMeshActorFactory::SetupObject_GameThread(const FSetupObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413422)

<a id="sym-414096"></a>

## UInterchangeSkeletalMeshActorFactory::ProcessActor

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeSkeletalMeshActorFactory.h, строка 45 · prototype

```
UE_API UObject * UInterchangeSkeletalMeshActorFactory::ProcessActor(class AActor & SpawnedActor,const UInterchangeActorFactoryNode & FactoryNode,const UInterchangeBaseNodeContainer & NodeContainer,const FImportSceneObjectsParams & Params)
```

[Разбор связанной реализации](symbols-0414.md#sym-413419)

<a id="sym-414097"></a>

## UInterchangeSkeletalMeshActorFactory::ExecuteResetObjectProperties

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeSkeletalMeshActorFactory.h, строка 47 · prototype

```
void UInterchangeSkeletalMeshActorFactory::ExecuteResetObjectProperties(const UInterchangeBaseNodeContainer * BaseNodeContainer,UInterchangeFactoryBaseNode * FactoryNode,UObject * ImportedObject)
```

[Разбор связанной реализации](symbols-0414.md#sym-413420)

<a id="sym-414098"></a>

## UInterchangeSkyLightActorFactory::GetFactoryClass

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeSkyLightActorFactory.h, строка 17 · prototype

```
UE_API UClass * UInterchangeSkyLightActorFactory::GetFactoryClass() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413423)

<a id="sym-414099"></a>

## UInterchangeSkyLightActorFactory::SetupObject_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeSkyLightActorFactory.h, строка 18 · prototype

```
UE_API void UInterchangeSkyLightActorFactory::SetupObject_GameThread(const FSetupObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413424)

<a id="sym-414100"></a>

## UInterchangeSkyLightActorFactory::ProcessActor

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeSkyLightActorFactory.h, строка 21 · prototype

```
UE_API UObject * UInterchangeSkyLightActorFactory::ProcessActor(class AActor & SpawnedActor,const UInterchangeActorFactoryNode & FactoryNode,const UInterchangeBaseNodeContainer & NodeContainer,const FImportSceneObjectsParams & Params)
```

[Разбор связанной реализации](symbols-0414.md#sym-413425)

<a id="sym-414101"></a>

## UInterchangeStaticMeshActorFactory::GetFactoryClass

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeStaticMeshActorFactory.h, строка 29 · prototype

```
UE_API UClass * UInterchangeStaticMeshActorFactory::GetFactoryClass() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413426)

<a id="sym-414102"></a>

## UInterchangeStaticMeshActorFactory::SetupObject_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeStaticMeshActorFactory.h, строка 31 · prototype

```
UE_API void UInterchangeStaticMeshActorFactory::SetupObject_GameThread(const FSetupObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413428)

<a id="sym-414103"></a>

## UInterchangeStaticMeshActorFactory::ImportSceneObject_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeStaticMeshActorFactory.h, строка 33 · function

```
UObject * UInterchangeStaticMeshActorFactory::ImportSceneObject_GameThread(const UInterchangeFactoryBase::FImportSceneObjectsParams & CreateSceneObjectsParams)
```

AST · строки 33–38

```
36 Записывает в PreviousFactoryNode значение CreateSceneObjectsParams.bIsReimport ? CreateSceneObjectsParams.ReimportFactoryNode : nullptr
37 Возвращает Super::ImportSceneObject_GameThread(CreateSceneObjectsParams)
```

<a id="sym-414104"></a>

## UInterchangeStaticMeshActorFactory::ProcessActor

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeStaticMeshActorFactory.h, строка 47 · prototype

```
UE_API UObject * UInterchangeStaticMeshActorFactory::ProcessActor(class AActor & SpawnedActor,const UInterchangeActorFactoryNode & FactoryNode,const UInterchangeBaseNodeContainer & NodeContainer,const FImportSceneObjectsParams & Params)
```

[Разбор связанной реализации](symbols-0414.md#sym-413427)

<a id="sym-414105"></a>

## UInterchangeStaticMeshActorFactory::ExecuteResetObjectProperties

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeStaticMeshActorFactory.h, строка 50 · prototype

```
UE_API void UInterchangeStaticMeshActorFactory::ExecuteResetObjectProperties(const UInterchangeBaseNodeContainer * BaseNodeContainer,UInterchangeFactoryBaseNode * FactoryNode,UObject * ImportedObject)
```

[Разбор связанной реализации](symbols-0414.md#sym-413429)

<a id="sym-414106"></a>

## UInterchangeStaticMeshActorFactory::ApplyStaticMeshToComponent

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeStaticMeshActorFactory.h, строка 57 · prototype

```
void UInterchangeStaticMeshActorFactory::ApplyStaticMeshToComponent(const UInterchangeFactoryBaseNode * MeshNode,UStaticMeshComponent * StaticMeshComponent,const UInterchangeBaseNodeContainer & NodeContainer,const UInterchangeMeshActorFactoryNode * MeshFactoryNode)
```

[Разбор связанной реализации](symbols-0414.md#sym-413430)

Комментарий исходника

```
Helper function to assign a static mesh to its component while checking for other settings like navigation bounds and material dependencies.
```

<a id="sym-414107"></a>

## IInterchangeVariantSetPayloadInterface::GetVariantSetPayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Scene/InterchangeVariantSetPayloadInterface.h, строка 77 · prototype

```
TOptional<UE::Interchange::FVariantSetPayloadData> IInterchangeVariantSetPayloadInterface::GetVariantSetPayloadData(const FString & PayloadKey) const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-414108"></a>

## UInterchangeSpecularProfileFactory::GetFactoryClass

Plugins/Interchange/Runtime/Source/Import/Public/SpecularProfile/InterchangeSpecularProfileFactory.h, строка 18 · prototype

```
UE_API UClass * UInterchangeSpecularProfileFactory::GetFactoryClass() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413431)

<a id="sym-414109"></a>

## UInterchangeSpecularProfileFactory::GetFactoryAssetType

Plugins/Interchange/Runtime/Source/Import/Public/SpecularProfile/InterchangeSpecularProfileFactory.h, строка 19 · prototype

```
UE_API EInterchangeFactoryAssetType UInterchangeSpecularProfileFactory::GetFactoryAssetType()
```

[Разбор связанной реализации](symbols-0414.md#sym-413432)

<a id="sym-414110"></a>

## UInterchangeSpecularProfileFactory::BeginImportAsset_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/SpecularProfile/InterchangeSpecularProfileFactory.h, строка 20 · prototype

```
UE_API FImportAssetResult UInterchangeSpecularProfileFactory::BeginImportAsset_GameThread(const FImportAssetObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413433)

<a id="sym-414111"></a>

## UE::Interchange::FImportBlockedImage::ComputeBufferSize

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeBlockedTexturePayloadData.h, строка 29 · prototype

```
UE_API int64 UE::Interchange::FImportBlockedImage::ComputeBufferSize() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413437)

<a id="sym-414112"></a>

## UE::Interchange::FImportBlockedImage::IsValid

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeBlockedTexturePayloadData.h, строка 30 · prototype

```
UE_API bool UE::Interchange::FImportBlockedImage::IsValid() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413438)

<a id="sym-414113"></a>

## UE::Interchange::FImportBlockedImage::InitDataSharedAmongBlocks

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeBlockedTexturePayloadData.h, строка 33 · prototype

```
UE_API bool UE::Interchange::FImportBlockedImage::InitDataSharedAmongBlocks(const FImportImage & Image)
```

[Разбор связанной реализации](symbols-0414.md#sym-413439)

<a id="sym-414114"></a>

## UE::Interchange::FImportBlockedImage::InitBlockFromImage

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeBlockedTexturePayloadData.h, строка 38 · prototype

```
UE_API bool UE::Interchange::FImportBlockedImage::InitBlockFromImage(int32 BlockX,int32 BlockY,const FImportImage & Image)
```

[Разбор связанной реализации](symbols-0414.md#sym-413440)

Комментарий исходника

```
Everything except the RawData and BlocksData must be initialized before calling this function
```

<a id="sym-414115"></a>

## UE::Interchange::FImportBlockedImage::MigrateDataFromImagesToRawData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeBlockedTexturePayloadData.h, строка 43 · prototype

```
UE_API bool UE::Interchange::FImportBlockedImage::MigrateDataFromImagesToRawData(TArray<FImportImage> & Images)
```

[Разбор связанной реализации](symbols-0414.md#sym-413441)

Комментарий исходника

```
Everything except the RawData must be initialized before calling this function
```

<a id="sym-414116"></a>

## IInterchangeBlockedTexturePayloadInterface::GetBlockedTexturePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeBlockedTexturePayloadInterface.h, строка 31 · function

```
TOptional<UE::Interchange::FImportBlockedImage> IInterchangeBlockedTexturePayloadInterface::GetBlockedTexturePayloadData(const UInterchangeSourceData * PayloadSourceData,const FString & PayloadKey)
```

AST · строки 31–35

```
33 Объявляет — TOptional<FString> AlternateTexturePath;
34 Возвращает GetBlockedTexturePayloadData(PayloadKey, AlternateTexturePath)
```

<a id="sym-414117"></a>

## IInterchangeBlockedTexturePayloadInterface::GetBlockedTexturePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeBlockedTexturePayloadInterface.h, строка 45 · function

```
TOptional<UE::Interchange::FImportBlockedImage> IInterchangeBlockedTexturePayloadInterface::GetBlockedTexturePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath) const
```

AST · строки 45–45

```
45 Возвращает {}
```

<a id="sym-414118"></a>

## UInterchangeDDSTranslator::GetSupportedFormats

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeDDSTranslator.h, строка 25 · prototype

```
UE_API TArray<FString> UInterchangeDDSTranslator::GetSupportedFormats() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413448)

<a id="sym-414119"></a>

## UInterchangeDDSTranslator::GetSupportedAssetTypes

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeDDSTranslator.h, строка 26 · function

```
EInterchangeTranslatorAssetType UInterchangeDDSTranslator::GetSupportedAssetTypes() const
```

AST · строки 26–26

```
26 Возвращает EInterchangeTranslatorAssetType::Textures
```

<a id="sym-414120"></a>

## UInterchangeDDSTranslator::CanImportSourceData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeDDSTranslator.h, строка 31 · prototype

```
UE_API bool UInterchangeDDSTranslator::CanImportSourceData(const UInterchangeSourceData * InSourceData) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413449)

Комментарий исходника

```
return true if the translator can translate the specified source data.
```

<a id="sym-414121"></a>

## UInterchangeDDSTranslator::Translate

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeDDSTranslator.h, строка 39 · prototype

```
UE_API bool UInterchangeDDSTranslator::Translate(UInterchangeBaseNodeContainer & BaseNodeContainer) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413450)

Комментарий исходника

```
Translate the associated source data into a node hold by the specified nodes container.

@param BaseNodeContainer - The unreal objects descriptions container where to put the translated source data.
@return true if the translator can translate the source data, false otherwise.
```

<a id="sym-414122"></a>

## UInterchangeDDSTranslator::GetTexturePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeDDSTranslator.h, строка 51 · prototype

```
UE_API TOptional<UE::Interchange::FImportImage> UInterchangeDDSTranslator::GetTexturePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413451)

Комментарий исходника

```
Once the translation is done, the import process need a way to retrieve payload data.
This payload will be use by the factories to create the asset.

@param PayloadKey - Unused. The translator uses its SourceData property to extract the payload.
@param AlternateTexturePath - Unused. The translator uses its SourceData property to extract the payload.
@return a PayloadData containing the import image data. The TOptional will not be set if there is an error.
```

<a id="sym-414123"></a>

## UInterchangeDDSTranslator::GetSlicedTexturePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeDDSTranslator.h, строка 66 · prototype

```
UE_API TOptional<UE::Interchange::FImportSlicedImage> UInterchangeDDSTranslator::GetSlicedTexturePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413452)

Комментарий исходника

```
Once the translation is done, the import process need a way to retrieve payload data.
This payload will be use by the factories to create the asset.

@param PayloadKey - Unused. The translator uses its SourceData property to extract the payload.
@param AlternateTexturePath - Unused. The translator uses its SourceData property to extract the payload.
@return a PayloadData containing the import image data. The TOptional will not be set if there is an error.
```

<a id="sym-414124"></a>

## UInterchangeIESTranslator::GetSupportedFormats

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeIESTranslator.h, строка 23 · prototype

```
UE_API TArray<FString> UInterchangeIESTranslator::GetSupportedFormats() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413453)

<a id="sym-414125"></a>

## UInterchangeIESTranslator::GetSupportedAssetTypes

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeIESTranslator.h, строка 24 · function

```
EInterchangeTranslatorAssetType UInterchangeIESTranslator::GetSupportedAssetTypes() const
```

AST · строки 24–24

```
24 Возвращает EInterchangeTranslatorAssetType::Textures
```

<a id="sym-414126"></a>

## UInterchangeIESTranslator::Translate

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeIESTranslator.h, строка 32 · prototype

```
UE_API bool UInterchangeIESTranslator::Translate(UInterchangeBaseNodeContainer & BaseNodeContainer) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413454)

Комментарий исходника

```
Translate the associated source data into a node hold by the specified nodes container.

@param BaseNodeContainer - The unreal objects descriptions container where to put the translated source data.
@return true if the translator can translate the source data, false otherwise.
```

<a id="sym-414127"></a>

## UInterchangeIESTranslator::GetLightProfilePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeIESTranslator.h, строка 45 · prototype

```
UE_API TOptional<UE::Interchange::FImportLightProfile> UInterchangeIESTranslator::GetLightProfilePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413455)

Комментарий исходника

```
Once the translation is done, the import process need a way to retrieve payload data.
This payload will be use by the factories to create the asset.

@param PayloadKey - Unused. The translator uses its SourceData property to extract the payload.
@param AlternateTexturePath - Unused. The translator uses its SourceData property to extract the payload.
@return a PayloadData containing the import light profile data. The TOptional will not be set if there is an error.
```

<a id="sym-414128"></a>

## UInterchangeIESTranslator::GetLightProfilePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeIESTranslator.h, строка 47 · prototype

```
UE_API TOptional<UE::Interchange::FImportLightProfile> UInterchangeIESTranslator::GetLightProfilePayloadData(const uint8 * Buffer,uint32 BufferLength) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413456)

<a id="sym-414129"></a>

## UInterchangeImageWrapperTranslator::UInterchangeImageWrapperTranslator

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeImageWrapperTranslator.h, строка 26 · prototype

```
UE_API UInterchangeImageWrapperTranslator::UInterchangeImageWrapperTranslator()
```

[Разбор связанной реализации](symbols-0414.md#sym-413458)

<a id="sym-414130"></a>

## UInterchangeImageWrapperTranslator::GetSupportedFormats

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeImageWrapperTranslator.h, строка 28 · prototype

```
UE_API TArray<FString> UInterchangeImageWrapperTranslator::GetSupportedFormats() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413459)

<a id="sym-414131"></a>

## UInterchangeImageWrapperTranslator::GetSupportedAssetTypes

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeImageWrapperTranslator.h, строка 30 · function

```
EInterchangeTranslatorAssetType UInterchangeImageWrapperTranslator::GetSupportedAssetTypes() const
```

AST · строки 30–30

```
30 Возвращает EInterchangeTranslatorAssetType::Textures
```

<a id="sym-414132"></a>

## UInterchangeImageWrapperTranslator::Translate

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeImageWrapperTranslator.h, строка 38 · prototype

```
UE_API bool UInterchangeImageWrapperTranslator::Translate(UInterchangeBaseNodeContainer & BaseNodeContainer) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413460)

Комментарий исходника

```
Translate the associated source data into a node hold by the specified nodes container.

@param BaseNodeContainer - The unreal objects descriptions container where to put the translated source data.
@return true if the translator can translate the source data, false otherwise.
```

<a id="sym-414133"></a>

## UInterchangeImageWrapperTranslator::GetTexturePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeImageWrapperTranslator.h, строка 50 · prototype

```
UE_API TOptional<UE::Interchange::FImportImage> UInterchangeImageWrapperTranslator::GetTexturePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413461)

Комментарий исходника

```
Once the translation is done, the import process need a way to retrieve payload data.
This payload will be use by the factories to create the asset.

@param PayloadKey - Unused. The translator uses its SourceData property to extract the payload.
@param AlternateTexturePath - Unused. The translator uses its SourceData property to extract the payload.
@return a PayloadData containing the import image data. The TOptional will not be set if there is an error.
```

<a id="sym-414134"></a>

## UInterchangeImageWrapperTranslator::GetTexturePayloadDataFromBuffer

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeImageWrapperTranslator.h, строка 54 · prototype

```
UE_API TOptional<UE::Interchange::FImportImage> UInterchangeImageWrapperTranslator::GetTexturePayloadDataFromBuffer(const TArray64<uint8> & SourceDataBuffer) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413462)

<a id="sym-414135"></a>

## UInterchangeJPGTranslator::GetSupportedFormats

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeJPGTranslator.h, строка 23 · prototype

```
UE_API TArray<FString> UInterchangeJPGTranslator::GetSupportedFormats() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413463)

<a id="sym-414136"></a>

## UInterchangeJPGTranslator::GetSupportedAssetTypes

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeJPGTranslator.h, строка 24 · function

```
EInterchangeTranslatorAssetType UInterchangeJPGTranslator::GetSupportedAssetTypes() const
```

AST · строки 24–24

```
24 Возвращает EInterchangeTranslatorAssetType::Textures
```

<a id="sym-414137"></a>

## UInterchangeJPGTranslator::Translate

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeJPGTranslator.h, строка 32 · prototype

```
UE_API bool UInterchangeJPGTranslator::Translate(UInterchangeBaseNodeContainer & BaseNodeContainer) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413464)

Комментарий исходника

```
Translate the associated source data into a node hold by the specified nodes container.

@param BaseNodeContainer - The unreal objects descriptions container where to put the translated source data.
@return true if the translator can translate the source data, false otherwise.
```

<a id="sym-414138"></a>

## UInterchangeJPGTranslator::GetTexturePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeJPGTranslator.h, строка 44 · prototype

```
UE_API TOptional<UE::Interchange::FImportImage> UInterchangeJPGTranslator::GetTexturePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413465)

Комментарий исходника

```
Once the translation is done, the import process need a way to retrieve payload data.
This payload will be use by the factories to create the asset.

@param PayloadKey - Unused. The translator uses its SourceData property to extract the payload.
@param AlternateTexturePath - Unused. The translator uses its SourceData property to extract the payload.
@return a PayloadData containing the import image data. The TOptional will not be set if there is an error.
```

<a id="sym-414139"></a>

## UInterchangeJPGTranslator::SupportCompressedTexturePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeJPGTranslator.h, строка 46 · prototype

```
UE_API bool UInterchangeJPGTranslator::SupportCompressedTexturePayloadData() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413466)

<a id="sym-414140"></a>

## UInterchangeJPGTranslator::GetCompressedTexturePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeJPGTranslator.h, строка 56 · prototype

```
UE_API TOptional<UE::Interchange::FImportImage> UInterchangeJPGTranslator::GetCompressedTexturePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413467)

Комментарий исходника

```
Once the translation is done, the import process need a way to retrieve payload data.
This payload will be use by the factories to create the asset.

@param PayloadKey - Unused. The translator uses its SourceData property to extract the payload.
@param AlternateTexturePath - Unused. The translator uses its SourceData property to extract the payload.
@return a PayloadData containing the import image data. The TOptional will not be set if there is an error.
```

<a id="sym-414141"></a>

## UInterchangeJPGTranslator::GetTexturePayloadImplementation

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeJPGTranslator.h, строка 62 · prototype

```
UE_API TOptional<UE::Interchange::FImportImage> UInterchangeJPGTranslator::GetTexturePayloadImplementation(TArray64<uint8> && SourceDataBuffer,bool bShouldImportRaw) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413468)

<a id="sym-414142"></a>

## UInterchangePSDTranslator::GetSupportedFormats

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangePSDTranslator.h, строка 23 · prototype

```
UE_API TArray<FString> UInterchangePSDTranslator::GetSupportedFormats() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413478)

<a id="sym-414143"></a>

## UInterchangePSDTranslator::GetSupportedAssetTypes

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangePSDTranslator.h, строка 24 · function

```
EInterchangeTranslatorAssetType UInterchangePSDTranslator::GetSupportedAssetTypes() const
```

AST · строки 24–24

```
24 Возвращает EInterchangeTranslatorAssetType::Textures
```

<a id="sym-414144"></a>

## UInterchangePSDTranslator::Translate

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangePSDTranslator.h, строка 32 · prototype

```
UE_API bool UInterchangePSDTranslator::Translate(UInterchangeBaseNodeContainer & BaseNodeContainer) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413479)

Комментарий исходника

```
Translate the associated source data into a node hold by the specified nodes container.

@param BaseNodeContainer - The unreal objects descriptions container where to put the translated source data.
@return true if the translator can translate the source data, false otherwise.
```

<a id="sym-414145"></a>

## UInterchangePSDTranslator::GetTexturePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangePSDTranslator.h, строка 44 · prototype

```
UE_API TOptional<UE::Interchange::FImportImage> UInterchangePSDTranslator::GetTexturePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413480)

Комментарий исходника

```
Once the translation is done, the import process need a way to retrieve payload data.
This payload will be use by the factories to create the asset.

@param PayloadKey - Unused. The translator uses its SourceData property to extract the payload.
@param AlternateTexturePath - Unused. The translator uses its SourceData property to extract the payload.
@return a PayloadData containing the import image data. The TOptional will not be set if there is an error.
```

<a id="sym-414146"></a>

## UE::Interchange::FImportSlicedImage::Init

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeSlicedTexturePayloadData.h, строка 19 · prototype

```
UE_API void UE::Interchange::FImportSlicedImage::Init(int32 InSizeX,int32 InSizeY,int32 InNumSlice,int32 InNumMips,ETextureSourceFormat InFormat,bool InSRGB)
```

[Разбор связанной реализации](symbols-0414.md#sym-413481)

<a id="sym-414147"></a>

## UE::Interchange::FImportSlicedImage::InitVolume

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeSlicedTexturePayloadData.h, строка 20 · prototype

```
UE_API void UE::Interchange::FImportSlicedImage::InitVolume(int32 InSizeX,int32 InSizeY,int32 InNumSlice,int32 InNumMips,ETextureSourceFormat InFormat,bool InSRGB)
```

[Разбор связанной реализации](symbols-0414.md#sym-413482)

<a id="sym-414148"></a>

## UE::Interchange::FImportSlicedImage::GetMipData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeSlicedTexturePayloadData.h, строка 22 · prototype

```
UE_API const uint8 * UE::Interchange::FImportSlicedImage::GetMipData(int32 InMipIndex,int32 InSliceIndex=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413483)

<a id="sym-414149"></a>

## UE::Interchange::FImportSlicedImage::GetMipData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeSlicedTexturePayloadData.h, строка 23 · prototype

```
UE_API uint8 * UE::Interchange::FImportSlicedImage::GetMipData(int32 InMipIndex,int32 InSliceIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0414.md#sym-413484)

<a id="sym-414150"></a>

## UE::Interchange::FImportSlicedImage::GetMipSize

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeSlicedTexturePayloadData.h, строка 25 · prototype

```
UE_API int64 UE::Interchange::FImportSlicedImage::GetMipSize(int32 InMipIndex) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413485)

<a id="sym-414151"></a>

## UE::Interchange::FImportSlicedImage::ComputeBufferSize

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeSlicedTexturePayloadData.h, строка 26 · prototype

```
UE_API int64 UE::Interchange::FImportSlicedImage::ComputeBufferSize() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413486)

<a id="sym-414152"></a>

## UE::Interchange::FImportSlicedImage::IsValid

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeSlicedTexturePayloadData.h, строка 28 · prototype

```
UE_API bool UE::Interchange::FImportSlicedImage::IsValid() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413487)

<a id="sym-414153"></a>

## IInterchangeSlicedTexturePayloadInterface::GetSlicedTexturePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeSlicedTexturePayloadInterface.h, строка 29 · function

```
TOptional<UE::Interchange::FImportSlicedImage> IInterchangeSlicedTexturePayloadInterface::GetSlicedTexturePayloadData(const UInterchangeSourceData * SourceData,const FString & PayloadKey) const
```

AST · строки 29–33

```
31 Объявляет — TOptional<FString> AlternateTexturePath;
32 Возвращает GetSlicedTexturePayloadData(PayloadKey, AlternateTexturePath)
```

<a id="sym-414154"></a>

## IInterchangeSlicedTexturePayloadInterface::GetSlicedTexturePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeSlicedTexturePayloadInterface.h, строка 43 · prototype

```
TOptional<UE::Interchange::FImportSlicedImage> IInterchangeSlicedTexturePayloadInterface::GetSlicedTexturePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath) const
```

Явное объявление · строки 43–43

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-414155"></a>

## UE::Interchange::Private::InterchangeTextureFactory::FProcessedPayload::FProcessedPayload

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTextureFactory.h, строка 34 · prototype

```
UE::Interchange::Private::InterchangeTextureFactory::FProcessedPayload::FProcessedPayload()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-414156"></a>

## UE::Interchange::Private::InterchangeTextureFactory::FProcessedPayload::FProcessedPayload

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTextureFactory.h, строка 35 · prototype

```
UE::Interchange::Private::InterchangeTextureFactory::FProcessedPayload::FProcessedPayload(FProcessedPayload &&)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-414157"></a>

## UE::Interchange::Private::InterchangeTextureFactory::FProcessedPayload::operator =

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTextureFactory.h, строка 36 · prototype

```
FProcessedPayload & UE::Interchange::Private::InterchangeTextureFactory::FProcessedPayload::operator =(FProcessedPayload &&)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-414158"></a>

## UE::Interchange::Private::InterchangeTextureFactory::FProcessedPayload::FProcessedPayload

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTextureFactory.h, строка 38 · prototype

```
UE::Interchange::Private::InterchangeTextureFactory::FProcessedPayload::FProcessedPayload(const FProcessedPayload &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-414159"></a>

## UE::Interchange::Private::InterchangeTextureFactory::FProcessedPayload::operator =

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTextureFactory.h, строка 39 · prototype

```
FProcessedPayload & UE::Interchange::Private::InterchangeTextureFactory::FProcessedPayload::operator =(const FProcessedPayload &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-414160"></a>

## UE::Interchange::Private::InterchangeTextureFactory::FProcessedPayload::operator =

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTextureFactory.h, строка 41 · prototype

```
FProcessedPayload & UE::Interchange::Private::InterchangeTextureFactory::FProcessedPayload::operator =(UE::Interchange::Private::InterchangeTextureFactory::FTexturePayloadVariant && InPayloadVariant)
```

[Разбор связанной реализации](symbols-0414.md#sym-413528)

<a id="sym-414161"></a>

## UE::Interchange::Private::InterchangeTextureFactory::FProcessedPayload::IsValid

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTextureFactory.h, строка 43 · prototype

```
bool UE::Interchange::Private::InterchangeTextureFactory::FProcessedPayload::IsValid() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413529)

<a id="sym-414162"></a>

## UInterchangeTextureFactory::GetFactoryClass

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTextureFactory.h, строка 59 · prototype

```
UE_API UClass * UInterchangeTextureFactory::GetFactoryClass() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413538)

<a id="sym-414163"></a>

## UInterchangeTextureFactory::GetFactoryAssetType

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTextureFactory.h, строка 60 · function

```
EInterchangeFactoryAssetType UInterchangeTextureFactory::GetFactoryAssetType()
```

AST · строки 60–60

```
60 Возвращает EInterchangeFactoryAssetType::Textures
```

<a id="sym-414164"></a>

## UInterchangeTextureFactory::BeginImportAsset_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTextureFactory.h, строка 61 · prototype

```
UE_API FImportAssetResult UInterchangeTextureFactory::BeginImportAsset_GameThread(const FImportAssetObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413539)

<a id="sym-414165"></a>

## UInterchangeTextureFactory::ImportAsset_Async

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTextureFactory.h, строка 62 · prototype

```
UE_API FImportAssetResult UInterchangeTextureFactory::ImportAsset_Async(const FImportAssetObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413541)

<a id="sym-414166"></a>

## UInterchangeTextureFactory::EndImportAsset_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTextureFactory.h, строка 63 · prototype

```
UE_API FImportAssetResult UInterchangeTextureFactory::EndImportAsset_GameThread(const FImportAssetObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413543)

<a id="sym-414167"></a>

## UInterchangeTextureFactory::SetupObject_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTextureFactory.h, строка 64 · prototype

```
UE_API void UInterchangeTextureFactory::SetupObject_GameThread(const FSetupObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413544)

<a id="sym-414168"></a>

## UInterchangeTextureFactory::GetSourceFilenames

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTextureFactory.h, строка 65 · prototype

```
UE_API bool UInterchangeTextureFactory::GetSourceFilenames(const UObject * Object,TArray<FString> & OutSourceFilenames) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413547)

<a id="sym-414169"></a>

## UInterchangeTextureFactory::SetSourceFilename

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTextureFactory.h, строка 66 · prototype

```
UE_API bool UInterchangeTextureFactory::SetSourceFilename(const UObject * Object,const FString & SourceFilename,int32 SourceIndex) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413548)

<a id="sym-414170"></a>

## UInterchangeTextureFactory::BackupSourceData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTextureFactory.h, строка 67 · prototype

```
UE_API void UInterchangeTextureFactory::BackupSourceData(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413549)

<a id="sym-414171"></a>

## UInterchangeTextureFactory::ReinstateSourceData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTextureFactory.h, строка 68 · prototype

```
UE_API void UInterchangeTextureFactory::ReinstateSourceData(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413550)

<a id="sym-414172"></a>

## UInterchangeTextureFactory::ClearBackupSourceData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTextureFactory.h, строка 69 · prototype

```
UE_API void UInterchangeTextureFactory::ClearBackupSourceData(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413551)

<a id="sym-414173"></a>

## UInterchangeTextureFactory::CheckForInvalidResolutions

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTextureFactory.h, строка 78 · prototype

```
UE_API void UInterchangeTextureFactory::CheckForInvalidResolutions(UE::Interchange::Private::InterchangeTextureFactory::FTexturePayloadVariant & InPayloadVariant,const UInterchangeSourceData * SourceData,const UInterchangeTextureFactoryNode * TextureFactoryNode)
```

[Разбор связанной реализации](symbols-0414.md#sym-413545)

Комментарий исходника

```
Check for any invalid resolutions and remove those from the payload
```

<a id="sym-414174"></a>

## IInterchangeTextureLightProfilePayloadInterface::GetLightProfilePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTextureLightProfilePayloadInterface.h, строка 29 · function

```
TOptional<UE::Interchange::FImportLightProfile> IInterchangeTextureLightProfilePayloadInterface::GetLightProfilePayloadData(const UInterchangeSourceData * SourceData,const FString & PayloadKey) const
```

AST · строки 29–33

```
31 Объявляет — TOptional<FString> AlternateTexturePath;
32 Возвращает GetLightProfilePayloadData(PayloadKey, AlternateTexturePath)
```

<a id="sym-414175"></a>

## IInterchangeTextureLightProfilePayloadInterface::GetLightProfilePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTextureLightProfilePayloadInterface.h, строка 43 · prototype

```
TOptional<UE::Interchange::FImportLightProfile> IInterchangeTextureLightProfilePayloadInterface::GetLightProfilePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath) const
```

Явное объявление · строки 43–43

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-414176"></a>

## IInterchangeTextureLightProfilePayloadInterface::GetLightProfilePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTextureLightProfilePayloadInterface.h, строка 48 · function

```
TOptional<UE::Interchange::FImportLightProfile> IInterchangeTextureLightProfilePayloadInterface::GetLightProfilePayloadData(const uint8 * Buffer,uint32 BufferLength) const
```

AST · строки 48–48

```
48 Возвращает {}
```

<a id="sym-414177"></a>

## UE::Interchange::FImportImage::~FImportImage

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTexturePayloadData.h, строка 25 · prototype

```
UE::Interchange::FImportImage::~FImportImage()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-414178"></a>

## UE::Interchange::FImportImage::FImportImage

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTexturePayloadData.h, строка 26 · prototype

```
UE::Interchange::FImportImage::FImportImage()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-414179"></a>

## UE::Interchange::FImportImage::FImportImage

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTexturePayloadData.h, строка 27 · prototype

```
UE::Interchange::FImportImage::FImportImage(FImportImage &&)
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-414180"></a>

## UE::Interchange::FImportImage::operator =

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTexturePayloadData.h, строка 28 · prototype

```
FImportImage & UE::Interchange::FImportImage::operator =(FImportImage &&)
```

Явное объявление · строки 28–28

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-414181"></a>

## UE::Interchange::FImportImage::FImportImage

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTexturePayloadData.h, строка 30 · prototype

```
UE::Interchange::FImportImage::FImportImage(const FImportImage &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-414182"></a>

## UE::Interchange::FImportImage::operator =

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTexturePayloadData.h, строка 31 · prototype

```
FImportImage & UE::Interchange::FImportImage::operator =(const FImportImage &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-414183"></a>

## UE::Interchange::FImportImage::Init2DWithParams

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTexturePayloadData.h, строка 47 · prototype

```
UE_API void UE::Interchange::FImportImage::Init2DWithParams(int32 InSizeX,int32 InSizeY,ETextureSourceFormat InFormat,bool bInSRGB,bool bShouldAllocateRawData=true)
```

[Разбор связанной реализации](symbols-0414.md#sym-413552)

<a id="sym-414184"></a>

## UE::Interchange::FImportImage::Init2DWithParams

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTexturePayloadData.h, строка 48 · prototype

```
UE_API void UE::Interchange::FImportImage::Init2DWithParams(int32 InSizeX,int32 InSizeY,int32 InNumMips,ETextureSourceFormat InFormat,bool bInSRGB,bool bShouldAllocateRawData=true)
```

[Разбор связанной реализации](symbols-0414.md#sym-413553)

<a id="sym-414185"></a>

## UE::Interchange::FImportImage::GetMipSize

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTexturePayloadData.h, строка 50 · prototype

```
UE_API int64 UE::Interchange::FImportImage::GetMipSize(int32 InMipIndex) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413554)

<a id="sym-414186"></a>

## UE::Interchange::FImportImage::ComputeBufferSize

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTexturePayloadData.h, строка 51 · prototype

```
UE_API int64 UE::Interchange::FImportImage::ComputeBufferSize() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413555)

<a id="sym-414187"></a>

## UE::Interchange::FImportImage::GetArrayViewOfRawData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTexturePayloadData.h, строка 53 · prototype

```
UE_API TArrayView64<uint8> UE::Interchange::FImportImage::GetArrayViewOfRawData()
```

[Разбор связанной реализации](symbols-0414.md#sym-413556)

<a id="sym-414188"></a>

## UE::Interchange::FImportImage::IsValid

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTexturePayloadData.h, строка 54 · prototype

```
UE_API bool UE::Interchange::FImportImage::IsValid() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413557)

<a id="sym-414189"></a>

## IInterchangeTexturePayloadInterface::GetTexturePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTexturePayloadInterface.h, строка 29 · function

```
TOptional<UE::Interchange::FImportImage> IInterchangeTexturePayloadInterface::GetTexturePayloadData(const UInterchangeSourceData * PayloadSourceData,const FString & PayloadKey) const
```

AST · строки 29–33

```
31 Объявляет — TOptional<FString> AlternateTexturePath;
32 Возвращает GetTexturePayloadData(PayloadKey, AlternateTexturePath)
```

<a id="sym-414190"></a>

## IInterchangeTexturePayloadInterface::GetTexturePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTexturePayloadInterface.h, строка 43 · prototype

```
TOptional<UE::Interchange::FImportImage> IInterchangeTexturePayloadInterface::GetTexturePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath) const
```

Явное объявление · строки 43–43

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-414191"></a>

## IInterchangeTexturePayloadInterface::SupportCompressedTexturePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTexturePayloadInterface.h, строка 48 · function

```
bool IInterchangeTexturePayloadInterface::SupportCompressedTexturePayloadData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-414192"></a>

## IInterchangeTexturePayloadInterface::GetCompressedTexturePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTexturePayloadInterface.h, строка 51 · function

```
TOptional<UE::Interchange::FImportImage> IInterchangeTexturePayloadInterface::GetCompressedTexturePayloadData(const UInterchangeSourceData * PayloadSourceData,const FString & PayloadKey)
```

AST · строки 51–55

```
53 Объявляет — TOptional<FString> AlternateTexturePath;
54 Возвращает GetCompressedTexturePayloadData(FString(), AlternateTexturePath)
```

<a id="sym-414193"></a>

## IInterchangeTexturePayloadInterface::GetCompressedTexturePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeTexturePayloadInterface.h, строка 65 · function

```
TOptional<UE::Interchange::FImportImage> IInterchangeTexturePayloadInterface::GetCompressedTexturePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath) const
```

AST · строки 65–65

```
65 Возвращает {}
```

<a id="sym-414194"></a>

## UInterchangeUEJPEGTranslator::GetSupportedFormats

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeUEJPEGTranslator.h, строка 23 · prototype

```
UE_API TArray<FString> UInterchangeUEJPEGTranslator::GetSupportedFormats() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413558)

<a id="sym-414195"></a>

## UInterchangeUEJPEGTranslator::GetSupportedAssetTypes

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeUEJPEGTranslator.h, строка 24 · function

```
EInterchangeTranslatorAssetType UInterchangeUEJPEGTranslator::GetSupportedAssetTypes() const
```

AST · строки 24–24

```
24 Возвращает EInterchangeTranslatorAssetType::Textures
```

<a id="sym-414196"></a>

## UInterchangeUEJPEGTranslator::Translate

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeUEJPEGTranslator.h, строка 32 · prototype

```
UE_API bool UInterchangeUEJPEGTranslator::Translate(UInterchangeBaseNodeContainer & BaseNodeContainer) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413559)

Комментарий исходника

```
Translate the associated source data into a node hold by the specified nodes container.

@param BaseNodeContainer - The unreal objects descriptions container where to put the translated source data.
@return true if the translator can translate the source data, false otherwise.
```

<a id="sym-414197"></a>

## UInterchangeUEJPEGTranslator::GetTexturePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeUEJPEGTranslator.h, строка 44 · prototype

```
UE_API TOptional<UE::Interchange::FImportImage> UInterchangeUEJPEGTranslator::GetTexturePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413560)

Комментарий исходника

```
Once the translation is done, the import process need a way to retrieve payload data.
This payload will be use by the factories to create the asset.

@param PayloadKey - Unused. The translator uses its SourceData property to extract the payload.
@param AlternateTexturePath - Unused. The translator uses its SourceData property to extract the payload.
@return a PayloadData containing the import image data. The TOptional will not be set if there is an error.
```

<a id="sym-414198"></a>

## UInterchangeUEJPEGTranslator::SupportCompressedTexturePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeUEJPEGTranslator.h, строка 46 · prototype

```
UE_API bool UInterchangeUEJPEGTranslator::SupportCompressedTexturePayloadData() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413561)

<a id="sym-414199"></a>

## UInterchangeUEJPEGTranslator::GetCompressedTexturePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeUEJPEGTranslator.h, строка 56 · prototype

```
UE_API TOptional<UE::Interchange::FImportImage> UInterchangeUEJPEGTranslator::GetCompressedTexturePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413562)

Комментарий исходника

```
Once the translation is done, the import process need a way to retrieve payload data.
This payload will be use by the factories to create the asset.

@param PayloadKey - Unused. The translator uses its SourceData property to extract the payload.
@param AlternateTexturePath - Unused. The translator uses its SourceData property to extract the payload.
@return a PayloadData containing the import image data. The TOptional will not be set if there is an error.
```

<a id="sym-414200"></a>

## UInterchangeUEJPEGTranslator::GetTexturePayloadImplementation

Plugins/Interchange/Runtime/Source/Import/Public/Texture/InterchangeUEJPEGTranslator.h, строка 62 · prototype

```
UE_API TOptional<UE::Interchange::FImportImage> UInterchangeUEJPEGTranslator::GetTexturePayloadImplementation(TArray64<uint8> && SourceDataBuffer,bool bShouldImportRaw) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413563)

<a id="sym-414201"></a>

## UInterchangeSparseVolumeTextureFactory::GetFactoryClass

Plugins/Interchange/Runtime/Source/Import/Public/Volume/InterchangeSparseVolumeTextureFactory.h, строка 39 · prototype

```
UE_API UClass * UInterchangeSparseVolumeTextureFactory::GetFactoryClass() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413596)

Комментарий исходника

```
Begin UInterchangeFactoryBase interface
```

<a id="sym-414202"></a>

## UInterchangeSparseVolumeTextureFactory::GetFactoryAssetType

Plugins/Interchange/Runtime/Source/Import/Public/Volume/InterchangeSparseVolumeTextureFactory.h, строка 40 · function

```
EInterchangeFactoryAssetType UInterchangeSparseVolumeTextureFactory::GetFactoryAssetType()
```

AST · строки 40–43

```
42 Возвращает EInterchangeFactoryAssetType::Textures
```

<a id="sym-414203"></a>

## UInterchangeSparseVolumeTextureFactory::BeginImportAsset_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Volume/InterchangeSparseVolumeTextureFactory.h, строка 44 · prototype

```
UE_API FImportAssetResult UInterchangeSparseVolumeTextureFactory::BeginImportAsset_GameThread(const FImportAssetObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413597)

<a id="sym-414204"></a>

## UInterchangeSparseVolumeTextureFactory::ImportAsset_Async

Plugins/Interchange/Runtime/Source/Import/Public/Volume/InterchangeSparseVolumeTextureFactory.h, строка 45 · prototype

```
UE_API FImportAssetResult UInterchangeSparseVolumeTextureFactory::ImportAsset_Async(const FImportAssetObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413599)

<a id="sym-414205"></a>

## UInterchangeSparseVolumeTextureFactory::EndImportAsset_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Volume/InterchangeSparseVolumeTextureFactory.h, строка 46 · prototype

```
UE_API FImportAssetResult UInterchangeSparseVolumeTextureFactory::EndImportAsset_GameThread(const FImportAssetObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413602)

<a id="sym-414206"></a>

## UInterchangeSparseVolumeTextureFactory::SetupObject_GameThread

Plugins/Interchange/Runtime/Source/Import/Public/Volume/InterchangeSparseVolumeTextureFactory.h, строка 47 · prototype

```
UE_API void UInterchangeSparseVolumeTextureFactory::SetupObject_GameThread(const FSetupObjectParams & Arguments)
```

[Разбор связанной реализации](symbols-0414.md#sym-413603)

<a id="sym-414207"></a>

## UInterchangeSparseVolumeTextureFactory::GetSourceFilenames

Plugins/Interchange/Runtime/Source/Import/Public/Volume/InterchangeSparseVolumeTextureFactory.h, строка 48 · prototype

```
UE_API bool UInterchangeSparseVolumeTextureFactory::GetSourceFilenames(const UObject * Object,TArray<FString> & OutSourceFilenames) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413604)

<a id="sym-414208"></a>

## UInterchangeSparseVolumeTextureFactory::SetSourceFilename

Plugins/Interchange/Runtime/Source/Import/Public/Volume/InterchangeSparseVolumeTextureFactory.h, строка 49 · prototype

```
UE_API bool UInterchangeSparseVolumeTextureFactory::SetSourceFilename(const UObject * Object,const FString & SourceFilename,int32 SourceIndex) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413605)

<a id="sym-414209"></a>

## UInterchangeSparseVolumeTextureFactory::BackupSourceData

Plugins/Interchange/Runtime/Source/Import/Public/Volume/InterchangeSparseVolumeTextureFactory.h, строка 50 · prototype

```
UE_API void UInterchangeSparseVolumeTextureFactory::BackupSourceData(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413606)

<a id="sym-414210"></a>

## UInterchangeSparseVolumeTextureFactory::ReinstateSourceData

Plugins/Interchange/Runtime/Source/Import/Public/Volume/InterchangeSparseVolumeTextureFactory.h, строка 51 · prototype

```
UE_API void UInterchangeSparseVolumeTextureFactory::ReinstateSourceData(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413607)

<a id="sym-414211"></a>

## UInterchangeSparseVolumeTextureFactory::ClearBackupSourceData

Plugins/Interchange/Runtime/Source/Import/Public/Volume/InterchangeSparseVolumeTextureFactory.h, строка 52 · prototype

```
UE_API void UInterchangeSparseVolumeTextureFactory::ClearBackupSourceData(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0414.md#sym-413608)

<a id="sym-414212"></a>

## UInterchangeSparseVolumeTextureFactory::HasValidPayloads

Plugins/Interchange/Runtime/Source/Import/Public/Volume/InterchangeSparseVolumeTextureFactory.h, строка 56 · prototype

```
UE_API bool UInterchangeSparseVolumeTextureFactory::HasValidPayloads() const
```

[Разбор связанной реализации](symbols-0414.md#sym-413609)

<a id="sym-414213"></a>

## UE::Interchange::FVolumePayloadData::~FVolumePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Volume/InterchangeVolumePayloadData.h, строка 13 · prototype

```
UE::Interchange::FVolumePayloadData::~FVolumePayloadData()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-414214"></a>

## UE::Interchange::FVolumePayloadData::FVolumePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Volume/InterchangeVolumePayloadData.h, строка 14 · prototype

```
UE::Interchange::FVolumePayloadData::FVolumePayloadData()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-414215"></a>

## UE::Interchange::FVolumePayloadData::FVolumePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Volume/InterchangeVolumePayloadData.h, строка 15 · prototype

```
UE::Interchange::FVolumePayloadData::FVolumePayloadData(FVolumePayloadData &&)
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-414216"></a>

## UE::Interchange::FVolumePayloadData::operator =

Plugins/Interchange/Runtime/Source/Import/Public/Volume/InterchangeVolumePayloadData.h, строка 16 · prototype

```
FVolumePayloadData & UE::Interchange::FVolumePayloadData::operator =(FVolumePayloadData &&)
```

Явное объявление · строки 16–16

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-414217"></a>

## UE::Interchange::FVolumePayloadData::FVolumePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Volume/InterchangeVolumePayloadData.h, строка 18 · prototype

```
UE::Interchange::FVolumePayloadData::FVolumePayloadData(const FVolumePayloadData &)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-414218"></a>

## UE::Interchange::FVolumePayloadData::operator =

Plugins/Interchange/Runtime/Source/Import/Public/Volume/InterchangeVolumePayloadData.h, строка 19 · prototype

```
FVolumePayloadData & UE::Interchange::FVolumePayloadData::operator =(const FVolumePayloadData &)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-414219"></a>

## IInterchangeVolumePayloadInterface::GetVolumePayloadData

Plugins/Interchange/Runtime/Source/Import/Public/Volume/InterchangeVolumePayloadInterface.h, строка 28 · function

```
TOptional<UE::Interchange::FVolumePayloadData> IInterchangeVolumePayloadInterface::GetVolumePayloadData(const UE::Interchange::FVolumePayloadKey & PayloadKey) const
```

AST · строки 28–31

```
30 Возвращает {}
```

<a id="sym-414220"></a>

## UInterchangeResultMeshWarning_Generic::GetText

Plugins/Interchange/Runtime/Source/Messages/Private/Fbx/InterchangeFbxMessages.cpp, строка 10 · function

```
FText UInterchangeResultMeshWarning_Generic::GetText() const
```

AST · строки 10–19

```
13 Объявляет — FFormatNamedArguments Args { { TEXT("MeshName"), FText::FromString(MeshName) } };
18 Возвращает FText::Format(Text, Args)
```

<a id="sym-414221"></a>

## UInterchangeResultMeshError_Generic::GetText

Plugins/Interchange/Runtime/Source/Messages/Private/Fbx/InterchangeFbxMessages.cpp, строка 22 · function

```
FText UInterchangeResultMeshError_Generic::GetText() const
```

AST · строки 22–31

```
25 Объявляет — FFormatNamedArguments Args { { TEXT("MeshName"), FText::FromString(MeshName) } };
30 Возвращает FText::Format(Text, Args)
```

<a id="sym-414222"></a>

## UInterchangeResultMeshWarning_TooManyUVs::GetText

Plugins/Interchange/Runtime/Source/Messages/Private/Fbx/InterchangeFbxMessages.cpp, строка 34 · function

```
FText UInterchangeResultMeshWarning_TooManyUVs::GetText() const
```

AST · строки 34–43

```
36 Объявляет — FFormatNamedArguments Args { { TEXT("MeshName"), FText::FromString(MeshName) }, { TEXT("ExcessUVs"), ExcessUVs} };
42 Возвращает FText::Format(LOCTEXT("TooManyUVs", "Reached the maximum number of UV Channels for mesh '{MeshName}' - discarding {ExcessUVs} {ExcessUVs}|plural(one=channel,other=channels)."), Args)
```

<a id="sym-414223"></a>

## UInterchangeResultTextureDisplay_TextureFileDoNotExist::GetText

Plugins/Interchange/Runtime/Source/Messages/Private/Fbx/InterchangeFbxMessages.cpp, строка 45 · function

```
FText UInterchangeResultTextureDisplay_TextureFileDoNotExist::GetText() const
```

AST · строки 45–59

```
47 Объявляет — FFormatNamedArguments Args { { TEXT("TextureName"), FText::FromString(TextureName) }, { TEXT("MaterialName"), FText::FromString(MaterialName) } };
53 Если (MaterialName.IsEmpty())
55   Возвращает FText::Format(LOCTEXT("TextureFileCannotBeOpened", "Cannot open texture file '{TextureName}'."), Args)
58 Возвращает FText::Format(LOCTEXT("CannotOpenTextureFileOnImport", "Cannot open texture file '{TextureName}' when importing material '{MaterialName}'."), Args)
```

<a id="sym-414224"></a>

## UInterchangeResultMeshWarning_Generic::GetText

Plugins/Interchange/Runtime/Source/Messages/Public/Fbx/InterchangeFbxMessages.h, строка 79 · prototype

```
UE_API FText UInterchangeResultMeshWarning_Generic::GetText() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414220)

<a id="sym-414225"></a>

## UInterchangeResultMeshError_Generic::GetText

Plugins/Interchange/Runtime/Source/Messages/Public/Fbx/InterchangeFbxMessages.h, строка 95 · prototype

```
UE_API FText UInterchangeResultMeshError_Generic::GetText() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414221)

<a id="sym-414226"></a>

## UInterchangeResultMeshWarning_TooManyUVs::GetText

Plugins/Interchange/Runtime/Source/Messages/Public/Fbx/InterchangeFbxMessages.h, строка 111 · prototype

```
UE_API FText UInterchangeResultMeshWarning_TooManyUVs::GetText() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414222)

<a id="sym-414227"></a>

## UInterchangeResultTextureDisplay_TextureFileDoNotExist::GetText

Plugins/Interchange/Runtime/Source/Messages/Public/Fbx/InterchangeFbxMessages.h, строка 126 · prototype

```
UE_API FText UInterchangeResultTextureDisplay_TextureFileDoNotExist::GetText() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414223)

<a id="sym-414228"></a>

## UE::Interchange::FAnimationStaticData::AnimationPayLoadUidKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 14 · function

```
const FAttributeKey & UE::Interchange::FAnimationStaticData::AnimationPayLoadUidKey()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static FAttributeKey AttributeKey(TEXT("__AnimationPayloadUidKey__"));
17 Возвращает AttributeKey
```

<a id="sym-414229"></a>

## UE::Interchange::FAnimationStaticData::AnimationPayLoadTypeKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 20 · function

```
const FAttributeKey & UE::Interchange::FAnimationStaticData::AnimationPayLoadTypeKey()
```

Границы Ctags · строки 20–24

```
22 Объявляет — static FAttributeKey AttributeKey(TEXT("__AnimationPayloadTypeKey__"));
23 Возвращает AttributeKey
```

<a id="sym-414230"></a>

## UE::Interchange::FAnimationStaticData::MorphTargetAnimationPayLoadUidKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 26 · function

```
const FAttributeKey & UE::Interchange::FAnimationStaticData::MorphTargetAnimationPayLoadUidKey()
```

Границы Ctags · строки 26–30

```
28 Объявляет — static FAttributeKey AttributeKey(TEXT("__MorphTargetAnimationPayloadUidKey__"));
29 Возвращает AttributeKey
```

<a id="sym-414231"></a>

## UE::Interchange::FAnimationStaticData::MorphTargetAnimationPayLoadTypeKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 32 · function

```
const FAttributeKey & UE::Interchange::FAnimationStaticData::MorphTargetAnimationPayLoadTypeKey()
```

Границы Ctags · строки 32–36

```
34 Объявляет — static FAttributeKey AttributeKey(TEXT("__MorphTargetAnimationPayloadTypeKey__"));
35 Возвращает AttributeKey
```

<a id="sym-414232"></a>

## UE::Interchange::Animation::ConvertSampleRateToFrameRate

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 40 · function

```
FFrameRate UE::Interchange::Animation::ConvertSampleRateToFrameRate(double SampleRate)
```

AST · строки 40–50

```
42 Объявляет — double IntegralPart = FMath::FloorToDouble(SampleRate);
43 Объявляет — double FractionalPart = SampleRate - IntegralPart;
44 Объявляет — const int32 Tolerance = 1000000;
45 Объявляет — double Divisor = static_cast<double>(FMath::GreatestCommonDivisor(FMath::RoundToInt(FractionalPart * Tolerance), Tolerance));
46 Объявляет — int32 Denominator = static_cast<int32>(Tolerance / Divisor);
47 Объявляет — int32 Numerator = static_cast<int32>(IntegralPart * Denominator + FMath::RoundToDouble(FractionalPart * Tolerance) / Divisor);
48 Вызывает check(Denominator != 0)
49 Возвращает FFrameRate(Numerator, Denominator)
```

<a id="sym-414233"></a>

## UInterchangeAnimationTrackSetNode::UInterchangeAnimationTrackSetNode

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 55 · function

```
UInterchangeAnimationTrackSetNode::UInterchangeAnimationTrackSetNode()
```

AST · строки 55–58

```
57 Вызывает CustomAnimationTrackUids.Initialize(Attributes, TEXT("AnimationTrackUids"))
```

<a id="sym-414234"></a>

## UInterchangeAnimationTrackSetNode::GetCustomAnimationTrackUidCount

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 60 · function

```
int32 UInterchangeAnimationTrackSetNode::GetCustomAnimationTrackUidCount() const
```

Возвращает результат CustomAnimationTrackUids.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает CustomAnimationTrackUids.GetCount()
```

<a id="sym-414235"></a>

## UInterchangeAnimationTrackSetNode::GetCustomAnimationTrackUids

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 65 · function

```
void UInterchangeAnimationTrackSetNode::GetCustomAnimationTrackUids(TArray<FString> & OutAnimationTrackUids) const
```

Передаёт управление CustomAnimationTrackUids.GetItems с аргументами OutAnimationTrackUids. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает CustomAnimationTrackUids.GetItems(OutAnimationTrackUids)
```

<a id="sym-414236"></a>

## UInterchangeAnimationTrackSetNode::GetCustomAnimationTrackUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 70 · function

```
void UInterchangeAnimationTrackSetNode::GetCustomAnimationTrackUid(const int32 Index,FString & OutAnimationTrackUid) const
```

Передаёт управление CustomAnimationTrackUids.GetItem с аргументами Index, OutAnimationTrackUid. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает CustomAnimationTrackUids.GetItem(Index, OutAnimationTrackUid)
```

<a id="sym-414237"></a>

## UInterchangeAnimationTrackSetNode::AddCustomAnimationTrackUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 75 · function

```
bool UInterchangeAnimationTrackSetNode::AddCustomAnimationTrackUid(const FString & AnimationTrackUid)
```

Возвращает результат CustomAnimationTrackUids.AddItem с аргументами AnimationTrackUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает CustomAnimationTrackUids.AddItem(AnimationTrackUid)
```

<a id="sym-414238"></a>

## UInterchangeAnimationTrackSetNode::RemoveCustomAnimationTrackUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 80 · function

```
bool UInterchangeAnimationTrackSetNode::RemoveCustomAnimationTrackUid(const FString & AnimationTrackUid)
```

Возвращает результат CustomAnimationTrackUids.RemoveItem с аргументами AnimationTrackUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает CustomAnimationTrackUids.RemoveItem(AnimationTrackUid)
```

<a id="sym-414239"></a>

## UInterchangeAnimationTrackSetNode::GetCustomFrameRate

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 85 · function

```
bool UInterchangeAnimationTrackSetNode::GetCustomFrameRate(float & AttributeValue) const
```

AST с фрагментами · строки 85–88

```
87 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(FrameRate, float)
87 Операция — ;
```

<a id="sym-414240"></a>

## UInterchangeAnimationTrackSetNode::SetCustomFrameRate

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 90 · function

```
bool UInterchangeAnimationTrackSetNode::SetCustomFrameRate(const float & AttributeValue)
```

AST с фрагментами · строки 90–93

```
92 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(FrameRate, float)
92 Операция — ;
```

<a id="sym-414241"></a>

## UInterchangeAnimationTrackBaseNode::GetCustomCompletionMode

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 97 · function

```
bool UInterchangeAnimationTrackBaseNode::GetCustomCompletionMode(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами CompletionMode, int32. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(CompletionMode, int32)
```

<a id="sym-414242"></a>

## UInterchangeAnimationTrackBaseNode::SetCustomCompletionMode

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 102 · function

```
bool UInterchangeAnimationTrackBaseNode::SetCustomCompletionMode(const int32 & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами CompletionMode, int32. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(CompletionMode, int32)
```

<a id="sym-414243"></a>

## UInterchangeAnimationTrackNode::GetCustomActorDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 109 · function

```
bool UInterchangeAnimationTrackNode::GetCustomActorDependencyUid(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами ActorDependency, FString. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(ActorDependency, FString)
```

<a id="sym-414244"></a>

## UInterchangeAnimationTrackNode::SetCustomActorDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 114 · function

```
bool UInterchangeAnimationTrackNode::SetCustomActorDependencyUid(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами ActorDependency, FString. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ActorDependency, FString)
```

<a id="sym-414245"></a>

## UInterchangeAnimationTrackNode::GetCustomAnimationPayloadKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 119 · function

```
bool UInterchangeAnimationTrackNode::GetCustomAnimationPayloadKey(FInterchangeAnimationPayLoadKey & AnimationPayLoadKey) const
```

AST · строки 119–167

```
121 Объявляет — FString UniqueId;
122 Объявляет — EInterchangeAnimationPayLoadType PayLoadType;
126 Если (!Attributes->ContainAttribute(UE::Interchange::FAnimationStaticData::AnimationPayLoadUidKey()))
128   Возвращает false
130 Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<FString> AttributeHandle = Attributes->GetAttributeHandle<FString>(UE::Interchange::FAnimationStaticData::AnimationPayLoadUidKey());
131 Если (!AttributeHandle.IsValid())
133   Возвращает false
135 Объявляет — UE::Interchange::EAttributeStorageResult Result = AttributeHandle.Get(UniqueId);
136 Если (!IsAttributeStorageResultSuccess(Result))
138   Вызывает LogAttributeStorageErrors(Result, TEXT("UInterchangeMeshNode.GetPayLoadKey"), UE::Interchange::FAnimationStaticData::AnimationPayLoadUidKey())
139   Возвращает false
145 Если (!Attributes->ContainAttribute(UE::Interchange::FAnimationStaticData::AnimationPayLoadTypeKey()))
147   Возвращает false
149 Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<EInterchangeAnimationPayLoadType> AttributeHandle = Attributes->GetAttributeHandle<EInterchangeAnimationPayLoadType>(UE::Interchange::FAnimationStaticData::AnimationPayLoadTypeKey());
150 Если (!AttributeHandle.IsValid())
152   Возвращает false
155 Объявляет — UE::Interchange::EAttributeStorageResult Result = AttributeHandle.Get(PayLoadType);
156 Если (!IsAttributeStorageResultSuccess(Result))
158   Вызывает LogAttributeStorageErrors(Result, TEXT("UInterchangeMeshNode.GetPayLoadTypeKey"), UE::Interchange::FAnimationStaticData::AnimationPayLoadTypeKey())
159   Возвращает false
163 Записывает в AnimationPayLoadKey.UniqueId значение UniqueId
164 Записывает в AnimationPayLoadKey.Type значение PayLoadType
166 Возвращает true
```

<a id="sym-414246"></a>

## UInterchangeAnimationTrackNode::SetCustomAnimationPayloadKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 169 · function

```
bool UInterchangeAnimationTrackNode::SetCustomAnimationPayloadKey(const FString & InUniqueId,const EInterchangeAnimationPayLoadType & InType)
```

AST · строки 169–188

```
171 Объявляет — UE::Interchange::EAttributeStorageResult Result = Attributes->RegisterAttribute(UE::Interchange::FAnimationStaticData::AnimationPayLoadUidKey(), InUniqueId);
172 Если (!IsAttributeStorageResultSuccess(Result))
174   Вызывает LogAttributeStorageErrors(Result, TEXT("UInterchangeAnimationTrackNode.SetPayLoadKey"), UE::Interchange::FAnimationStaticData::AnimationPayLoadUidKey())
175   Возвращает false
177 Иначе
179   Записывает в Result значение Attributes->RegisterAttribute(UE::Interchange::FAnimationStaticData::AnimationPayLoadTypeKey(), InType)
180   Если (!IsAttributeStorageResultSuccess(Result))
182     Вызывает LogAttributeStorageErrors(Result, TEXT("UInterchangeAnimationTrackNode.SetPayLoadTypeKey"), UE::Interchange::FAnimationStaticData::AnimationPayLoadTypeKey())
183     Возвращает false
187 Возвращает true
```

<a id="sym-414247"></a>

## UInterchangeAnimationTrackNode::GetCustomFrameCount

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 190 · function

```
bool UInterchangeAnimationTrackNode::GetCustomFrameCount(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами FrameCount, int32. Сам вызов записан как отдельная инструкция.

AST · строки 190–193

```
192 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(FrameCount, int32)
```

<a id="sym-414248"></a>

## UInterchangeAnimationTrackNode::SetCustomFrameCount

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 195 · function

```
bool UInterchangeAnimationTrackNode::SetCustomFrameCount(const int32 & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами FrameCount, int32. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(FrameCount, int32)
```

<a id="sym-414249"></a>

## UInterchangeAnimationTrackNode::GetCustomPropertyTrack

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 200 · function

```
bool UInterchangeAnimationTrackNode::GetCustomPropertyTrack(FName & AttributeValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 200–203

```
202 Возвращает false
```

<a id="sym-414250"></a>

## UInterchangeAnimationTrackNode::SetCustomPropertyTrack

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 205 · function

```
bool UInterchangeAnimationTrackNode::SetCustomPropertyTrack(const FName & AttributeValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 205–208

```
207 Возвращает false
```

<a id="sym-414251"></a>

## UInterchangeAnimationTrackNode::SetCustomPropertyTrack

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 210 · function

```
bool UInterchangeAnimationTrackNode::SetCustomPropertyTrack(EInterchangePropertyTracks AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами PropertyTrack, EInterchangePropertyTracks. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(PropertyTrack, EInterchangePropertyTracks)
```

<a id="sym-414252"></a>

## UInterchangeAnimationTrackNode::GetCustomPropertyTrack

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 215 · function

```
bool UInterchangeAnimationTrackNode::GetCustomPropertyTrack(EInterchangePropertyTracks & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами PropertyTrack, EInterchangePropertyTracks. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(PropertyTrack, EInterchangePropertyTracks)
```

<a id="sym-414253"></a>

## UInterchangeAnimationTrackSetInstanceNode::SetCustomTimeScale

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 222 · function

```
bool UInterchangeAnimationTrackSetInstanceNode::SetCustomTimeScale(const float & AttributeValue)
```

AST с фрагментами · строки 222–225

```
224 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(TimeScale, float)
224 Операция — ;
```

<a id="sym-414254"></a>

## UInterchangeAnimationTrackSetInstanceNode::GetCustomTimeScale

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 227 · function

```
bool UInterchangeAnimationTrackSetInstanceNode::GetCustomTimeScale(float & AttributeValue) const
```

AST с фрагментами · строки 227–230

```
229 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(TimeScale, float)
229 Операция — ;
```

<a id="sym-414255"></a>

## UInterchangeAnimationTrackSetInstanceNode::SetCustomDuration

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 232 · function

```
bool UInterchangeAnimationTrackSetInstanceNode::SetCustomDuration(const int32 & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами Duration, int32. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(Duration, int32)
```

<a id="sym-414256"></a>

## UInterchangeAnimationTrackSetInstanceNode::GetCustomDuration

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 237 · function

```
bool UInterchangeAnimationTrackSetInstanceNode::GetCustomDuration(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами Duration, int32. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(Duration, int32)
```

<a id="sym-414257"></a>

## UInterchangeAnimationTrackSetInstanceNode::SetCustomStartFrame

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 242 · function

```
bool UInterchangeAnimationTrackSetInstanceNode::SetCustomStartFrame(const int32 & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами StartFrame, int32. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(StartFrame, int32)
```

<a id="sym-414258"></a>

## UInterchangeAnimationTrackSetInstanceNode::GetCustomStartFrame

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 247 · function

```
bool UInterchangeAnimationTrackSetInstanceNode::GetCustomStartFrame(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами StartFrame, int32. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(StartFrame, int32)
```

<a id="sym-414259"></a>

## UInterchangeAnimationTrackSetInstanceNode::SetCustomTrackSetDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 252 · function

```
bool UInterchangeAnimationTrackSetInstanceNode::SetCustomTrackSetDependencyUid(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами TrackSetDependencyUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 252–255

```
254 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(TrackSetDependencyUid, FString)
```

<a id="sym-414260"></a>

## UInterchangeAnimationTrackSetInstanceNode::GetCustomTrackSetDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 257 · function

```
bool UInterchangeAnimationTrackSetInstanceNode::GetCustomTrackSetDependencyUid(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами TrackSetDependencyUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(TrackSetDependencyUid, FString)
```

<a id="sym-414261"></a>

## UInterchangeTransformAnimationTrackNode::SetCustomUsedChannels

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 264 · function

```
bool UInterchangeTransformAnimationTrackNode::SetCustomUsedChannels(const int32 & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами UsedChannels, int32. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(UsedChannels, int32)
```

<a id="sym-414262"></a>

## UInterchangeTransformAnimationTrackNode::GetCustomUsedChannels

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 269 · function

```
bool UInterchangeTransformAnimationTrackNode::GetCustomUsedChannels(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами UsedChannels, int32. Сам вызов записан как отдельная инструкция.

AST · строки 269–272

```
271 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(UsedChannels, int32)
```

<a id="sym-414263"></a>

## UInterchangeSkeletalAnimationTrackNode::UInterchangeSkeletalAnimationTrackNode

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 276 · function

```
UInterchangeSkeletalAnimationTrackNode::UInterchangeSkeletalAnimationTrackNode()
```

AST · строки 276–283

```
278 Вызывает SceneNodeAnimationPayloadKeyUidMap.Initialize(Attributes.ToSharedRef(), TEXT("__SceneNodeAnimationPayloadKeyUidMap__"))
279 Вызывает SceneNodeAnimationPayloadKeyTypeMap.Initialize(Attributes.ToSharedRef(), TEXT("__SceneNodeAnimationPayloadKeyTypeMap__"))
281 Вызывает MorphTargetPayloadKeyUidMap.Initialize(Attributes.ToSharedRef(), TEXT("__MorphTargetPayloadKeyUidMap__"))
282 Вызывает MorphTargetPayloadKeyTypeMap.Initialize(Attributes.ToSharedRef(), TEXT("__MorphTargetPayloadKeyTypeMap__"))
```

<a id="sym-414264"></a>

## UInterchangeSkeletalAnimationTrackNode::GetCustomSkeletonNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 285 · function

```
bool UInterchangeSkeletalAnimationTrackNode::GetCustomSkeletonNodeUid(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами SkeletonNodeUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 285–288

```
287 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(SkeletonNodeUid, FString)
```

<a id="sym-414265"></a>

## UInterchangeSkeletalAnimationTrackNode::SetCustomSkeletonNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 290 · function

```
bool UInterchangeSkeletalAnimationTrackNode::SetCustomSkeletonNodeUid(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами SkeletonNodeUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SkeletonNodeUid, FString)
```

<a id="sym-414266"></a>

## UInterchangeSkeletalAnimationTrackNode::GetCustomAnimationSampleRate

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 295 · function

```
bool UInterchangeSkeletalAnimationTrackNode::GetCustomAnimationSampleRate(double & AttributeValue) const
```

AST с фрагментами · строки 295–298

```
297 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(AnimationSampleRate, double)
297 Операция — ;
```

<a id="sym-414267"></a>

## UInterchangeSkeletalAnimationTrackNode::SetCustomAnimationSampleRate

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 300 · function

```
bool UInterchangeSkeletalAnimationTrackNode::SetCustomAnimationSampleRate(const double & AttributeValue)
```

AST с фрагментами · строки 300–303

```
302 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(AnimationSampleRate, double)
302 Операция — ;
```

<a id="sym-414268"></a>

## UInterchangeSkeletalAnimationTrackNode::GetCustomAnimationStartTime

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 305 · function

```
bool UInterchangeSkeletalAnimationTrackNode::GetCustomAnimationStartTime(double & AttributeValue) const
```

AST с фрагментами · строки 305–308

```
307 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(AnimationStartTime, double)
307 Операция — ;
```

<a id="sym-414269"></a>

## UInterchangeSkeletalAnimationTrackNode::SetCustomAnimationStartTime

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 310 · function

```
bool UInterchangeSkeletalAnimationTrackNode::SetCustomAnimationStartTime(const double & AttributeValue)
```

AST с фрагментами · строки 310–313

```
312 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(AnimationStartTime, double)
312 Операция — ;
```

<a id="sym-414270"></a>

## UInterchangeSkeletalAnimationTrackNode::GetCustomAnimationStopTime

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 315 · function

```
bool UInterchangeSkeletalAnimationTrackNode::GetCustomAnimationStopTime(double & AttributeValue) const
```

AST с фрагментами · строки 315–318

```
317 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(AnimationStopTime, double)
317 Операция — ;
```

<a id="sym-414271"></a>

## UInterchangeSkeletalAnimationTrackNode::SetCustomAnimationStopTime

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 320 · function

```
bool UInterchangeSkeletalAnimationTrackNode::SetCustomAnimationStopTime(const double & AttributeValue)
```

AST с фрагментами · строки 320–323

```
322 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(AnimationStopTime, double)
322 Операция — ;
```

<a id="sym-414272"></a>

## UInterchangeSkeletalAnimationTrackNode::SetCustomSourceTimelineAnimationStartTime

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 325 · function

```
bool UInterchangeSkeletalAnimationTrackNode::SetCustomSourceTimelineAnimationStartTime(const double & AttributeValue)
```

AST с фрагментами · строки 325–328

```
327 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SourceTimelineAnimationStartTime, double)
327 Операция — ;
```

<a id="sym-414273"></a>

## UInterchangeSkeletalAnimationTrackNode::GetCustomSourceTimelineAnimationStartTime

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 330 · function

```
bool UInterchangeSkeletalAnimationTrackNode::GetCustomSourceTimelineAnimationStartTime(double & AttributeValue) const
```

AST с фрагментами · строки 330–333

```
332 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SourceTimelineAnimationStartTime, double)
332 Операция — ;
```

<a id="sym-414274"></a>

## UInterchangeSkeletalAnimationTrackNode::SetCustomSourceTimelineAnimationStopTime

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 335 · function

```
bool UInterchangeSkeletalAnimationTrackNode::SetCustomSourceTimelineAnimationStopTime(const double & AttributeValue)
```

AST с фрагментами · строки 335–338

```
337 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SourceTimelineAnimationStopTime, double)
337 Операция — ;
```

<a id="sym-414275"></a>

## UInterchangeSkeletalAnimationTrackNode::GetCustomSourceTimelineAnimationStopTime

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 340 · function

```
bool UInterchangeSkeletalAnimationTrackNode::GetCustomSourceTimelineAnimationStopTime(double & AttributeValue) const
```

AST с фрагментами · строки 340–343

```
342 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SourceTimelineAnimationStopTime, double)
342 Операция — ;
```

<a id="sym-414276"></a>

## UInterchangeSkeletalAnimationTrackNode::GetSceneNodeAnimationPayloadKeys

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 345 · function

```
void UInterchangeSkeletalAnimationTrackNode::GetSceneNodeAnimationPayloadKeys(TMap<FString,FString> & OutSceneNodeAnimationPayloadKeyUids,TMap<FString,uint8> & OutSceneNodeAnimationPayloadKeyTypes) const
```

AST · строки 345–349

```
347 Записывает в OutSceneNodeAnimationPayloadKeyUids значение SceneNodeAnimationPayloadKeyUidMap.ToMap()
348 Записывает в OutSceneNodeAnimationPayloadKeyTypes значение SceneNodeAnimationPayloadKeyTypeMap.ToMap()
```

<a id="sym-414277"></a>

## UInterchangeSkeletalAnimationTrackNode::SetAnimationPayloadKeyForSceneNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 351 · function

```
bool UInterchangeSkeletalAnimationTrackNode::SetAnimationPayloadKeyForSceneNodeUid(const FString & SceneNodeUid,const FString & InUniqueId,const EInterchangeAnimationPayLoadType & InType)
```

AST · строки 351–356

```
353 Объявляет — bool bSuccess = SceneNodeAnimationPayloadKeyUidMap.SetKeyValue(SceneNodeUid, InUniqueId);
354 Обновляет bSuccess операцией &= с SceneNodeAnimationPayloadKeyTypeMap.SetKeyValue(SceneNodeUid, (uint8)InType)
355 Возвращает bSuccess
```

<a id="sym-414278"></a>

## UInterchangeSkeletalAnimationTrackNode::GetMorphTargetNodeAnimationPayloadKeys

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 358 · function

```
void UInterchangeSkeletalAnimationTrackNode::GetMorphTargetNodeAnimationPayloadKeys(TMap<FString,FString> & OutMorphTargetNodeAnimationPayloadKeyUids,TMap<FString,uint8> & OutMorphTargetNodeAnimationPayloadKeyTypes) const
```

AST · строки 358–362

```
360 Записывает в OutMorphTargetNodeAnimationPayloadKeyUids значение MorphTargetPayloadKeyUidMap.ToMap()
361 Записывает в OutMorphTargetNodeAnimationPayloadKeyTypes значение MorphTargetPayloadKeyTypeMap.ToMap()
```

<a id="sym-414279"></a>

## UInterchangeSkeletalAnimationTrackNode::SetAnimationPayloadKeyForMorphTargetNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 364 · function

```
bool UInterchangeSkeletalAnimationTrackNode::SetAnimationPayloadKeyForMorphTargetNodeUid(const FString & MorphTargetNodeUid,const FString & InUniqueId,const EInterchangeAnimationPayLoadType & InType)
```

AST · строки 364–369

```
366 Объявляет — bool bSuccess = MorphTargetPayloadKeyUidMap.SetKeyValue(MorphTargetNodeUid, InUniqueId);
367 Обновляет bSuccess операцией &= с MorphTargetPayloadKeyTypeMap.SetKeyValue(MorphTargetNodeUid, (uint8)InType)
368 Возвращает bSuccess
```

<a id="sym-414280"></a>

## UInterchangeSkeletalAnimationTrackNode::IsNodeAnimatedWithBakedCurve

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAnimationTrackSetNode.cpp, строка 371 · function

```
bool UInterchangeSkeletalAnimationTrackNode::IsNodeAnimatedWithBakedCurve(const FString & SceneNodeUid) const
```

AST · строки 371–379

```
373 Объявляет — uint8 OutValue = 0;
374 Если (SceneNodeAnimationPayloadKeyTypeMap.GetValue(SceneNodeUid, OutValue))
376   Возвращает (OutValue == static_cast<uint8>(EInterchangeAnimationPayLoadType::BAKED))
378 Возвращает false
```

<a id="sym-414281"></a>

## UE::Interchange::FSoundWaveNodeStaticData::PayloadSourceFileKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAudioSoundWaveNode.cpp, строка 12 · function

```
const FAttributeKey & UE::Interchange::FSoundWaveNodeStaticData::PayloadSourceFileKey()
```

Границы Ctags · строки 12–16

```
14 Объявляет — static FAttributeKey AttributeKey(TEXT("__PayloadSourceFile__"));
15 Возвращает AttributeKey
```

<a id="sym-414282"></a>

## UInterchangeAudioSoundWaveNode::Create

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAudioSoundWaveNode.cpp, строка 19 · function

```
UInterchangeAudioSoundWaveNode * UInterchangeAudioSoundWaveNode::Create(UInterchangeBaseNodeContainer & NodeContainer,const FString & NodeName)
```

AST · строки 19–28

```
21 Объявляет — UInterchangeAudioSoundWaveNode* SoundWaveNode = NewObject<UInterchangeAudioSoundWaveNode>();
22 Вызывает check(SoundWaveNode)
24 Объявляет — const FString SoundWaveNodeUid = MakeNodeUid(NodeName);
25 Вызывает NodeContainer.SetupNode(SoundWaveNode, SoundWaveNodeUid, NodeName, EInterchangeNodeContainerType::TranslatedAsset)
27 Возвращает SoundWaveNode
```

<a id="sym-414283"></a>

## UInterchangeAudioSoundWaveNode::GetPayloadKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAudioSoundWaveNode.cpp, строка 31 · function

```
const TOptional<FString> UInterchangeAudioSoundWaveNode::GetPayloadKey() const
```

AST · строки 31–41

```
33 Объявляет — using namespace UE::Interchange;
34 Объявляет — FString OutAttributeValue;
35 Если (InterchangePrivateNodeBase::GetCustomAttribute(*Attributes, FSoundWaveNodeStaticData::PayloadSourceFileKey(), TEXT("UInterchangeAudioSoundWaveNode.GetPayloadKey"), OutAttributeValue))
37   Возвращает TOptional<FString>(MoveTemp(OutAttributeValue))
40 Возвращает TOptional<FString>()
```

<a id="sym-414284"></a>

## UInterchangeAudioSoundWaveNode::SetPayloadKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeAudioSoundWaveNode.cpp, строка 43 · function

```
void UInterchangeAudioSoundWaveNode::SetPayloadKey(const FString & PayloadKey)
```

AST · строки 43–47

```
45 Объявляет — using namespace UE::Interchange;
46 Вызывает InterchangePrivateNodeBase::SetCustomAttribute(*Attributes, FSoundWaveNodeStaticData::PayloadSourceFileKey(), TEXT("UInterchangeAudioSoundWaveNode.SetPayloadKey"), PayloadKey)
```

<a id="sym-414285"></a>

## UInterchangeGroomBindingNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomBindingNode.cpp, строка 7 · function

```
FString UInterchangeGroomBindingNode::GetTypeName() const
```

AST · строки 7–11

```
9 Объявляет — const FString TypeName = TEXT("GroomBindingNode");
10 Возвращает TypeName
```

<a id="sym-414286"></a>

## UInterchangeGroomBindingNode::GetGroomDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomBindingNode.cpp, строка 13 · function

```
bool UInterchangeGroomBindingNode::GetGroomDependencyUid(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами GroomUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(GroomUid, FString)
```

<a id="sym-414287"></a>

## UInterchangeGroomBindingNode::SetGroomDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomBindingNode.cpp, строка 18 · function

```
bool UInterchangeGroomBindingNode::SetGroomDependencyUid(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами GroomUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(GroomUid, FString)
```

<a id="sym-414288"></a>

## UInterchangeGroomBindingNode::GetTargetMeshDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomBindingNode.cpp, строка 23 · function

```
bool UInterchangeGroomBindingNode::GetTargetMeshDependencyUid(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами TargetMeshUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(TargetMeshUid, FString)
```

<a id="sym-414289"></a>

## UInterchangeGroomBindingNode::SetTargetMeshDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomBindingNode.cpp, строка 28 · function

```
bool UInterchangeGroomBindingNode::SetTargetMeshDependencyUid(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами TargetMeshUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(TargetMeshUid, FString)
```

<a id="sym-414290"></a>

## UInterchangeGroomComponentNode::UInterchangeGroomComponentNode

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomComponentNode.cpp, строка 7 · function

```
UInterchangeGroomComponentNode::UInterchangeGroomComponentNode()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-414291"></a>

## UInterchangeGroomComponentNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomComponentNode.cpp, строка 11 · function

```
FString UInterchangeGroomComponentNode::GetTypeName() const
```

Возвращает результат TEXT с аргументами "UInterchangeGroomComponentNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает TEXT("UInterchangeGroomComponentNode")
```

<a id="sym-414292"></a>

## UInterchangeGroomComponentNode::GetGroomDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomComponentNode.cpp, строка 16 · function

```
bool UInterchangeGroomComponentNode::GetGroomDependencyUid(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами GroomUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(GroomUid, FString)
```

<a id="sym-414293"></a>

## UInterchangeGroomComponentNode::SetGroomDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomComponentNode.cpp, строка 21 · function

```
bool UInterchangeGroomComponentNode::SetGroomDependencyUid(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами GroomUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(GroomUid, FString)
```

<a id="sym-414294"></a>

## UInterchangeGroomComponentNode::GetGroomBindingDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomComponentNode.cpp, строка 26 · function

```
bool UInterchangeGroomComponentNode::GetGroomBindingDependencyUid(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами GroomBindingUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(GroomBindingUid, FString)
```

<a id="sym-414295"></a>

## UInterchangeGroomComponentNode::SetGroomBindingDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomComponentNode.cpp, строка 31 · function

```
bool UInterchangeGroomComponentNode::SetGroomBindingDependencyUid(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами GroomBindingUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(GroomBindingUid, FString)
```

<a id="sym-414296"></a>

## UE::Interchange::FGroomNodeStaticData::PayloadKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomNode.cpp, строка 9 · function

```
const FAttributeKey & UE::Interchange::FGroomNodeStaticData::PayloadKey()
```

Границы Ctags · строки 9–13

```
11 Объявляет — static FAttributeKey AttributeKey(TEXT("__PayloadKey__"));
12 Возвращает AttributeKey
```

<a id="sym-414297"></a>

## UE::Interchange::FGroomNodeStaticData::PayloadTypeKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomNode.cpp, строка 15 · function

```
const FAttributeKey & UE::Interchange::FGroomNodeStaticData::PayloadTypeKey()
```

Границы Ctags · строки 15–19

```
17 Объявляет — static FAttributeKey AttributeKey(TEXT("__PayloadTypeKey__"));
18 Возвращает AttributeKey
```

<a id="sym-414298"></a>

## UInterchangeGroomNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomNode.cpp, строка 22 · function

```
FString UInterchangeGroomNode::GetTypeName() const
```

AST · строки 22–26

```
24 Объявляет — const FString TypeName = TEXT("GroomNode");
25 Возвращает TypeName
```

<a id="sym-414299"></a>

## UInterchangeGroomNode::GetPayloadKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomNode.cpp, строка 28 · function

```
const TOptional<FInterchangeGroomPayloadKey> UInterchangeGroomNode::GetPayloadKey() const
```

AST · строки 28–73

```
30 Объявляет — FString PayloadKey;
31 Объявляет — EInterchangeGroomPayLoadType PayloadType;
35 Если (!Attributes->ContainAttribute(UE::Interchange::FGroomNodeStaticData::PayloadKey()))
37   Возвращает {}
39 Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<FString> AttributeHandle = Attributes->GetAttributeHandle<FString>(UE::Interchange::FGroomNodeStaticData::PayloadKey());
40 Если (!AttributeHandle.IsValid())
42   Возвращает {}
44 Объявляет — UE::Interchange::EAttributeStorageResult Result = AttributeHandle.Get(PayloadKey);
45 Если (!IsAttributeStorageResultSuccess(Result))
47   Вызывает LogAttributeStorageErrors(Result, TEXT("UInterchangeGroomNode.GetPayloadKey"), UE::Interchange::FGroomNodeStaticData::PayloadKey())
48   Возвращает {}
54 Если (!Attributes->ContainAttribute(UE::Interchange::FGroomNodeStaticData::PayloadTypeKey()))
56   Возвращает {}
58 Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<EInterchangeGroomPayLoadType> AttributeHandle = Attributes->GetAttributeHandle<EInterchangeGroomPayLoadType>(UE::Interchange::FGroomNodeStaticData::PayloadTypeKey());
59 Если (!AttributeHandle.IsValid())
61   Возвращает {}
64 Объявляет — UE::Interchange::EAttributeStorageResult Result = AttributeHandle.Get(PayloadType);
65 Если (!IsAttributeStorageResultSuccess(Result))
67   Вызывает LogAttributeStorageErrors(Result, TEXT("UInterchangeGroomNode.GetPayloadTypeKey"), UE::Interchange::FGroomNodeStaticData::PayloadTypeKey())
68   Возвращает {}
72 Возвращает TOptional<FInterchangeGroomPayloadKey>(FInterchangeGroomPayloadKey(PayloadKey, PayloadType))
```

<a id="sym-414300"></a>

## UInterchangeGroomNode::SetPayloadKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomNode.cpp, строка 75 · function

```
void UInterchangeGroomNode::SetPayloadKey(const FString & PayloadKey,EInterchangeGroomPayLoadType PayLoadType)
```

AST · строки 75–88

```
77 Объявляет — UE::Interchange::EAttributeStorageResult Result = Attributes->RegisterAttribute(UE::Interchange::FGroomNodeStaticData::PayloadKey(), PayloadKey);
78 Если (!IsAttributeStorageResultSuccess(Result))
80   Вызывает LogAttributeStorageErrors(Result, TEXT("UInterchangeGroomNode.SetPayloadKey"), UE::Interchange::FGroomNodeStaticData::PayloadKey())
81   Завершает вызов без значения
83 Записывает в Result значение Attributes->RegisterAttribute(UE::Interchange::FGroomNodeStaticData::PayloadTypeKey(), PayLoadType)
84 Если (!IsAttributeStorageResultSuccess(Result))
86   Вызывает LogAttributeStorageErrors(Result, TEXT("UInterchangeGroomNode.SetPayloadTypeKey"), UE::Interchange::FGroomNodeStaticData::PayloadTypeKey())
```

<a id="sym-414301"></a>

## UInterchangeGroomNode::GetCustomStartFrame

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomNode.cpp, строка 90 · function

```
bool UInterchangeGroomNode::GetCustomStartFrame(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами StartFrame, int32. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(StartFrame, int32)
```

<a id="sym-414302"></a>

## UInterchangeGroomNode::SetCustomStartFrame

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomNode.cpp, строка 95 · function

```
bool UInterchangeGroomNode::SetCustomStartFrame(const int32 & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами StartFrame, int32. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(StartFrame, int32)
```

<a id="sym-414303"></a>

## UInterchangeGroomNode::GetCustomEndFrame

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomNode.cpp, строка 100 · function

```
bool UInterchangeGroomNode::GetCustomEndFrame(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами EndFrame, int32. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(EndFrame, int32)
```

<a id="sym-414304"></a>

## UInterchangeGroomNode::SetCustomEndFrame

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomNode.cpp, строка 105 · function

```
bool UInterchangeGroomNode::SetCustomEndFrame(const int32 & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами EndFrame, int32. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(EndFrame, int32)
```

<a id="sym-414305"></a>

## UInterchangeGroomNode::GetCustomNumFrames

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomNode.cpp, строка 110 · function

```
bool UInterchangeGroomNode::GetCustomNumFrames(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами NumFrames, int32. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(NumFrames, int32)
```

<a id="sym-414306"></a>

## UInterchangeGroomNode::SetCustomNumFrames

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomNode.cpp, строка 115 · function

```
bool UInterchangeGroomNode::SetCustomNumFrames(const int32 & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами NumFrames, int32. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(NumFrames, int32)
```

<a id="sym-414307"></a>

## UInterchangeGroomNode::GetCustomFrameRate

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomNode.cpp, строка 120 · function

```
bool UInterchangeGroomNode::GetCustomFrameRate(double & AttributeValue) const
```

AST с фрагментами · строки 120–123

```
122 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(FrameRate, double)
122 Операция — ;
```

<a id="sym-414308"></a>

## UInterchangeGroomNode::SetCustomFrameRate

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomNode.cpp, строка 125 · function

```
bool UInterchangeGroomNode::SetCustomFrameRate(const double & AttributeValue)
```

AST с фрагментами · строки 125–128

```
127 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(FrameRate, double)
127 Операция — ;
```

<a id="sym-414309"></a>

## UInterchangeGroomNode::GetCustomGroomCacheAttributes

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomNode.cpp, строка 130 · function

```
bool UInterchangeGroomNode::GetCustomGroomCacheAttributes(EInterchangeGroomCacheAttributes & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами GroomCacheAttributes, EInterchangeGroomCacheAttributes. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(GroomCacheAttributes, EInterchangeGroomCacheAttributes)
```

<a id="sym-414310"></a>

## UInterchangeGroomNode::SetCustomGroomCacheAttributes

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeGroomNode.cpp, строка 135 · function

```
bool UInterchangeGroomNode::SetCustomGroomCacheAttributes(const EInterchangeGroomCacheAttributes & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами GroomCacheAttributes, EInterchangeGroomCacheAttributes. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(GroomCacheAttributes, EInterchangeGroomCacheAttributes)
```

<a id="sym-414311"></a>

## UInterchangeJointNode::UInterchangeJointNode

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeJointNode.cpp, строка 8 · function

```
UInterchangeJointNode::UInterchangeJointNode()
```

AST · строки 8–11

```
10 Вызывает MeshToGlobalBindPoseReferences.Initialize(Attributes.ToSharedRef(), UE::Interchange::FSceneNodeStaticData::GetMeshToGlobalBindPoseReferencesString())
```

<a id="sym-414312"></a>

## UInterchangeJointNode::GetAttributeCategory

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeJointNode.cpp, строка 15 · function

```
FString UInterchangeJointNode::GetAttributeCategory(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

AST · строки 15–26

```
17 Объявляет — const FString NodeAttributeKeyString = NodeAttributeKey.ToString();
19 Если (NodeAttributeKey == Macro_CustomBindPoseLocalTransformKey || NodeAttributeKey == Macro_CustomTimeZeroLocalTransformKey || NodeAttributeKey == Macro_CustomHasInvalidBindPoseKey || NodeAttributeKey == Macro_CustomGlobalMatrixForT0RebindingKey)
22   Возвращает FString(TEXT("Joint"))
25 Возвращает Super::GetAttributeCategory(NodeAttributeKey)
```

<a id="sym-414313"></a>

## UInterchangeJointNode::GetIconName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeJointNode.cpp, строка 30 · function

```
FName UInterchangeJointNode::GetIconName() const
```

AST · строки 30–34

```
32 Объявляет — static const FString SpecializedType = TEXT("SceneGraphIcon.Joint");
33 Возвращает FName(*SpecializedType)
```

<a id="sym-414314"></a>

## UInterchangeJointNode::GetBindPoseLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeJointNode.cpp, строка 36 · function

```
bool UInterchangeJointNode::GetBindPoseLocalTransform(FTransform & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами BindPoseLocalTransform, FTransform. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(BindPoseLocalTransform, FTransform)
```

<a id="sym-414315"></a>

## UInterchangeJointNode::SetBindPoseLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeJointNode.cpp, строка 41 · function

```
bool UInterchangeJointNode::SetBindPoseLocalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & AttributeValue)
```

AST · строки 41–51

```
45 Если (GlobalTransformCache.Contains(Macro_CustomBindPoseLocalTransformKey))
48   Вызывает ResetGlobalTransformCacheInternal(BaseNodeContainer, Macro_CustomBindPoseLocalTransformKey)
50 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(BindPoseLocalTransform, FTransform)
```

<a id="sym-414316"></a>

## UInterchangeJointNode::GetBindPoseGlobalTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeJointNode.cpp, строка 53 · function

```
bool UInterchangeJointNode::GetBindPoseGlobalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & GlobalOffsetTransform,FTransform & AttributeValue) const
```

Возвращает результат GetGlobalTransformWithOffsetInternal с аргументами Macro_CustomBindPoseLocalTransformKey, BaseNodeContainer, GlobalOffsetTransform, AttributeValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает GetGlobalTransformWithOffsetInternal(Macro_CustomBindPoseLocalTransformKey, BaseNodeContainer, GlobalOffsetTransform, AttributeValue)
```

<a id="sym-414317"></a>

## UInterchangeJointNode::GetTimeZeroLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeJointNode.cpp, строка 58 · function

```
bool UInterchangeJointNode::GetTimeZeroLocalTransform(FTransform & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами TimeZeroLocalTransform, FTransform. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(TimeZeroLocalTransform, FTransform)
```

<a id="sym-414318"></a>

## UInterchangeJointNode::SetTimeZeroLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeJointNode.cpp, строка 63 · function

```
bool UInterchangeJointNode::SetTimeZeroLocalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & AttributeValue)
```

AST · строки 63–73

```
67 Если (GlobalTransformCache.Contains(Macro_CustomTimeZeroLocalTransformKey))
70   Вызывает ResetGlobalTransformCacheInternal(BaseNodeContainer, Macro_CustomTimeZeroLocalTransformKey)
72 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(TimeZeroLocalTransform, FTransform)
```

<a id="sym-414319"></a>

## UInterchangeJointNode::GetTimeZeroGlobalTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeJointNode.cpp, строка 75 · function

```
bool UInterchangeJointNode::GetTimeZeroGlobalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & GlobalOffsetTransform,FTransform & AttributeValue) const
```

Возвращает результат GetGlobalTransformWithOffsetInternal с аргументами Macro_CustomTimeZeroLocalTransformKey, BaseNodeContainer, GlobalOffsetTransform, AttributeValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает GetGlobalTransformWithOffsetInternal(Macro_CustomTimeZeroLocalTransformKey, BaseNodeContainer, GlobalOffsetTransform, AttributeValue)
```

<a id="sym-414320"></a>

## UInterchangeJointNode::GetGlobalBindPoseReferenceFromMeshUID

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeJointNode.cpp, строка 80 · function

```
bool UInterchangeJointNode::GetGlobalBindPoseReferenceFromMeshUID(const FString & MeshUID,FMatrix & GlobalBindPoseReference) const
```

Возвращает результат MeshToGlobalBindPoseReferences.GetValue с аргументами MeshUID, GlobalBindPoseReference. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает MeshToGlobalBindPoseReferences.GetValue(MeshUID, GlobalBindPoseReference)
```

<a id="sym-414321"></a>

## UInterchangeJointNode::SetMeshUIDToGlobalBindPoseReferenceMap

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeJointNode.cpp, строка 85 · function

```
void UInterchangeJointNode::SetMeshUIDToGlobalBindPoseReferenceMap(const TMap<FString,FMatrix> & InMeshToGlobalBindPoseReferences)
```

AST · строки 85–91

```
87 Перебор — for (const TPair<FString, FMatrix>& Entry : InMeshToGlobalBindPoseReferences)
89   Вызывает MeshToGlobalBindPoseReferences.SetKeyValue(Entry.Key, Entry.Value)
```

<a id="sym-414322"></a>

## UInterchangeJointNode::SetHasInvalidBindPose

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeJointNode.cpp, строка 93 · function

```
bool UInterchangeJointNode::SetHasInvalidBindPose(const bool & AttributeValue)
```

AST с фрагментами · строки 93–96

```
95 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(HasInvalidBindPose, bool)
95 Операция — ;
```

<a id="sym-414323"></a>

## UInterchangeJointNode::GetHasInvalidBindPose

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeJointNode.cpp, строка 98 · function

```
bool UInterchangeJointNode::GetHasInvalidBindPose(bool & AttributeValue) const
```

AST с фрагментами · строки 98–101

```
100 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(HasInvalidBindPose, bool)
100 Операция — ;
```

<a id="sym-414324"></a>

## UInterchangeJointNode::SetGlobalMatrixForT0Rebinding

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeJointNode.cpp, строка 103 · function

```
bool UInterchangeJointNode::SetGlobalMatrixForT0Rebinding(const FMatrix & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами GlobalMatrixForT0Rebinding, FMatrix. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(GlobalMatrixForT0Rebinding, FMatrix)
```

<a id="sym-414325"></a>

## UInterchangeJointNode::GetGlobalMatrixForT0Rebinding

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeJointNode.cpp, строка 108 · function

```
bool UInterchangeJointNode::GetGlobalMatrixForT0Rebinding(FMatrix & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами GlobalMatrixForT0Rebinding, FMatrix. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(GlobalMatrixForT0Rebinding, FMatrix)
```

<a id="sym-414326"></a>

## UInterchangeBaseLightNode::StaticAssetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 7 · function

```
FStringView UInterchangeBaseLightNode::StaticAssetTypeName()
```

Возвращает результат TEXT с аргументами "Light". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает TEXT("Light")
```

<a id="sym-414327"></a>

## UInterchangeBaseLightNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 12 · function

```
FString UInterchangeBaseLightNode::GetTypeName() const
```

Возвращает результат TEXT с аргументами "BaseLightNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает TEXT("BaseLightNode")
```

<a id="sym-414328"></a>

## UInterchangeBaseLightNode::GetCustomLightColor

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 17 · function

```
bool UInterchangeBaseLightNode::GetCustomLightColor(FLinearColor & AttributeValue) const
```

Текст тела в диапазоне Ctags · строки 17–20

```
19 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_GETTER(LightColor, FLinearColor)
```

<a id="sym-414329"></a>

## UInterchangeBaseLightNode::SetCustomLightColor

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 22 · function

```
bool UInterchangeBaseLightNode::SetCustomLightColor(const FLinearColor & AttributeValue)
```

Текст тела в диапазоне Ctags · строки 22–25

```
24 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(LightColor, FLinearColor)
```

<a id="sym-414330"></a>

## UInterchangeBaseLightNode::GetCustomIntensity

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 27 · function

```
bool UInterchangeBaseLightNode::GetCustomIntensity(float & AttributeValue) const
```

AST с фрагментами · строки 27–30

```
29 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(LightIntensity, float)
```

<a id="sym-414331"></a>

## UInterchangeBaseLightNode::SetCustomIntensity

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 32 · function

```
bool UInterchangeBaseLightNode::SetCustomIntensity(float AttributeValue)
```

AST с фрагментами · строки 32–35

```
34 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(LightIntensity, float)
```

<a id="sym-414332"></a>

## UInterchangeBaseLightNode::GetCustomTemperature

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 37 · function

```
bool UInterchangeBaseLightNode::GetCustomTemperature(float & AttributeValue) const
```

AST с фрагментами · строки 37–40

```
39 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(Temperature, float)
```

<a id="sym-414333"></a>

## UInterchangeBaseLightNode::SetCustomTemperature

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 42 · function

```
bool UInterchangeBaseLightNode::SetCustomTemperature(float AttributeValue)
```

AST с фрагментами · строки 42–45

```
44 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(Temperature, float)
```

<a id="sym-414334"></a>

## UInterchangeBaseLightNode::GetCustomUseTemperature

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 47 · function

```
bool UInterchangeBaseLightNode::GetCustomUseTemperature(bool & AttributeValue) const
```

AST с фрагментами · строки 47–50

```
49 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(UseTemperature, bool)
```

<a id="sym-414335"></a>

## UInterchangeBaseLightNode::SetCustomUseTemperature

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 52 · function

```
bool UInterchangeBaseLightNode::SetCustomUseTemperature(bool AttributeValue)
```

AST с фрагментами · строки 52–55

```
54 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(UseTemperature, bool)
```

<a id="sym-414336"></a>

## UInterchangeLightNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 57 · function

```
FString UInterchangeLightNode::GetTypeName() const
```

Возвращает результат TEXT с аргументами "LightNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает TEXT("LightNode")
```

<a id="sym-414337"></a>

## UInterchangeLightNode::GetCustomIntensityUnits

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 62 · function

```
bool UInterchangeLightNode::GetCustomIntensityUnits(EInterchangeLightUnits & AttributeValue) const
```

Текст тела в диапазоне Ctags · строки 62–65

```
64 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_GETTER(IntensityUnits, EInterchangeLightUnits)
```

<a id="sym-414338"></a>

## UInterchangeLightNode::SetCustomIntensityUnits

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 67 · function

```
bool UInterchangeLightNode::SetCustomIntensityUnits(const EInterchangeLightUnits & AttributeValue)
```

Текст тела в диапазоне Ctags · строки 67–70

```
69 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(IntensityUnits, EInterchangeLightUnits )
```

<a id="sym-414339"></a>

## UInterchangeLightNode::GetCustomAttenuationRadius

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 72 · function

```
bool UInterchangeLightNode::GetCustomAttenuationRadius(float & AttributeValue) const
```

AST с фрагментами · строки 72–75

```
74 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(AttenuationRadius, float)
```

<a id="sym-414340"></a>

## UInterchangeLightNode::SetCustomAttenuationRadius

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 77 · function

```
bool UInterchangeLightNode::SetCustomAttenuationRadius(float AttributeValue)
```

AST с фрагментами · строки 77–80

```
79 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(AttenuationRadius, float)
```

<a id="sym-414341"></a>

## UInterchangeLightNode::GetCustomIESTexture

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 82 · function

```
bool UInterchangeLightNode::GetCustomIESTexture(FString & AttributeValue) const
```

Текст тела в диапазоне Ctags · строки 82–85

```
84 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_GETTER(IESTexture, FString)
```

<a id="sym-414342"></a>

## UInterchangeLightNode::SetCustomIESTexture

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 87 · function

```
bool UInterchangeLightNode::SetCustomIESTexture(const FString & AttributeValue)
```

Текст тела в диапазоне Ctags · строки 87–90

```
89 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(IESTexture, FString)
```

<a id="sym-414343"></a>

## UInterchangeLightNode::GetCustomUseIESBrightness

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 92 · function

```
bool UInterchangeLightNode::GetCustomUseIESBrightness(bool & AttributeValue) const
```

AST с фрагментами · строки 92–95

```
94 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(UseIESBrightness, bool)
94 Операция — ;
```

<a id="sym-414344"></a>

## UInterchangeLightNode::SetCustomUseIESBrightness

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 97 · function

```
bool UInterchangeLightNode::SetCustomUseIESBrightness(const bool & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 97–100

```
99 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(UseIESBrightness, bool)
99 Операция — ;
```

<a id="sym-414345"></a>

## UInterchangeLightNode::GetCustomIESBrightnessScale

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 102 · function

```
bool UInterchangeLightNode::GetCustomIESBrightnessScale(float & AttributeValue) const
```

AST с фрагментами · строки 102–105

```
104 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(IESBrightnessScale, float)
104 Операция — ;
```

<a id="sym-414346"></a>

## UInterchangeLightNode::SetCustomIESBrightnessScale

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 107 · function

```
bool UInterchangeLightNode::SetCustomIESBrightnessScale(const float & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 107–110

```
109 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(IESBrightnessScale, float)
109 Операция — ;
```

<a id="sym-414347"></a>

## UInterchangeLightNode::GetCustomRotation

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 112 · function

```
bool UInterchangeLightNode::GetCustomRotation(FRotator & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами Rotation, FRotator. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(Rotation, FRotator)
```

<a id="sym-414348"></a>

## UInterchangeLightNode::SetCustomRotation

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 117 · function

```
bool UInterchangeLightNode::SetCustomRotation(const FRotator & AttributeValue,bool bAddApplyDelegate)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами Rotation, FRotator. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(Rotation, FRotator)
```

<a id="sym-414349"></a>

## UInterchangePointLightNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 123 · function

```
FString UInterchangePointLightNode::GetTypeName() const
```

Возвращает результат TEXT с аргументами "PointLightNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает TEXT("PointLightNode")
```

<a id="sym-414350"></a>

## UInterchangePointLightNode::GetCustomUseInverseSquaredFalloff

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 128 · function

```
bool UInterchangePointLightNode::GetCustomUseInverseSquaredFalloff(bool & AttributeValue) const
```

AST с фрагментами · строки 128–131

```
130 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(UseInverseSquaredFalloff, bool)
```

<a id="sym-414351"></a>

## UInterchangePointLightNode::SetCustomUseInverseSquaredFalloff

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 133 · function

```
bool UInterchangePointLightNode::SetCustomUseInverseSquaredFalloff(bool AttributeValue)
```

AST с фрагментами · строки 133–136

```
135 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(UseInverseSquaredFalloff, bool)
```

<a id="sym-414352"></a>

## UInterchangePointLightNode::GetCustomLightFalloffExponent

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 138 · function

```
bool UInterchangePointLightNode::GetCustomLightFalloffExponent(float & AttributeValue) const
```

AST с фрагментами · строки 138–141

```
140 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(LightFalloffExponent, float)
```

<a id="sym-414353"></a>

## UInterchangePointLightNode::SetCustomLightFalloffExponent

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 143 · function

```
bool UInterchangePointLightNode::SetCustomLightFalloffExponent(float AttributeValue)
```

AST с фрагментами · строки 143–146

```
145 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(LightFalloffExponent, float)
```

<a id="sym-414354"></a>

## UInterchangePointLightNode::GetCustomSourceRadius

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 148 · function

```
bool UInterchangePointLightNode::GetCustomSourceRadius(float & AttributeValue) const
```

AST с фрагментами · строки 148–151

```
150 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SourceRadius, float)
```

<a id="sym-414355"></a>

## UInterchangePointLightNode::SetCustomSourceRadius

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 153 · function

```
bool UInterchangePointLightNode::SetCustomSourceRadius(float AttributeValue)
```

AST с фрагментами · строки 153–156

```
155 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SourceRadius, float)
```

<a id="sym-414356"></a>

## UInterchangeSpotLightNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 158 · function

```
FString UInterchangeSpotLightNode::GetTypeName() const
```

Возвращает результат TEXT с аргументами "SpotLightNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает TEXT("SpotLightNode")
```

<a id="sym-414357"></a>

## UInterchangeSpotLightNode::GetCustomInnerConeAngle

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 163 · function

```
bool UInterchangeSpotLightNode::GetCustomInnerConeAngle(float & AttributeValue) const
```

AST с фрагментами · строки 163–166

```
165 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(InnerConeAngle, float)
```

<a id="sym-414358"></a>

## UInterchangeSpotLightNode::SetCustomInnerConeAngle

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 168 · function

```
bool UInterchangeSpotLightNode::SetCustomInnerConeAngle(float AttributeValue)
```

AST с фрагментами · строки 168–171

```
170 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(InnerConeAngle, float)
```

<a id="sym-414359"></a>

## UInterchangeSpotLightNode::GetCustomOuterConeAngle

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 173 · function

```
bool UInterchangeSpotLightNode::GetCustomOuterConeAngle(float & AttributeValue) const
```

AST с фрагментами · строки 173–176

```
175 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(OuterConeAngle, float)
```

<a id="sym-414360"></a>

## UInterchangeSpotLightNode::SetCustomOuterConeAngle

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 178 · function

```
bool UInterchangeSpotLightNode::SetCustomOuterConeAngle(float AttributeValue)
```

AST с фрагментами · строки 178–181

```
180 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(OuterConeAngle, float)
```

<a id="sym-414361"></a>

## UInterchangeRectLightNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 183 · function

```
FString UInterchangeRectLightNode::GetTypeName() const
```

Возвращает результат TEXT с аргументами "RectLightNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает TEXT("RectLightNode")
```

<a id="sym-414362"></a>

## UInterchangeRectLightNode::GetCustomSourceWidth

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 188 · function

```
bool UInterchangeRectLightNode::GetCustomSourceWidth(float & AttributeValue) const
```

AST с фрагментами · строки 188–191

```
190 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SourceWidth, float)
```

<a id="sym-414363"></a>

## UInterchangeRectLightNode::SetCustomSourceWidth

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 193 · function

```
bool UInterchangeRectLightNode::SetCustomSourceWidth(float AttributeValue)
```

AST с фрагментами · строки 193–196

```
195 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SourceWidth, float)
```

<a id="sym-414364"></a>

## UInterchangeRectLightNode::GetCustomSourceHeight

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 198 · function

```
bool UInterchangeRectLightNode::GetCustomSourceHeight(float & AttributeValue) const
```

AST с фрагментами · строки 198–201

```
200 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SourceHeight, float)
```

<a id="sym-414365"></a>

## UInterchangeRectLightNode::SetCustomSourceHeight

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 203 · function

```
bool UInterchangeRectLightNode::SetCustomSourceHeight(float AttributeValue)
```

AST с фрагментами · строки 203–206

```
205 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SourceHeight, float)
```

<a id="sym-414366"></a>

## UInterchangeDirectionalLightNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 208 · function

```
FString UInterchangeDirectionalLightNode::GetTypeName() const
```

Возвращает результат TEXT с аргументами "DirectionalLightNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает TEXT("DirectionalLightNode")
```

<a id="sym-414367"></a>

## UInterchangeDirectionalLightNode::GetCustomLightSourceAngle

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 213 · function

```
bool UInterchangeDirectionalLightNode::GetCustomLightSourceAngle(float & AttributeValue) const
```

AST с фрагментами · строки 213–216

```
215 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(LightSourceAngle, float)
```

<a id="sym-414368"></a>

## UInterchangeDirectionalLightNode::SetCustomLightSourceAngle

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 218 · function

```
bool UInterchangeDirectionalLightNode::SetCustomLightSourceAngle(float AttributeValue)
```

AST с фрагментами · строки 218–221

```
220 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(LightSourceAngle, float)
```

<a id="sym-414369"></a>

## UInterchangeSkyLightNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 223 · function

```
FString UInterchangeSkyLightNode::GetTypeName() const
```

Возвращает результат TEXT с аргументами "SkyLightNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает TEXT("SkyLightNode")
```

<a id="sym-414370"></a>

## UInterchangeSkyLightNode::GetCustomCubemapDependency

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 228 · function

```
bool UInterchangeSkyLightNode::GetCustomCubemapDependency(FString & AttributeValue) const
```

Текст тела в диапазоне Ctags · строки 228–231

```
230 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_GETTER(CubemapDependency, FString)
```

<a id="sym-414371"></a>

## UInterchangeSkyLightNode::SetCustomCubemapDependency

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 233 · function

```
bool UInterchangeSkyLightNode::SetCustomCubemapDependency(FString AttributeValue)
```

Текст тела в диапазоне Ctags · строки 233–236

```
235 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(CubemapDependency, FString)
```

<a id="sym-414372"></a>

## UInterchangeSkyLightNode::GetCustomSourceType

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 238 · function

```
bool UInterchangeSkyLightNode::GetCustomSourceType(EInterchangeSkyLightSourceType & AttributeValue) const
```

Текст тела в диапазоне Ctags · строки 238–241

```
240 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SourceType, EInterchangeSkyLightSourceType)
```

<a id="sym-414373"></a>

## UInterchangeSkyLightNode::SetCustomSourceType

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeLightNode.cpp, строка 243 · function

```
bool UInterchangeSkyLightNode::SetCustomSourceType(EInterchangeSkyLightSourceType AttributeValue)
```

Текст тела в диапазоне Ctags · строки 243–246

```
245 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SourceType, EInterchangeSkyLightSourceType)
```

<a id="sym-414374"></a>

## UInterchangeMaterialInstanceNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMaterialInstanceNode.cpp, строка 9 · function

```
FString UInterchangeMaterialInstanceNode::GetTypeName() const
```

Возвращает результат TEXT с аргументами "MaterialInstanceNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает TEXT("MaterialInstanceNode")
```

<a id="sym-414375"></a>

## UInterchangeMaterialInstanceNode::GetIconName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMaterialInstanceNode.cpp, строка 14 · function

```
FName UInterchangeMaterialInstanceNode::GetIconName() const
```

AST · строки 14–17

```
16 Возвращает FName(TEXT("ClassIcon.MaterialInstanceConstant"))
```

<a id="sym-414376"></a>

## UInterchangeMaterialInstanceNode::MakeNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMaterialInstanceNode.cpp, строка 19 · function

```
FString UInterchangeMaterialInstanceNode::MakeNodeUid(const FStringView NodeName,const FStringView ParentNodeUid)
```

AST · строки 19–33

```
21 Объявляет — FString MaterialInstanceNodeUid = FString(UInterchangeBaseNode::HierarchySeparator) + TEXT("MaterialInstances") + FString(UInterchangeBaseNode::HierarchySeparator);
23 Если (ParentNodeUid.IsEmpty())
25   Обновляет MaterialInstanceNodeUid операцией += с NodeName
27 Иначе
29   Обновляет MaterialInstanceNodeUid операцией += с ParentNodeUid + FString(UInterchangeBaseNode::HierarchySeparator) + NodeName
32 Возвращает MaterialInstanceNodeUid
```

<a id="sym-414377"></a>

## UInterchangeMaterialInstanceNode::Create

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMaterialInstanceNode.cpp, строка 35 · function

```
UInterchangeMaterialInstanceNode * UInterchangeMaterialInstanceNode::Create(UInterchangeBaseNodeContainer * NodeContainer,const FStringView NodeName,const FStringView ParentNodeUid)
```

AST · строки 35–45

```
37 Вызывает check(NodeContainer)
39 Объявляет — const FString MaterialInstanceNodeUid = MakeNodeUid(NodeName, ParentNodeUid);
41 Объявляет — UInterchangeMaterialInstanceNode* MaterialInstanceNode = NewObject<UInterchangeMaterialInstanceNode>(NodeContainer);
42 Вызывает NodeContainer->SetupNode(MaterialInstanceNode, MaterialInstanceNodeUid, FString(NodeName), EInterchangeNodeContainerType::TranslatedAsset, FString(ParentNodeUid))
44 Возвращает MaterialInstanceNode
```

<a id="sym-414378"></a>

## UInterchangeMaterialInstanceNode::SetCustomParent

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMaterialInstanceNode.cpp, строка 47 · function

```
bool UInterchangeMaterialInstanceNode::SetCustomParent(const FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами Parent, FString. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(Parent, FString)
```

<a id="sym-414379"></a>

## UInterchangeMaterialInstanceNode::GetCustomParent

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMaterialInstanceNode.cpp, строка 52 · function

```
bool UInterchangeMaterialInstanceNode::GetCustomParent(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами Parent, FString. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(Parent, FString)
```

<a id="sym-414380"></a>

## UInterchangeMaterialInstanceNode::AddScalarParameterValue

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMaterialInstanceNode.cpp, строка 57 · function

```
bool UInterchangeMaterialInstanceNode::AddScalarParameterValue(const FString & ParameterName,float AttributeValue)
```

AST · строки 57–60

```
59 Возвращает AddFloatAttribute(UInterchangeShaderPortsAPI::MakeInputValueKey(ParameterName), AttributeValue)
```

<a id="sym-414381"></a>

## UInterchangeMaterialInstanceNode::GetScalarParameterValue

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMaterialInstanceNode.cpp, строка 62 · function

```
bool UInterchangeMaterialInstanceNode::GetScalarParameterValue(const FString & ParameterName,float & AttributeValue) const
```

AST · строки 62–65

```
64 Возвращает GetFloatAttribute(UInterchangeShaderPortsAPI::MakeInputValueKey(ParameterName), AttributeValue)
```

<a id="sym-414382"></a>

## UInterchangeMaterialInstanceNode::AddVectorParameterValue

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMaterialInstanceNode.cpp, строка 67 · function

```
bool UInterchangeMaterialInstanceNode::AddVectorParameterValue(const FString & ParameterName,const FLinearColor & AttributeValue)
```

AST · строки 67–70

```
69 Возвращает AddLinearColorAttribute(UInterchangeShaderPortsAPI::MakeInputValueKey(ParameterName), AttributeValue)
```

<a id="sym-414383"></a>

## UInterchangeMaterialInstanceNode::GetVectorParameterValue

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMaterialInstanceNode.cpp, строка 72 · function

```
bool UInterchangeMaterialInstanceNode::GetVectorParameterValue(const FString & ParameterName,FLinearColor & AttributeValue) const
```

AST · строки 72–75

```
74 Возвращает GetLinearColorAttribute(UInterchangeShaderPortsAPI::MakeInputValueKey(ParameterName), AttributeValue)
```

<a id="sym-414384"></a>

## UInterchangeMaterialInstanceNode::AddTextureParameterValue

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMaterialInstanceNode.cpp, строка 77 · function

```
bool UInterchangeMaterialInstanceNode::AddTextureParameterValue(const FString & ParameterName,const FString & AttributeValue)
```

AST · строки 77–80

```
79 Возвращает AddStringAttribute(UInterchangeShaderPortsAPI::MakeInputValueKey(ParameterName), AttributeValue)
```

<a id="sym-414385"></a>

## UInterchangeMaterialInstanceNode::GetTextureParameterValue

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMaterialInstanceNode.cpp, строка 82 · function

```
bool UInterchangeMaterialInstanceNode::GetTextureParameterValue(const FString & ParameterName,FString & AttributeValue) const
```

AST · строки 82–85

```
84 Возвращает GetStringAttribute(UInterchangeShaderPortsAPI::MakeInputValueKey(ParameterName), AttributeValue)
```

<a id="sym-414386"></a>

## UInterchangeMaterialInstanceNode::AddStaticSwitchParameterValue

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMaterialInstanceNode.cpp, строка 87 · function

```
bool UInterchangeMaterialInstanceNode::AddStaticSwitchParameterValue(const FString & ParameterName,bool AttributeValue)
```

AST · строки 87–90

```
89 Возвращает AddBooleanAttribute(UInterchangeShaderPortsAPI::MakeInputValueKey(ParameterName), AttributeValue)
```

<a id="sym-414387"></a>

## UInterchangeMaterialInstanceNode::GetStaticSwitchParameterValue

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMaterialInstanceNode.cpp, строка 92 · function

```
bool UInterchangeMaterialInstanceNode::GetStaticSwitchParameterValue(const FString & ParameterName,bool & AttributeValue) const
```

AST · строки 92–95

```
94 Возвращает GetBooleanAttribute(UInterchangeShaderPortsAPI::MakeInputValueKey(ParameterName), AttributeValue)
```

<a id="sym-414388"></a>

## UInterchangeMaterialInstanceNode::GetCustomBlendMode

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMaterialInstanceNode.cpp, строка 97 · function

```
bool UInterchangeMaterialInstanceNode::GetCustomBlendMode(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами BlendMode, int32. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(BlendMode, int32)
```

<a id="sym-414389"></a>

## UInterchangeMaterialInstanceNode::SetCustomBlendMode

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMaterialInstanceNode.cpp, строка 102 · function

```
bool UInterchangeMaterialInstanceNode::SetCustomBlendMode(int32 AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами BlendMode, int32. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(BlendMode, int32)
```

<a id="sym-414390"></a>

## UInterchangeMaterialInstanceNode::GetCustomTwoSided

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMaterialInstanceNode.cpp, строка 107 · function

```
bool UInterchangeMaterialInstanceNode::GetCustomTwoSided(bool & AttributeValue) const
```

AST с фрагментами · строки 107–110

```
109 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(TwoSided, bool)
109 Операция — ;
```

<a id="sym-414391"></a>

## UInterchangeMaterialInstanceNode::SetCustomTwoSided

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMaterialInstanceNode.cpp, строка 112 · function

```
bool UInterchangeMaterialInstanceNode::SetCustomTwoSided(bool AttributeValue)
```

AST с фрагментами · строки 112–115

```
114 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(TwoSided, bool)
114 Операция — ;
```

<a id="sym-414392"></a>

## UInterchangeMaterialInstanceNode::GetCustomEnableTessellation

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMaterialInstanceNode.cpp, строка 117 · function

```
bool UInterchangeMaterialInstanceNode::GetCustomEnableTessellation(bool & AttributeValue) const
```

AST с фрагментами · строки 117–120

```
119 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(EnableTessellation, bool)
119 Операция — ;
```

<a id="sym-414393"></a>

## UInterchangeMaterialInstanceNode::SetCustomEnableTessellation

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMaterialInstanceNode.cpp, строка 122 · function

```
bool UInterchangeMaterialInstanceNode::SetCustomEnableTessellation(bool AttributeValue)
```

AST с фрагментами · строки 122–125

```
124 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(EnableTessellation, bool)
124 Операция — ;
```

<a id="sym-414394"></a>

## UInterchangeMaterialReferenceNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMaterialReferenceNode.cpp, строка 10 · function

```
FString UInterchangeMaterialReferenceNode::GetTypeName() const
```

Возвращает результат TEXT с аргументами "MaterialReferenceNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает TEXT("MaterialReferenceNode")
```

<a id="sym-414395"></a>

## UInterchangeMaterialReferenceNode::GetCustomContentPath

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMaterialReferenceNode.cpp, строка 15 · function

```
bool UInterchangeMaterialReferenceNode::GetCustomContentPath(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами ContentPath, FString. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(ContentPath, FString)
```

<a id="sym-414396"></a>

## UInterchangeMaterialReferenceNode::SetCustomContentPath

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMaterialReferenceNode.cpp, строка 20 · function

```
bool UInterchangeMaterialReferenceNode::SetCustomContentPath(const FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами ContentPath, FString. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ContentPath, FString)
```

<a id="sym-414397"></a>

## UInterchangeMeshBundleNode::UInterchangeMeshBundleNode

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshBundleNode.cpp, строка 7 · function

```
UInterchangeMeshBundleNode::UInterchangeMeshBundleNode()
```

AST · строки 7–10

```
9 Вызывает MeshNodeToTransforms.Initialize(Attributes.ToSharedRef(), TEXT("__MeshNodeToTransforms__Key"))
```

<a id="sym-414398"></a>

## UInterchangeMeshBundleNode::Serialize

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshBundleNode.cpp, строка 12 · function

```
void UInterchangeMeshBundleNode::Serialize(FArchive & Ar)
```

AST · строки 12–20

```
14 Вызывает Super::Serialize(Ar)
16 Если (Ar.IsLoading() && bIsInitialized)
18   Вызывает MeshNodeToTransforms.RebuildCache()
```

<a id="sym-414399"></a>

## UInterchangeMeshBundleNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshBundleNode.cpp, строка 22 · function

```
FString UInterchangeMeshBundleNode::GetTypeName() const
```

AST · строки 22–26

```
24 Объявляет — const static FString TypeName = TEXT("MeshBundleNode");
25 Возвращает TypeName
```

<a id="sym-414400"></a>

## UInterchangeMeshBundleNode::GetIconName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshBundleNode.cpp, строка 28 · function

```
FName UInterchangeMeshBundleNode::GetIconName() const
```

AST · строки 28–32

```
30 Объявляет — static const FString MeshIconName = TEXT("MeshIcon.Static");
31 Возвращает FName(*MeshIconName)
```

<a id="sym-414401"></a>

## UInterchangeMeshBundleNode::AddMeshNodeTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshBundleNode.cpp, строка 34 · function

```
bool UInterchangeMeshBundleNode::AddMeshNodeTransform(const FString & MeshNodeUid,const FTransform & Transform)
```

AST · строки 34–41

```
36 Объявляет — TArray<FTransform> Transforms;
37 Вызывает MeshNodeToTransforms.GetValue(MeshNodeUid, Transforms)
39 Вызывает Transforms.Add(Transform)
40 Возвращает MeshNodeToTransforms.SetKeyValue(MeshNodeUid, Transforms)
```

<a id="sym-414402"></a>

## UInterchangeMeshBundleNode::AddMeshNodeTransforms

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshBundleNode.cpp, строка 43 · function

```
bool UInterchangeMeshBundleNode::AddMeshNodeTransforms(const FString & MeshNodeUid,const TArray<FTransform> & InTransforms)
```

AST · строки 43–50

```
45 Объявляет — TArray<FTransform> Transforms;
46 Вызывает MeshNodeToTransforms.GetValue(MeshNodeUid, Transforms)
48 Вызывает Transforms.Append(InTransforms)
49 Возвращает MeshNodeToTransforms.SetKeyValue(MeshNodeUid, Transforms)
```

<a id="sym-414403"></a>

## UInterchangeMeshBundleNode::GetMeshNodeUids

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshBundleNode.cpp, строка 52 · function

```
bool UInterchangeMeshBundleNode::GetMeshNodeUids(TArray<FString> & OutMeshNodeUid) const
```

AST · строки 52–55

```
54 Возвращает MeshNodeToTransforms.ToMap().GetKeys(OutMeshNodeUid) > 0
```

<a id="sym-414404"></a>

## UInterchangeMeshBundleNode::GetMeshNodeTransforms

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshBundleNode.cpp, строка 57 · function

```
bool UInterchangeMeshBundleNode::GetMeshNodeTransforms(const FString & MeshNodeUid,TArray<FTransform> & OutNodeTransforms) const
```

Возвращает результат MeshNodeToTransforms.GetValue с аргументами MeshNodeUid, OutNodeTransforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает MeshNodeToTransforms.GetValue(MeshNodeUid, OutNodeTransforms)
```

<a id="sym-414405"></a>

## UInterchangeMeshBundleNode::RemoveMeshNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshBundleNode.cpp, строка 62 · function

```
bool UInterchangeMeshBundleNode::RemoveMeshNodeUid(const FString & MeshNodeUid)
```

AST · строки 62–70

```
64 Если (MeshNodeToTransforms.RemoveKey(MeshNodeUid))
66   Возвращает true
69 Возвращает false
```

<a id="sym-414406"></a>

## UInterchangeMeshBundleNode::ResetMeshNodeUids

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshBundleNode.cpp, строка 72 · function

```
void UInterchangeMeshBundleNode::ResetMeshNodeUids()
```

Передаёт управление MeshNodeToTransforms.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает MeshNodeToTransforms.Empty()
```

<a id="sym-414407"></a>

## UInterchangeMeshBundleNode::GetCustomSkeletonDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshBundleNode.cpp, строка 77 · function

```
bool UInterchangeMeshBundleNode::GetCustomSkeletonDependencyUid(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами SkeletonDependencyUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(SkeletonDependencyUid, FString)
```

<a id="sym-414408"></a>

## UInterchangeMeshBundleNode::SetCustomSkeletonDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshBundleNode.cpp, строка 82 · function

```
bool UInterchangeMeshBundleNode::SetCustomSkeletonDependencyUid(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами SkeletonDependencyUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SkeletonDependencyUid, FString)
```

<a id="sym-414409"></a>

## UInterchangeMeshBundleNode::IsSkinnedMeshBundle

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshBundleNode.cpp, строка 87 · function

```
bool UInterchangeMeshBundleNode::IsSkinnedMeshBundle() const
```

AST · строки 87–91

```
89 Объявляет — FString SkeletonUid;
90 Возвращает GetCustomSkeletonDependencyUid(SkeletonUid) && !SkeletonUid.IsEmpty()
```

<a id="sym-414410"></a>

## UInterchangeMeshBundleNode::GetAllMeshNodesAndTransforms

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshBundleNode.cpp, строка 93 · function

```
void UInterchangeMeshBundleNode::GetAllMeshNodesAndTransforms(TMap<FString,TArray<FTransform>> & OutMeshNodeToTransforms) const
```

AST · строки 93–96

```
95 Записывает в OutMeshNodeToTransforms значение MeshNodeToTransforms.ToMap()
```

<a id="sym-414411"></a>

## UInterchangeMeshBundleNode::SetAllMeshNodesAndTransforms

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshBundleNode.cpp, строка 98 · function

```
void UInterchangeMeshBundleNode::SetAllMeshNodesAndTransforms(const TMap<FString,TArray<FTransform>> & InMeshNodeToTransforms)
```

Выполняет присваивание MeshNodeToTransforms из InMeshNodeToTransforms. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–101

```
100 Записывает в MeshNodeToTransforms значение InMeshNodeToTransforms
```

<a id="sym-414412"></a>

## DEFINE_LOG_CATEGORY

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshLODContainerNode.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogInterchangeMeshLODContainerNode)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-414413"></a>

## UInterchangeMeshLODContainerNode::UInterchangeMeshLODContainerNode

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshLODContainerNode.cpp, строка 15 · function

```
UInterchangeMeshLODContainerNode::UInterchangeMeshLODContainerNode()
```

AST · строки 15–18

```
17 Вызывает LODMeshDataPerLODIndices.Initialize(Attributes.ToSharedRef(), TEXT("__LODMeshDataPerLODIndices_Key"))
```

<a id="sym-414414"></a>

## UInterchangeMeshLODContainerNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshLODContainerNode.cpp, строка 20 · function

```
FString UInterchangeMeshLODContainerNode::GetTypeName() const
```

AST · строки 20–24

```
22 Объявляет — const FString TypeName = TEXT("MeshLODContainerNode");
23 Возвращает TypeName
```

<a id="sym-414415"></a>

## UInterchangeMeshLODContainerNode::GetIconName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshLODContainerNode.cpp, строка 26 · function

```
FName UInterchangeMeshLODContainerNode::GetIconName() const
```

AST · строки 26–30

```
28 Объявляет — const FString IconName = TEXT("SceneGraphIcon.LodGroup");
29 Возвращает FName(*IconName)
```

<a id="sym-414416"></a>

## UInterchangeMeshLODContainerNode::AddMeshLODNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshLODContainerNode.cpp, строка 32 · function

```
bool UInterchangeMeshLODContainerNode::AddMeshLODNodeUid(const FString & MeshLODNodeUid)
```

Возвращает результат AddMeshForLODIndex с аргументами 0, MeshLODNodeUid, FTransform::Identity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает AddMeshForLODIndex(0, MeshLODNodeUid, FTransform::Identity)
```

<a id="sym-414417"></a>

## UInterchangeMeshLODContainerNode::GetMeshLODNodeUids

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshLODContainerNode.cpp, строка 37 · function

```
void UInterchangeMeshLODContainerNode::GetMeshLODNodeUids(TArray<FString> & OutMeshLODNodeUids) const
```

AST · строки 37–42

```
39 Объявляет — TSet<FString> MeshLODNodeUids;
40 Вызывает GetAllReferencedMeshUids(MeshLODNodeUids)
41 Записывает в OutMeshLODNodeUids значение MeshLODNodeUids.Array()
```

<a id="sym-414418"></a>

## UInterchangeMeshLODContainerNode::RemoveMeshLODNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshLODContainerNode.cpp, строка 44 · function

```
bool UInterchangeMeshLODContainerNode::RemoveMeshLODNodeUid(const FString & MeshUid)
```

AST · строки 44–67

```
46 Объявляет — TMap<int32, TArray<FInterchangeLODMeshData>> LODMeshesPerLODIndices = LODMeshDataPerLODIndices.ToMap();
47 Вызывает LODMeshDataPerLODIndices.Empty()
49 Объявляет — bool bSuccess = true;
51 Перебор — for (const TPair<int32, TArray<FInterchangeLODMeshData>>& LODMeshDataPerLODIndex : LODMeshesPerLODIndices)
53   Объявляет — TArray<FInterchangeLODMeshData> LODMeshArray;
55   Перебор — for (const FInterchangeLODMeshData& LODMeshData : LODMeshDataPerLODIndex.Value)
57     Если (LODMeshData.MeshUid != MeshUid)
59       Вызывает LODMeshArray.Add(LODMeshData)
63   Записывает в bSuccess значение LODMeshDataPerLODIndices.SetKeyValue(LODMeshDataPerLODIndex.Key, LODMeshArray) && bSuccess
66 Возвращает bSuccess
```

<a id="sym-414419"></a>

## UInterchangeMeshLODContainerNode::ResetMeshLODNodeUids

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshLODContainerNode.cpp, строка 69 · function

```
bool UInterchangeMeshLODContainerNode::ResetMeshLODNodeUids()
```

AST · строки 69–74

```
71 Вызывает LODMeshDataPerLODIndices.Empty()
73 Возвращает true
```

<a id="sym-414420"></a>

## UInterchangeMeshLODContainerNode::GetLODMeshDataPerLODIndices

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshLODContainerNode.cpp, строка 76 · function

```
void UInterchangeMeshLODContainerNode::GetLODMeshDataPerLODIndices(TMap<int32,TArray<FInterchangeLODMeshData>> & OutLODMeshesPerLODIndices) const
```

AST · строки 76–79

```
78 Записывает в OutLODMeshesPerLODIndices значение LODMeshDataPerLODIndices.ToMap()
```

<a id="sym-414421"></a>

## UInterchangeMeshLODContainerNode::GetAllReferencedMeshUids

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshLODContainerNode.cpp, строка 81 · function

```
void UInterchangeMeshLODContainerNode::GetAllReferencedMeshUids(TSet<FString> & OutMeshUids) const
```

AST · строки 81–91

```
83 Объявляет — TMap<int32, TArray<FInterchangeLODMeshData>> LODMeshesPerLODIndices = LODMeshDataPerLODIndices.ToMap();
84 Перебор — for (const TPair<int32, TArray<FInterchangeLODMeshData>>& LODMeshes : LODMeshesPerLODIndices)
86   Перебор — for (const FInterchangeLODMeshData& LODLODMeshData : LODMeshes.Value)
88     Вызывает OutMeshUids.Add(LODLODMeshData.MeshUid)
```

<a id="sym-414422"></a>

## UInterchangeMeshLODContainerNode::AddMeshForLODIndex

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshLODContainerNode.cpp, строка 93 · function

```
bool UInterchangeMeshLODContainerNode::AddMeshForLODIndex(const int32 LODIndex,const FString & MeshUid,const FTransform & Transform)
```

AST · строки 93–101

```
95 Объявляет — TArray<FInterchangeLODMeshData> LODMeshArray;
96 Вызывает LODMeshDataPerLODIndices.GetValue(LODIndex, LODMeshArray)
98 Вызывает LODMeshArray.Add(FInterchangeLODMeshData(MeshUid, Transform))
100 Возвращает LODMeshDataPerLODIndices.SetKeyValue(LODIndex, LODMeshArray)
```

<a id="sym-414423"></a>

## UInterchangeMeshLODContainerNode::ValidateMorphTargets

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshLODContainerNode.cpp, строка 103 · function

```
void UInterchangeMeshLODContainerNode::ValidateMorphTargets(UInterchangeBaseNodeContainer * NodeContainer,const TMap<int32,TArray<FInterchangeLODMeshData>> & LODMeshesPerLODIndices) const
```

AST · строки 103–156

```
105 Если (!NodeContainer)
107   Завершает вызов без значения
109 Объявляет — int32 MaxLODIndex = 0;
110 Перебор — for (const TPair<int32, TArray<FInterchangeLODMeshData>>& LODMeshesPerLODIndex : LODMeshesPerLODIndices)
112   Записывает в MaxLODIndex значение FMath::Max(MaxLODIndex, LODMeshesPerLODIndex.Key)
115 Объявляет — FString DisplayLabel = GetDisplayLabel();
117 Объявляет — TSet<FString> AllowedLODMorphTargetNames;
118 Цикл — for (int32 LODIndex = 0; LODIndex <= MaxLODIndex; LODIndex++)
120   Если (!LODMeshesPerLODIndices.Contains(LODIndex))
122     Переходит к следующей итерации — continue;
125   Объявляет — TSet<FString> LODMorphTargetNames;
126   Перебор — for (const FInterchangeLODMeshData& LODMeshTransformPair : LODMeshesPerLODIndices[LODIndex])
128     Объявляет — const UInterchangeMeshNode* MeshNode = Cast<const UInterchangeMeshNode>(NodeContainer->GetNode(LODMeshTransformPair.MeshUid));
129     Если (!MeshNode)
131       Переходит к следующей итерации — continue;
134     Объявляет — TArray<FString> LODMorphTargetUids;
135     Вызывает MeshNode->GetMorphTargetDependencies(LODMorphTargetUids)
137     Вызывает LODMorphTargetNames.Reserve(LODMorphTargetNames.Num() + LODMorphTargetUids.Num())
139     Перебор — for (const FString& MorphTargetUid : LODMorphTargetUids)
141       Если (const UInterchangeMeshNode* MorphTargetNode = Cast<const UInterchangeMeshNode>(NodeContainer->GetNode(MorphTargetUid)))
143         Вызывает LODMorphTargetNames.Add(MorphTargetNode->GetDisplayLabel())
148   Если ((LODIndex != 0) && LODMorphTargetNames.Num() && !AllowedLODMorphTargetNames.Includes(LODMorphTargetNames))
151     Вызывает UE_LOGF(LogInterchangeMeshLODContainerNode, Display, "Invalid Morph Target configuration for Mesh [%ls] at LOD [%i]: The set of Morph Targets used by lower LODs should include all Morph Targets used by higher LODs.", *DisplayLabel, LODIndex)
154   Вызывает Swap(AllowedLODMorphTargetNames, LODMorphTargetNames)
```

<a id="sym-414424"></a>

## UInterchangeMeshLODContainerNode::CheckForLODPattern

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshLODContainerNode.cpp, строка 158 · function

```
bool UInterchangeMeshLODContainerNode::CheckForLODPattern(const FString & Candidate,int32 & LODIndex,FString & Name,FString & ErrorString)
```

AST · строки 158–189

```
160 Записывает в LODIndex значение 0
161 Записывает в Name значение TEXT("")
162 Записывает в ErrorString значение TEXT("")
164 Объявляет — const FString LODPrefix = TEXT("LOD");
165 Если (!Candidate.Contains(LODPrefix))
167   Возвращает false
169 Если (Candidate.StartsWith(LODPrefix))
171   Если (int32 UnderScoreIndex = Candidate.Find(TEXT("_")); UnderScoreIndex != INDEX_NONE)
173     Записывает в Name значение Candidate.RightChop(UnderScoreIndex + 1)
174     Объявляет — FString LODIndexString = Candidate.LeftChop(Candidate.Len() - UnderScoreIndex);
176     Записывает в LODIndexString значение LODIndexString.RightChop(3)
178     Если (LODIndexString.IsNumeric())
180       Записывает в LODIndex значение FPlatformString::Atoi(*LODIndexString)
181       Возвращает true
186 Записывает в ErrorString значение FString::Printf(TEXT("Possible LOD pattern missmatch. Expecting 'LODxx_Name', but found '%s'."), *Candidate)
188 Возвращает false
```

<a id="sym-414425"></a>

## UInterchangeMeshLODContainerNode::MakeMeshLODContainerUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshLODContainerNode.cpp, строка 191 · function

```
FString UInterchangeMeshLODContainerNode::MakeMeshLODContainerUid(const FString & OriginalUid)
```

AST · строки 191–194

```
193 Возвращает MeshLODContainerPrefix + OriginalUid
```

<a id="sym-414426"></a>

## UE::Interchange::FMeshNodeStaticData::PayLoadKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 12 · function

```
const FAttributeKey & UE::Interchange::FMeshNodeStaticData::PayLoadKey()
```

Границы Ctags · строки 12–16

```
14 Объявляет — static FAttributeKey AttributeKey(TEXT("__PayloadKey__"));
15 Возвращает AttributeKey
```

<a id="sym-414427"></a>

## UE::Interchange::FMeshNodeStaticData::PayLoadTypeKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 18 · function

```
const FAttributeKey & UE::Interchange::FMeshNodeStaticData::PayLoadTypeKey()
```

Границы Ctags · строки 18–22

```
20 Объявляет — static FAttributeKey AttributeKey(TEXT("__PayloadTypeKey__"));
21 Возвращает AttributeKey
```

<a id="sym-414428"></a>

## UE::Interchange::FMeshNodeStaticData::IsSkinnedMeshKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 24 · function

```
const FAttributeKey & UE::Interchange::FMeshNodeStaticData::IsSkinnedMeshKey()
```

Границы Ctags · строки 24–28

```
26 Объявляет — static FAttributeKey AttributeKey(TEXT("__IsSkinnedMeshKey__"));
27 Возвращает AttributeKey
```

<a id="sym-414429"></a>

## UE::Interchange::FMeshNodeStaticData::IsMorphTargetKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 30 · function

```
const FAttributeKey & UE::Interchange::FMeshNodeStaticData::IsMorphTargetKey()
```

Границы Ctags · строки 30–34

```
32 Объявляет — static FAttributeKey AttributeKey(TEXT("__IsMorphTargetKey__"));
33 Возвращает AttributeKey
```

<a id="sym-414430"></a>

## UE::Interchange::FMeshNodeStaticData::MorphTargetNameKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 36 · function

```
const FAttributeKey & UE::Interchange::FMeshNodeStaticData::MorphTargetNameKey()
```

Границы Ctags · строки 36–40

```
38 Объявляет — static FAttributeKey AttributeKey(TEXT("__MorphTargetNameKey__"));
39 Возвращает AttributeKey
```

<a id="sym-414431"></a>

## UE::Interchange::FMeshNodeStaticData::GetSkeletonDependenciesKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 42 · function

```
const FAttributeKey & UE::Interchange::FMeshNodeStaticData::GetSkeletonDependenciesKey()
```

Границы Ctags · строки 42–46

```
44 Объявляет — static FAttributeKey Dependencies_BaseKey(TEXT("__MeshSkeletonDependencies__"));
45 Возвращает Dependencies_BaseKey
```

<a id="sym-414432"></a>

## UE::Interchange::FMeshNodeStaticData::GetMorphTargetDependenciesKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 48 · function

```
const FAttributeKey & UE::Interchange::FMeshNodeStaticData::GetMorphTargetDependenciesKey()
```

Границы Ctags · строки 48–52

```
50 Объявляет — static FAttributeKey Dependencies_BaseKey(TEXT("__MeshMorphTargetDependencies__"));
51 Возвращает Dependencies_BaseKey
```

<a id="sym-414433"></a>

## UE::Interchange::FMeshNodeStaticData::GetSceneInstancesUidsKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 54 · function

```
const FAttributeKey & UE::Interchange::FMeshNodeStaticData::GetSceneInstancesUidsKey()
```

Границы Ctags · строки 54–58

```
56 Объявляет — static FAttributeKey SceneInstanceUids_BaseKey(TEXT("__MeshSceneInstancesUids__"));
57 Возвращает SceneInstanceUids_BaseKey
```

<a id="sym-414434"></a>

## UE::Interchange::FMeshNodeStaticData::GetSlotMaterialDependenciesKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 60 · function

```
const FAttributeKey & UE::Interchange::FMeshNodeStaticData::GetSlotMaterialDependenciesKey()
```

Границы Ctags · строки 60–64

```
62 Объявляет — static FAttributeKey Dependencies_BaseKey(TEXT("__SlotMaterialDependencies__"));
63 Возвращает Dependencies_BaseKey
```

<a id="sym-414435"></a>

## UE::Interchange::FMeshNodeStaticData::GetAssemblyPartDependenciesKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 66 · function

```
const FAttributeKey & UE::Interchange::FMeshNodeStaticData::GetAssemblyPartDependenciesKey()
```

Границы Ctags · строки 66–70

```
68 Объявляет — static FAttributeKey Dependencies_BaseKey(TEXT("__AssemblyPartDependencies__"));
69 Возвращает Dependencies_BaseKey
```

<a id="sym-414436"></a>

## UInterchangeMeshNode::UInterchangeMeshNode

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 75 · function

```
UInterchangeMeshNode::UInterchangeMeshNode()
```

AST · строки 75–82

```
77 Вызывает SkeletonDependencies.Initialize(Attributes, UE::Interchange::FMeshNodeStaticData::GetSkeletonDependenciesKey().ToString())
78 Вызывает MorphTargetDependencies.Initialize(Attributes, UE::Interchange::FMeshNodeStaticData::GetMorphTargetDependenciesKey().ToString())
79 Вызывает SceneInstancesUids.Initialize(Attributes, UE::Interchange::FMeshNodeStaticData::GetSceneInstancesUidsKey().ToString())
80 Вызывает SlotMaterialDependencies.Initialize(Attributes.ToSharedRef(), UE::Interchange::FMeshNodeStaticData::GetSlotMaterialDependenciesKey().ToString())
81 Вызывает AssemblyPartDependencies.Initialize(Attributes, UE::Interchange::FMeshNodeStaticData::GetAssemblyPartDependenciesKey().ToString())
```

<a id="sym-414437"></a>

## UInterchangeMeshNode::GetKeyDisplayName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 86 · function

```
FString UInterchangeMeshNode::GetKeyDisplayName(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

AST · строки 86–135

```
88 Объявляет — FString KeyDisplayName = NodeAttributeKey.ToString();
89 Объявляет — const FString NodeAttributeKeyString = KeyDisplayName;
90 Если (NodeAttributeKey == UE::Interchange::FMeshNodeStaticData::PayLoadKey())
92   Возвращает KeyDisplayName = TEXT("Payload Source Key")
94 Иначе
94   Если (NodeAttributeKey == UE::Interchange::FMeshNodeStaticData::IsSkinnedMeshKey())
96     Возвращает KeyDisplayName = TEXT("Is a Skinned Mesh")
98   Иначе
98     Если (NodeAttributeKey == UE::Interchange::FMeshNodeStaticData::IsMorphTargetKey())
100       Возвращает KeyDisplayName = TEXT("Is a Morph Target")
102     Иначе
102       Если (NodeAttributeKey == UE::Interchange::FMeshNodeStaticData::MorphTargetNameKey())
104         Возвращает KeyDisplayName = TEXT("Morph Target Name")
106       Иначе
106         Если (NodeAttributeKey == UE::Interchange::FMeshNodeStaticData::GetSkeletonDependenciesKey())
108           Возвращает KeyDisplayName = TEXT("Skeleton Dependencies count")
110         Иначе
110           Если (NodeAttributeKeyString.StartsWith(UE::Interchange::FMeshNodeStaticData::GetSkeletonDependenciesKey().ToString()))
112             Возвращает KeyDisplayName = UE::Interchange::BuildDisplayNameForArrayKey(TEXT("Skeleton Dependencies Index "), NodeAttributeKeyString)
114           Иначе
114             Если (NodeAttributeKey == UE::Interchange::FMeshNodeStaticData::GetMorphTargetDependenciesKey())
116               Возвращает KeyDisplayName = TEXT("Morph Target Dependencies Count")
118             Иначе
118               Если (NodeAttributeKeyString.StartsWith(UE::Interchange::FMeshNodeStaticData::GetMorphTargetDependenciesKey().ToString()))
120                 Возвращает KeyDisplayName = UE::Interchange::BuildDisplayNameForArrayKey(TEXT("Morph Target Dependencies Index "), NodeAttributeKeyString)
122               Иначе
122                 Если (NodeAttributeKey == UE::Interchange::FMeshNodeStaticData::GetSceneInstancesUidsKey())
124                   Возвращает KeyDisplayName = TEXT("Scene mesh instances count")
126                 Иначе
126                   Если (NodeAttributeKeyString.StartsWith(UE::Interchange::FMeshNodeStaticData::GetSceneInstancesUidsKey().ToString()))
128                     Возвращает KeyDisplayName = UE::Interchange::BuildDisplayNameForArrayKey(TEXT("Scene mesh instances Index "), NodeAttributeKeyString)
130                   Иначе
130                     Если (NodeAttributeKeyString.StartsWith(UE::Interchange::FMeshNodeStaticData::GetSlotMaterialDependenciesKey().ToString()))
132                       Возвращает KeyDisplayName = TEXT("Slot material dependencies")
134 Возвращает Super::GetKeyDisplayName(NodeAttributeKey)
```

<a id="sym-414438"></a>

## UInterchangeMeshNode::GetAttributeCategory

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 137 · function

```
FString UInterchangeMeshNode::GetAttributeCategory(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

AST · строки 137–169

```
139 Объявляет — const FString NodeAttributeKeyString = NodeAttributeKey.ToString();
139 Операция — ;
140 Если (NodeAttributeKeyString.StartsWith(UE::Interchange::FMeshNodeStaticData::GetSkeletonDependenciesKey().ToString()))
142   Возвращает FString(TEXT("SkeletonDependencies"))
144 Иначе
144   Если (NodeAttributeKeyString.StartsWith(UE::Interchange::FMeshNodeStaticData::GetMorphTargetDependenciesKey().ToString()))
146     Возвращает FString(TEXT("MorphTargetDependencies"))
148   Иначе
148     Если (NodeAttributeKeyString.StartsWith(UE::Interchange::FMeshNodeStaticData::GetSceneInstancesUidsKey().ToString()))
150       Возвращает FString(TEXT("SceneInstances"))
152     Иначе
152       Если (NodeAttributeKey == Macro_CustomVertexCountKey || NodeAttributeKey == Macro_CustomPolygonCountKey || NodeAttributeKey == Macro_CustomBoundingBoxKey || NodeAttributeKey == Macro_CustomHasVertexNormalKey || NodeAttributeKey == Macro_CustomHasVertexBinormalKey || NodeAttributeKey == Macro_CustomHasVertexTangentKey || NodeAttributeKey == Macro_CustomHasSmoothGroupKey || NodeAttributeKey == Macro_CustomHasVertexColorKey || NodeAttributeKey == Macro_CustomUVCountKey)
162         Возвращает FString(TEXT("MeshInfo"))
164       Иначе
164         Если (NodeAttributeKeyString.StartsWith(UE::Interchange::FMeshNodeStaticData::GetSlotMaterialDependenciesKey().ToString()))
166           Возвращает FString(TEXT("SlotMaterialDependencies"))
168 Возвращает Super::GetAttributeCategory(NodeAttributeKey)
```

<a id="sym-414439"></a>

## UInterchangeMeshNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 173 · function

```
FString UInterchangeMeshNode::GetTypeName() const
```

AST · строки 173–177

```
175 Объявляет — const FString TypeName = TEXT("MeshNode");
176 Возвращает TypeName
```

<a id="sym-414440"></a>

## UInterchangeMeshNode::GetIconName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 179 · function

```
FName UInterchangeMeshNode::GetIconName() const
```

AST · строки 179–192

```
181 Объявляет — FString MeshIconName = TEXT("MeshIcon.");
182 Если (IsSkinnedMesh())
184   Обновляет MeshIconName операцией += с TEXT("Skinned")
186 Иначе
188   Обновляет MeshIconName операцией += с TEXT("Static")
191 Возвращает FName(*MeshIconName)
```

<a id="sym-414441"></a>

## UInterchangeMeshNode::IsSkinnedMesh

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 194 · function

```
bool UInterchangeMeshNode::IsSkinnedMesh() const
```

AST · строки 194–209

```
196 Если (!Attributes->ContainAttribute(UE::Interchange::FMeshNodeStaticData::IsSkinnedMeshKey()))
198   Возвращает false
201 Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<bool> Handle = Attributes->GetAttributeHandle<bool>(UE::Interchange::FMeshNodeStaticData::IsSkinnedMeshKey());
202 Если (Handle.IsValid())
204   Объявляет — bool bValue = false;
205   Вызывает Handle.Get(bValue)
206   Возвращает bValue
208 Возвращает false
```

<a id="sym-414442"></a>

## UInterchangeMeshNode::SetSkinnedMesh

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 211 · function

```
bool UInterchangeMeshNode::SetSkinnedMesh(const bool bIsSkinnedMesh)
```

AST · строки 211–220

```
213 Объявляет — UE::Interchange::EAttributeStorageResult Result = Attributes->RegisterAttribute(UE::Interchange::FMeshNodeStaticData::IsSkinnedMeshKey(), bIsSkinnedMesh);
214 Если (IsAttributeStorageResultSuccess(Result))
216   Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<bool> Handle = Attributes->GetAttributeHandle<bool>(UE::Interchange::FMeshNodeStaticData::IsSkinnedMeshKey());
217   Возвращает Handle.IsValid()
219 Возвращает false
```

<a id="sym-414443"></a>

## UInterchangeMeshNode::IsMorphTarget

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 222 · function

```
bool UInterchangeMeshNode::IsMorphTarget() const
```

AST · строки 222–237

```
224 Если (!Attributes->ContainAttribute(UE::Interchange::FMeshNodeStaticData::IsMorphTargetKey()))
226   Возвращает false
229 Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<bool> Handle = Attributes->GetAttributeHandle<bool>(UE::Interchange::FMeshNodeStaticData::IsMorphTargetKey());
230 Если (Handle.IsValid())
232   Объявляет — bool bValue = false;
233   Вызывает Handle.Get(bValue)
234   Возвращает bValue
236 Возвращает false
```

<a id="sym-414444"></a>

## UInterchangeMeshNode::SetMorphTarget

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 239 · function

```
bool UInterchangeMeshNode::SetMorphTarget(const bool bIsMorphTarget)
```

AST · строки 239–248

```
241 Объявляет — UE::Interchange::EAttributeStorageResult Result = Attributes->RegisterAttribute(UE::Interchange::FMeshNodeStaticData::IsMorphTargetKey(), bIsMorphTarget);
242 Если (IsAttributeStorageResultSuccess(Result))
244   Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<bool> Handle = Attributes->GetAttributeHandle<bool>(UE::Interchange::FMeshNodeStaticData::IsMorphTargetKey());
245   Возвращает Handle.IsValid()
247 Возвращает false
```

<a id="sym-414445"></a>

## UInterchangeMeshNode::GetMorphTargetName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 250 · function

```
bool UInterchangeMeshNode::GetMorphTargetName(FString & OutMorphTargetName) const
```

AST · строки 250–265

```
252 Вызывает OutMorphTargetName.Empty()
253 Если (!Attributes->ContainAttribute(UE::Interchange::FMeshNodeStaticData::MorphTargetNameKey()))
255   Возвращает false
258 Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<FString> Handle = Attributes->GetAttributeHandle<FString>(UE::Interchange::FMeshNodeStaticData::MorphTargetNameKey());
259 Если (Handle.IsValid())
261   Вызывает Handle.Get(OutMorphTargetName)
262   Возвращает true
264 Возвращает false
```

<a id="sym-414446"></a>

## UInterchangeMeshNode::SetMorphTargetName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 267 · function

```
bool UInterchangeMeshNode::SetMorphTargetName(const FString & MorphTargetName)
```

AST · строки 267–276

```
269 Объявляет — UE::Interchange::EAttributeStorageResult Result = Attributes->RegisterAttribute(UE::Interchange::FMeshNodeStaticData::MorphTargetNameKey(), MorphTargetName);
270 Если (IsAttributeStorageResultSuccess(Result))
272   Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<FString> Handle = Attributes->GetAttributeHandle<FString>(UE::Interchange::FMeshNodeStaticData::MorphTargetNameKey());
273   Возвращает Handle.IsValid()
275 Возвращает false
```

<a id="sym-414447"></a>

## UInterchangeMeshNode::GetPayLoadKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 278 · function

```
const TOptional<FInterchangeMeshPayLoadKey> UInterchangeMeshNode::GetPayLoadKey() const
```

AST · строки 278–323

```
280 Объявляет — FString PayloadKey;
281 Объявляет — EInterchangeMeshPayLoadType PayLoadType;
285 Если (!Attributes->ContainAttribute(UE::Interchange::FMeshNodeStaticData::PayLoadKey()))
287   Возвращает TOptional<FInterchangeMeshPayLoadKey>()
289 Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<FString> AttributeHandle = Attributes->GetAttributeHandle<FString>(UE::Interchange::FMeshNodeStaticData::PayLoadKey());
290 Если (!AttributeHandle.IsValid())
292   Возвращает TOptional<FInterchangeMeshPayLoadKey>()
294 Объявляет — UE::Interchange::EAttributeStorageResult Result = AttributeHandle.Get(PayloadKey);
295 Если (!IsAttributeStorageResultSuccess(Result))
297   Вызывает LogAttributeStorageErrors(Result, TEXT("UInterchangeMeshNode.GetPayLoadKey"), UE::Interchange::FMeshNodeStaticData::PayLoadKey())
298   Возвращает TOptional<FInterchangeMeshPayLoadKey>()
304 Если (!Attributes->ContainAttribute(UE::Interchange::FMeshNodeStaticData::PayLoadTypeKey()))
306   Возвращает TOptional<FInterchangeMeshPayLoadKey>()
308 Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<EInterchangeMeshPayLoadType> AttributeHandle = Attributes->GetAttributeHandle<EInterchangeMeshPayLoadType>(UE::Interchange::FMeshNodeStaticData::PayLoadTypeKey());
309 Если (!AttributeHandle.IsValid())
311   Возвращает TOptional<FInterchangeMeshPayLoadKey>()
314 Объявляет — UE::Interchange::EAttributeStorageResult Result = AttributeHandle.Get(PayLoadType);
315 Если (!IsAttributeStorageResultSuccess(Result))
317   Вызывает LogAttributeStorageErrors(Result, TEXT("UInterchangeMeshNode.GetPayLoadTypeKey"), UE::Interchange::FMeshNodeStaticData::PayLoadTypeKey())
318   Возвращает TOptional<FInterchangeMeshPayLoadKey>()
322 Возвращает TOptional<FInterchangeMeshPayLoadKey>(FInterchangeMeshPayLoadKey(PayloadKey, PayLoadType))
```

<a id="sym-414448"></a>

## UInterchangeMeshNode::SetPayLoadKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 325 · function

```
void UInterchangeMeshNode::SetPayLoadKey(const FString & PayLoadKey,const EInterchangeMeshPayLoadType & PayLoadType)
```

AST · строки 325–340

```
327 Объявляет — UE::Interchange::EAttributeStorageResult Result = Attributes->RegisterAttribute(UE::Interchange::FMeshNodeStaticData::PayLoadKey(), PayLoadKey);
328 Если (!IsAttributeStorageResultSuccess(Result))
330   Вызывает LogAttributeStorageErrors(Result, TEXT("UInterchangeMeshNode.SetPayLoadKey"), UE::Interchange::FMeshNodeStaticData::PayLoadKey())
332 Иначе
334   Записывает в Result значение Attributes->RegisterAttribute(UE::Interchange::FMeshNodeStaticData::PayLoadTypeKey(), PayLoadType)
335   Если (!IsAttributeStorageResultSuccess(Result))
337     Вызывает LogAttributeStorageErrors(Result, TEXT("UInterchangeMeshNode.SetPayLoadTypeKey"), UE::Interchange::FMeshNodeStaticData::PayLoadTypeKey())
```

<a id="sym-414449"></a>

## UInterchangeMeshNode::GetCustomVertexCount

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 342 · function

```
bool UInterchangeMeshNode::GetCustomVertexCount(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами VertexCount, int32. Сам вызов записан как отдельная инструкция.

AST · строки 342–345

```
344 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(VertexCount, int32)
```

<a id="sym-414450"></a>

## UInterchangeMeshNode::SetCustomVertexCount

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 347 · function

```
bool UInterchangeMeshNode::SetCustomVertexCount(const int32 & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами VertexCount, int32. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(VertexCount, int32)
```

<a id="sym-414451"></a>

## UInterchangeMeshNode::GetCustomPolygonCount

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 352 · function

```
bool UInterchangeMeshNode::GetCustomPolygonCount(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами PolygonCount, int32. Сам вызов записан как отдельная инструкция.

AST · строки 352–355

```
354 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(PolygonCount, int32)
```

<a id="sym-414452"></a>

## UInterchangeMeshNode::SetCustomPolygonCount

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 357 · function

```
bool UInterchangeMeshNode::SetCustomPolygonCount(const int32 & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами PolygonCount, int32. Сам вызов записан как отдельная инструкция.

AST · строки 357–360

```
359 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(PolygonCount, int32)
```

<a id="sym-414453"></a>

## UInterchangeMeshNode::GetCustomBoundingBox

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 362 · function

```
bool UInterchangeMeshNode::GetCustomBoundingBox(FBox & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами BoundingBox, FBox. Сам вызов записан как отдельная инструкция.

AST · строки 362–365

```
364 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(BoundingBox, FBox)
```

<a id="sym-414454"></a>

## UInterchangeMeshNode::SetCustomBoundingBox

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 367 · function

```
bool UInterchangeMeshNode::SetCustomBoundingBox(const FBox & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами BoundingBox, FBox. Сам вызов записан как отдельная инструкция.

AST · строки 367–370

```
369 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(BoundingBox, FBox)
```

<a id="sym-414455"></a>

## UInterchangeMeshNode::GetCustomHasVertexNormal

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 372 · function

```
bool UInterchangeMeshNode::GetCustomHasVertexNormal(bool & AttributeValue) const
```

AST с фрагментами · строки 372–375

```
374 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(HasVertexNormal, bool)
374 Операция — ;
```

<a id="sym-414456"></a>

## UInterchangeMeshNode::SetCustomHasVertexNormal

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 377 · function

```
bool UInterchangeMeshNode::SetCustomHasVertexNormal(const bool & AttributeValue)
```

AST с фрагментами · строки 377–380

```
379 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(HasVertexNormal, bool)
379 Операция — ;
```

<a id="sym-414457"></a>

## UInterchangeMeshNode::GetCustomHasVertexBinormal

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 382 · function

```
bool UInterchangeMeshNode::GetCustomHasVertexBinormal(bool & AttributeValue) const
```

AST с фрагментами · строки 382–385

```
384 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(HasVertexBinormal, bool)
384 Операция — ;
```

<a id="sym-414458"></a>

## UInterchangeMeshNode::SetCustomHasVertexBinormal

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 387 · function

```
bool UInterchangeMeshNode::SetCustomHasVertexBinormal(const bool & AttributeValue)
```

AST с фрагментами · строки 387–390

```
389 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(HasVertexBinormal, bool)
389 Операция — ;
```

<a id="sym-414459"></a>

## UInterchangeMeshNode::GetCustomHasVertexTangent

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 392 · function

```
bool UInterchangeMeshNode::GetCustomHasVertexTangent(bool & AttributeValue) const
```

AST с фрагментами · строки 392–395

```
394 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(HasVertexTangent, bool)
394 Операция — ;
```

<a id="sym-414460"></a>

## UInterchangeMeshNode::SetCustomHasVertexTangent

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 397 · function

```
bool UInterchangeMeshNode::SetCustomHasVertexTangent(const bool & AttributeValue)
```

AST с фрагментами · строки 397–400

```
399 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(HasVertexTangent, bool)
399 Операция — ;
```

<a id="sym-414461"></a>

## UInterchangeMeshNode::GetCustomHasSmoothGroup

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 402 · function

```
bool UInterchangeMeshNode::GetCustomHasSmoothGroup(bool & AttributeValue) const
```

AST с фрагментами · строки 402–405

```
404 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(HasSmoothGroup, bool)
404 Операция — ;
```

<a id="sym-414462"></a>

## UInterchangeMeshNode::SetCustomHasSmoothGroup

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 407 · function

```
bool UInterchangeMeshNode::SetCustomHasSmoothGroup(const bool & AttributeValue)
```

AST с фрагментами · строки 407–410

```
409 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(HasSmoothGroup, bool)
409 Операция — ;
```

<a id="sym-414463"></a>

## UInterchangeMeshNode::GetCustomHasVertexColor

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 412 · function

```
bool UInterchangeMeshNode::GetCustomHasVertexColor(bool & AttributeValue) const
```

AST с фрагментами · строки 412–415

```
414 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(HasVertexColor, bool)
414 Операция — ;
```

<a id="sym-414464"></a>

## UInterchangeMeshNode::SetCustomHasVertexColor

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 417 · function

```
bool UInterchangeMeshNode::SetCustomHasVertexColor(const bool & AttributeValue)
```

AST с фрагментами · строки 417–420

```
419 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(HasVertexColor, bool)
419 Операция — ;
```

<a id="sym-414465"></a>

## UInterchangeMeshNode::GetCustomUVCount

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 422 · function

```
bool UInterchangeMeshNode::GetCustomUVCount(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами UVCount, int32. Сам вызов записан как отдельная инструкция.

AST · строки 422–425

```
424 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(UVCount, int32)
```

<a id="sym-414466"></a>

## UInterchangeMeshNode::SetCustomUVCount

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 427 · function

```
bool UInterchangeMeshNode::SetCustomUVCount(const int32 & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами UVCount, int32. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(UVCount, int32)
```

<a id="sym-414467"></a>

## UInterchangeMeshNode::GetSkeletonDependeciesCount

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 432 · function

```
int32 UInterchangeMeshNode::GetSkeletonDependeciesCount() const
```

Возвращает результат SkeletonDependencies.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–435

```
434 Возвращает SkeletonDependencies.GetCount()
```

<a id="sym-414468"></a>

## UInterchangeMeshNode::GetSkeletonDependencies

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 437 · function

```
void UInterchangeMeshNode::GetSkeletonDependencies(TArray<FString> & OutDependencies) const
```

Передаёт управление SkeletonDependencies.GetItems с аргументами OutDependencies. Сам вызов записан как отдельная инструкция.

AST · строки 437–440

```
439 Вызывает SkeletonDependencies.GetItems(OutDependencies)
```

<a id="sym-414469"></a>

## UInterchangeMeshNode::GetSkeletonDependency

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 442 · function

```
void UInterchangeMeshNode::GetSkeletonDependency(const int32 Index,FString & OutDependency) const
```

Передаёт управление SkeletonDependencies.GetItem с аргументами Index, OutDependency. Сам вызов записан как отдельная инструкция.

AST · строки 442–445

```
444 Вызывает SkeletonDependencies.GetItem(Index, OutDependency)
```

<a id="sym-414470"></a>

## UInterchangeMeshNode::SetSkeletonDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 447 · function

```
bool UInterchangeMeshNode::SetSkeletonDependencyUid(const FString & DependencyUid)
```

Возвращает результат SkeletonDependencies.AddItem с аргументами DependencyUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–450

```
449 Возвращает SkeletonDependencies.AddItem(DependencyUid)
```

<a id="sym-414471"></a>

## UInterchangeMeshNode::RemoveSkeletonDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 452 · function

```
bool UInterchangeMeshNode::RemoveSkeletonDependencyUid(const FString & DependencyUid)
```

Возвращает результат SkeletonDependencies.RemoveItem с аргументами DependencyUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–455

```
454 Возвращает SkeletonDependencies.RemoveItem(DependencyUid)
```

<a id="sym-414472"></a>

## UInterchangeMeshNode::GetMorphTargetDependeciesCount

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 457 · function

```
int32 UInterchangeMeshNode::GetMorphTargetDependeciesCount() const
```

Возвращает результат MorphTargetDependencies.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–460

```
459 Возвращает MorphTargetDependencies.GetCount()
```

<a id="sym-414473"></a>

## UInterchangeMeshNode::GetMorphTargetDependencies

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 462 · function

```
void UInterchangeMeshNode::GetMorphTargetDependencies(TArray<FString> & OutDependencies) const
```

Передаёт управление MorphTargetDependencies.GetItems с аргументами OutDependencies. Сам вызов записан как отдельная инструкция.

AST · строки 462–465

```
464 Вызывает MorphTargetDependencies.GetItems(OutDependencies)
```

<a id="sym-414474"></a>

## UInterchangeMeshNode::GetMorphTargetDependency

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 467 · function

```
void UInterchangeMeshNode::GetMorphTargetDependency(const int32 Index,FString & OutDependency) const
```

Передаёт управление MorphTargetDependencies.GetItem с аргументами Index, OutDependency. Сам вызов записан как отдельная инструкция.

AST · строки 467–470

```
469 Вызывает MorphTargetDependencies.GetItem(Index, OutDependency)
```

<a id="sym-414475"></a>

## UInterchangeMeshNode::SetMorphTargetDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 472 · function

```
bool UInterchangeMeshNode::SetMorphTargetDependencyUid(const FString & DependencyUid)
```

Возвращает результат MorphTargetDependencies.AddItem с аргументами DependencyUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–475

```
474 Возвращает MorphTargetDependencies.AddItem(DependencyUid)
```

<a id="sym-414476"></a>

## UInterchangeMeshNode::RemoveMorphTargetDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 477 · function

```
bool UInterchangeMeshNode::RemoveMorphTargetDependencyUid(const FString & DependencyUid)
```

Возвращает результат MorphTargetDependencies.RemoveItem с аргументами DependencyUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–480

```
479 Возвращает MorphTargetDependencies.RemoveItem(DependencyUid)
```

<a id="sym-414477"></a>

## UInterchangeMeshNode::GetSceneInstanceUidsCount

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 482 · function

```
int32 UInterchangeMeshNode::GetSceneInstanceUidsCount() const
```

Возвращает результат SceneInstancesUids.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает SceneInstancesUids.GetCount()
```

<a id="sym-414478"></a>

## UInterchangeMeshNode::GetSceneInstanceUids

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 487 · function

```
void UInterchangeMeshNode::GetSceneInstanceUids(TArray<FString> & OutDependencies) const
```

Передаёт управление SceneInstancesUids.GetItems с аргументами OutDependencies. Сам вызов записан как отдельная инструкция.

AST · строки 487–490

```
489 Вызывает SceneInstancesUids.GetItems(OutDependencies)
```

<a id="sym-414479"></a>

## UInterchangeMeshNode::GetSceneInstanceUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 492 · function

```
void UInterchangeMeshNode::GetSceneInstanceUid(const int32 Index,FString & OutDependency) const
```

Передаёт управление SceneInstancesUids.GetItem с аргументами Index, OutDependency. Сам вызов записан как отдельная инструкция.

AST · строки 492–495

```
494 Вызывает SceneInstancesUids.GetItem(Index, OutDependency)
```

<a id="sym-414480"></a>

## UInterchangeMeshNode::SetSceneInstanceUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 497 · function

```
bool UInterchangeMeshNode::SetSceneInstanceUid(const FString & DependencyUid)
```

Возвращает результат SceneInstancesUids.AddItem с аргументами DependencyUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–500

```
499 Возвращает SceneInstancesUids.AddItem(DependencyUid)
```

<a id="sym-414481"></a>

## UInterchangeMeshNode::RemoveSceneInstanceUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 502 · function

```
bool UInterchangeMeshNode::RemoveSceneInstanceUid(const FString & DependencyUid)
```

Возвращает результат SceneInstancesUids.RemoveItem с аргументами DependencyUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–505

```
504 Возвращает SceneInstancesUids.RemoveItem(DependencyUid)
```

<a id="sym-414482"></a>

## UInterchangeMeshNode::GetSlotMaterialDependencies

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 507 · function

```
void UInterchangeMeshNode::GetSlotMaterialDependencies(TMap<FString,FString> & OutMaterialDependencies) const
```

AST · строки 507–510

```
509 Записывает в OutMaterialDependencies значение SlotMaterialDependencies.ToMap()
```

<a id="sym-414483"></a>

## UInterchangeMeshNode::GetSlotMaterialDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 512 · function

```
bool UInterchangeMeshNode::GetSlotMaterialDependencyUid(const FString & SlotName,FString & OutMaterialDependency) const
```

Возвращает результат SlotMaterialDependencies.GetValue с аргументами SlotName, OutMaterialDependency. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–515

```
514 Возвращает SlotMaterialDependencies.GetValue(SlotName, OutMaterialDependency)
```

<a id="sym-414484"></a>

## UInterchangeMeshNode::SetSlotMaterialDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 517 · function

```
bool UInterchangeMeshNode::SetSlotMaterialDependencyUid(const FString & SlotName,const FString & MaterialDependencyUid)
```

Возвращает результат SlotMaterialDependencies.SetKeyValue с аргументами SlotName, MaterialDependencyUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–520

```
519 Возвращает SlotMaterialDependencies.SetKeyValue(SlotName, MaterialDependencyUid)
```

<a id="sym-414485"></a>

## UInterchangeMeshNode::RemoveSlotMaterialDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 522 · function

```
bool UInterchangeMeshNode::RemoveSlotMaterialDependencyUid(const FString & SlotName)
```

Возвращает результат SlotMaterialDependencies.RemoveKey с аргументами SlotName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–525

```
524 Возвращает SlotMaterialDependencies.RemoveKey(SlotName)
```

<a id="sym-414486"></a>

## UInterchangeMeshNode::GetAssemblyPartDependenciesCount

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 527 · function

```
int32 UInterchangeMeshNode::GetAssemblyPartDependenciesCount() const
```

Возвращает результат AssemblyPartDependencies.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–530

```
529 Возвращает AssemblyPartDependencies.GetCount()
```

<a id="sym-414487"></a>

## UInterchangeMeshNode::GetAssemblyPartDependencies

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 532 · function

```
void UInterchangeMeshNode::GetAssemblyPartDependencies(TArray<FString> & OutDependencies) const
```

Передаёт управление AssemblyPartDependencies.GetItems с аргументами OutDependencies. Сам вызов записан как отдельная инструкция.

AST · строки 532–535

```
534 Вызывает AssemblyPartDependencies.GetItems(OutDependencies)
```

<a id="sym-414488"></a>

## UInterchangeMeshNode::GetAssemblyPartDependency

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 537 · function

```
void UInterchangeMeshNode::GetAssemblyPartDependency(const int32 Index,FString & OutDependency) const
```

Передаёт управление AssemblyPartDependencies.GetItem с аргументами Index, OutDependency. Сам вызов записан как отдельная инструкция.

AST · строки 537–540

```
539 Вызывает AssemblyPartDependencies.GetItem(Index, OutDependency)
```

<a id="sym-414489"></a>

## UInterchangeMeshNode::AddAssemblyPartDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 542 · function

```
bool UInterchangeMeshNode::AddAssemblyPartDependencyUid(const FString & DependencyUid)
```

Возвращает результат AssemblyPartDependencies.AddItem с аргументами DependencyUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–545

```
544 Возвращает AssemblyPartDependencies.AddItem(DependencyUid)
```

<a id="sym-414490"></a>

## UInterchangeMeshNode::RemoveAssemblyPartDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 547 · function

```
bool UInterchangeMeshNode::RemoveAssemblyPartDependencyUid(const FString & DependencyUid)
```

Возвращает результат AssemblyPartDependencies.RemoveItem с аргументами DependencyUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–550

```
549 Возвращает AssemblyPartDependencies.RemoveItem(DependencyUid)
```

<a id="sym-414491"></a>

## UInterchangeMeshNode::GetCustomCollisionType

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 552 · function

```
bool UInterchangeMeshNode::GetCustomCollisionType(EInterchangeMeshCollision & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами CollisionType, EInterchangeMeshCollision. Сам вызов записан как отдельная инструкция.

AST · строки 552–555

```
554 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(CollisionType, EInterchangeMeshCollision)
```

<a id="sym-414492"></a>

## UInterchangeMeshNode::SetCustomCollisionType

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 557 · function

```
bool UInterchangeMeshNode::SetCustomCollisionType(EInterchangeMeshCollision AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами CollisionType, EInterchangeMeshCollision. Сам вызов записан как отдельная инструкция.

AST · строки 557–560

```
559 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(CollisionType, EInterchangeMeshCollision)
```

<a id="sym-414493"></a>

## UInterchangeGeometryCacheNode::UInterchangeGeometryCacheNode

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 562 · function

```
UInterchangeGeometryCacheNode::UInterchangeGeometryCacheNode()
```

AST · строки 562–564

```
563 Пустое тело функции.
```

<a id="sym-414494"></a>

## UInterchangeGeometryCacheNode::GetCustomStartFrame

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 566 · function

```
bool UInterchangeGeometryCacheNode::GetCustomStartFrame(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами StartFrame, int32. Сам вызов записан как отдельная инструкция.

AST · строки 566–569

```
568 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(StartFrame, int32)
```

<a id="sym-414495"></a>

## UInterchangeGeometryCacheNode::SetCustomStartFrame

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 571 · function

```
bool UInterchangeGeometryCacheNode::SetCustomStartFrame(const int32 & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами StartFrame, int32. Сам вызов записан как отдельная инструкция.

AST · строки 571–574

```
573 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(StartFrame, int32)
```

<a id="sym-414496"></a>

## UInterchangeGeometryCacheNode::GetCustomEndFrame

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 576 · function

```
bool UInterchangeGeometryCacheNode::GetCustomEndFrame(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами EndFrame, int32. Сам вызов записан как отдельная инструкция.

AST · строки 576–579

```
578 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(EndFrame, int32)
```

<a id="sym-414497"></a>

## UInterchangeGeometryCacheNode::SetCustomEndFrame

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 581 · function

```
bool UInterchangeGeometryCacheNode::SetCustomEndFrame(const int32 & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами EndFrame, int32. Сам вызов записан как отдельная инструкция.

AST · строки 581–584

```
583 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(EndFrame, int32)
```

<a id="sym-414498"></a>

## UInterchangeGeometryCacheNode::GetCustomFrameRate

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 586 · function

```
bool UInterchangeGeometryCacheNode::GetCustomFrameRate(double & AttributeValue) const
```

AST с фрагментами · строки 586–589

```
588 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(FrameRate, double)
588 Операция — ;
```

<a id="sym-414499"></a>

## UInterchangeGeometryCacheNode::SetCustomFrameRate

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 591 · function

```
bool UInterchangeGeometryCacheNode::SetCustomFrameRate(const double & AttributeValue)
```

AST с фрагментами · строки 591–594

```
593 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(FrameRate, double)
593 Операция — ;
```

<a id="sym-414500"></a>

## UInterchangeGeometryCacheNode::GetCustomHasConstantTopology

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 596 · function

```
bool UInterchangeGeometryCacheNode::GetCustomHasConstantTopology(bool & AttributeValue) const
```

AST с фрагментами · строки 596–599

```
598 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(HasConstantTopology, bool)
598 Операция — ;
```

<a id="sym-414501"></a>

## UInterchangeGeometryCacheNode::SetCustomHasConstantTopology

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeMeshNode.cpp, строка 601 · function

```
bool UInterchangeGeometryCacheNode::SetCustomHasConstantTopology(const bool & AttributeValue)
```

AST с фрагментами · строки 601–604

```
603 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(HasConstantTopology, bool)
603 Операция — ;
```

<a id="sym-414502"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeNodeLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogInterchangeNode,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-414503"></a>

## DEFINE_LOG_CATEGORY

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeNodesModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogInterchangeNodes)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-414504"></a>

## FInterchangeNodesModule::StartupModule

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeNodesModule.cpp, строка 14 · prototype

```
void FInterchangeNodesModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-414505"></a>

## FInterchangeNodesModule::ShutdownModule

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeNodesModule.cpp, строка 15 · prototype

```
void FInterchangeNodesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0415.md#sym-414507)

<a id="sym-414506"></a>

## IMPLEMENT_MODULE

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeNodesModule.cpp, строка 18 · function

```
IMPLEMENT_MODULE(FInterchangeNodesModule,InterchangeNodes)
```

Границы Ctags · строки 18–27

```
23 Пустое тело функции.
```

<a id="sym-414507"></a>

## FInterchangeNodesModule::ShutdownModule

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeNodesModule.cpp, строка 30 · function

```
void FInterchangeNodesModule::ShutdownModule()
```

AST · строки 30–33

```
31 Пустое тело функции.
```

<a id="sym-414508"></a>

## UInterchangeSceneComponentNode::UInterchangeSceneComponentNode

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneComponentNodes.cpp, строка 9 · function

```
UInterchangeSceneComponentNode::UInterchangeSceneComponentNode()
```

AST · строки 9–12

```
11 Вызывает ComponentUids.Initialize(Attributes, TEXT("__ComponentUids__Key"))
```

<a id="sym-414509"></a>

## UInterchangeSceneComponentNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneComponentNodes.cpp, строка 14 · function

```
FString UInterchangeSceneComponentNode::GetTypeName() const
```

AST · строки 14–18

```
16 Объявляет — static const FString TypeName = TEXT("SceneComponentNode");
17 Возвращает TypeName
```

<a id="sym-414510"></a>

## UInterchangeSceneComponentNode::AddComponentUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneComponentNodes.cpp, строка 20 · function

```
bool UInterchangeSceneComponentNode::AddComponentUid(const FString & ComponentUid)
```

Возвращает результат ComponentUids.AddItem с аргументами ComponentUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает ComponentUids.AddItem(ComponentUid)
```

<a id="sym-414511"></a>

## UInterchangeSceneComponentNode::GetComponentUids

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneComponentNodes.cpp, строка 25 · function

```
void UInterchangeSceneComponentNode::GetComponentUids(TArray<FString> & OutComponentUids) const
```

Передаёт управление ComponentUids.GetItems с аргументами OutComponentUids. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает ComponentUids.GetItems(OutComponentUids)
```

<a id="sym-414512"></a>

## UInterchangeSceneComponentNode::GetCustomLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneComponentNodes.cpp, строка 30 · function

```
bool UInterchangeSceneComponentNode::GetCustomLocalTransform(FTransform & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами LocalTransform, FTransform. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(LocalTransform, FTransform)
```

<a id="sym-414513"></a>

## UInterchangeSceneComponentNode::SetCustomLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneComponentNodes.cpp, строка 35 · function

```
bool UInterchangeSceneComponentNode::SetCustomLocalTransform(const FTransform & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами LocalTransform, FTransform. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(LocalTransform, FTransform)
```

<a id="sym-414514"></a>

## UInterchangeSceneComponentNode::GetCustomComponentVisibility

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneComponentNodes.cpp, строка 40 · function

```
bool UInterchangeSceneComponentNode::GetCustomComponentVisibility(bool & AttributeValue) const
```

AST с фрагментами · строки 40–43

```
42 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ComponentVisibility, bool)
42 Операция — ;
```

<a id="sym-414515"></a>

## UInterchangeSceneComponentNode::SetCustomComponentVisibility

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneComponentNodes.cpp, строка 45 · function

```
bool UInterchangeSceneComponentNode::SetCustomComponentVisibility(const bool & AttributeValue)
```

AST с фрагментами · строки 45–48

```
47 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ComponentVisibility, bool)
47 Операция — ;
```

<a id="sym-414516"></a>

## UInterchangeSceneComponentNode::GetParentSceneNodeAndTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneComponentNodes.cpp, строка 50 · function

```
const UInterchangeSceneNode * UInterchangeSceneComponentNode::GetParentSceneNodeAndTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,FTransform & SceneNodeTransform,bool bForceRecache) const
```

AST · строки 50–113

```
54 Если (bForceRecache)
56   Вызывает CacheSceneNodeTransform.Reset()
57   Вызывает CacheParentSceneNode.Reset()
59 Если (!CacheSceneNodeTransform.IsSet())
61   Объявляет — FTransform LocalTransform;
62   Если (GetCustomLocalTransform(LocalTransform))
65     Объявляет — FString ParentUid = GetParentUid();
66     Если (!ParentUid.IsEmpty())
68       Объявляет — const UInterchangeBaseNode* ParentBaseNode = BaseNodeContainer->GetNode(ParentUid);
69       Объявляет — FTransform SceneNodeGlobalParent;
70       Если (const UInterchangeSceneComponentNode* ParentSceneComponentNode = Cast<UInterchangeSceneComponentNode>(ParentBaseNode))
72         Объявляет — const UInterchangeSceneNode* ParentSceneNode = ParentSceneComponentNode->GetParentSceneNodeAndTransform(BaseNodeContainer, SceneNodeGlobalParent, bForceRecache);
73         Записывает в CacheParentSceneNode значение ParentSceneNode
75       Если (const UInterchangeSceneNode* ParentSceneNode = Cast<UInterchangeSceneNode>(ParentBaseNode))
77         Записывает в CacheParentSceneNode значение ParentSceneNode
78         Записывает в CacheSceneNodeTransform значение LocalTransform
80       Записывает в CacheSceneNodeTransform значение LocalTransform * SceneNodeGlobalParent
82     Иначе
85       Записывает в CacheSceneNodeTransform значение LocalTransform
87       Возвращает nullptr
90   Иначе
92     Записывает в CacheSceneNodeTransform значение FTransform::Identity
96 Если (ensure(CacheSceneNodeTransform.IsSet()))
98   Записывает в SceneNodeTransform значение CacheSceneNodeTransform.GetValue()
100 Иначе
102   Записывает в SceneNodeTransform значение FTransform::Identity
105 Если (CacheParentSceneNode.IsSet())
107   Возвращает CacheParentSceneNode.GetValue()
109 Иначе
111   Возвращает nullptr
```

<a id="sym-414517"></a>

## UInterchangeInstancedStaticMeshComponentNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneComponentNodes.cpp, строка 118 · function

```
FString UInterchangeInstancedStaticMeshComponentNode::GetTypeName() const
```

AST · строки 118–122

```
120 Объявляет — const FString TypeName = TEXT("InstancedStaticMeshComponentNode");
121 Возвращает TypeName
```

<a id="sym-414518"></a>

## UInterchangeInstancedStaticMeshComponentNode::UInterchangeInstancedStaticMeshComponentNode

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneComponentNodes.cpp, строка 124 · function

```
UInterchangeInstancedStaticMeshComponentNode::UInterchangeInstancedStaticMeshComponentNode()
```

AST · строки 124–127

```
126 Вызывает InstanceTransforms.Initialize(Attributes, TEXT("__InstanceTransforms__"))
```

<a id="sym-414519"></a>

## UInterchangeInstancedStaticMeshComponentNode::AddInstanceTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneComponentNodes.cpp, строка 128 · function

```
void UInterchangeInstancedStaticMeshComponentNode::AddInstanceTransform(const FTransform & InstanceTransform)
```

Передаёт управление InstanceTransforms.AddItem с аргументами InstanceTransform. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает InstanceTransforms.AddItem(InstanceTransform)
```

<a id="sym-414520"></a>

## UInterchangeInstancedStaticMeshComponentNode::AddInstanceTransforms

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneComponentNodes.cpp, строка 132 · function

```
void UInterchangeInstancedStaticMeshComponentNode::AddInstanceTransforms(const TArray<FTransform> & InInstanceTransforms)
```

AST · строки 132–138

```
134 Перебор — for (const FTransform& InstanceTransform : InInstanceTransforms)
136   Вызывает InstanceTransforms.AddItem(InstanceTransform)
```

<a id="sym-414521"></a>

## UInterchangeInstancedStaticMeshComponentNode::GetInstanceTransforms

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneComponentNodes.cpp, строка 139 · function

```
void UInterchangeInstancedStaticMeshComponentNode::GetInstanceTransforms(TArray<FTransform> & OutInstanceTransforms) const
```

Передаёт управление InstanceTransforms.GetItems с аргументами OutInstanceTransforms. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает InstanceTransforms.GetItems(OutInstanceTransforms)
```

<a id="sym-414522"></a>

## UInterchangeInstancedStaticMeshComponentNode::GetCustomInstancedAssetUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneComponentNodes.cpp, строка 144 · function

```
bool UInterchangeInstancedStaticMeshComponentNode::GetCustomInstancedAssetUid(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами AssetInstanceUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(AssetInstanceUid, FString)
```

<a id="sym-414523"></a>

## UInterchangeInstancedStaticMeshComponentNode::SetCustomInstancedAssetUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneComponentNodes.cpp, строка 149 · function

```
bool UInterchangeInstancedStaticMeshComponentNode::SetCustomInstancedAssetUid(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами AssetInstanceUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(AssetInstanceUid, FString)
```

<a id="sym-414524"></a>

## DEFINE_LOG_CATEGORY

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogInterchangeNode)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-414525"></a>

## UE::Interchange::FSceneNodeStaticData::GetNodeSpecializeTypeBaseKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 17 · function

```
const FAttributeKey & UE::Interchange::FSceneNodeStaticData::GetNodeSpecializeTypeBaseKey()
```

Границы Ctags · строки 17–21

```
19 Объявляет — static const FAttributeKey SceneNodeSpecializeType_BaseKey(TEXT("SceneNodeSpecializeType"));
20 Возвращает SceneNodeSpecializeType_BaseKey
```

<a id="sym-414526"></a>

## UE::Interchange::FSceneNodeStaticData::GetMaterialDependencyUidsBaseKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 23 · function

```
const FAttributeKey & UE::Interchange::FSceneNodeStaticData::GetMaterialDependencyUidsBaseKey()
```

Границы Ctags · строки 23–27

```
25 Объявляет — static const FAttributeKey MaterialDependencyUids_BaseKey(TEXT("__MaterialDependencyUidsBaseKey__"));
26 Возвращает MaterialDependencyUids_BaseKey
```

<a id="sym-414527"></a>

## UE::Interchange::FSceneNodeStaticData::GetJointSpecializeTypeString

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 29 · function

```
const FString & UE::Interchange::FSceneNodeStaticData::GetJointSpecializeTypeString()
```

Границы Ctags · строки 29–33

```
31 Объявляет — static const FString JointSpecializeTypeString(TEXT("Joint"));
32 Возвращает JointSpecializeTypeString
```

<a id="sym-414528"></a>

## UE::Interchange::FSceneNodeStaticData::GetLodGroupSpecializeTypeString

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 35 · function

```
const FString & UE::Interchange::FSceneNodeStaticData::GetLodGroupSpecializeTypeString()
```

Границы Ctags · строки 35–39

```
37 Объявляет — static const FString LodGroupSpecializeTypeString(TEXT("LodGroup"));
38 Возвращает LodGroupSpecializeTypeString
```

<a id="sym-414529"></a>

## UE::Interchange::FSceneNodeStaticData::GetSlotMaterialDependenciesString

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 41 · function

```
const FString & UE::Interchange::FSceneNodeStaticData::GetSlotMaterialDependenciesString()
```

Границы Ctags · строки 41–45

```
43 Объявляет — static const FString SlotMaterialDependenciesString(TEXT("__SlotMaterialDependencies__"));
44 Возвращает SlotMaterialDependenciesString
```

<a id="sym-414530"></a>

## UE::Interchange::FSceneNodeStaticData::GetMeshToGlobalBindPoseReferencesString

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 47 · function

```
const FString & UE::Interchange::FSceneNodeStaticData::GetMeshToGlobalBindPoseReferencesString()
```

Границы Ctags · строки 47–51

```
49 Объявляет — static const FString MeshToGlobalBindPoseReferncesString(TEXT("__MeshToGlobalBindPoseReferences__"));
50 Возвращает MeshToGlobalBindPoseReferncesString
```

<a id="sym-414531"></a>

## UE::Interchange::FSceneNodeStaticData::GetMorphTargetCurveWeightsKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 53 · function

```
const FString & UE::Interchange::FSceneNodeStaticData::GetMorphTargetCurveWeightsKey()
```

Границы Ctags · строки 53–57

```
55 Объявляет — static const FString MorphTargetCurvesKey(TEXT("__MorphTargetCurveWeights__Key"));
56 Возвращает MorphTargetCurvesKey
```

<a id="sym-414532"></a>

## UE::Interchange::FSceneNodeStaticData::GetLayerNamesKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 59 · function

```
const FString & UE::Interchange::FSceneNodeStaticData::GetLayerNamesKey()
```

Границы Ctags · строки 59–63

```
61 Объявляет — static const FString LayerNamesKey(TEXT("__LayerNames__Key"));
62 Возвращает LayerNamesKey
```

<a id="sym-414533"></a>

## UE::Interchange::FSceneNodeStaticData::GetTagsKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 65 · function

```
const FString & UE::Interchange::FSceneNodeStaticData::GetTagsKey()
```

Границы Ctags · строки 65–69

```
67 Объявляет — static const FString TagsKey(TEXT("__Tags__Key"));
68 Возвращает TagsKey
```

<a id="sym-414534"></a>

## UE::Interchange::FSceneNodeStaticData::GetCurveAnimationTypesKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 71 · function

```
const FString & UE::Interchange::FSceneNodeStaticData::GetCurveAnimationTypesKey()
```

Границы Ctags · строки 71–75

```
73 Объявляет — static const FString CurveAnimationTypesKey(TEXT("__CurveAnimationTypes__Key"));
74 Возвращает CurveAnimationTypesKey
```

<a id="sym-414535"></a>

## UE::Interchange::FSceneNodeStaticData::GetComponentUidsKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 77 · function

```
const FString & UE::Interchange::FSceneNodeStaticData::GetComponentUidsKey()
```

Границы Ctags · строки 77–81

```
79 Объявляет — static const FString ComponentsUidsKey(TEXT("__ComponentUids__Key"));
80 Возвращает ComponentsUidsKey
```

<a id="sym-414536"></a>

## UInterchangeSceneNode::UInterchangeSceneNode

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 85 · function

```
UInterchangeSceneNode::UInterchangeSceneNode()
```

AST · строки 85–100

```
87 Вызывает NodeSpecializeTypes.Initialize(Attributes, UE::Interchange::FSceneNodeStaticData::GetNodeSpecializeTypeBaseKey().ToString())
88 Вызывает SlotMaterialDependencies.Initialize(Attributes.ToSharedRef(), UE::Interchange::FSceneNodeStaticData::GetSlotMaterialDependenciesString())
89 Вызывает MorphTargetCurveWeights.Initialize(Attributes.ToSharedRef(), UE::Interchange::FSceneNodeStaticData::GetMorphTargetCurveWeightsKey())
90 Вызывает LayerNames.Initialize(Attributes, UE::Interchange::FSceneNodeStaticData::GetLayerNamesKey())
91 Вызывает Tags.Initialize(Attributes, UE::Interchange::FSceneNodeStaticData::GetTagsKey())
92 Вызывает CurveAnimationTypes.Initialize(Attributes.ToSharedRef(), UE::Interchange::FSceneNodeStaticData::GetCurveAnimationTypesKey())
93 Вызывает ComponentUids.Initialize(Attributes.ToSharedRef(), UE::Interchange::FSceneNodeStaticData::GetComponentUidsKey())
99 Вызывает InterchangePrivateNodeBase::SetCustomAttribute<FTransform>(*Attributes, Macro_CustomLocalTransformKey, TEXT("SceneNode.SetLocalTransform"), FTransform::Identity)
```

<a id="sym-414537"></a>

## UInterchangeSceneNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 105 · function

```
FString UInterchangeSceneNode::GetTypeName() const
```

AST · строки 105–109

```
107 Объявляет — static const FString TypeName = TEXT("SceneNode");
108 Возвращает TypeName
```

<a id="sym-414538"></a>

## UInterchangeSceneNode::GetKeyDisplayName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 113 · function

```
FString UInterchangeSceneNode::GetKeyDisplayName(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

AST · строки 113–136

```
115 Объявляет — FString KeyDisplayName = NodeAttributeKey.ToString();
116 Объявляет — const FString NodeAttributeKeyString = KeyDisplayName;
117 Если (NodeAttributeKey == UE::Interchange::FSceneNodeStaticData::GetNodeSpecializeTypeBaseKey())
119   Записывает в KeyDisplayName значение TEXT("Specialized type count")
120   Возвращает KeyDisplayName
122 Иначе
122   Если (NodeAttributeKeyString.StartsWith(UE::Interchange::FSceneNodeStaticData::GetNodeSpecializeTypeBaseKey().ToString()))
124     Возвращает KeyDisplayName = UE::Interchange::BuildDisplayNameForArrayKey(TEXT("Specialized type index "), NodeAttributeKeyString)
126   Иначе
126     Если (NodeAttributeKey == UE::Interchange::FSceneNodeStaticData::GetMaterialDependencyUidsBaseKey())
128       Записывает в KeyDisplayName значение TEXT("Material dependencies count")
129       Возвращает KeyDisplayName
131     Иначе
131       Если (NodeAttributeKeyString.StartsWith(UE::Interchange::FSceneNodeStaticData::GetMaterialDependencyUidsBaseKey().ToString()))
133         Возвращает KeyDisplayName = UE::Interchange::BuildDisplayNameForArrayKey(TEXT("Material dependency index "), NodeAttributeKeyString)
135 Возвращает Super::GetKeyDisplayName(NodeAttributeKey)
```

<a id="sym-414539"></a>

## UInterchangeSceneNode::GetAttributeCategory

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 138 · function

```
FString UInterchangeSceneNode::GetAttributeCategory(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

AST · строки 138–157

```
140 Если (NodeAttributeKey == Macro_CustomLocalTransformKey || NodeAttributeKey == Macro_CustomAssetInstanceUidKey)
142   Возвращает FString(TEXT("Scene"))
145 Объявляет — const FString NodeAttributeKeyString = NodeAttributeKey.ToString();
147 Если (NodeAttributeKeyString.StartsWith(UE::Interchange::FSceneNodeStaticData::GetNodeSpecializeTypeBaseKey().ToString()))
149   Возвращает FString(TEXT("SpecializeType"))
151 Иначе
151   Если (NodeAttributeKeyString.StartsWith(UE::Interchange::FSceneNodeStaticData::GetMaterialDependencyUidsBaseKey().ToString()))
153     Возвращает FString(TEXT("MaterialDependencies"))
156 Возвращает Super::GetAttributeCategory(NodeAttributeKey)
```

<a id="sym-414540"></a>

## UInterchangeSceneNode::GetIconName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 161 · function

```
FName UInterchangeSceneNode::GetIconName() const
```

AST · строки 161–171

```
163 Объявляет — FString SpecializedType;
164 Вызывает GetSpecializedType(0, SpecializedType)
165 Если (SpecializedType.IsEmpty())
167   Возвращает NAME_None
169 Записывает в SpecializedType значение TEXT("SceneGraphIcon.") + SpecializedType
170 Возвращает FName(*SpecializedType)
```

<a id="sym-414541"></a>

## UInterchangeSceneNode::IsSpecializedTypeContains

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 173 · function

```
bool UInterchangeSceneNode::IsSpecializedTypeContains(const FString & SpecializedType) const
```

AST · строки 173–185

```
175 Объявляет — TArray<FString> SpecializedTypes;
176 Вызывает GetSpecializedTypes(SpecializedTypes)
177 Перебор — for (const FString& SpecializedTypeRef : SpecializedTypes)
179   Если (SpecializedTypeRef.Equals(SpecializedType))
181     Возвращает true
184 Возвращает false
```

<a id="sym-414542"></a>

## UInterchangeSceneNode::GetSpecializedTypeCount

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 187 · function

```
int32 UInterchangeSceneNode::GetSpecializedTypeCount() const
```

Возвращает результат NodeSpecializeTypes.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает NodeSpecializeTypes.GetCount()
```

<a id="sym-414543"></a>

## UInterchangeSceneNode::GetSpecializedType

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 192 · function

```
void UInterchangeSceneNode::GetSpecializedType(const int32 Index,FString & OutSpecializedType) const
```

Передаёт управление NodeSpecializeTypes.GetItem с аргументами Index, OutSpecializedType. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает NodeSpecializeTypes.GetItem(Index, OutSpecializedType)
```

<a id="sym-414544"></a>

## UInterchangeSceneNode::GetSpecializedTypes

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 197 · function

```
void UInterchangeSceneNode::GetSpecializedTypes(TArray<FString> & OutSpecializedTypes) const
```

Передаёт управление NodeSpecializeTypes.GetItems с аргументами OutSpecializedTypes. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает NodeSpecializeTypes.GetItems(OutSpecializedTypes)
```

<a id="sym-414545"></a>

## UInterchangeSceneNode::AddSpecializedType

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 202 · function

```
bool UInterchangeSceneNode::AddSpecializedType(const FString & SpecializedType)
```

Возвращает результат NodeSpecializeTypes.AddItem с аргументами SpecializedType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает NodeSpecializeTypes.AddItem(SpecializedType)
```

<a id="sym-414546"></a>

## UInterchangeSceneNode::RemoveSpecializedType

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 207 · function

```
bool UInterchangeSceneNode::RemoveSpecializedType(const FString & SpecializedType)
```

Возвращает результат NodeSpecializeTypes.RemoveItem с аргументами SpecializedType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает NodeSpecializeTypes.RemoveItem(SpecializedType)
```

<a id="sym-414547"></a>

## UInterchangeSceneNode::GetCustomLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 212 · function

```
bool UInterchangeSceneNode::GetCustomLocalTransform(FTransform & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами LocalTransform, FTransform. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(LocalTransform, FTransform)
```

<a id="sym-414548"></a>

## UInterchangeSceneNode::SetCustomLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 217 · function

```
bool UInterchangeSceneNode::SetCustomLocalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & AttributeValue)
```

AST · строки 217–227

```
221 Если (!GlobalTransformCache.IsEmpty())
224   Вызывает ResetGlobalTransformCachesOfNodeAndAllChildren(BaseNodeContainer, this)
226 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(LocalTransform, FTransform)
```

<a id="sym-414549"></a>

## UInterchangeSceneNode::GetCustomGlobalTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 229 · function

```
bool UInterchangeSceneNode::GetCustomGlobalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & GlobalOffsetTransform,FTransform & AttributeValue) const
```

Возвращает результат GetGlobalTransformWithOffsetInternal с аргументами Macro_CustomLocalTransformKey, BaseNodeContainer, GlobalOffsetTransform, AttributeValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает GetGlobalTransformWithOffsetInternal(Macro_CustomLocalTransformKey, BaseNodeContainer, GlobalOffsetTransform, AttributeValue)
```

<a id="sym-414550"></a>

## UInterchangeSceneNode::GetCustomGeometricTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 234 · function

```
bool UInterchangeSceneNode::GetCustomGeometricTransform(FTransform & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами GeometricTransform, FTransform. Сам вызов записан как отдельная инструкция.

AST · строки 234–237

```
236 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(GeometricTransform, FTransform)
```

<a id="sym-414551"></a>

## UInterchangeSceneNode::SetCustomGeometricTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 239 · function

```
bool UInterchangeSceneNode::SetCustomGeometricTransform(const FTransform & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами GeometricTransform, FTransform. Сам вызов записан как отдельная инструкция.

AST · строки 239–242

```
241 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(GeometricTransform, FTransform)
```

<a id="sym-414552"></a>

## UInterchangeSceneNode::GetCustomPivotNodeTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 244 · function

```
bool UInterchangeSceneNode::GetCustomPivotNodeTransform(FTransform & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами PivotNodeTransform, FTransform. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(PivotNodeTransform, FTransform)
```

<a id="sym-414553"></a>

## UInterchangeSceneNode::SetCustomPivotNodeTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 249 · function

```
bool UInterchangeSceneNode::SetCustomPivotNodeTransform(const FTransform & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами PivotNodeTransform, FTransform. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(PivotNodeTransform, FTransform)
```

<a id="sym-414554"></a>

## UInterchangeSceneNode::GetCustomComponentVisibility

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 254 · function

```
bool UInterchangeSceneNode::GetCustomComponentVisibility(bool & AttributeValue) const
```

AST с фрагментами · строки 254–257

```
256 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ComponentVisibility, bool)
256 Операция — ;
```

<a id="sym-414555"></a>

## UInterchangeSceneNode::SetCustomComponentVisibility

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 259 · function

```
bool UInterchangeSceneNode::SetCustomComponentVisibility(bool AttributeValue)
```

AST с фрагментами · строки 259–262

```
261 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ComponentVisibility, bool)
261 Операция — ;
```

<a id="sym-414556"></a>

## UInterchangeSceneNode::GetCustomActorVisibility

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 264 · function

```
bool UInterchangeSceneNode::GetCustomActorVisibility(bool & AttributeValue) const
```

AST с фрагментами · строки 264–267

```
266 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ActorVisibility, bool)
266 Операция — ;
```

<a id="sym-414557"></a>

## UInterchangeSceneNode::SetCustomActorVisibility

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 269 · function

```
bool UInterchangeSceneNode::SetCustomActorVisibility(bool AttributeValue)
```

AST с фрагментами · строки 269–272

```
271 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ActorVisibility, bool)
271 Операция — ;
```

<a id="sym-414558"></a>

## UInterchangeSceneNode::GetCustomAssetInstanceUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 274 · function

```
bool UInterchangeSceneNode::GetCustomAssetInstanceUid(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами AssetInstanceUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 274–277

```
276 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(AssetInstanceUid, FString)
```

<a id="sym-414559"></a>

## UInterchangeSceneNode::SetCustomAssetInstanceUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 279 · function

```
bool UInterchangeSceneNode::SetCustomAssetInstanceUid(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами AssetInstanceUid, FString. Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
281 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(AssetInstanceUid, FString)
```

<a id="sym-414560"></a>

## UInterchangeSceneNode::ResetAllGlobalTransformCaches

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 284 · function

```
void UInterchangeSceneNode::ResetAllGlobalTransformCaches(const UInterchangeBaseNodeContainer * BaseNodeContainer)
```

AST · строки 284–290

```
286 Вызывает BaseNodeContainer->IterateNodesOfType<UInterchangeSceneNode>([](const FString& NodeUid, UInterchangeSceneNode* SceneNode) { SceneNode->GlobalTransformCache.Reset(); })
```

<a id="sym-414561"></a>

## UInterchangeSceneNode::ResetAllGlobalTransformCaches::__anonafdcab1f0102

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 287 · function

```
UInterchangeSceneNode::ResetAllGlobalTransformCaches::__anonafdcab1f0102(const FString& NodeUid, UInterchangeSceneNode* SceneNode)
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — []
288 Вызывает SceneNode->GlobalTransformCache.Reset()
```

<a id="sym-414562"></a>

## UInterchangeSceneNode::ResetGlobalTransformCachesOfNodeAndAllChildren

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 292 · function

```
void UInterchangeSceneNode::ResetGlobalTransformCachesOfNodeAndAllChildren(const UInterchangeBaseNodeContainer * BaseNodeContainer,const UInterchangeBaseNode * ParentNode)
```

AST · строки 292–307

```
294 Вызывает check(ParentNode)
295 Если (const UInterchangeSceneNode* SceneNode = Cast<UInterchangeSceneNode>(ParentNode))
297   Вызывает SceneNode->GlobalTransformCache.Reset()
299 Объявляет — TArray<FString> ChildrenUids = BaseNodeContainer->GetNodeChildrenUids(ParentNode->GetUniqueID());
300 Перебор — for (const FString& ChildUid : ChildrenUids)
302   Если (const UInterchangeBaseNode* ChildNode = BaseNodeContainer->GetNode(ChildUid))
304     Вызывает ResetGlobalTransformCachesOfNodeAndAllChildren(BaseNodeContainer, ChildNode)
```

<a id="sym-414563"></a>

## UInterchangeSceneNode::ResetGlobalTransformCacheInternal

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 309 · function

```
void UInterchangeSceneNode::ResetGlobalTransformCacheInternal(const UInterchangeBaseNodeContainer * BaseNodeContainer,const UE::Interchange::FAttributeKey LocalTransformKey) const
```

AST · строки 309–322

```
312 Вызывает GlobalTransformCache.Remove(LocalTransformKey)
314 Объявляет — TArray<FString> ChildrenUids = BaseNodeContainer->GetNodeChildrenUids(GetUniqueID());
315 Перебор — for (const FString& ChildUid : ChildrenUids)
317   Если (const UInterchangeSceneNode* ChildNode = Cast<UInterchangeSceneNode>(BaseNodeContainer->GetNode(ChildUid)))
319     Вызывает ChildNode->ResetGlobalTransformCacheInternal(BaseNodeContainer, LocalTransformKey)
```

<a id="sym-414564"></a>

## UInterchangeSceneNode::GetGlobalTransformWithOffsetInternal

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 324 · function

```
bool UInterchangeSceneNode::GetGlobalTransformWithOffsetInternal(const UE::Interchange::FAttributeKey LocalTransformKey,const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & GlobalOffsetTransform,FTransform & OutAttributeValue) const
```

AST · строки 324–336

```
329 Если (GetGlobalTransformInternal(LocalTransformKey, BaseNodeContainer, OutAttributeValue))
331   Обновляет OutAttributeValue операцией *= с GlobalOffsetTransform
332   Возвращает true
335 Возвращает false
```

<a id="sym-414565"></a>

## UInterchangeSceneNode::GetGlobalTransformInternal

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 341 · function

```
bool UInterchangeSceneNode::GetGlobalTransformInternal(const UE::Interchange::FAttributeKey LocalTransformKey,const UInterchangeBaseNodeContainer * BaseNodeContainer,FTransform & OutAttributeValue) const
```

AST · строки 341–392

```
345 Если (GlobalTransformCache.Contains(LocalTransformKey))
347   Записывает в OutAttributeValue значение GlobalTransformCache.FindRef(LocalTransformKey)
349 Иначе
351   Объявляет — UE::Interchange::FAttributeKey TransformKey = LocalTransformKey;
352   Если (!Attributes->ContainAttribute(TransformKey))
355     Если (TransformKey != Macro_CustomLocalTransformKey && Attributes->ContainAttribute(Macro_CustomLocalTransformKey))
357       Записывает в TransformKey значение Macro_CustomLocalTransformKey
359     Иначе
361       Возвращает false
365   Записывает в OutAttributeValue значение FTransform::Identity
367   Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<FTransform> AttributeHandle;
368   Если (Attributes->ContainAttribute(TransformKey))
370     Записывает в AttributeHandle значение GetAttributeHandle<FTransform>(TransformKey)
373   Если ((AttributeHandle.IsValid() && IsAttributeStorageResultSuccess(AttributeHandle.Get(OutAttributeValue))))
376     Объявляет — FString ParentUid = GetParentUid();
377     Если (!ParentUid.IsEmpty())
379       Объявляет — FTransform GlobalParent = FTransform::Identity;
380       Если (const UInterchangeSceneNode* ParentSceneNode = Cast<UInterchangeSceneNode>(BaseNodeContainer->GetNode(ParentUid)))
382         Вызывает ParentSceneNode->GetGlobalTransformInternal(LocalTransformKey, BaseNodeContainer, GlobalParent)
384       Обновляет OutAttributeValue операцией *= с GlobalParent
388   Вызывает GlobalTransformCache.Add(LocalTransformKey, OutAttributeValue)
391 Возвращает true
```

<a id="sym-414566"></a>

## UInterchangeSceneNode::GetSlotMaterialDependencies

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 394 · function

```
void UInterchangeSceneNode::GetSlotMaterialDependencies(TMap<FString,FString> & OutMaterialDependencies) const
```

AST · строки 394–397

```
396 Записывает в OutMaterialDependencies значение SlotMaterialDependencies.ToMap()
```

<a id="sym-414567"></a>

## UInterchangeSceneNode::GetSlotMaterialDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 399 · function

```
bool UInterchangeSceneNode::GetSlotMaterialDependencyUid(const FString & SlotName,FString & OutMaterialDependency) const
```

Возвращает результат SlotMaterialDependencies.GetValue с аргументами SlotName, OutMaterialDependency. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает SlotMaterialDependencies.GetValue(SlotName, OutMaterialDependency)
```

<a id="sym-414568"></a>

## UInterchangeSceneNode::SetSlotMaterialDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 404 · function

```
bool UInterchangeSceneNode::SetSlotMaterialDependencyUid(const FString & SlotName,const FString & MaterialDependencyUid)
```

Возвращает результат SlotMaterialDependencies.SetKeyValue с аргументами SlotName, MaterialDependencyUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–407

```
406 Возвращает SlotMaterialDependencies.SetKeyValue(SlotName, MaterialDependencyUid)
```

<a id="sym-414569"></a>

## UInterchangeSceneNode::RemoveSlotMaterialDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 409 · function

```
bool UInterchangeSceneNode::RemoveSlotMaterialDependencyUid(const FString & SlotName)
```

Возвращает результат SlotMaterialDependencies.RemoveKey с аргументами SlotName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–412

```
411 Возвращает SlotMaterialDependencies.RemoveKey(SlotName)
```

<a id="sym-414570"></a>

## UInterchangeSceneNode::SetMorphTargetCurveWeight

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 415 · function

```
bool UInterchangeSceneNode::SetMorphTargetCurveWeight(const FString & MorphTargetName,const float & Weight)
```

Возвращает результат MorphTargetCurveWeights.SetKeyValue с аргументами MorphTargetName, Weight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–418

```
417 Возвращает MorphTargetCurveWeights.SetKeyValue(MorphTargetName, Weight)
```

<a id="sym-414571"></a>

## UInterchangeSceneNode::GetMorphTargetCurveWeights

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 420 · function

```
void UInterchangeSceneNode::GetMorphTargetCurveWeights(TMap<FString,float> & OutMorphTargetCurveWeights) const
```

AST · строки 420–423

```
422 Записывает в OutMorphTargetCurveWeights значение MorphTargetCurveWeights.ToMap()
```

<a id="sym-414572"></a>

## UInterchangeSceneNode::SetCustomAnimationAssetUidToPlay

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 425 · function

```
bool UInterchangeSceneNode::SetCustomAnimationAssetUidToPlay(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами AnimationAssetUidToPlay, FString. Сам вызов записан как отдельная инструкция.

AST · строки 425–428

```
427 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(AnimationAssetUidToPlay, FString)
```

<a id="sym-414573"></a>

## UInterchangeSceneNode::GetCustomAnimationAssetUidToPlay

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 429 · function

```
bool UInterchangeSceneNode::GetCustomAnimationAssetUidToPlay(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами AnimationAssetUidToPlay, FString. Сам вызов записан как отдельная инструкция.

AST · строки 429–432

```
431 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(AnimationAssetUidToPlay, FString)
```

<a id="sym-414574"></a>

## UInterchangeSceneNode::GetLayerNames

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 434 · function

```
void UInterchangeSceneNode::GetLayerNames(TArray<FString> & OutLayerNames) const
```

Передаёт управление LayerNames.GetItems с аргументами OutLayerNames. Сам вызов записан как отдельная инструкция.

AST · строки 434–437

```
436 Вызывает LayerNames.GetItems(OutLayerNames)
```

<a id="sym-414575"></a>

## UInterchangeSceneNode::AddLayerName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 439 · function

```
bool UInterchangeSceneNode::AddLayerName(const FString & LayerName)
```

Возвращает результат LayerNames.AddItem с аргументами LayerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–442

```
441 Возвращает LayerNames.AddItem(LayerName)
```

<a id="sym-414576"></a>

## UInterchangeSceneNode::RemoveLayerName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 444 · function

```
bool UInterchangeSceneNode::RemoveLayerName(const FString & LayerName)
```

Возвращает результат LayerNames.RemoveItem с аргументами LayerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 444–447

```
446 Возвращает LayerNames.RemoveItem(LayerName)
```

<a id="sym-414577"></a>

## UInterchangeSceneNode::GetTags

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 449 · function

```
void UInterchangeSceneNode::GetTags(TArray<FString> & OutTags) const
```

Передаёт управление Tags.GetItems с аргументами OutTags. Сам вызов записан как отдельная инструкция.

AST · строки 449–452

```
451 Вызывает Tags.GetItems(OutTags)
```

<a id="sym-414578"></a>

## UInterchangeSceneNode::AddTag

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 454 · function

```
bool UInterchangeSceneNode::AddTag(const FString & Tag)
```

Возвращает результат Tags.AddItem с аргументами Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–457

```
456 Возвращает Tags.AddItem(Tag)
```

<a id="sym-414579"></a>

## UInterchangeSceneNode::RemoveTag

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 459 · function

```
bool UInterchangeSceneNode::RemoveTag(const FString & Tag)
```

Возвращает результат Tags.RemoveItem с аргументами Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–462

```
461 Возвращает Tags.RemoveItem(Tag)
```

<a id="sym-414580"></a>

## UInterchangeSceneNode::SetAnimationCurveTypeForCurveName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 464 · function

```
bool UInterchangeSceneNode::SetAnimationCurveTypeForCurveName(const FString & CurveName,const EInterchangeAnimationPayLoadType & AnimationCurveType)
```

Возвращает результат CurveAnimationTypes.SetKeyValue с аргументами CurveName, AnimationCurveType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–467

```
466 Возвращает CurveAnimationTypes.SetKeyValue(CurveName, AnimationCurveType)
```

<a id="sym-414581"></a>

## UInterchangeSceneNode::GetAnimationCurveTypeForCurveName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 469 · function

```
bool UInterchangeSceneNode::GetAnimationCurveTypeForCurveName(const FString & CurveName,EInterchangeAnimationPayLoadType & OutCurveAnimationType) const
```

Возвращает результат CurveAnimationTypes.GetValue с аргументами CurveName, OutCurveAnimationType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–472

```
471 Возвращает CurveAnimationTypes.GetValue(CurveName, OutCurveAnimationType)
```

<a id="sym-414582"></a>

## UInterchangeSceneNode::AddComponentUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 474 · function

```
bool UInterchangeSceneNode::AddComponentUid(const FString & ComponentUid)
```

Возвращает результат ComponentUids.AddItem с аргументами ComponentUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–477

```
476 Возвращает ComponentUids.AddItem(ComponentUid)
```

<a id="sym-414583"></a>

## UInterchangeSceneNode::GetComponentUids

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 479 · function

```
void UInterchangeSceneNode::GetComponentUids(TArray<FString> & OutComponentUids) const
```

Передаёт управление ComponentUids.GetItems с аргументами OutComponentUids. Сам вызов записан как отдельная инструкция.

AST · строки 479–482

```
481 Вызывает ComponentUids.GetItems(OutComponentUids)
```

<a id="sym-414584"></a>

## UInterchangeSceneNode::SetCustomIsSceneRoot

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 484 · function

```
bool UInterchangeSceneNode::SetCustomIsSceneRoot(const bool & AttributeValue)
```

AST с фрагментами · строки 484–487

```
486 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(IsSceneRoot, bool)
486 Операция — ;
```

<a id="sym-414585"></a>

## UInterchangeSceneNode::GetCustomIsSceneRoot

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 489 · function

```
bool UInterchangeSceneNode::GetCustomIsSceneRoot(bool & AttributeValue) const
```

AST с фрагментами · строки 489–492

```
491 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(IsSceneRoot, bool)
491 Операция — ;
```

<a id="sym-414586"></a>

## UInterchangeSceneNode::GetCustomDoNotInstantiateInLevel

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 494 · function

```
bool UInterchangeSceneNode::GetCustomDoNotInstantiateInLevel(bool & AttributeValue) const
```

AST с фрагментами · строки 494–497

```
496 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(DoNotInstantiateInLevel, bool)
496 Операция — ;
```

<a id="sym-414587"></a>

## UInterchangeSceneNode::SetCustomDoNotInstantiateInLevel

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 500 · function

```
bool UInterchangeSceneNode::SetCustomDoNotInstantiateInLevel(bool AttributeValue)
```

AST с фрагментами · строки 500–503

```
502 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(DoNotInstantiateInLevel, bool)
502 Операция — ;
```

<a id="sym-414588"></a>

## UInterchangeSceneNode::SetCustomLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 506 · function

```
bool UInterchangeSceneNode::SetCustomLocalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & AttributeValue,bool bResetCache)
```

Возвращает результат SetCustomLocalTransform с аргументами BaseNodeContainer, AttributeValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 506–509

```
508 Возвращает SetCustomLocalTransform(BaseNodeContainer, AttributeValue)
```

<a id="sym-414589"></a>

## UInterchangeSceneNode::GetCustomGlobalTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 512 · function

```
bool UInterchangeSceneNode::GetCustomGlobalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & GlobalOffsetTransform,FTransform & AttributeValue,bool BForceRecache) const
```

Возвращает результат GetCustomGlobalTransform с аргументами BaseNodeContainer, GlobalOffsetTransform, AttributeValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–515

```
514 Возвращает GetCustomGlobalTransform(BaseNodeContainer, GlobalOffsetTransform, AttributeValue)
```

<a id="sym-414590"></a>

## UInterchangeSceneNode::GetCustomBindPoseLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 518 · function

```
bool UInterchangeSceneNode::GetCustomBindPoseLocalTransform(FTransform & AttributeValue) const
```

AST · строки 518–524

```
520 Вызывает UE_LOGF(LogTemp, Error, "GetCustomBindPoseLocalTransform() is deprecated on UInterchangeSceneNode. Use UInterchangeJointNode::GetBindPoseLocalTransform instead.")
522 Записывает в AttributeValue значение FTransform::Identity
523 Возвращает false
```

<a id="sym-414591"></a>

## UInterchangeSceneNode::SetCustomBindPoseLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 527 · function

```
bool UInterchangeSceneNode::SetCustomBindPoseLocalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & AttributeValue,bool bResetCache)
```

AST · строки 527–531

```
529 Вызывает UE_LOGF(LogTemp, Error, "SetCustomBindPoseLocalTransform() is deprecated on UInterchangeSceneNode. Use UInterchangeJointNode::SetBindPoseLocalTransform instead.")
530 Возвращает false
```

<a id="sym-414592"></a>

## UInterchangeSceneNode::GetCustomBindPoseGlobalTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 534 · function

```
bool UInterchangeSceneNode::GetCustomBindPoseGlobalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & GlobalOffsetTransform,FTransform & AttributeValue,bool bForceRecache) const
```

AST · строки 534–539

```
536 Вызывает UE_LOGF(LogTemp, Error, "GetCustomBindPoseGlobalTransform() is deprecated on UInterchangeSceneNode. Use UInterchangeJointNode::GetBindPoseGlobalTransform instead.")
537 Записывает в AttributeValue значение FTransform::Identity
538 Возвращает false
```

<a id="sym-414593"></a>

## UInterchangeSceneNode::GetCustomTimeZeroLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 542 · function

```
bool UInterchangeSceneNode::GetCustomTimeZeroLocalTransform(FTransform & AttributeValue) const
```

AST · строки 542–547

```
544 Вызывает UE_LOGF(LogTemp, Error, "GetCustomTimeZeroLocalTransform() is deprecated on UInterchangeSceneNode. Use UInterchangeJointNode::GetTimeZeroLocalTransform instead.")
545 Записывает в AttributeValue значение FTransform::Identity
546 Возвращает false
```

<a id="sym-414594"></a>

## UInterchangeSceneNode::SetCustomTimeZeroLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 550 · function

```
bool UInterchangeSceneNode::SetCustomTimeZeroLocalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & AttributeValue,bool bResetCache)
```

AST · строки 550–554

```
552 Вызывает UE_LOGF(LogTemp, Error, "SetCustomTimeZeroLocalTransform() is deprecated on UInterchangeSceneNode. Use UInterchangeJointNode::SetTimeZeroLocalTransform instead.")
553 Возвращает false
```

<a id="sym-414595"></a>

## UInterchangeSceneNode::GetCustomTimeZeroGlobalTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 557 · function

```
bool UInterchangeSceneNode::GetCustomTimeZeroGlobalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & GlobalOffsetTransform,FTransform & AttributeValue,bool bForceRecache) const
```

AST · строки 557–562

```
559 Вызывает UE_LOGF(LogTemp, Error, "GetCustomTimeZeroGlobalTransform() is deprecated on UInterchangeSceneNode. Use UInterchangeJointNode::GetTimeZeroGlobalTransform instead.")
560 Записывает в AttributeValue значение FTransform::Identity
561 Возвращает false
```

<a id="sym-414596"></a>

## UInterchangeSceneNode::GetGlobalBindPoseReferenceForMeshUID

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 565 · function

```
bool UInterchangeSceneNode::GetGlobalBindPoseReferenceForMeshUID(const FString & MeshUID,FMatrix & GlobalBindPoseReference) const
```

AST · строки 565–570

```
567 Вызывает UE_LOGF(LogInterchangeNode, Error, "GetGlobalBindPoseReferenceForMeshUID() is deprecated on UInterchangeSceneNode. Use UInterchangeJointNode instead.")
568 Записывает в GlobalBindPoseReference значение FMatrix::Identity
569 Возвращает false
```

<a id="sym-414597"></a>

## UInterchangeSceneNode::SetGlobalBindPoseReferenceForMeshUIDs

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 573 · function

```
void UInterchangeSceneNode::SetGlobalBindPoseReferenceForMeshUIDs(const TMap<FString,FMatrix> & GlobalBindPoseReferenceForMeshUIDs)
```

AST · строки 573–576

```
575 Вызывает UE_LOGF(LogInterchangeNode, Error, "SetGlobalBindPoseReferenceForMeshUIDs() is deprecated on UInterchangeSceneNode. Use UInterchangeJointNode instead.")
```

<a id="sym-414598"></a>

## UInterchangeSceneNode::SetCustomHasBindPose

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 579 · function

```
bool UInterchangeSceneNode::SetCustomHasBindPose(const bool & AttributeValue)
```

AST · строки 579–583

```
581 Вызывает UE_LOGF(LogInterchangeNode, Error, "SetCustomHasBindPose() is deprecated on UInterchangeSceneNode. Use UInterchangeJointNode::SetHasBindPose instead.")
582 Возвращает false
```

<a id="sym-414599"></a>

## UInterchangeSceneNode::GetCustomHasBindPose

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 586 · function

```
bool UInterchangeSceneNode::GetCustomHasBindPose(bool & AttributeValue) const
```

AST · строки 586–591

```
588 Вызывает UE_LOGF(LogInterchangeNode, Error, "GetCustomHasBindPose() is deprecated on UInterchangeSceneNode. Use UInterchangeJointNode::GetHasBindPose instead.")
589 Записывает в AttributeValue значение false
590 Возвращает false
```

<a id="sym-414600"></a>

## UInterchangeSceneNode::SetCustomGlobalMatrixForT0Rebinding

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 594 · function

```
bool UInterchangeSceneNode::SetCustomGlobalMatrixForT0Rebinding(const FMatrix & AttributeValue)
```

AST · строки 594–598

```
596 Вызывает UE_LOGF(LogInterchangeNode, Error, "SetCustomGlobalMatrixForT0Rebinding() is deprecated on UInterchangeSceneNode. Use UInterchangeJointNode::SetGlobalMatrixForT0Rebinding instead.")
597 Возвращает false
```

<a id="sym-414601"></a>

## UInterchangeSceneNode::GetCustomGlobalMatrixForT0Rebinding

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSceneNode.cpp, строка 601 · function

```
bool UInterchangeSceneNode::GetCustomGlobalMatrixForT0Rebinding(FMatrix & AttributeValue) const
```

AST · строки 601–606

```
603 Вызывает UE_LOGF(LogInterchangeNode, Error, "GetCustomGlobalMatrixForT0Rebinding() is deprecated on UInterchangeSceneNode. Use UInterchangeJointNode::GetGlobalMatrixForT0Rebinding instead.")
604 Записывает в AttributeValue значение FMatrix::Identity
605 Возвращает false
```

<a id="sym-414602"></a>

## UInterchangeShaderPortsAPI::MakeInputConnectionKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 13 · function

```
FString UInterchangeShaderPortsAPI::MakeInputConnectionKey(const FString & InputName)
```

AST · строки 13–23

```
15 Объявляет — TStringBuilder<128> StringBuilder;
16 Вызывает StringBuilder.Append(InputPrefix)
17 Вызывает StringBuilder.Append(InputSeparator)
18 Вызывает StringBuilder.Append(InputName)
19 Вызывает StringBuilder.Append(InputSeparator)
20 Вызывает StringBuilder.Append(TEXT("Connect"))
22 Возвращает StringBuilder.ToString()
```

<a id="sym-414603"></a>

## UInterchangeShaderPortsAPI::MakeInputValueKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 25 · function

```
FString UInterchangeShaderPortsAPI::MakeInputValueKey(const FString & InputName)
```

AST · строки 25–35

```
27 Объявляет — TStringBuilder<128> StringBuilder;
28 Вызывает StringBuilder.Append(InputPrefix)
29 Вызывает StringBuilder.Append(InputSeparator)
30 Вызывает StringBuilder.Append(InputName)
31 Вызывает StringBuilder.Append(InputSeparator)
32 Вызывает StringBuilder.Append(TEXT("Value"))
34 Возвращает StringBuilder.ToString()
```

<a id="sym-414604"></a>

## UInterchangeShaderPortsAPI::MakeInputParameterKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 37 · function

```
FString UInterchangeShaderPortsAPI::MakeInputParameterKey(const FString & InputName)
```

AST · строки 37–47

```
39 Объявляет — TStringBuilder<128> StringBuilder;
40 Вызывает StringBuilder.Append(InputPrefix)
41 Вызывает StringBuilder.Append(InputSeparator)
42 Вызывает StringBuilder.Append(InputName)
43 Вызывает StringBuilder.Append(InputSeparator)
44 Вызывает StringBuilder.Append(ParameterSuffix)
46 Возвращает StringBuilder.ToString()
```

<a id="sym-414605"></a>

## UInterchangeShaderPortsAPI::MakeInputName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 49 · function

```
FString UInterchangeShaderPortsAPI::MakeInputName(const FString & InputKey)
```

AST · строки 49–58

```
51 Объявляет — FString InputName;
52 Объявляет — FString Discard;
54 Вызывает InputKey.Split(InputSeparator, &Discard, &InputName, ESearchCase::IgnoreCase, ESearchDir::FromStart)
55 Вызывает InputName.Split(InputSeparator, &InputName, &Discard, ESearchCase::IgnoreCase, ESearchDir::FromStart)
57 Возвращает InputName
```

<a id="sym-414606"></a>

## UInterchangeShaderPortsAPI::IsAnInput

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 60 · function

```
bool UInterchangeShaderPortsAPI::IsAnInput(const FString & AttributeKey)
```

AST · строки 60–67

```
62 Объявляет — TStringBuilder<128> PrefixStringBuilder;
63 Вызывает PrefixStringBuilder.Append(InputPrefix)
64 Вызывает PrefixStringBuilder.Append(InputSeparator)
66 Возвращает AttributeKey.StartsWith(PrefixStringBuilder.ToString())
```

<a id="sym-414607"></a>

## UInterchangeShaderPortsAPI::IsAParameter

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 69 · function

```
bool UInterchangeShaderPortsAPI::IsAParameter(const FString & AttributeKey)
```

AST · строки 69–76

```
71 Объявляет — TStringBuilder<128> StringBuilder;
72 Вызывает StringBuilder.Append(InputSeparator)
73 Вызывает StringBuilder.Append(ParameterSuffix)
75 Возвращает AttributeKey.EndsWith(StringBuilder.ToString())
```

<a id="sym-414608"></a>

## UInterchangeShaderPortsAPI::HasInput

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 78 · function

```
bool UInterchangeShaderPortsAPI::HasInput(const UInterchangeBaseNode * InterchangeNode,const FName & InInputName)
```

AST · строки 78–92

```
80 Объявляет — TArray<FString> InputNames;
81 Вызывает GatherInputs(InterchangeNode, InputNames)
83 Перебор — for (const FString& InputName : InputNames)
85   Если (InputName.Equals(InInputName.ToString(), ESearchCase::IgnoreCase))
87     Возвращает true
91 Возвращает false
```

<a id="sym-414609"></a>

## UInterchangeShaderPortsAPI::HasParameter

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 94 · function

```
bool UInterchangeShaderPortsAPI::HasParameter(const UInterchangeBaseNode * InterchangeNode,const FName & InInputName)
```

AST · строки 94–98

```
96 Объявляет — FString ParameterKey = MakeInputParameterKey(InInputName.ToString());
97 Возвращает InterchangeNode->HasAttribute(UE::Interchange::FAttributeKey(ParameterKey))
```

<a id="sym-414610"></a>

## UInterchangeShaderPortsAPI::GatherInputs

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 100 · function

```
void UInterchangeShaderPortsAPI::GatherInputs(const UInterchangeBaseNode * InterchangeNode,TArray<FString> & OutInputNames)
```

AST · строки 100–112

```
102 Объявляет — TArray< UE::Interchange::FAttributeKey > AttributeKeys;
103 Вызывает InterchangeNode->GetAttributeKeys(AttributeKeys)
105 Перебор — for (const UE::Interchange::FAttributeKey& AttributeKey : AttributeKeys)
107   Если (IsAnInput(AttributeKey.ToString()))
109     Вызывает OutInputNames.Add(MakeInputName(AttributeKey.ToString()))
```

<a id="sym-414611"></a>

## UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 114 · function

```
bool UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(UInterchangeBaseNode * InterchangeNode,const FString & InputName,const FString & ExpressionUid)
```

AST · строки 114–117

```
116 Возвращает InterchangeNode->AddStringAttribute(MakeInputConnectionKey(InputName), ExpressionUid)
```

<a id="sym-414612"></a>

## UInterchangeShaderPortsAPI::DisconnectInput

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 119 · function

```
bool UInterchangeShaderPortsAPI::DisconnectInput(UInterchangeBaseNode * InterchangeNode,const FString & InputName)
```

AST · строки 119–122

```
121 Возвращает InterchangeNode->RemoveAttribute(MakeInputConnectionKey(InputName))
```

<a id="sym-414613"></a>

## UInterchangeShaderPortsAPI::DisconnectInputFromOutputNode

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 124 · function

```
bool UInterchangeShaderPortsAPI::DisconnectInputFromOutputNode(UInterchangeBaseNode * InterchangeNode,const FString & InputName,FString & OutExpressionUid,FString & OutputName)
```

AST · строки 124–131

```
126 Если (GetInputConnection(InterchangeNode, InputName, OutExpressionUid, OutputName))
128   Возвращает DisconnectInput(InterchangeNode, InputName)
130 Возвращает false
```

<a id="sym-414614"></a>

## UInterchangeShaderPortsAPI::ConnectOuputToInputByName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 133 · function

```
bool UInterchangeShaderPortsAPI::ConnectOuputToInputByName(UInterchangeBaseNode * InterchangeNode,const FString & InputName,const FString & ExpressionUid,const FString & OutputName)
```

AST · строки 133–143

```
135 Если (OutputName.IsEmpty())
137   Возвращает ConnectDefaultOuputToInput(InterchangeNode, InputName, ExpressionUid)
139 Иначе
141   Возвращает InterchangeNode->AddStringAttribute(MakeInputConnectionKey(InputName), ExpressionUid + InputSeparator + OutputName)
```

<a id="sym-414615"></a>

## UInterchangeShaderPortsAPI::ConnectOuputToInputByIndex

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 145 · function

```
bool UInterchangeShaderPortsAPI::ConnectOuputToInputByIndex(UInterchangeBaseNode * InterchangeNode,const FString & InputName,const FString & ExpressionUid,int32 OutputIndex)
```

AST · строки 145–155

```
147 Объявляет — TStringBuilder<128> StringBuilder;
148 Вызывает StringBuilder.Append(ExpressionUid)
149 Вызывает StringBuilder.Append(InputSeparator)
150 Вызывает StringBuilder.Append(OutputByIndex)
151 Вызывает StringBuilder.Append(InputSeparator)
152 Вызывает StringBuilder.Append(FString::FromInt(OutputIndex))
154 Возвращает InterchangeNode->AddStringAttribute(MakeInputConnectionKey(InputName), StringBuilder.ToString())
```

<a id="sym-414616"></a>

## UInterchangeShaderPortsAPI::GetInputType

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 157 · function

```
UE::Interchange::EAttributeTypes UInterchangeShaderPortsAPI::GetInputType(const UInterchangeBaseNode * InterchangeNode,const FString & InputName,bool bIsAParameter)
```

AST · строки 157–167

```
159 Если (bIsAParameter)
161   Возвращает InterchangeNode->GetAttributeType(UE::Interchange::FAttributeKey(MakeInputParameterKey(InputName)))
163 Иначе
165   Возвращает InterchangeNode->GetAttributeType(UE::Interchange::FAttributeKey(MakeInputValueKey(InputName)))
```

<a id="sym-414617"></a>

## UInterchangeShaderPortsAPI::GetInputConnection

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 169 · function

```
bool UInterchangeShaderPortsAPI::GetInputConnection(const UInterchangeBaseNode * InterchangeNode,const FString & InputName,FString & OutExpressionUid,FString & OutputName)
```

AST · строки 169–178

```
171 Если (InterchangeNode->GetStringAttribute(MakeInputConnectionKey(InputName), OutExpressionUid))
173   Вызывает OutExpressionUid.Split(InputSeparator, &OutExpressionUid, &OutputName)
174   Возвращает true
177 Возвращает false
```

<a id="sym-414618"></a>

## UInterchangeShaderPortsAPI::GetOutputIndexFromName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 180 · function

```
int32 UInterchangeShaderPortsAPI::GetOutputIndexFromName(const FString & OutputName)
```

AST · строки 180–193

```
182 Если (OutputName.StartsWith(OutputByIndex))
184   Объявляет — FString OutputIndex;
185   Объявляет — FString Discard;
187   Вызывает OutputName.Split(InputSeparator, &Discard, &OutputIndex, ESearchCase::IgnoreCase, ESearchDir::FromStart)
189   Возвращает FCString::Atoi(*OutputIndex)
192 Возвращает INDEX_NONE
```

<a id="sym-414619"></a>

## UInterchangeShaderNode::MakeNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 195 · function

```
FString UInterchangeShaderNode::MakeNodeUid(const FStringView NodeName,const FStringView ParentNodeUid)
```

AST · строки 195–209

```
197 Объявляет — FString ShaderNodeUid = FString(UInterchangeBaseNode::HierarchySeparator) + TEXT("Shaders") + FString(UInterchangeBaseNode::HierarchySeparator);
199 Если (ParentNodeUid.IsEmpty())
201   Обновляет ShaderNodeUid операцией += с NodeName
203 Иначе
205   Обновляет ShaderNodeUid операцией += с ParentNodeUid + FString(UInterchangeBaseNode::HierarchySeparator) + NodeName
208 Возвращает ShaderNodeUid
```

<a id="sym-414620"></a>

## UInterchangeShaderNode::Create

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 211 · function

```
UInterchangeShaderNode * UInterchangeShaderNode::Create(UInterchangeBaseNodeContainer * NodeContainer,const FStringView NodeName,const FStringView ParentNodeUid)
```

AST · строки 211–221

```
213 Вызывает check(NodeContainer)
215 Объявляет — const FString ShaderNodeUid = MakeNodeUid(NodeName, ParentNodeUid);
217 Объявляет — UInterchangeShaderNode* ShaderNode = NewObject< UInterchangeShaderNode >(NodeContainer);
218 Вызывает NodeContainer->SetupNode(ShaderNode, ShaderNodeUid, FString(NodeName), EInterchangeNodeContainerType::TranslatedAsset, FString(ParentNodeUid))
220 Возвращает ShaderNode
```

<a id="sym-414621"></a>

## UInterchangeShaderNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 223 · function

```
FString UInterchangeShaderNode::GetTypeName() const
```

AST · строки 223–227

```
225 Объявляет — const FString TypeName = TEXT("ShaderNode");
226 Возвращает TypeName
```

<a id="sym-414622"></a>

## UInterchangeShaderNode::AddFloatInput

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 229 · function

```
bool UInterchangeShaderNode::AddFloatInput(const FString & InputName,const float & AttributeValue,bool bIsAParameter)
```

AST · строки 229–242

```
231 Объявляет — bool bResult;
232 Если (bIsAParameter)
234   Записывает в bResult значение AddFloatAttribute(UInterchangeShaderPortsAPI::MakeInputParameterKey(InputName), AttributeValue)
236 Иначе
238   Записывает в bResult значение AddFloatAttribute(UInterchangeShaderPortsAPI::MakeInputValueKey(InputName), AttributeValue)
241 Возвращает bResult
```

<a id="sym-414623"></a>

## UInterchangeShaderNode::AddLinearColorInput

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 244 · function

```
bool UInterchangeShaderNode::AddLinearColorInput(const FString & InputName,const FLinearColor & AttributeValue,bool bIsAParameter)
```

AST · строки 244–257

```
246 Объявляет — bool bResult;
247 Если (bIsAParameter)
249   Записывает в bResult значение AddLinearColorAttribute(UInterchangeShaderPortsAPI::MakeInputParameterKey(InputName), AttributeValue)
251 Иначе
253   Записывает в bResult значение AddLinearColorAttribute(UInterchangeShaderPortsAPI::MakeInputValueKey(InputName), AttributeValue)
256 Возвращает bResult
```

<a id="sym-414624"></a>

## UInterchangeShaderNode::AddStringInput

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 259 · function

```
bool UInterchangeShaderNode::AddStringInput(const FString & InputName,const FString & AttributeValue,bool bIsAParameter)
```

AST · строки 259–272

```
261 Объявляет — bool bResult;
262 Если (bIsAParameter)
264   Записывает в bResult значение AddStringAttribute(UInterchangeShaderPortsAPI::MakeInputParameterKey(InputName), AttributeValue)
266 Иначе
268   Записывает в bResult значение AddStringAttribute(UInterchangeShaderPortsAPI::MakeInputValueKey(InputName), AttributeValue)
271 Возвращает bResult
```

<a id="sym-414625"></a>

## UInterchangeShaderNode::GetCustomShaderType

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 274 · function

```
bool UInterchangeShaderNode::GetCustomShaderType(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами ShaderType, FString. Сам вызов записан как отдельная инструкция.

AST · строки 274–277

```
276 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(ShaderType, FString)
```

<a id="sym-414626"></a>

## UInterchangeShaderNode::SetCustomShaderType

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 279 · function

```
bool UInterchangeShaderNode::SetCustomShaderType(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами ShaderType, FString. Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
281 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ShaderType, FString)
```

<a id="sym-414627"></a>

## UInterchangeShaderGraphNode::MakeNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 284 · function

```
FString UInterchangeShaderGraphNode::MakeNodeUid(const FStringView NodeName)
```

AST · строки 284–287

```
286 Возвращает FString(UInterchangeBaseNode::HierarchySeparator) + TEXT("Shaders") + FString(UInterchangeBaseNode::HierarchySeparator) + NodeName
```

<a id="sym-414628"></a>

## UInterchangeShaderGraphNode::Create

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 289 · function

```
UInterchangeShaderGraphNode * UInterchangeShaderGraphNode::Create(UInterchangeBaseNodeContainer * NodeContainer,const FStringView NodeName)
```

AST · строки 289–299

```
291 Вызывает check(NodeContainer)
293 Объявляет — const FString ShaderGraphNodeUid = MakeNodeUid(NodeName);
295 Объявляет — UInterchangeShaderGraphNode* ShaderGraphNode = NewObject< UInterchangeShaderGraphNode >(NodeContainer);
296 Вызывает NodeContainer->SetupNode(ShaderGraphNode, ShaderGraphNodeUid, FString(NodeName), EInterchangeNodeContainerType::TranslatedAsset)
298 Возвращает ShaderGraphNode
```

<a id="sym-414629"></a>

## UInterchangeShaderGraphNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 301 · function

```
FString UInterchangeShaderGraphNode::GetTypeName() const
```

AST · строки 301–305

```
303 Объявляет — const FString TypeName = TEXT("ShaderGraphNode");
304 Возвращает TypeName
```

<a id="sym-414630"></a>

## UInterchangeShaderGraphNode::GetCustomTwoSided

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 307 · function

```
bool UInterchangeShaderGraphNode::GetCustomTwoSided(bool & AttributeValue) const
```

AST с фрагментами · строки 307–310

```
309 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(TwoSided, bool)
309 Операция — ;
```

<a id="sym-414631"></a>

## UInterchangeShaderGraphNode::SetCustomTwoSided

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 312 · function

```
bool UInterchangeShaderGraphNode::SetCustomTwoSided(const bool & AttributeValue)
```

AST с фрагментами · строки 312–315

```
314 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(TwoSided, bool)
314 Операция — ;
```

<a id="sym-414632"></a>

## UInterchangeShaderGraphNode::GetCustomTwoSidedTransmission

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 317 · function

```
bool UInterchangeShaderGraphNode::GetCustomTwoSidedTransmission(bool & AttributeValue) const
```

AST с фрагментами · строки 317–320

```
319 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(TwoSidedTransmission, bool)
319 Операция — ;
```

<a id="sym-414633"></a>

## UInterchangeShaderGraphNode::SetCustomTwoSidedTransmission

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 322 · function

```
bool UInterchangeShaderGraphNode::SetCustomTwoSidedTransmission(const bool & AttributeValue)
```

AST с фрагментами · строки 322–325

```
324 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(TwoSidedTransmission, bool)
324 Операция — ;
```

<a id="sym-414634"></a>

## UInterchangeShaderGraphNode::GetCustomOpacityMaskClipValue

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 327 · function

```
bool UInterchangeShaderGraphNode::GetCustomOpacityMaskClipValue(float & AttributeValue) const
```

AST с фрагментами · строки 327–330

```
329 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(OpacityMaskClipValue, float)
329 Операция — ;
```

<a id="sym-414635"></a>

## UInterchangeShaderGraphNode::SetCustomOpacityMaskClipValue

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 332 · function

```
bool UInterchangeShaderGraphNode::SetCustomOpacityMaskClipValue(const float & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 332–335

```
334 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(OpacityMaskClipValue, float)
334 Операция — ;
```

<a id="sym-414636"></a>

## UInterchangeShaderGraphNode::GetCustomIsAShaderFunction

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 337 · function

```
bool UInterchangeShaderGraphNode::GetCustomIsAShaderFunction(bool & AttributeValue) const
```

AST с фрагментами · строки 337–340

```
339 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(IsAShaderFunction, bool)
339 Операция — ;
```

<a id="sym-414637"></a>

## UInterchangeShaderGraphNode::SetCustomIsAShaderFunction

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 342 · function

```
bool UInterchangeShaderGraphNode::SetCustomIsAShaderFunction(const bool & AttributeValue)
```

AST с фрагментами · строки 342–345

```
344 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(IsAShaderFunction, bool)
344 Операция — ;
```

<a id="sym-414638"></a>

## UInterchangeShaderGraphNode::GetCustomScreenSpaceReflections

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 347 · function

```
bool UInterchangeShaderGraphNode::GetCustomScreenSpaceReflections(bool & AttributeValue) const
```

AST с фрагментами · строки 347–350

```
349 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ScreenSpaceReflections, bool)
349 Операция — ;
```

<a id="sym-414639"></a>

## UInterchangeShaderGraphNode::SetCustomScreenSpaceReflections

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 351 · function

```
bool UInterchangeShaderGraphNode::SetCustomScreenSpaceReflections(const bool & AttributeValue)
```

AST с фрагментами · строки 351–354

```
353 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ScreenSpaceReflections, bool)
353 Операция — ;
```

<a id="sym-414640"></a>

## UInterchangeShaderGraphNode::GetCustomBlendMode

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 356 · function

```
bool UInterchangeShaderGraphNode::GetCustomBlendMode(int & AttributeValue) const
```

AST с фрагментами · строки 356–359

```
358 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(BlendMode, int)
358 Операция — ;
```

<a id="sym-414641"></a>

## UInterchangeShaderGraphNode::SetCustomBlendMode

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 361 · function

```
bool UInterchangeShaderGraphNode::SetCustomBlendMode(int AttributeValue)
```

AST с фрагментами · строки 361–364

```
363 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(BlendMode, int)
363 Операция — ;
```

<a id="sym-414642"></a>

## UInterchangeShaderGraphNode::GetCustomDisplacementCenterMode

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 366 · function

```
bool UInterchangeShaderGraphNode::GetCustomDisplacementCenterMode(float & AttributeValue) const
```

AST с фрагментами · строки 366–369

```
368 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(DisplacementCenter, float)
368 Операция — ;
```

<a id="sym-414643"></a>

## UInterchangeShaderGraphNode::SetCustomDisplacementCenterMode

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 371 · function

```
bool UInterchangeShaderGraphNode::SetCustomDisplacementCenterMode(float AttributeValue)
```

AST с фрагментами · строки 371–374

```
373 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(DisplacementCenter, float)
373 Операция — ;
```

<a id="sym-414644"></a>

## UInterchangeShaderGraphNode::GetCustomDisplacementMagnitude

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 376 · function

```
bool UInterchangeShaderGraphNode::GetCustomDisplacementMagnitude(float & AttributeValue) const
```

AST с фрагментами · строки 376–379

```
378 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(DisplacementMagnitude, float)
378 Операция — ;
```

<a id="sym-414645"></a>

## UInterchangeShaderGraphNode::SetCustomDisplacementMagnitude

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 381 · function

```
bool UInterchangeShaderGraphNode::SetCustomDisplacementMagnitude(float AttributeValue)
```

AST с фрагментами · строки 381–384

```
383 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(DisplacementMagnitude, float)
383 Операция — ;
```

<a id="sym-414646"></a>

## UInterchangeFunctionCallShaderNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 386 · function

```
FString UInterchangeFunctionCallShaderNode::GetTypeName() const
```

AST · строки 386–390

```
388 Объявляет — const FString TypeName = TEXT("FunctionCallShaderNode");
389 Возвращает TypeName
```

<a id="sym-414647"></a>

## UInterchangeFunctionCallShaderNode::GetCustomMaterialFunction

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 392 · function

```
bool UInterchangeFunctionCallShaderNode::GetCustomMaterialFunction(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами MaterialFunction, FString. Сам вызов записан как отдельная инструкция.

AST · строки 392–395

```
394 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(MaterialFunction, FString)
```

<a id="sym-414648"></a>

## UInterchangeFunctionCallShaderNode::SetCustomMaterialFunction

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeShaderGraphNode.cpp, строка 397 · function

```
bool UInterchangeFunctionCallShaderNode::SetCustomMaterialFunction(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами MaterialFunction, FString. Сам вызов записан как отдельная инструкция.

AST · строки 397–400

```
399 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(MaterialFunction, FString)
```

<a id="sym-414649"></a>

## UInterchangeSpecularProfileNode::MakeNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSpecularProfileNode.cpp, строка 8 · function

```
FString UInterchangeSpecularProfileNode::MakeNodeUid(const FStringView & NodeName)
```

AST · строки 8–11

```
10 Возвращает FString(UInterchangeBaseNode::HierarchySeparator) + TEXT("SpecularProfile") + FString(UInterchangeBaseNode::HierarchySeparator) + NodeName
```

<a id="sym-414650"></a>

## UInterchangeSpecularProfileNode::Create

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSpecularProfileNode.cpp, строка 13 · function

```
UInterchangeSpecularProfileNode * UInterchangeSpecularProfileNode::Create(UInterchangeBaseNodeContainer * NodeContainer,const FStringView & NodeName)
```

AST · строки 13–23

```
15 Вызывает check(NodeContainer)
17 Объявляет — const FString SpecularProfileNodeUid = MakeNodeUid(NodeName);
19 Объявляет — UInterchangeSpecularProfileNode* SpecularProfileNode = NewObject<UInterchangeSpecularProfileNode>(NodeContainer);
20 Вызывает NodeContainer->SetupNode(SpecularProfileNode, SpecularProfileNodeUid, FString{ NodeName }, EInterchangeNodeContainerType::TranslatedAsset)
22 Возвращает SpecularProfileNode
```

<a id="sym-414651"></a>

## UInterchangeSpecularProfileNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSpecularProfileNode.cpp, строка 25 · function

```
FString UInterchangeSpecularProfileNode::GetTypeName() const
```

Возвращает результат TEXT с аргументами "SpecularProfileNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает TEXT("SpecularProfileNode")
```

<a id="sym-414652"></a>

## UInterchangeSpecularProfileNode::SetCustomFormat

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSpecularProfileNode.cpp, строка 30 · function

```
bool UInterchangeSpecularProfileNode::SetCustomFormat(uint8 AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами Format, uint8. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(Format, uint8)
```

<a id="sym-414653"></a>

## UInterchangeSpecularProfileNode::GetCustomFormat

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSpecularProfileNode.cpp, строка 35 · function

```
bool UInterchangeSpecularProfileNode::GetCustomFormat(uint8 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами Format, uint8. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(Format, uint8)
```

<a id="sym-414654"></a>

## UInterchangeSpecularProfileNode::GetCustomTexture

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSpecularProfileNode.cpp, строка 40 · function

```
bool UInterchangeSpecularProfileNode::GetCustomTexture(FString & AttributeValue) const
```

Текст тела в диапазоне Ctags · строки 40–43

```
42 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_GETTER(Texture, FString)
```

<a id="sym-414655"></a>

## UInterchangeSpecularProfileNode::SetCustomTexture

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeSpecularProfileNode.cpp, строка 45 · function

```
bool UInterchangeSpecularProfileNode::SetCustomTexture(const FString & AttributeValue)
```

Текст тела в диапазоне Ctags · строки 45–48

```
47 Строка реализации — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(Texture, FString)
```

<a id="sym-414656"></a>

## UInterchangeTexture2DNode::MakeNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeTexture2DNode.cpp, строка 8 · function

```
FString UInterchangeTexture2DNode::MakeNodeUid(const FStringView NodeName)
```

Возвращает результат UInterchangeTextureNode::MakeNodeUid с аргументами NodeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает UInterchangeTextureNode::MakeNodeUid(NodeName)
```

<a id="sym-414657"></a>

## UInterchangeTexture2DNode::Create

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeTexture2DNode.cpp, строка 13 · function

```
UInterchangeTexture2DNode * UInterchangeTexture2DNode::Create(UInterchangeBaseNodeContainer * NodeContainer,const FString & TextureNodeUid,const FString & TextureNodeName)
```

AST · строки 13–19

```
15 Объявляет — UInterchangeTexture2DNode* TextureNode = NewObject< UInterchangeTexture2DNode >(NodeContainer);
16 Вызывает NodeContainer->SetupNode(TextureNode, TextureNodeUid, TextureNodeName, EInterchangeNodeContainerType::TranslatedAsset)
18 Возвращает TextureNode
```

<a id="sym-414658"></a>

## UInterchangeTextureBlurNode::MakeNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeTextureBlurNode.cpp, строка 8 · function

```
FString UInterchangeTextureBlurNode::MakeNodeUid(const FStringView NodeName)
```

Возвращает результат UInterchangeTextureNode::MakeNodeUid с аргументами NodeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает UInterchangeTextureNode::MakeNodeUid(NodeName)
```

<a id="sym-414659"></a>

## UInterchangeTextureBlurNode::Create

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeTextureBlurNode.cpp, строка 13 · function

```
UInterchangeTextureBlurNode * UInterchangeTextureBlurNode::Create(UInterchangeBaseNodeContainer * NodeContainer,const FStringView TextureNodeName)
```

AST · строки 13–21

```
15 Объявляет — UInterchangeTextureBlurNode* TextureNode = NewObject<UInterchangeTextureBlurNode>(NodeContainer);
16 Объявляет — const FString TextureNodeUid = UInterchangeTextureNode::MakeNodeUid(TextureNodeName);
18 Вызывает NodeContainer->SetupNode(TextureNode, TextureNodeUid, FString(TextureNodeName), EInterchangeNodeContainerType::TranslatedAsset)
20 Возвращает TextureNode
```

<a id="sym-414660"></a>

## UInterchangeTextureNode::ExtractNodeUidAndNameFromFilePath

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeTextureNode.cpp, строка 9 · function

```
bool UInterchangeTextureNode::ExtractNodeUidAndNameFromFilePath(const FStringView TextureFilePath,FString & OutNodeUid,FString & OutNodeName)
```

AST · строки 9–24

```
11 Если (TextureFilePath.IsEmpty())
13   Возвращает false
16 Объявляет — FString NormalizeFilePath = FString(TextureFilePath);
17 Вызывает FPaths::NormalizeFilename(NormalizeFilePath)
19 Записывает в OutNodeName значение FPaths::GetBaseFilename(NormalizeFilePath)
20 Объявляет — const FString HashString = FMD5::HashAnsiString(*NormalizeFilePath).Left(6);
21 Записывает в OutNodeUid значение MakeNodeUid(OutNodeName + "_" + HashString)
23 Возвращает true
```

<a id="sym-414661"></a>

## UInterchangeSceneVariantSetsNode::UInterchangeSceneVariantSetsNode

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVariantSetNode.cpp, строка 9 · function

```
UInterchangeSceneVariantSetsNode::UInterchangeSceneVariantSetsNode()
```

AST · строки 9–12

```
11 Вызывает CustomVariantSetUids.Initialize(Attributes, TEXT("VariantSetUids"))
```

<a id="sym-414662"></a>

## UInterchangeSceneVariantSetsNode::GetCustomVariantSetUidCount

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVariantSetNode.cpp, строка 14 · function

```
int32 UInterchangeSceneVariantSetsNode::GetCustomVariantSetUidCount() const
```

Возвращает результат CustomVariantSetUids.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает CustomVariantSetUids.GetCount()
```

<a id="sym-414663"></a>

## UInterchangeSceneVariantSetsNode::GetCustomVariantSetUids

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVariantSetNode.cpp, строка 19 · function

```
void UInterchangeSceneVariantSetsNode::GetCustomVariantSetUids(TArray<FString> & OutVariantSetUids) const
```

Передаёт управление CustomVariantSetUids.GetItems с аргументами OutVariantSetUids. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает CustomVariantSetUids.GetItems(OutVariantSetUids)
```

<a id="sym-414664"></a>

## UInterchangeSceneVariantSetsNode::GetCustomVariantSetUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVariantSetNode.cpp, строка 24 · function

```
void UInterchangeSceneVariantSetsNode::GetCustomVariantSetUid(const int32 Index,FString & OutVariantSetUid) const
```

Передаёт управление CustomVariantSetUids.GetItem с аргументами Index, OutVariantSetUid. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает CustomVariantSetUids.GetItem(Index, OutVariantSetUid)
```

<a id="sym-414665"></a>

## UInterchangeSceneVariantSetsNode::AddCustomVariantSetUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVariantSetNode.cpp, строка 29 · function

```
bool UInterchangeSceneVariantSetsNode::AddCustomVariantSetUid(const FString & VariantSetUid)
```

Возвращает результат CustomVariantSetUids.AddItem с аргументами VariantSetUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает CustomVariantSetUids.AddItem(VariantSetUid)
```

<a id="sym-414666"></a>

## UInterchangeSceneVariantSetsNode::RemoveCustomVariantSetUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVariantSetNode.cpp, строка 34 · function

```
bool UInterchangeSceneVariantSetsNode::RemoveCustomVariantSetUid(const FString & VariantSetUid)
```

Возвращает результат CustomVariantSetUids.RemoveItem с аргументами VariantSetUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает CustomVariantSetUids.RemoveItem(VariantSetUid)
```

<a id="sym-414667"></a>

## UInterchangeVariantSetNode::UInterchangeVariantSetNode

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVariantSetNode.cpp, строка 41 · function

```
UInterchangeVariantSetNode::UInterchangeVariantSetNode()
```

AST · строки 41–44

```
43 Вызывает CustomDependencyUids.Initialize(Attributes, TEXT("DependencyUids"))
```

<a id="sym-414668"></a>

## UInterchangeVariantSetNode::GetCustomDisplayText

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVariantSetNode.cpp, строка 46 · function

```
bool UInterchangeVariantSetNode::GetCustomDisplayText(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами DisplayText, FString. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(DisplayText, FString)
```

<a id="sym-414669"></a>

## UInterchangeVariantSetNode::SetCustomDisplayText

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVariantSetNode.cpp, строка 51 · function

```
bool UInterchangeVariantSetNode::SetCustomDisplayText(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами DisplayText, FString. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(DisplayText, FString)
```

<a id="sym-414670"></a>

## UInterchangeVariantSetNode::GetCustomVariantsPayloadKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVariantSetNode.cpp, строка 56 · function

```
bool UInterchangeVariantSetNode::GetCustomVariantsPayloadKey(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами VariantsPayload, FString. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(VariantsPayload, FString)
```

<a id="sym-414671"></a>

## UInterchangeVariantSetNode::SetCustomVariantsPayloadKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVariantSetNode.cpp, строка 61 · function

```
bool UInterchangeVariantSetNode::SetCustomVariantsPayloadKey(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами VariantsPayload, FString. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(VariantsPayload, FString)
```

<a id="sym-414672"></a>

## UInterchangeVariantSetNode::GetCustomDependencyUidCount

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVariantSetNode.cpp, строка 66 · function

```
int32 UInterchangeVariantSetNode::GetCustomDependencyUidCount() const
```

Возвращает результат CustomDependencyUids.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает CustomDependencyUids.GetCount()
```

<a id="sym-414673"></a>

## UInterchangeVariantSetNode::GetCustomDependencyUids

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVariantSetNode.cpp, строка 71 · function

```
void UInterchangeVariantSetNode::GetCustomDependencyUids(TArray<FString> & OutDependencyUids) const
```

Передаёт управление CustomDependencyUids.GetItems с аргументами OutDependencyUids. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает CustomDependencyUids.GetItems(OutDependencyUids)
```

<a id="sym-414674"></a>

## UInterchangeVariantSetNode::GetCustomDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVariantSetNode.cpp, строка 76 · function

```
void UInterchangeVariantSetNode::GetCustomDependencyUid(const int32 Index,FString & OutDependencyUid) const
```

Передаёт управление CustomDependencyUids.GetItem с аргументами Index, OutDependencyUid. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает CustomDependencyUids.GetItem(Index, OutDependencyUid)
```

<a id="sym-414675"></a>

## UInterchangeVariantSetNode::AddCustomDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVariantSetNode.cpp, строка 81 · function

```
bool UInterchangeVariantSetNode::AddCustomDependencyUid(const FString & DependencyUid)
```

Возвращает результат CustomDependencyUids.AddItem с аргументами DependencyUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает CustomDependencyUids.AddItem(DependencyUid)
```

<a id="sym-414676"></a>

## UInterchangeVariantSetNode::RemoveCustomDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVariantSetNode.cpp, строка 86 · function

```
bool UInterchangeVariantSetNode::RemoveCustomDependencyUid(const FString & DependencyUid)
```

Возвращает результат CustomDependencyUids.RemoveItem с аргументами DependencyUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает CustomDependencyUids.RemoveItem(DependencyUid)
```

<a id="sym-414677"></a>

## UE::Interchange::FInterchangeVolumeNodeStaticData::GetCustomGridDependeciesBaseKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 9 · function

```
const FAttributeKey & UE::Interchange::FInterchangeVolumeNodeStaticData::GetCustomGridDependeciesBaseKey()
```

Границы Ctags · строки 9–13

```
11 Объявляет — static FAttributeKey AttributeKey(TEXT("__GridDependencies__"));
12 Возвращает AttributeKey
```

<a id="sym-414678"></a>

## UE::Interchange::FInterchangeVolumeNodeStaticData::GetCustomFrameIndicesInAnimationBaseKey

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 15 · function

```
const FAttributeKey & UE::Interchange::FInterchangeVolumeNodeStaticData::GetCustomFrameIndicesInAnimationBaseKey()
```

Границы Ctags · строки 15–19

```
17 Объявляет — static FAttributeKey AttributeKey(TEXT("__FrameIndexInAnimation__"));
18 Возвращает AttributeKey
```

<a id="sym-414679"></a>

## UInterchangeVolumeNode::UInterchangeVolumeNode

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 22 · function

```
UInterchangeVolumeNode::UInterchangeVolumeNode()
```

AST · строки 22–30

```
24 Вызывает GridDependencies.Initialize(Attributes, UE::Interchange::FInterchangeVolumeNodeStaticData::GetCustomGridDependeciesBaseKey().ToString())
26 Вызывает IndexInVolumeAnimation.Initialize( Attributes, UE::Interchange::FInterchangeVolumeNodeStaticData::GetCustomFrameIndicesInAnimationBaseKey().ToString() )
```

<a id="sym-414680"></a>

## UInterchangeVolumeNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 32 · function

```
FString UInterchangeVolumeNode::GetTypeName() const
```

Возвращает результат TEXT с аргументами "Volume". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает TEXT("Volume")
```

<a id="sym-414681"></a>

## UInterchangeVolumeNode::GetCustomFileName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 37 · function

```
bool UInterchangeVolumeNode::GetCustomFileName(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами FileName, FString. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(FileName, FString)
```

<a id="sym-414682"></a>

## UInterchangeVolumeNode::SetCustomFileName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 42 · function

```
bool UInterchangeVolumeNode::SetCustomFileName(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами FileName, FString. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(FileName, FString)
```

<a id="sym-414683"></a>

## UInterchangeVolumeNode::GetCustomGridDependeciesCount

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 47 · function

```
int32 UInterchangeVolumeNode::GetCustomGridDependeciesCount() const
```

Возвращает результат GridDependencies.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает GridDependencies.GetCount()
```

<a id="sym-414684"></a>

## UInterchangeVolumeNode::GetCustomGridDependecies

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 52 · function

```
void UInterchangeVolumeNode::GetCustomGridDependecies(TArray<FString> & OutDependencies) const
```

Передаёт управление GridDependencies.GetItems с аргументами OutDependencies. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает GridDependencies.GetItems(OutDependencies)
```

<a id="sym-414685"></a>

## UInterchangeVolumeNode::GetCustomGridDependency

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 57 · function

```
void UInterchangeVolumeNode::GetCustomGridDependency(const int32 Index,FString & OutDependency) const
```

Передаёт управление GridDependencies.GetItem с аргументами Index, OutDependency. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает GridDependencies.GetItem(Index, OutDependency)
```

<a id="sym-414686"></a>

## UInterchangeVolumeNode::AddCustomGridDependency

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 62 · function

```
bool UInterchangeVolumeNode::AddCustomGridDependency(const FString & DependencyUid)
```

Возвращает результат GridDependencies.AddItem с аргументами DependencyUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает GridDependencies.AddItem(DependencyUid)
```

<a id="sym-414687"></a>

## UInterchangeVolumeNode::RemoveCustomGridDependency

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 67 · function

```
bool UInterchangeVolumeNode::RemoveCustomGridDependency(const FString & DependencyUid)
```

Возвращает результат GridDependencies.RemoveItem с аргументами DependencyUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает GridDependencies.RemoveItem(DependencyUid)
```

<a id="sym-414688"></a>

## UInterchangeVolumeNode::GetCustomAnimationID

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 72 · function

```
bool UInterchangeVolumeNode::GetCustomAnimationID(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами AnimationID, FString. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(AnimationID, FString)
```

<a id="sym-414689"></a>

## UInterchangeVolumeNode::SetCustomAnimationID

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 77 · function

```
bool UInterchangeVolumeNode::SetCustomAnimationID(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами AnimationID, FString. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(AnimationID, FString)
```

<a id="sym-414690"></a>

## UInterchangeVolumeNode::GetCustomFrameIndicesInAnimation

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 82 · function

```
void UInterchangeVolumeNode::GetCustomFrameIndicesInAnimation(TArray<int32> & OutVolumeIndices) const
```

Передаёт управление IndexInVolumeAnimation.GetItems с аргументами OutVolumeIndices. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает IndexInVolumeAnimation.GetItems(OutVolumeIndices)
```

<a id="sym-414691"></a>

## UInterchangeVolumeNode::GetCustomFrameIndexInAnimation

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 87 · function

```
void UInterchangeVolumeNode::GetCustomFrameIndexInAnimation(int32 IndexIndex,int32 & OutIndex) const
```

Передаёт управление IndexInVolumeAnimation.GetItem с аргументами IndexIndex, OutIndex. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает IndexInVolumeAnimation.GetItem(IndexIndex, OutIndex)
```

<a id="sym-414692"></a>

## UInterchangeVolumeNode::AddCustomFrameIndexInAnimation

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 92 · function

```
bool UInterchangeVolumeNode::AddCustomFrameIndexInAnimation(int32 Index)
```

Возвращает результат IndexInVolumeAnimation.AddItem с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает IndexInVolumeAnimation.AddItem(Index)
```

<a id="sym-414693"></a>

## UInterchangeVolumeNode::RemoveCustomFrameIndexInAnimation

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 97 · function

```
bool UInterchangeVolumeNode::RemoveCustomFrameIndexInAnimation(int32 FrameIndex)
```

Возвращает результат IndexInVolumeAnimation.RemoveItem с аргументами FrameIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает IndexInVolumeAnimation.RemoveItem(FrameIndex)
```

<a id="sym-414694"></a>

## UInterchangeVolumeGridNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 102 · function

```
FString UInterchangeVolumeGridNode::GetTypeName() const
```

Возвращает результат TEXT с аргументами "VolumeGrid". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает TEXT("VolumeGrid")
```

<a id="sym-414695"></a>

## UInterchangeVolumeGridNode::GetCustomElementType

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 107 · function

```
bool UInterchangeVolumeGridNode::GetCustomElementType(EVolumeGridElementType & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами ElementType, EVolumeGridElementType. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(ElementType, EVolumeGridElementType)
```

<a id="sym-414696"></a>

## UInterchangeVolumeGridNode::SetCustomElementType

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 112 · function

```
bool UInterchangeVolumeGridNode::SetCustomElementType(const EVolumeGridElementType & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами ElementType, EVolumeGridElementType. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ElementType, EVolumeGridElementType)
```

<a id="sym-414697"></a>

## UInterchangeVolumeGridNode::GetCustomNumComponents

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 117 · function

```
bool UInterchangeVolumeGridNode::GetCustomNumComponents(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами NumComponents, int32. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(NumComponents, int32)
```

<a id="sym-414698"></a>

## UInterchangeVolumeGridNode::SetCustomNumComponents

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 122 · function

```
bool UInterchangeVolumeGridNode::SetCustomNumComponents(const int32 & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами NumComponents, int32. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(NumComponents, int32)
```

<a id="sym-414699"></a>

## UInterchangeVolumeGridNode::GetCustomGridTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 127 · function

```
bool UInterchangeVolumeGridNode::GetCustomGridTransform(FTransform & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами GridTransform, FTransform. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(GridTransform, FTransform)
```

<a id="sym-414700"></a>

## UInterchangeVolumeGridNode::SetCustomGridTransform

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 132 · function

```
bool UInterchangeVolumeGridNode::SetCustomGridTransform(const FTransform & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами GridTransform, FTransform. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(GridTransform, FTransform)
```

<a id="sym-414701"></a>

## UInterchangeVolumeGridNode::GetCustomGridActiveAABBMin

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 137 · function

```
bool UInterchangeVolumeGridNode::GetCustomGridActiveAABBMin(FIntVector & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами GridActiveAABBMin, FIntVector. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(GridActiveAABBMin, FIntVector)
```

<a id="sym-414702"></a>

## UInterchangeVolumeGridNode::SetCustomGridActiveAABBMin

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 142 · function

```
bool UInterchangeVolumeGridNode::SetCustomGridActiveAABBMin(const FIntVector & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами GridActiveAABBMin, FIntVector. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(GridActiveAABBMin, FIntVector)
```

<a id="sym-414703"></a>

## UInterchangeVolumeGridNode::GetCustomGridActiveAABBMax

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 147 · function

```
bool UInterchangeVolumeGridNode::GetCustomGridActiveAABBMax(FIntVector & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами GridActiveAABBMin, FIntVector. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(GridActiveAABBMin, FIntVector)
```

<a id="sym-414704"></a>

## UInterchangeVolumeGridNode::SetCustomGridActiveAABBMax

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 152 · function

```
bool UInterchangeVolumeGridNode::SetCustomGridActiveAABBMax(const FIntVector & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами GridActiveAABBMax, FIntVector. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(GridActiveAABBMax, FIntVector)
```

<a id="sym-414705"></a>

## UInterchangeVolumeGridNode::GetCustomGridActiveDimensions

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 157 · function

```
bool UInterchangeVolumeGridNode::GetCustomGridActiveDimensions(FIntVector & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами GridActiveDim, FIntVector. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(GridActiveDim, FIntVector)
```

<a id="sym-414706"></a>

## UInterchangeVolumeGridNode::SetCustomGridActiveDimensions

Plugins/Interchange/Runtime/Source/Nodes/Private/InterchangeVolumeNode.cpp, строка 162 · function

```
bool UInterchangeVolumeGridNode::SetCustomGridActiveDimensions(const FIntVector & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами GridActiveDim, FIntVector. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(GridActiveDim, FIntVector)
```

<a id="sym-414707"></a>

## FInterchangeAnimationPayLoadKey::FInterchangeAnimationPayLoadKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 45 · function

```
FInterchangeAnimationPayLoadKey::FInterchangeAnimationPayLoadKey()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-414708"></a>

## FInterchangeAnimationPayLoadKey::FInterchangeAnimationPayLoadKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 47 · function

```
FInterchangeAnimationPayLoadKey::FInterchangeAnimationPayLoadKey(const FString & InUniqueId,const EInterchangeAnimationPayLoadType & InType)
```

AST · строки 47–51

```
48 Инициализирует — : UniqueId(InUniqueId) , Type(InType)
50 Пустое тело функции.
```

<a id="sym-414709"></a>

## FInterchangeAnimationPayLoadKey::operator ==

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 53 · function

```
bool FInterchangeAnimationPayLoadKey::operator ==(const FInterchangeAnimationPayLoadKey & Other) const
```

AST · строки 53–56

```
55 Возвращает UniqueId.Equals(Other.UniqueId) && Type == Other.Type
```

<a id="sym-414710"></a>

## GetTypeHash

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 58 · function

```
uint32 GetTypeHash(const FInterchangeAnimationPayLoadKey & InterchangeAnimationPayLoadKey)
```

AST · строки 58–61

```
60 Возвращает GetTypeHash(InterchangeAnimationPayLoadKey.UniqueId + FString::FromInt(static_cast<int32>(InterchangeAnimationPayLoadKey.Type)))
```

<a id="sym-414711"></a>

## UE::Interchange::FAnimationStaticData::AnimationPayLoadUidKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 72 · prototype

```
UE_API const FAttributeKey & UE::Interchange::FAnimationStaticData::AnimationPayLoadUidKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414228)

<a id="sym-414712"></a>

## UE::Interchange::FAnimationStaticData::AnimationPayLoadTypeKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 73 · prototype

```
UE_API const FAttributeKey & UE::Interchange::FAnimationStaticData::AnimationPayLoadTypeKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414229)

<a id="sym-414713"></a>

## UE::Interchange::FAnimationStaticData::MorphTargetAnimationPayLoadUidKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 74 · prototype

```
UE_API const FAttributeKey & UE::Interchange::FAnimationStaticData::MorphTargetAnimationPayLoadUidKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414230)

<a id="sym-414714"></a>

## UE::Interchange::FAnimationStaticData::MorphTargetAnimationPayLoadTypeKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 75 · prototype

```
UE_API const FAttributeKey & UE::Interchange::FAnimationStaticData::MorphTargetAnimationPayLoadTypeKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414231)

<a id="sym-414715"></a>

## UE::Interchange::Animation::ConvertSampleRateToFrameRate

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 80 · prototype

```
UE_API FFrameRate UE::Interchange::Animation::ConvertSampleRateToFrameRate(double SampleRate)
```

[Разбор связанной реализации](symbols-0415.md#sym-414232)

<a id="sym-414716"></a>

## UInterchangeAnimationTrackSetNode::UInterchangeAnimationTrackSetNode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 116 · prototype

```
UE_API UInterchangeAnimationTrackSetNode::UInterchangeAnimationTrackSetNode()
```

[Разбор связанной реализации](symbols-0415.md#sym-414233)

<a id="sym-414717"></a>

## UInterchangeAnimationTrackSetNode::StaticAssetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 119 · function

```
FStringView UInterchangeAnimationTrackSetNode::StaticAssetTypeName()
```

Возвращает результат TEXT с аргументами "AnimationTrackSet". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает TEXT("AnimationTrackSet")
```

<a id="sym-414718"></a>

## UInterchangeAnimationTrackSetNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 127 · function

```
FString UInterchangeAnimationTrackSetNode::GetTypeName() const
```

AST · строки 127–131

```
129 Объявляет — const FString TypeName = TEXT("AnimationTrackSetNode");
130 Возвращает TypeName
```

<a id="sym-414719"></a>

## UInterchangeAnimationTrackSetNode::GetCustomAnimationTrackUidCount

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 137 · prototype

```
UE_API int32 UInterchangeAnimationTrackSetNode::GetCustomAnimationTrackUidCount() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414234)

Комментарий исходника

```
Retrieve the number of track dependencies for this object.
```

<a id="sym-414720"></a>

## UInterchangeAnimationTrackSetNode::GetCustomAnimationTrackUids

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 143 · prototype

```
UE_API void UInterchangeAnimationTrackSetNode::GetCustomAnimationTrackUids(TArray<FString> & OutAnimationTrackUids) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414235)

Комментарий исходника

```
Retrieve the track dependency for this object.
```

<a id="sym-414721"></a>

## UInterchangeAnimationTrackSetNode::GetCustomAnimationTrackUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 149 · prototype

```
UE_API void UInterchangeAnimationTrackSetNode::GetCustomAnimationTrackUid(const int32 Index,FString & OutAnimationTrackUid) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414236)

Комментарий исходника

```
Retrieve one track dependency for this object.
```

<a id="sym-414722"></a>

## UInterchangeAnimationTrackSetNode::AddCustomAnimationTrackUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 155 · prototype

```
UE_API bool UInterchangeAnimationTrackSetNode::AddCustomAnimationTrackUid(const FString & AnimationTrackUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414237)

Комментарий исходника

```
Add one track dependency to this object.
```

<a id="sym-414723"></a>

## UInterchangeAnimationTrackSetNode::RemoveCustomAnimationTrackUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 161 · prototype

```
UE_API bool UInterchangeAnimationTrackSetNode::RemoveCustomAnimationTrackUid(const FString & AnimationTrackUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414238)

Комментарий исходника

```
Remove one track dependency from this object.
```

<a id="sym-414724"></a>

## UInterchangeAnimationTrackSetNode::SetCustomFrameRate

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 167 · prototype

```
UE_API bool UInterchangeAnimationTrackSetNode::SetCustomFrameRate(const float & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414240)

Комментарий исходника

```
Set the frame rate for the animations in the level sequence.
```

<a id="sym-414725"></a>

## UInterchangeAnimationTrackSetNode::GetCustomFrameRate

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 173 · prototype

```
UE_API bool UInterchangeAnimationTrackSetNode::GetCustomFrameRate(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414239)

Комментарий исходника

```
Get the frame rate for the animations in the level sequence.
```

<a id="sym-414726"></a>

## UInterchangeAnimationTrackBaseNode::StaticAssetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 190 · function

```
FStringView UInterchangeAnimationTrackBaseNode::StaticAssetTypeName()
```

Возвращает результат TEXT с аргументами "AnimationTrackBaseNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает TEXT("AnimationTrackBaseNode")
```

<a id="sym-414727"></a>

## UInterchangeAnimationTrackBaseNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 198 · function

```
FString UInterchangeAnimationTrackBaseNode::GetTypeName() const
```

AST · строки 198–202

```
200 Объявляет — const FString TypeName = TEXT("AnimationTrackBaseNode");
201 Возвращает TypeName
```

<a id="sym-414728"></a>

## UInterchangeAnimationTrackBaseNode::SetCustomCompletionMode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 208 · prototype

```
UE_API bool UInterchangeAnimationTrackBaseNode::SetCustomCompletionMode(const int32 & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414242)

Комментарий исходника

```
Set how the actor's animated property should behave once its animation completes.
```

<a id="sym-414729"></a>

## UInterchangeAnimationTrackBaseNode::GetCustomCompletionMode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 215 · prototype

```
UE_API bool UInterchangeAnimationTrackBaseNode::GetCustomCompletionMode(int32 & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414241)

Комментарий исходника

```
Get how the actor's animated property behaves once this animation is complete.
The output value will be clamped to the range of values defined in EInterchangeAimationCompletionMode.
```

<a id="sym-414730"></a>

## UInterchangeAnimationTrackSetInstanceNode::StaticAssetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 230 · function

```
FStringView UInterchangeAnimationTrackSetInstanceNode::StaticAssetTypeName()
```

Возвращает результат TEXT с аргументами "AnimationTrackSetInstanceNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает TEXT("AnimationTrackSetInstanceNode")
```

<a id="sym-414731"></a>

## UInterchangeAnimationTrackSetInstanceNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 238 · function

```
FString UInterchangeAnimationTrackSetInstanceNode::GetTypeName() const
```

AST · строки 238–242

```
240 Объявляет — const FString TypeName = TEXT("AnimationTrackSetInstanceNode");
241 Возвращает TypeName
```

<a id="sym-414732"></a>

## UInterchangeAnimationTrackSetInstanceNode::SetCustomTimeScale

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 248 · prototype

```
UE_API bool UInterchangeAnimationTrackSetInstanceNode::SetCustomTimeScale(const float & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414253)

Комментарий исходника

```
Set the time scale used for the level sequence instance.
```

<a id="sym-414733"></a>

## UInterchangeAnimationTrackSetInstanceNode::GetCustomTimeScale

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 254 · prototype

```
UE_API bool UInterchangeAnimationTrackSetInstanceNode::GetCustomTimeScale(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414254)

Комментарий исходника

```
Get the time scale used for the level sequence instance.
```

<a id="sym-414734"></a>

## UInterchangeAnimationTrackSetInstanceNode::SetCustomDuration

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 260 · prototype

```
UE_API bool UInterchangeAnimationTrackSetInstanceNode::SetCustomDuration(const int32 & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414255)

Комментарий исходника

```
Set the level sequence instance duration in number of frames.
```

<a id="sym-414735"></a>

## UInterchangeAnimationTrackSetInstanceNode::GetCustomDuration

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 266 · prototype

```
UE_API bool UInterchangeAnimationTrackSetInstanceNode::GetCustomDuration(int32 & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414256)

Комментарий исходника

```
Get the level sequence instance duration in number of frames.
```

<a id="sym-414736"></a>

## UInterchangeAnimationTrackSetInstanceNode::SetCustomStartFrame

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 272 · prototype

```
UE_API bool UInterchangeAnimationTrackSetInstanceNode::SetCustomStartFrame(const int32 & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414257)

Комментарий исходника

```
Set the frame where the level sequence instance starts.
```

<a id="sym-414737"></a>

## UInterchangeAnimationTrackSetInstanceNode::GetCustomStartFrame

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 278 · prototype

```
UE_API bool UInterchangeAnimationTrackSetInstanceNode::GetCustomStartFrame(int32 & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414258)

Комментарий исходника

```
Get the frame where the level sequence instance starts.
```

<a id="sym-414738"></a>

## UInterchangeAnimationTrackSetInstanceNode::SetCustomTrackSetDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 284 · prototype

```
UE_API bool UInterchangeAnimationTrackSetInstanceNode::SetCustomTrackSetDependencyUid(const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414259)

Комментарий исходника

```
Set the unique id of the level sequence this instance references.
```

<a id="sym-414739"></a>

## UInterchangeAnimationTrackSetInstanceNode::GetCustomTrackSetDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 290 · prototype

```
UE_API bool UInterchangeAnimationTrackSetInstanceNode::GetCustomTrackSetDependencyUid(FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414260)

Комментарий исходника

```
Get the unique id of the level sequence this instance references.
```

<a id="sym-414740"></a>

## UInterchangeAnimationTrackNode::StaticAssetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 309 · function

```
FStringView UInterchangeAnimationTrackNode::StaticAssetTypeName()
```

Возвращает результат TEXT с аргументами "AnimationTrack". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает TEXT("AnimationTrack")
```

<a id="sym-414741"></a>

## UInterchangeAnimationTrackNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 317 · function

```
FString UInterchangeAnimationTrackNode::GetTypeName() const
```

AST · строки 317–321

```
319 Объявляет — const FString TypeName = TEXT("AnimationTrackNode");
320 Возвращает TypeName
```

<a id="sym-414742"></a>

## UInterchangeAnimationTrackNode::SetCustomActorDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 327 · prototype

```
UE_API bool UInterchangeAnimationTrackNode::SetCustomActorDependencyUid(const FString & DependencyUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414244)

Комментарий исходника

```
Set the actor dependency to this object.
```

<a id="sym-414743"></a>

## UInterchangeAnimationTrackNode::GetCustomActorDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 333 · prototype

```
UE_API bool UInterchangeAnimationTrackNode::GetCustomActorDependencyUid(FString & DependencyUid) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414243)

Комментарий исходника

```
Get the actor dependency to this object.
```

<a id="sym-414744"></a>

## UInterchangeAnimationTrackNode::SetCustomPropertyTrack

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 336 · prototype

```
UE_API bool UInterchangeAnimationTrackNode::SetCustomPropertyTrack(const FName & PropertyTrack)
```

[Разбор связанной реализации](symbols-0415.md#sym-414250)

<a id="sym-414745"></a>

## UInterchangeAnimationTrackNode::GetCustomPropertyTrack

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 339 · prototype

```
UE_API bool UInterchangeAnimationTrackNode::GetCustomPropertyTrack(FName & PropertyTrack) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414249)

<a id="sym-414746"></a>

## UInterchangeAnimationTrackNode::SetCustomPropertyTrack

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 345 · prototype

```
UE_API bool UInterchangeAnimationTrackNode::SetCustomPropertyTrack(EInterchangePropertyTracks PropertyTrack)
```

[Разбор связанной реализации](symbols-0415.md#sym-414251)

Комментарий исходника

```
Set the property animated by this track.
```

<a id="sym-414747"></a>

## UInterchangeAnimationTrackNode::GetCustomPropertyTrack

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 351 · prototype

```
UE_API bool UInterchangeAnimationTrackNode::GetCustomPropertyTrack(EInterchangePropertyTracks & PropertyTrack) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414252)

Комментарий исходника

```
Get the property animated by this track.
```

<a id="sym-414748"></a>

## UInterchangeAnimationTrackNode::SetCustomAnimationPayloadKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 357 · prototype

```
UE_API bool UInterchangeAnimationTrackNode::SetCustomAnimationPayloadKey(const FString & InUniqueId,const EInterchangeAnimationPayLoadType & InType)
```

[Разбор связанной реализации](symbols-0415.md#sym-414246)

Комментарий исходника

```
Set the payload key needed to retrieve the animation for this track.
```

<a id="sym-414749"></a>

## UInterchangeAnimationTrackNode::GetCustomAnimationPayloadKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 363 · prototype

```
UE_API bool UInterchangeAnimationTrackNode::GetCustomAnimationPayloadKey(FInterchangeAnimationPayLoadKey & AnimationPayLoadKey) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414245)

Комментарий исходника

```
Get the payload key needed to retrieve the animation for this track.
```

<a id="sym-414750"></a>

## UInterchangeAnimationTrackNode::SetCustomFrameCount

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 369 · prototype

```
UE_API bool UInterchangeAnimationTrackNode::SetCustomFrameCount(const int32 & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414248)

Комментарий исходника

```
Set the number of frames for the animation of this track.
```

<a id="sym-414751"></a>

## UInterchangeAnimationTrackNode::GetCustomFrameCount

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 375 · prototype

```
UE_API bool UInterchangeAnimationTrackNode::GetCustomFrameCount(int32 & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414247)

Комментарий исходника

```
Get the number of frames for the animation of this track.
```

<a id="sym-414752"></a>

## UInterchangeTransformAnimationTrackNode::StaticAssetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 395 · function

```
FStringView UInterchangeTransformAnimationTrackNode::StaticAssetTypeName()
```

Возвращает результат TEXT с аргументами "TransformAnimationTrack". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–398

```
397 Возвращает TEXT("TransformAnimationTrack")
```

<a id="sym-414753"></a>

## UInterchangeTransformAnimationTrackNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 403 · function

```
FString UInterchangeTransformAnimationTrackNode::GetTypeName() const
```

AST · строки 403–407

```
405 Объявляет — const FString TypeName = TEXT("TransformAnimationTrackNode");
406 Возвращает TypeName
```

<a id="sym-414754"></a>

## UInterchangeTransformAnimationTrackNode::SetCustomUsedChannels

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 430 · prototype

```
UE_API bool UInterchangeTransformAnimationTrackNode::SetCustomUsedChannels(const int32 & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414261)

Комментарий исходника

```
Set which channels of this animation should be used. This is a bitwise mask.
Bits are interpreted as follow:
   None          = 0x000,
   TranslationX  = 0x001,
   TranslationY  = 0x002,
   TranslationZ  = 0x004,
   Translation   = TranslationX | TranslationY | TranslationZ,
   RotationX     = 0x008,
   RotationY     = 0x010,
   RotationZ     = 0x020,
   Rotation      = RotationX | RotationY | RotationZ,
   ScaleX        = 0x040,
   ScaleY        = 0x080,
   ScaleZ        = 0x100,
   Scale         = ScaleX | ScaleY | ScaleZ,
   AllTransform  = Translation | Rotation | Scale,
   Weight        = 0x200,
   All           = Translation | Rotation | Scale | Weight,
```

<a id="sym-414755"></a>

## UInterchangeTransformAnimationTrackNode::GetCustomUsedChannels

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 437 · prototype

```
UE_API bool UInterchangeTransformAnimationTrackNode::GetCustomUsedChannels(int32 & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414262)

Комментарий исходника

```
Get which channels of this animation should be used. This is a bitmask.
See SetCustomUsedChannels for description of bitmask
```

<a id="sym-414756"></a>

## UInterchangeSkeletalAnimationTrackNode::UInterchangeSkeletalAnimationTrackNode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 452 · prototype

```
UE_API UInterchangeSkeletalAnimationTrackNode::UInterchangeSkeletalAnimationTrackNode()
```

[Разбор связанной реализации](symbols-0415.md#sym-414263)

<a id="sym-414757"></a>

## UInterchangeSkeletalAnimationTrackNode::Serialize

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 457 · function

```
void UInterchangeSkeletalAnimationTrackNode::Serialize(FArchive & Ar)
```

AST · строки 457–469

```
459 Вызывает Super::Serialize(Ar)
461 Если (Ar.IsLoading() && bIsInitialized)
463   Вызывает SceneNodeAnimationPayloadKeyUidMap.RebuildCache()
464   Вызывает SceneNodeAnimationPayloadKeyTypeMap.RebuildCache()
466   Вызывает MorphTargetPayloadKeyUidMap.RebuildCache()
467   Вызывает MorphTargetPayloadKeyTypeMap.RebuildCache()
```

<a id="sym-414758"></a>

## UInterchangeSkeletalAnimationTrackNode::StaticAssetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 471 · function

```
FStringView UInterchangeSkeletalAnimationTrackNode::StaticAssetTypeName()
```

Возвращает результат TEXT с аргументами "SkeletalAnimationTrack". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–474

```
473 Возвращает TEXT("SkeletalAnimationTrack")
```

<a id="sym-414759"></a>

## UInterchangeSkeletalAnimationTrackNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 479 · function

```
FString UInterchangeSkeletalAnimationTrackNode::GetTypeName() const
```

AST · строки 479–483

```
481 Объявляет — const FString TypeName = TEXT("SkeletalAnimationTrack");
482 Возвращает TypeName
```

<a id="sym-414760"></a>

## UInterchangeSkeletalAnimationTrackNode::GetCustomSkeletonNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 489 · prototype

```
UE_API bool UInterchangeSkeletalAnimationTrackNode::GetCustomSkeletonNodeUid(FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414264)

Комментарий исходника

```
Get the unique ID of the skeleton factory node. Return false if the attribute is not set.
```

<a id="sym-414761"></a>

## UInterchangeSkeletalAnimationTrackNode::SetCustomSkeletonNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 493 · prototype

```
UE_API bool UInterchangeSkeletalAnimationTrackNode::SetCustomSkeletonNodeUid(const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414265)

Комментарий исходника

```
Set the unique ID of the skeleton factory node. Return false if the attribute could not be set.
```

<a id="sym-414762"></a>

## UInterchangeSkeletalAnimationTrackNode::SetCustomAnimationSampleRate

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 499 · prototype

```
UE_API bool UInterchangeSkeletalAnimationTrackNode::SetCustomAnimationSampleRate(const double & SampleRate)
```

[Разбор связанной реализации](symbols-0415.md#sym-414267)

Комментарий исходника

```
Set the animation sample rate. Return false if the attribute could not be set.
```

<a id="sym-414763"></a>

## UInterchangeSkeletalAnimationTrackNode::GetCustomAnimationSampleRate

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 505 · prototype

```
UE_API bool UInterchangeSkeletalAnimationTrackNode::GetCustomAnimationSampleRate(double & SampleRate) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414266)

Комментарий исходника

```
Get the animation sample rate. Return false if the attribute is not set.
```

<a id="sym-414764"></a>

## UInterchangeSkeletalAnimationTrackNode::SetCustomAnimationStartTime

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 511 · prototype

```
UE_API bool UInterchangeSkeletalAnimationTrackNode::SetCustomAnimationStartTime(const double & StartTime)
```

[Разбор связанной реализации](symbols-0415.md#sym-414269)

Комментарий исходника

```
Set the animation start time. Return false if the attribute could not be set.
```

<a id="sym-414765"></a>

## UInterchangeSkeletalAnimationTrackNode::GetCustomAnimationStartTime

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 517 · prototype

```
UE_API bool UInterchangeSkeletalAnimationTrackNode::GetCustomAnimationStartTime(double & StartTime) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414268)

Комментарий исходника

```
Get the animation start time. Return false if the attribute is not set.
```

<a id="sym-414766"></a>

## UInterchangeSkeletalAnimationTrackNode::SetCustomAnimationStopTime

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 523 · prototype

```
UE_API bool UInterchangeSkeletalAnimationTrackNode::SetCustomAnimationStopTime(const double & StopTime)
```

[Разбор связанной реализации](symbols-0415.md#sym-414271)

Комментарий исходника

```
Set the animation stop time. Return false if the attribute could not be set.
```

<a id="sym-414767"></a>

## UInterchangeSkeletalAnimationTrackNode::GetCustomAnimationStopTime

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 529 · prototype

```
UE_API bool UInterchangeSkeletalAnimationTrackNode::GetCustomAnimationStopTime(double & StopTime) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414270)

Комментарий исходника

```
Get the animation stop time. Return false if the attribute is not set.
```

<a id="sym-414768"></a>

## UInterchangeSkeletalAnimationTrackNode::SetCustomSourceTimelineAnimationStartTime

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 537 · prototype

```
UE_API bool UInterchangeSkeletalAnimationTrackNode::SetCustomSourceTimelineAnimationStartTime(const double & StartTime)
```

[Разбор связанной реализации](symbols-0415.md#sym-414272)

Комментарий исходника

```
Set the source timeline animation start time. Return false if the attribute could not be set.
Note: This represent the DCC setup of the time for the animation.
Optional: if not set CustomAnimationStartTime will be used
```

<a id="sym-414769"></a>

## UInterchangeSkeletalAnimationTrackNode::GetCustomSourceTimelineAnimationStartTime

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 545 · prototype

```
UE_API bool UInterchangeSkeletalAnimationTrackNode::GetCustomSourceTimelineAnimationStartTime(double & StartTime) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414273)

Комментарий исходника

```
Get the source timeline animation start time. Return false if the attribute is not set.
Note: This represent the DCC setup of the time for the animation.
Optional: if not set CustomAnimationStartTime will be used
```

<a id="sym-414770"></a>

## UInterchangeSkeletalAnimationTrackNode::SetCustomSourceTimelineAnimationStopTime

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 553 · prototype

```
UE_API bool UInterchangeSkeletalAnimationTrackNode::SetCustomSourceTimelineAnimationStopTime(const double & StopTime)
```

[Разбор связанной реализации](symbols-0415.md#sym-414274)

Комментарий исходника

```
Set the source timeline animation stop time. Return false if the attribute could not be set.
Note: This represent the DCC setup of the time for the animation.
Optional: if not set CustomAnimationStopTime will be used
```

<a id="sym-414771"></a>

## UInterchangeSkeletalAnimationTrackNode::GetCustomSourceTimelineAnimationStopTime

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 561 · prototype

```
UE_API bool UInterchangeSkeletalAnimationTrackNode::GetCustomSourceTimelineAnimationStopTime(double & StopTime) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414275)

Комментарий исходника

```
Get the source timeline animation stop time. Return false if the attribute is not set.
Note: This represent the DCC setup of the time for the animation.
Optional: if not set CustomAnimationStopTime will be used
```

<a id="sym-414772"></a>

## UInterchangeSkeletalAnimationTrackNode::GetSceneNodeAnimationPayloadKeys

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 565 · prototype

```
UE_API void UInterchangeSkeletalAnimationTrackNode::GetSceneNodeAnimationPayloadKeys(TMap<FString,FString> & OutSceneNodeAnimationPayloadKeyUids,TMap<FString,uint8> & OutSceneNodeAnimationPayloadKeyTypes) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414276)

<a id="sym-414773"></a>

## UInterchangeSkeletalAnimationTrackNode::SetAnimationPayloadKeyForSceneNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 568 · prototype

```
UE_API bool UInterchangeSkeletalAnimationTrackNode::SetAnimationPayloadKeyForSceneNodeUid(const FString & SceneNodeUid,const FString & InUniqueId,const EInterchangeAnimationPayLoadType & InType)
```

[Разбор связанной реализации](symbols-0415.md#sym-414277)

<a id="sym-414774"></a>

## UInterchangeSkeletalAnimationTrackNode::GetMorphTargetNodeAnimationPayloadKeys

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 571 · prototype

```
UE_API void UInterchangeSkeletalAnimationTrackNode::GetMorphTargetNodeAnimationPayloadKeys(TMap<FString,FString> & OutMorphTargetNodeAnimationPayloadKeyUids,TMap<FString,uint8> & OutMorphTargetNodeAnimationPayloadKeyTypes) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414278)

<a id="sym-414775"></a>

## UInterchangeSkeletalAnimationTrackNode::SetAnimationPayloadKeyForMorphTargetNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 574 · prototype

```
UE_API bool UInterchangeSkeletalAnimationTrackNode::SetAnimationPayloadKeyForMorphTargetNodeUid(const FString & MorphTargetNodeUid,const FString & InUniqueId,const EInterchangeAnimationPayLoadType & InType)
```

[Разбор связанной реализации](symbols-0415.md#sym-414279)

<a id="sym-414776"></a>

## UInterchangeSkeletalAnimationTrackNode::IsNodeAnimatedWithBakedCurve

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAnimationTrackSetNode.h, строка 577 · prototype

```
UE_API bool UInterchangeSkeletalAnimationTrackNode::IsNodeAnimatedWithBakedCurve(const FString & SceneNodeUid) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414280)

<a id="sym-414777"></a>

## UE::Interchange::FSoundWaveNodeStaticData::PayloadSourceFileKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAudioSoundWaveNode.h, строка 17 · prototype

```
UE_API const FAttributeKey & UE::Interchange::FSoundWaveNodeStaticData::PayloadSourceFileKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414281)

<a id="sym-414778"></a>

## UInterchangeAudioSoundWaveNode::Create

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAudioSoundWaveNode.h, строка 27 · prototype

```
UE_API UInterchangeAudioSoundWaveNode * UInterchangeAudioSoundWaveNode::Create(UInterchangeBaseNodeContainer & NodeContainer,const FString & NodeName)
```

[Разбор связанной реализации](symbols-0415.md#sym-414282)

<a id="sym-414779"></a>

## UInterchangeAudioSoundWaveNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAudioSoundWaveNode.h, строка 29 · function

```
FString UInterchangeAudioSoundWaveNode::GetTypeName() const
```

Возвращает результат TEXT с аргументами "SoundWaveNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает TEXT("SoundWaveNode")
```

<a id="sym-414780"></a>

## UInterchangeAudioSoundWaveNode::MakeNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAudioSoundWaveNode.h, строка 34 · function

```
FString UInterchangeAudioSoundWaveNode::MakeNodeUid(const FStringView NodeName)
```

AST · строки 34–37

```
36 Возвращает TEXT("SoundWaves") + FString(HierarchySeparator) + NodeName
```

<a id="sym-414781"></a>

## UInterchangeAudioSoundWaveNode::GetPayloadKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAudioSoundWaveNode.h, строка 39 · prototype

```
UE_API const TOptional<FString> UInterchangeAudioSoundWaveNode::GetPayloadKey() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414283)

<a id="sym-414782"></a>

## UInterchangeAudioSoundWaveNode::SetPayloadKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeAudioSoundWaveNode.h, строка 41 · prototype

```
UE_API void UInterchangeAudioSoundWaveNode::SetPayloadKey(const FString & PayloadKey)
```

[Разбор связанной реализации](symbols-0415.md#sym-414284)

<a id="sym-414783"></a>

## UInterchangeBaseCameraNode::GetCustomNearClipPlane

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 33 · function

```
bool UInterchangeBaseCameraNode::GetCustomNearClipPlane(float & AttributeValue) const
```

AST с фрагментами · строки 33–36

```
35 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(NearClipPlane, float)
35 Операция — ;
```

<a id="sym-414784"></a>

## UInterchangeBaseCameraNode::SetCustomNearClipPlane

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 39 · function

```
bool UInterchangeBaseCameraNode::SetCustomNearClipPlane(const float & AttributeValue)
```

AST с фрагментами · строки 39–42

```
41 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(NearClipPlane, float)
41 Операция — ;
```

<a id="sym-414785"></a>

## UInterchangeBaseCameraNode::GetCustomAutoExposureMethod

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 45 · function

```
bool UInterchangeBaseCameraNode::GetCustomAutoExposureMethod(EInterchangeAutoExposureMethod & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами AutoExposureMethod, EInterchangeAutoExposureMethod. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(AutoExposureMethod, EInterchangeAutoExposureMethod)
```

<a id="sym-414786"></a>

## UInterchangeBaseCameraNode::SetCustomAutoExposureMethod

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 51 · function

```
bool UInterchangeBaseCameraNode::SetCustomAutoExposureMethod(const EInterchangeAutoExposureMethod & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами AutoExposureMethod, EInterchangeAutoExposureMethod. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(AutoExposureMethod, EInterchangeAutoExposureMethod)
```

<a id="sym-414787"></a>

## UInterchangeBaseCameraNode::GetCustomExposureCompensation

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 57 · function

```
bool UInterchangeBaseCameraNode::GetCustomExposureCompensation(float & AttributeValue) const
```

AST с фрагментами · строки 57–60

```
59 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ExposureCompensation, float)
59 Операция — ;
```

<a id="sym-414788"></a>

## UInterchangeBaseCameraNode::SetCustomExposureCompensation

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 63 · function

```
bool UInterchangeBaseCameraNode::SetCustomExposureCompensation(const float & AttributeValue)
```

AST с фрагментами · строки 63–66

```
65 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ExposureCompensation, float)
65 Операция — ;
```

<a id="sym-414789"></a>

## UInterchangeBaseCameraNode::GetCustomExposureFstop

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 69 · function

```
bool UInterchangeBaseCameraNode::GetCustomExposureFstop(float & AttributeValue) const
```

AST с фрагментами · строки 69–72

```
71 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ExposureFstop, float)
71 Операция — ;
```

<a id="sym-414790"></a>

## UInterchangeBaseCameraNode::SetCustomExposureFstop

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 75 · function

```
bool UInterchangeBaseCameraNode::SetCustomExposureFstop(const float & AttributeValue)
```

AST с фрагментами · строки 75–78

```
77 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ExposureFstop, float)
77 Операция — ;
```

<a id="sym-414791"></a>

## UInterchangeBaseCameraNode::GetCustomExposureISO

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 81 · function

```
bool UInterchangeBaseCameraNode::GetCustomExposureISO(float & AttributeValue) const
```

AST с фрагментами · строки 81–84

```
83 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ExposureISO, float)
83 Операция — ;
```

<a id="sym-414792"></a>

## UInterchangeBaseCameraNode::SetCustomExposureISO

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 87 · function

```
bool UInterchangeBaseCameraNode::SetCustomExposureISO(const float & AttributeValue)
```

AST с фрагментами · строки 87–90

```
89 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ExposureISO, float)
89 Операция — ;
```

<a id="sym-414793"></a>

## UInterchangeBaseCameraNode::GetCustomExposureShutterSpeed

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 93 · function

```
bool UInterchangeBaseCameraNode::GetCustomExposureShutterSpeed(float & AttributeValue) const
```

AST с фрагментами · строки 93–96

```
95 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(ExposureShutterSpeed, float)
95 Операция — ;
```

<a id="sym-414794"></a>

## UInterchangeBaseCameraNode::SetCustomExposureShutterSpeed

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 99 · function

```
bool UInterchangeBaseCameraNode::SetCustomExposureShutterSpeed(const float & AttributeValue)
```

AST с фрагментами · строки 99–102

```
101 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ExposureShutterSpeed, float)
101 Операция — ;
```

<a id="sym-414795"></a>

## UInterchangeBaseCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 105 · prototype

```
UInterchangeBaseCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(NearClipPlane)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414796"></a>

## UInterchangeBaseCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 106 · prototype

```
UInterchangeBaseCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(AutoExposureMethod)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414797"></a>

## UInterchangeBaseCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 107 · prototype

```
UInterchangeBaseCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(ExposureCompensation)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414798"></a>

## UInterchangeBaseCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 108 · prototype

```
UInterchangeBaseCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(ExposureFstop)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414799"></a>

## UInterchangeBaseCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 109 · prototype

```
UInterchangeBaseCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(ExposureISO)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414800"></a>

## UInterchangeBaseCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 110 · prototype

```
UInterchangeBaseCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(ExposureShutterSpeed)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414801"></a>

## UInterchangePhysicalCameraNode::StaticAssetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 119 · function

```
FStringView UInterchangePhysicalCameraNode::StaticAssetTypeName()
```

Возвращает результат TEXT с аргументами "PhysicalCamera". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает TEXT("PhysicalCamera")
```

<a id="sym-414802"></a>

## UInterchangePhysicalCameraNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 127 · function

```
FString UInterchangePhysicalCameraNode::GetTypeName() const
```

AST · строки 127–131

```
129 Объявляет — const FString TypeName = TEXT("PhysicalCameraNode");
130 Возвращает TypeName
```

<a id="sym-414803"></a>

## UInterchangePhysicalCameraNode::GetCustomFocalLength

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 135 · function

```
bool UInterchangePhysicalCameraNode::GetCustomFocalLength(float & AttributeValue) const
```

AST с фрагментами · строки 135–138

```
137 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(FocalLength, float)
137 Операция — ;
```

<a id="sym-414804"></a>

## UInterchangePhysicalCameraNode::SetCustomFocalLength

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 141 · function

```
bool UInterchangePhysicalCameraNode::SetCustomFocalLength(const float & AttributeValue)
```

AST с фрагментами · строки 141–144

```
143 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(FocalLength, float)
143 Операция — ;
```

<a id="sym-414805"></a>

## UInterchangePhysicalCameraNode::GetCustomFocusDistance

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 147 · function

```
bool UInterchangePhysicalCameraNode::GetCustomFocusDistance(float & AttributeValue) const
```

AST с фрагментами · строки 147–150

```
149 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(FocusDistance, float)
149 Операция — ;
```

<a id="sym-414806"></a>

## UInterchangePhysicalCameraNode::SetCustomFocusDistance

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 153 · function

```
bool UInterchangePhysicalCameraNode::SetCustomFocusDistance(const float & AttributeValue)
```

AST с фрагментами · строки 153–156

```
155 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(FocusDistance, float)
155 Операция — ;
```

<a id="sym-414807"></a>

## UInterchangePhysicalCameraNode::GetCustomSensorWidth

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 159 · function

```
bool UInterchangePhysicalCameraNode::GetCustomSensorWidth(float & AttributeValue) const
```

AST с фрагментами · строки 159–162

```
161 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SensorWidth, float)
161 Операция — ;
```

<a id="sym-414808"></a>

## UInterchangePhysicalCameraNode::SetCustomSensorWidth

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 165 · function

```
bool UInterchangePhysicalCameraNode::SetCustomSensorWidth(const float & AttributeValue)
```

AST с фрагментами · строки 165–168

```
167 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SensorWidth, float)
167 Операция — ;
```

<a id="sym-414809"></a>

## UInterchangePhysicalCameraNode::GetCustomSensorHeight

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 171 · function

```
bool UInterchangePhysicalCameraNode::GetCustomSensorHeight(float & AttributeValue) const
```

AST с фрагментами · строки 171–174

```
173 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SensorHeight, float)
173 Операция — ;
```

<a id="sym-414810"></a>

## UInterchangePhysicalCameraNode::SetCustomSensorHeight

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 177 · function

```
bool UInterchangePhysicalCameraNode::SetCustomSensorHeight(const float & AttributeValue)
```

AST с фрагментами · строки 177–180

```
179 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SensorHeight, float)
179 Операция — ;
```

<a id="sym-414811"></a>

## UInterchangePhysicalCameraNode::GetCustomSensorHorizontalOffset

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 183 · function

```
bool UInterchangePhysicalCameraNode::GetCustomSensorHorizontalOffset(float & AttributeValue) const
```

AST с фрагментами · строки 183–186

```
185 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SensorHorizontalOffset, float)
185 Операция — ;
```

<a id="sym-414812"></a>

## UInterchangePhysicalCameraNode::SetCustomSensorHorizontalOffset

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 189 · function

```
bool UInterchangePhysicalCameraNode::SetCustomSensorHorizontalOffset(const float & AttributeValue)
```

AST с фрагментами · строки 189–192

```
191 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SensorHorizontalOffset, float)
191 Операция — ;
```

<a id="sym-414813"></a>

## UInterchangePhysicalCameraNode::GetCustomSensorVerticalOffset

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 195 · function

```
bool UInterchangePhysicalCameraNode::GetCustomSensorVerticalOffset(float & AttributeValue) const
```

AST с фрагментами · строки 195–198

```
197 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SensorVerticalOffset, float)
197 Операция — ;
```

<a id="sym-414814"></a>

## UInterchangePhysicalCameraNode::SetCustomSensorVerticalOffset

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 201 · function

```
bool UInterchangePhysicalCameraNode::SetCustomSensorVerticalOffset(const float & AttributeValue)
```

AST с фрагментами · строки 201–204

```
203 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SensorVerticalOffset, float)
203 Операция — ;
```

<a id="sym-414815"></a>

## UInterchangePhysicalCameraNode::GetCustomEnableDepthOfField

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 207 · function

```
bool UInterchangePhysicalCameraNode::GetCustomEnableDepthOfField(bool & AttributeValue) const
```

AST с фрагментами · строки 207–210

```
209 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(EnableDepthOfField, bool)
209 Операция — ;
```

<a id="sym-414816"></a>

## UInterchangePhysicalCameraNode::SetCustomEnableDepthOfField

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 213 · function

```
bool UInterchangePhysicalCameraNode::SetCustomEnableDepthOfField(const bool & AttributeValue)
```

AST с фрагментами · строки 213–216

```
215 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(EnableDepthOfField, bool)
215 Операция — ;
```

<a id="sym-414817"></a>

## UInterchangePhysicalCameraNode::GetCustomDepthOfFieldFstop

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 219 · function

```
bool UInterchangePhysicalCameraNode::GetCustomDepthOfFieldFstop(float & AttributeValue) const
```

AST с фрагментами · строки 219–222

```
221 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(DepthOfFieldFstop, float)
221 Операция — ;
```

<a id="sym-414818"></a>

## UInterchangePhysicalCameraNode::SetCustomDepthOfFieldFstop

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 225 · function

```
bool UInterchangePhysicalCameraNode::SetCustomDepthOfFieldFstop(const float & AttributeValue)
```

AST с фрагментами · строки 225–228

```
227 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(DepthOfFieldFstop, float)
227 Операция — ;
```

<a id="sym-414819"></a>

## UInterchangePhysicalCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 231 · prototype

```
UInterchangePhysicalCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(FocalLength)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414820"></a>

## UInterchangePhysicalCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 232 · prototype

```
UInterchangePhysicalCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(FocusDistance)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414821"></a>

## UInterchangePhysicalCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 233 · prototype

```
UInterchangePhysicalCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(SensorWidth)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414822"></a>

## UInterchangePhysicalCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 234 · prototype

```
UInterchangePhysicalCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(SensorHeight)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414823"></a>

## UInterchangePhysicalCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 235 · prototype

```
UInterchangePhysicalCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(SensorHorizontalOffset)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414824"></a>

## UInterchangePhysicalCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 236 · prototype

```
UInterchangePhysicalCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(SensorVerticalOffset)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414825"></a>

## UInterchangePhysicalCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 237 · prototype

```
UInterchangePhysicalCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(EnableDepthOfField)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414826"></a>

## UInterchangePhysicalCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 238 · prototype

```
UInterchangePhysicalCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(DepthOfFieldFstop)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414827"></a>

## UInterchangeStandardCameraNode::StaticAssetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 255 · function

```
FStringView UInterchangeStandardCameraNode::StaticAssetTypeName()
```

Возвращает результат TEXT с аргументами "StandardCamera". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает TEXT("StandardCamera")
```

<a id="sym-414828"></a>

## UInterchangeStandardCameraNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 263 · function

```
FString UInterchangeStandardCameraNode::GetTypeName() const
```

AST · строки 263–267

```
265 Объявляет — const FString TypeName = TEXT("StandardCameraNode");
266 Возвращает TypeName
```

<a id="sym-414829"></a>

## UInterchangeStandardCameraNode::GetCustomProjectionMode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 271 · function

```
bool UInterchangeStandardCameraNode::GetCustomProjectionMode(EInterchangeCameraProjectionType & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами ProjectionMode, EInterchangeCameraProjectionType. Сам вызов записан как отдельная инструкция.

AST · строки 271–274

```
273 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(ProjectionMode, EInterchangeCameraProjectionType)
```

<a id="sym-414830"></a>

## UInterchangeStandardCameraNode::SetCustomProjectionMode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 276 · function

```
bool UInterchangeStandardCameraNode::SetCustomProjectionMode(const EInterchangeCameraProjectionType & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами ProjectionMode, EInterchangeCameraProjectionType. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(ProjectionMode, EInterchangeCameraProjectionType)
```

<a id="sym-414831"></a>

## UInterchangeStandardCameraNode::GetCustomWidth

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 282 · function

```
bool UInterchangeStandardCameraNode::GetCustomWidth(float & AttributeValue) const
```

AST с фрагментами · строки 282–285

```
284 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(Width, float)
284 Операция — ;
```

<a id="sym-414832"></a>

## UInterchangeStandardCameraNode::SetCustomWidth

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 287 · function

```
bool UInterchangeStandardCameraNode::SetCustomWidth(const float & AttributeValue)
```

AST с фрагментами · строки 287–290

```
289 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(Width, float)
289 Операция — ;
```

<a id="sym-414833"></a>

## UInterchangeStandardCameraNode::GetCustomFarClipPlane

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 293 · function

```
bool UInterchangeStandardCameraNode::GetCustomFarClipPlane(float & AttributeValue) const
```

AST с фрагментами · строки 293–296

```
295 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(FarClipPlane, float)
295 Операция — ;
```

<a id="sym-414834"></a>

## UInterchangeStandardCameraNode::SetCustomFarClipPlane

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 298 · function

```
bool UInterchangeStandardCameraNode::SetCustomFarClipPlane(const float & AttributeValue)
```

AST с фрагментами · строки 298–301

```
300 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(FarClipPlane, float)
300 Операция — ;
```

<a id="sym-414835"></a>

## UInterchangeStandardCameraNode::GetCustomAspectRatio

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 304 · function

```
bool UInterchangeStandardCameraNode::GetCustomAspectRatio(float & AttributeValue) const
```

AST с фрагментами · строки 304–307

```
306 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(AspectRatio, float)
306 Операция — ;
```

<a id="sym-414836"></a>

## UInterchangeStandardCameraNode::SetCustomAspectRatio

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 309 · function

```
bool UInterchangeStandardCameraNode::SetCustomAspectRatio(const float & AttributeValue)
```

AST с фрагментами · строки 309–312

```
311 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(AspectRatio, float)
311 Операция — ;
```

<a id="sym-414837"></a>

## UInterchangeStandardCameraNode::GetCustomFieldOfView

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 316 · function

```
bool UInterchangeStandardCameraNode::GetCustomFieldOfView(float & AttributeValue) const
```

AST с фрагментами · строки 316–319

```
318 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(FieldOfView, float)
318 Операция — ;
```

<a id="sym-414838"></a>

## UInterchangeStandardCameraNode::SetCustomFieldOfView

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 322 · function

```
bool UInterchangeStandardCameraNode::SetCustomFieldOfView(const float & AttributeValue)
```

AST с фрагментами · строки 322–325

```
324 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(FieldOfView, float)
324 Операция — ;
```

<a id="sym-414839"></a>

## UInterchangeStandardCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 328 · prototype

```
UInterchangeStandardCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(ProjectionMode)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414840"></a>

## UInterchangeStandardCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 329 · prototype

```
UInterchangeStandardCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(Width)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414841"></a>

## UInterchangeStandardCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 330 · prototype

```
UInterchangeStandardCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(FarClipPlane)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414842"></a>

## UInterchangeStandardCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 331 · prototype

```
UInterchangeStandardCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(AspectRatio)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414843"></a>

## UInterchangeStandardCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeCameraNode.h, строка 332 · prototype

```
UInterchangeStandardCameraNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(FieldOfView)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414844"></a>

## UInterchangeDecalMaterialNode::GetCustomDiffuseTexturePath

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeDecalMaterialNode.h, строка 20 · function

```
bool UInterchangeDecalMaterialNode::GetCustomDiffuseTexturePath(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами DiffuseTexturePath, FString. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(DiffuseTexturePath, FString)
```

<a id="sym-414845"></a>

## UInterchangeDecalMaterialNode::SetCustomDiffuseTexturePath

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeDecalMaterialNode.h, строка 25 · function

```
bool UInterchangeDecalMaterialNode::SetCustomDiffuseTexturePath(FString AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами DiffuseTexturePath, FString. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(DiffuseTexturePath, FString)
```

<a id="sym-414846"></a>

## UInterchangeDecalMaterialNode::GetCustomNormalTexturePath

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeDecalMaterialNode.h, строка 30 · function

```
bool UInterchangeDecalMaterialNode::GetCustomNormalTexturePath(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами NormalTexturePath, FString. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(NormalTexturePath, FString)
```

<a id="sym-414847"></a>

## UInterchangeDecalMaterialNode::SetCustomNormalTexturePath

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeDecalMaterialNode.h, строка 35 · function

```
bool UInterchangeDecalMaterialNode::SetCustomNormalTexturePath(FString AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами NormalTexturePath, FString. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(NormalTexturePath, FString)
```

<a id="sym-414848"></a>

## UInterchangeDecalNode::GetCustomSortOrder

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeDecalNode.h, строка 17 · function

```
bool UInterchangeDecalNode::GetCustomSortOrder(int32 & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами SortOrder, int32. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(SortOrder, int32)
```

<a id="sym-414849"></a>

## UInterchangeDecalNode::SetCustomSortOrder

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeDecalNode.h, строка 23 · function

```
bool UInterchangeDecalNode::SetCustomSortOrder(const int32 & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами SortOrder, int32. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SortOrder, int32)
```

<a id="sym-414850"></a>

## UInterchangeDecalNode::GetCustomDecalSize

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeDecalNode.h, строка 29 · function

```
bool UInterchangeDecalNode::GetCustomDecalSize(FVector & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами DecalSize, FVector. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(DecalSize, FVector)
```

<a id="sym-414851"></a>

## UInterchangeDecalNode::SetCustomDecalSize

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeDecalNode.h, строка 35 · function

```
bool UInterchangeDecalNode::SetCustomDecalSize(const FVector & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами DecalSize, FVector. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(DecalSize, FVector)
```

<a id="sym-414852"></a>

## UInterchangeDecalNode::GetCustomDecalMaterialPathName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeDecalNode.h, строка 41 · function

```
bool UInterchangeDecalNode::GetCustomDecalMaterialPathName(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами DecalMaterialPathName, FString. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(DecalMaterialPathName, FString)
```

<a id="sym-414853"></a>

## UInterchangeDecalNode::SetCustomDecalMaterialPathName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeDecalNode.h, строка 47 · function

```
bool UInterchangeDecalNode::SetCustomDecalMaterialPathName(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами DecalMaterialPathName, FString. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(DecalMaterialPathName, FString)
```

<a id="sym-414854"></a>

## UInterchangeGroomBindingNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomBindingNode.h, строка 17 · prototype

```
UE_API FString UInterchangeGroomBindingNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414285)

<a id="sym-414855"></a>

## UInterchangeGroomBindingNode::GetGroomDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomBindingNode.h, строка 21 · prototype

```
UE_API bool UInterchangeGroomBindingNode::GetGroomDependencyUid(FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414286)

Комментарий исходника

```
Get the groom asset to build the binding from
```

<a id="sym-414856"></a>

## UInterchangeGroomBindingNode::SetGroomDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomBindingNode.h, строка 25 · prototype

```
UE_API bool UInterchangeGroomBindingNode::SetGroomDependencyUid(const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414287)

Комментарий исходника

```
Set the groom asset to build the binding from
```

<a id="sym-414857"></a>

## UInterchangeGroomBindingNode::GetTargetMeshDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomBindingNode.h, строка 29 · prototype

```
UE_API bool UInterchangeGroomBindingNode::GetTargetMeshDependencyUid(FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414288)

Комментарий исходника

```
Get the target mesh to build the binding from
```

<a id="sym-414858"></a>

## UInterchangeGroomBindingNode::SetTargetMeshDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomBindingNode.h, строка 33 · prototype

```
UE_API bool UInterchangeGroomBindingNode::SetTargetMeshDependencyUid(const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414289)

Комментарий исходника

```
Set the target mesh to build the binding from
```

<a id="sym-414859"></a>

## UInterchangeGroomBindingNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomBindingNode.h, строка 36 · prototype

```
UInterchangeGroomBindingNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(GroomUid)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414860"></a>

## UInterchangeGroomBindingNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomBindingNode.h, строка 37 · prototype

```
UInterchangeGroomBindingNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(TargetMeshUid)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414861"></a>

## UInterchangeGroomComponentNode::UInterchangeGroomComponentNode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomComponentNode.h, строка 18 · prototype

```
UE_API UInterchangeGroomComponentNode::UInterchangeGroomComponentNode()
```

[Разбор связанной реализации](symbols-0415.md#sym-414290)

<a id="sym-414862"></a>

## UInterchangeGroomComponentNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomComponentNode.h, строка 20 · prototype

```
UE_API FString UInterchangeGroomComponentNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414291)

<a id="sym-414863"></a>

## UInterchangeGroomComponentNode::GetGroomDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomComponentNode.h, строка 24 · prototype

```
UE_API bool UInterchangeGroomComponentNode::GetGroomDependencyUid(FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414292)

Комментарий исходника

```
Get the groom asset to apply on the groom component
```

<a id="sym-414864"></a>

## UInterchangeGroomComponentNode::SetGroomDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomComponentNode.h, строка 28 · prototype

```
UE_API bool UInterchangeGroomComponentNode::SetGroomDependencyUid(const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414293)

Комментарий исходника

```
Set the groom asset to apply on the groom component
```

<a id="sym-414865"></a>

## UInterchangeGroomComponentNode::GetGroomBindingDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomComponentNode.h, строка 32 · prototype

```
UE_API bool UInterchangeGroomComponentNode::GetGroomBindingDependencyUid(FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414294)

Комментарий исходника

```
Get the groom binding asset to apply on the groom component
```

<a id="sym-414866"></a>

## UInterchangeGroomComponentNode::SetGroomBindingDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomComponentNode.h, строка 36 · prototype

```
UE_API bool UInterchangeGroomComponentNode::SetGroomBindingDependencyUid(const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414295)

Комментарий исходника

```
Set the groom binding asset to apply on the groom component
```

<a id="sym-414867"></a>

## UInterchangeGroomComponentNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomComponentNode.h, строка 39 · prototype

```
UInterchangeGroomComponentNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(GroomUid)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414868"></a>

## UInterchangeGroomComponentNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomComponentNode.h, строка 40 · prototype

```
UInterchangeGroomComponentNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(GroomBindingUid)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414869"></a>

## UE::Interchange::FGroomNodeStaticData::PayloadKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 15 · prototype

```
UE_API const FAttributeKey & UE::Interchange::FGroomNodeStaticData::PayloadKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414296)

<a id="sym-414870"></a>

## UE::Interchange::FGroomNodeStaticData::PayloadTypeKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 16 · prototype

```
UE_API const FAttributeKey & UE::Interchange::FGroomNodeStaticData::PayloadTypeKey()
```

[Разбор связанной реализации](symbols-0415.md#sym-414297)

<a id="sym-414871"></a>

## FInterchangeGroomPayloadKey::FInterchangeGroomPayloadKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 58 · function

```
FInterchangeGroomPayloadKey::FInterchangeGroomPayloadKey()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-414872"></a>

## FInterchangeGroomPayloadKey::FInterchangeGroomPayloadKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 60 · function

```
FInterchangeGroomPayloadKey::FInterchangeGroomPayloadKey(const FString & InUniqueId,const EInterchangeGroomPayLoadType & InType)
```

AST · строки 60–64

```
61 Инициализирует — : UniqueId(InUniqueId) , Type(InType)
63 Пустое тело функции.
```

<a id="sym-414873"></a>

## FInterchangeGroomPayloadKey::FInterchangeGroomPayloadKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 66 · function

```
FInterchangeGroomPayloadKey::FInterchangeGroomPayloadKey(const FString & InUniqueId,int32 InFrameNumber)
```

AST · строки 66–71

```
67 Инициализирует — : UniqueId(InUniqueId) , Type(EInterchangeGroomPayLoadType::ANIMATED) , FrameNumber(InFrameNumber)
70 Пустое тело функции.
```

<a id="sym-414874"></a>

## FInterchangeGroomPayloadKey::operator ==

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 73 · function

```
bool FInterchangeGroomPayloadKey::operator ==(const FInterchangeGroomPayloadKey & Other) const
```

AST · строки 73–76

```
75 Возвращает UniqueId.Equals(Other.UniqueId) && Type == Other.Type && FrameNumber == Other.FrameNumber
```

<a id="sym-414875"></a>

## GetTypeHash

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 78 · function

```
uint32 GetTypeHash(const FInterchangeGroomPayloadKey & InterchangeGroomPayLoadKey)
```

AST · строки 78–81

```
80 Возвращает GetTypeHash(InterchangeGroomPayLoadKey.UniqueId + FString::FromInt(static_cast<int32>(InterchangeGroomPayLoadKey.Type)) + FString::FromInt(InterchangeGroomPayLoadKey.FrameNumber))
```

<a id="sym-414876"></a>

## UInterchangeGroomNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 90 · prototype

```
UE_API FString UInterchangeGroomNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414298)

<a id="sym-414877"></a>

## UInterchangeGroomNode::GetPayloadKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 92 · prototype

```
UE_API const TOptional<FInterchangeGroomPayloadKey> UInterchangeGroomNode::GetPayloadKey() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414299)

<a id="sym-414878"></a>

## UInterchangeGroomNode::SetPayloadKey

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 95 · prototype

```
UE_API void UInterchangeGroomNode::SetPayloadKey(const FString & PayloadKey,EInterchangeGroomPayLoadType PayLoadType=EInterchangeGroomPayLoadType::STATIC)
```

[Разбор связанной реализации](symbols-0415.md#sym-414300)

<a id="sym-414879"></a>

## UInterchangeGroomNode::GetCustomStartFrame

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 99 · prototype

```
UE_API bool UInterchangeGroomNode::GetCustomStartFrame(int32 & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414301)

Комментарий исходника

```
Get the start frame index of the animation
```

<a id="sym-414880"></a>

## UInterchangeGroomNode::SetCustomStartFrame

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 103 · prototype

```
UE_API bool UInterchangeGroomNode::SetCustomStartFrame(const int32 & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414302)

Комментарий исходника

```
Set the start frame index of the animation
```

<a id="sym-414881"></a>

## UInterchangeGroomNode::GetCustomEndFrame

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 107 · prototype

```
UE_API bool UInterchangeGroomNode::GetCustomEndFrame(int32 & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414303)

Комментарий исходника

```
Get the end frame index of the animation
```

<a id="sym-414882"></a>

## UInterchangeGroomNode::SetCustomEndFrame

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 111 · prototype

```
UE_API bool UInterchangeGroomNode::SetCustomEndFrame(const int32 & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414304)

Комментарий исходника

```
Set the end frame index of the animation
```

<a id="sym-414883"></a>

## UInterchangeGroomNode::GetCustomNumFrames

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 115 · prototype

```
UE_API bool UInterchangeGroomNode::GetCustomNumFrames(int32 & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414305)

Комментарий исходника

```
Get the number of frames in the animation
```

<a id="sym-414884"></a>

## UInterchangeGroomNode::SetCustomNumFrames

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 119 · prototype

```
UE_API bool UInterchangeGroomNode::SetCustomNumFrames(const int32 & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414306)

Комментарий исходника

```
Set the number of frames in the animation
```

<a id="sym-414885"></a>

## UInterchangeGroomNode::GetCustomFrameRate

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 123 · prototype

```
UE_API bool UInterchangeGroomNode::GetCustomFrameRate(double & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414307)

Комментарий исходника

```
Get the animation's frame rate
```

<a id="sym-414886"></a>

## UInterchangeGroomNode::SetCustomFrameRate

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 127 · prototype

```
UE_API bool UInterchangeGroomNode::SetCustomFrameRate(const double & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414308)

Комментарий исходника

```
Set the animation's frame rate
```

<a id="sym-414887"></a>

## UInterchangeGroomNode::GetCustomGroomCacheAttributes

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 131 · prototype

```
UE_API bool UInterchangeGroomNode::GetCustomGroomCacheAttributes(EInterchangeGroomCacheAttributes & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414309)

Комментарий исходника

```
Get the groom attributes that are animated
```

<a id="sym-414888"></a>

## UInterchangeGroomNode::SetCustomGroomCacheAttributes

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 135 · prototype

```
UE_API bool UInterchangeGroomNode::SetCustomGroomCacheAttributes(const EInterchangeGroomCacheAttributes & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414310)

Комментарий исходника

```
Set the groom attributes that are animated
```

<a id="sym-414889"></a>

## UInterchangeGroomNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 138 · prototype

```
UInterchangeGroomNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(NumFrames)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414890"></a>

## UInterchangeGroomNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 139 · prototype

```
UInterchangeGroomNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(StartFrame)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414891"></a>

## UInterchangeGroomNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 140 · prototype

```
UInterchangeGroomNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(EndFrame)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414892"></a>

## UInterchangeGroomNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 141 · prototype

```
UInterchangeGroomNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(FrameRate)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414893"></a>

## UInterchangeGroomNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeGroomNode.h, строка 142 · prototype

```
UInterchangeGroomNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(GroomCacheAttributes)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414894"></a>

## UInterchangeJointNode::UInterchangeJointNode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeJointNode.h, строка 31 · prototype

```
UE_API UInterchangeJointNode::UInterchangeJointNode()
```

[Разбор связанной реализации](symbols-0415.md#sym-414311)

<a id="sym-414895"></a>

## UInterchangeJointNode::GetIconName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeJointNode.h, строка 33 · prototype

```
UE_API FName UInterchangeJointNode::GetIconName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414313)

<a id="sym-414896"></a>

## UInterchangeJointNode::GetAttributeCategory

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeJointNode.h, строка 36 · prototype

```
UE_API FString UInterchangeJointNode::GetAttributeCategory(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414312)

<a id="sym-414897"></a>

## UInterchangeJointNode::GetBindPoseLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeJointNode.h, строка 41 · prototype

```
UE_API bool UInterchangeJointNode::GetBindPoseLocalTransform(FTransform & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414314)

Комментарий исходника

```
Get the local transform of the bind pose scene node.
```

<a id="sym-414898"></a>

## UInterchangeJointNode::SetBindPoseLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeJointNode.h, строка 45 · prototype

```
UE_API bool UInterchangeJointNode::SetBindPoseLocalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414315)

Комментарий исходника

```
Set the local transform of the bind pose scene node.
```

<a id="sym-414899"></a>

## UInterchangeJointNode::GetBindPoseGlobalTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeJointNode.h, строка 49 · prototype

```
UE_API bool UInterchangeJointNode::GetBindPoseGlobalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & GlobalOffsetTransform,FTransform & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414316)

Комментарий исходника

```
Get the global transform of the bind pose scene node. This value is computed from the local transforms of all parent bind poses.
```

<a id="sym-414900"></a>

## UInterchangeJointNode::SetMeshUIDToGlobalBindPoseReferenceMap

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeJointNode.h, строка 52 · prototype

```
UE_API void UInterchangeJointNode::SetMeshUIDToGlobalBindPoseReferenceMap(const TMap<FString,FMatrix> & InMeshToGlobalBindPoseReferences)
```

[Разбор связанной реализации](symbols-0415.md#sym-414321)

<a id="sym-414901"></a>

## UInterchangeJointNode::GetGlobalBindPoseReferenceFromMeshUID

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeJointNode.h, строка 56 · prototype

```
UE_API bool UInterchangeJointNode::GetGlobalBindPoseReferenceFromMeshUID(const FString & MeshUID,FMatrix & GlobalBindPoseReference) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414320)

Комментарий исходника

```
Get the Global Bind Pose Reference for given MeshUID.
```

<a id="sym-414902"></a>

## UInterchangeJointNode::SetHasInvalidBindPose

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeJointNode.h, строка 60 · prototype

```
UE_API bool UInterchangeJointNode::SetHasInvalidBindPose(const bool & bHasInvalidBindPose)
```

[Разбор связанной реализации](symbols-0415.md#sym-414322)

Комментарий исходника

```
Sets if Joint has invalid Bind Pose. Automatic T0 usage will be configured in case if the Skeleton contains at least 1 Joint with invalid BindPose.
```

<a id="sym-414903"></a>

## UInterchangeJointNode::GetHasInvalidBindPose

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeJointNode.h, строка 64 · prototype

```
UE_API bool UInterchangeJointNode::GetHasInvalidBindPose(bool & bHasInvalidBindPose) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414323)

Комментарий исходника

```
Gets if the joint has invalid BindPose (if the setter was used, otherwise returns with false and T0 evaluation presumes bHasInvalidBindPose == false).
```

<a id="sym-414904"></a>

## UInterchangeJointNode::GetTimeZeroLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeJointNode.h, строка 68 · prototype

```
UE_API bool UInterchangeJointNode::GetTimeZeroLocalTransform(FTransform & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414317)

Комментарий исходника

```
Get the local transform of the time-zero scene node.
```

<a id="sym-414905"></a>

## UInterchangeJointNode::SetTimeZeroLocalTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeJointNode.h, строка 72 · prototype

```
UE_API bool UInterchangeJointNode::SetTimeZeroLocalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414318)

Комментарий исходника

```
Set the local transform of the time-zero scene node.
```

<a id="sym-414906"></a>

## UInterchangeJointNode::GetTimeZeroGlobalTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeJointNode.h, строка 76 · prototype

```
UE_API bool UInterchangeJointNode::GetTimeZeroGlobalTransform(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FTransform & GlobalOffsetTransform,FTransform & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414319)

Комментарий исходника

```
Get the global transform of the time-zero scene node. This value is computed from the local transforms of all parent time-zero scene nodes.
```

<a id="sym-414907"></a>

## UInterchangeJointNode::SetGlobalMatrixForT0Rebinding

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeJointNode.h, строка 80 · prototype

```
UE_API bool UInterchangeJointNode::SetGlobalMatrixForT0Rebinding(const FMatrix & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414324)

Комментарий исходника

```
Sets the Global Transformation Matrix used for T0 rebinding.
```

<a id="sym-414908"></a>

## UInterchangeJointNode::GetGlobalMatrixForT0Rebinding

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeJointNode.h, строка 84 · prototype

```
UE_API bool UInterchangeJointNode::GetGlobalMatrixForT0Rebinding(FMatrix & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414325)

Комментарий исходника

```
Gets the Global Transformation Matrix used for T0 rebinding.
```

<a id="sym-414909"></a>

## UInterchangeJointNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeJointNode.h, строка 88 · prototype

```
UInterchangeJointNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(BindPoseLocalTransform)
```

[Одноимённые определения макроса](macros.md#macro-659)

Комментарий исходника

```
Scene node Local bind pose transforms
```

<a id="sym-414910"></a>

## UInterchangeJointNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeJointNode.h, строка 91 · prototype

```
UInterchangeJointNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(HasInvalidBindPose)
```

[Одноимённые определения макроса](macros.md#macro-659)

Комментарий исходника

```
Tracks if Joint node Has invalid Bind Pose.
```

<a id="sym-414911"></a>

## UInterchangeJointNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeJointNode.h, строка 94 · prototype

```
UInterchangeJointNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(TimeZeroLocalTransform)
```

[Одноимённые определения макроса](macros.md#macro-659)

Комментарий исходника

```
Scene node local transforms at time zero. This attribute is important for rigid mesh import or if the translator did not fill the bind pose.
```

<a id="sym-414912"></a>

## UInterchangeJointNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeJointNode.h, строка 97 · prototype

```
UInterchangeJointNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(GlobalMatrixForT0Rebinding)
```

[Одноимённые определения макроса](macros.md#macro-659)

Комментарий исходника

```
Global Transform Matrix specifically used for T0 re-binding.
```

<a id="sym-414913"></a>

## UInterchangeBaseLightNode::StaticAssetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 37 · prototype

```
UE_API FStringView UInterchangeBaseLightNode::StaticAssetTypeName()
```

[Разбор связанной реализации](symbols-0415.md#sym-414326)

<a id="sym-414914"></a>

## UInterchangeBaseLightNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 42 · prototype

```
UE_API FString UInterchangeBaseLightNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414327)

Комментарий исходника

```
Return the node type name of the class. This is used when reporting errors.
```

<a id="sym-414915"></a>

## UInterchangeBaseLightNode::GetCustomLightColor

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 45 · prototype

```
UE_API bool UInterchangeBaseLightNode::GetCustomLightColor(FLinearColor & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414328)

<a id="sym-414916"></a>

## UInterchangeBaseLightNode::SetCustomLightColor

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 48 · prototype

```
UE_API bool UInterchangeBaseLightNode::SetCustomLightColor(const FLinearColor & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414329)

<a id="sym-414917"></a>

## UInterchangeBaseLightNode::GetCustomIntensity

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 51 · prototype

```
UE_API bool UInterchangeBaseLightNode::GetCustomIntensity(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414330)

<a id="sym-414918"></a>

## UInterchangeBaseLightNode::SetCustomIntensity

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 54 · prototype

```
UE_API bool UInterchangeBaseLightNode::SetCustomIntensity(float AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414331)

<a id="sym-414919"></a>

## UInterchangeBaseLightNode::GetCustomTemperature

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 57 · prototype

```
UE_API bool UInterchangeBaseLightNode::GetCustomTemperature(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414332)

<a id="sym-414920"></a>

## UInterchangeBaseLightNode::SetCustomTemperature

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 60 · prototype

```
UE_API bool UInterchangeBaseLightNode::SetCustomTemperature(float AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414333)

<a id="sym-414921"></a>

## UInterchangeBaseLightNode::GetCustomUseTemperature

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 63 · prototype

```
UE_API bool UInterchangeBaseLightNode::GetCustomUseTemperature(bool & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414334)

<a id="sym-414922"></a>

## UInterchangeBaseLightNode::SetCustomUseTemperature

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 66 · prototype

```
UE_API bool UInterchangeBaseLightNode::SetCustomUseTemperature(bool AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414335)

<a id="sym-414923"></a>

## UInterchangeLightNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 83 · prototype

```
UE_API FString UInterchangeLightNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414336)

<a id="sym-414924"></a>

## UInterchangeLightNode::GetCustomIntensityUnits

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 86 · prototype

```
UE_API bool UInterchangeLightNode::GetCustomIntensityUnits(EInterchangeLightUnits & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414337)

<a id="sym-414925"></a>

## UInterchangeLightNode::SetCustomIntensityUnits

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 89 · prototype

```
UE_API bool UInterchangeLightNode::SetCustomIntensityUnits(const EInterchangeLightUnits & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414338)

<a id="sym-414926"></a>

## UInterchangeLightNode::GetCustomAttenuationRadius

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 92 · prototype

```
UE_API bool UInterchangeLightNode::GetCustomAttenuationRadius(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414339)

<a id="sym-414927"></a>

## UInterchangeLightNode::SetCustomAttenuationRadius

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 95 · prototype

```
UE_API bool UInterchangeLightNode::SetCustomAttenuationRadius(float AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414340)

<a id="sym-414928"></a>

## UInterchangeLightNode::GetCustomIESTexture

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 98 · prototype

```
UE_API bool UInterchangeLightNode::GetCustomIESTexture(FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414341)

<a id="sym-414929"></a>

## UInterchangeLightNode::SetCustomIESTexture

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 101 · prototype

```
UE_API bool UInterchangeLightNode::SetCustomIESTexture(const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414342)

<a id="sym-414930"></a>

## UInterchangeLightNode::GetCustomUseIESBrightness

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 104 · prototype

```
UE_API bool UInterchangeLightNode::GetCustomUseIESBrightness(bool & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414343)

<a id="sym-414931"></a>

## UInterchangeLightNode::SetCustomUseIESBrightness

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 107 · prototype

```
UE_API bool UInterchangeLightNode::SetCustomUseIESBrightness(const bool & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0415.md#sym-414344)

<a id="sym-414932"></a>

## UInterchangeLightNode::GetCustomIESBrightnessScale

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 110 · prototype

```
UE_API bool UInterchangeLightNode::GetCustomIESBrightnessScale(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414345)

<a id="sym-414933"></a>

## UInterchangeLightNode::SetCustomIESBrightnessScale

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 113 · prototype

```
UE_API bool UInterchangeLightNode::SetCustomIESBrightnessScale(const float & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0415.md#sym-414346)

<a id="sym-414934"></a>

## UInterchangeLightNode::GetCustomRotation

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 116 · prototype

```
UE_API bool UInterchangeLightNode::GetCustomRotation(FRotator & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414347)

<a id="sym-414935"></a>

## UInterchangeLightNode::SetCustomRotation

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 119 · prototype

```
UE_API bool UInterchangeLightNode::SetCustomRotation(const FRotator & AttributeValue,bool bAddApplyDelegate=true)
```

[Разбор связанной реализации](symbols-0415.md#sym-414348)

<a id="sym-414936"></a>

## UInterchangePointLightNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 139 · prototype

```
UE_API FString UInterchangePointLightNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414349)

<a id="sym-414937"></a>

## UInterchangePointLightNode::GetCustomUseInverseSquaredFalloff

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 142 · prototype

```
UE_API bool UInterchangePointLightNode::GetCustomUseInverseSquaredFalloff(bool & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414350)

<a id="sym-414938"></a>

## UInterchangePointLightNode::SetCustomUseInverseSquaredFalloff

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 145 · prototype

```
UE_API bool UInterchangePointLightNode::SetCustomUseInverseSquaredFalloff(bool AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414351)

<a id="sym-414939"></a>

## UInterchangePointLightNode::GetCustomLightFalloffExponent

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 148 · prototype

```
UE_API bool UInterchangePointLightNode::GetCustomLightFalloffExponent(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414352)

<a id="sym-414940"></a>

## UInterchangePointLightNode::SetCustomLightFalloffExponent

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 151 · prototype

```
UE_API bool UInterchangePointLightNode::SetCustomLightFalloffExponent(float AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414353)

<a id="sym-414941"></a>

## UInterchangePointLightNode::GetCustomSourceRadius

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 154 · prototype

```
UE_API bool UInterchangePointLightNode::GetCustomSourceRadius(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414354)

<a id="sym-414942"></a>

## UInterchangePointLightNode::SetCustomSourceRadius

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 157 · prototype

```
UE_API bool UInterchangePointLightNode::SetCustomSourceRadius(float AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414355)

<a id="sym-414943"></a>

## UInterchangeSpotLightNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 172 · prototype

```
UE_API FString UInterchangeSpotLightNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414356)

<a id="sym-414944"></a>

## UInterchangeSpotLightNode::GetCustomInnerConeAngle

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 175 · prototype

```
UE_API bool UInterchangeSpotLightNode::GetCustomInnerConeAngle(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414357)

<a id="sym-414945"></a>

## UInterchangeSpotLightNode::SetCustomInnerConeAngle

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 178 · prototype

```
UE_API bool UInterchangeSpotLightNode::SetCustomInnerConeAngle(float AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414358)

<a id="sym-414946"></a>

## UInterchangeSpotLightNode::GetCustomOuterConeAngle

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 181 · prototype

```
UE_API bool UInterchangeSpotLightNode::GetCustomOuterConeAngle(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414359)

<a id="sym-414947"></a>

## UInterchangeSpotLightNode::SetCustomOuterConeAngle

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 184 · prototype

```
UE_API bool UInterchangeSpotLightNode::SetCustomOuterConeAngle(float AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414360)

<a id="sym-414948"></a>

## UInterchangeRectLightNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 199 · prototype

```
UE_API FString UInterchangeRectLightNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414361)

<a id="sym-414949"></a>

## UInterchangeRectLightNode::GetCustomSourceWidth

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 202 · prototype

```
UE_API bool UInterchangeRectLightNode::GetCustomSourceWidth(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414362)

<a id="sym-414950"></a>

## UInterchangeRectLightNode::SetCustomSourceWidth

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 205 · prototype

```
UE_API bool UInterchangeRectLightNode::SetCustomSourceWidth(float AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414363)

<a id="sym-414951"></a>

## UInterchangeRectLightNode::GetCustomSourceHeight

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 208 · prototype

```
UE_API bool UInterchangeRectLightNode::GetCustomSourceHeight(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414364)

<a id="sym-414952"></a>

## UInterchangeRectLightNode::SetCustomSourceHeight

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 211 · prototype

```
UE_API bool UInterchangeRectLightNode::SetCustomSourceHeight(float AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414365)

<a id="sym-414953"></a>

## UInterchangeDirectionalLightNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 225 · prototype

```
UE_API FString UInterchangeDirectionalLightNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414366)

<a id="sym-414954"></a>

## UInterchangeDirectionalLightNode::GetCustomLightSourceAngle

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 228 · prototype

```
UE_API bool UInterchangeDirectionalLightNode::GetCustomLightSourceAngle(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414367)

<a id="sym-414955"></a>

## UInterchangeDirectionalLightNode::SetCustomLightSourceAngle

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 231 · prototype

```
UE_API bool UInterchangeDirectionalLightNode::SetCustomLightSourceAngle(float AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414368)

<a id="sym-414956"></a>

## UInterchangeSkyLightNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 244 · prototype

```
UE_API FString UInterchangeSkyLightNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414369)

<a id="sym-414957"></a>

## UInterchangeSkyLightNode::GetCustomCubemapDependency

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 247 · prototype

```
UE_API bool UInterchangeSkyLightNode::GetCustomCubemapDependency(FString & TextureCubeNodeUid) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414370)

<a id="sym-414958"></a>

## UInterchangeSkyLightNode::SetCustomCubemapDependency

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 250 · prototype

```
UE_API bool UInterchangeSkyLightNode::SetCustomCubemapDependency(FString TextureCubeNodeUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414371)

<a id="sym-414959"></a>

## UInterchangeSkyLightNode::GetCustomSourceType

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 253 · prototype

```
UE_API bool UInterchangeSkyLightNode::GetCustomSourceType(EInterchangeSkyLightSourceType & SourceType) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414372)

<a id="sym-414960"></a>

## UInterchangeSkyLightNode::SetCustomSourceType

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeLightNode.h, строка 256 · prototype

```
UE_API bool UInterchangeSkyLightNode::SetCustomSourceType(EInterchangeSkyLightSourceType SourceType)
```

[Разбор связанной реализации](symbols-0415.md#sym-414373)

<a id="sym-414961"></a>

## UInterchangeMaterialInstanceNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 24 · prototype

```
UE_API FString UInterchangeMaterialInstanceNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414374)

Комментарий исходника

```
Return the node type name of the class. This is used when reporting errors.
```

<a id="sym-414962"></a>

## UInterchangeMaterialInstanceNode::GetIconName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 26 · prototype

```
UE_API FName UInterchangeMaterialInstanceNode::GetIconName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414375)

<a id="sym-414963"></a>

## UInterchangeMaterialInstanceNode::MakeNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 31 · prototype

```
UE_API FString UInterchangeMaterialInstanceNode::MakeNodeUid(const FStringView NodeName,const FStringView ParentNodeUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414376)

Комментарий исходника

```
Build and return a UID name for a material instance node.
```

<a id="sym-414964"></a>

## UInterchangeMaterialInstanceNode::Create

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 36 · prototype

```
UE_API UInterchangeMaterialInstanceNode * UInterchangeMaterialInstanceNode::Create(UInterchangeBaseNodeContainer * NodeContainer,const FStringView NodeName,const FStringView ParentNodeUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414377)

Комментарий исходника

```
Creates a new UInterchangeMaterialInstanceNode and adds it to NodeContainer as a translated node.
```

<a id="sym-414965"></a>

## UInterchangeMaterialInstanceNode::SetCustomParent

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 40 · prototype

```
UE_API bool UInterchangeMaterialInstanceNode::SetCustomParent(const FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414378)

Комментарий исходника

```
Path to an existing Material or the UID of a ShaderGraphNode
```

<a id="sym-414966"></a>

## UInterchangeMaterialInstanceNode::GetCustomParent

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 43 · prototype

```
UE_API bool UInterchangeMaterialInstanceNode::GetCustomParent(FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414379)

<a id="sym-414967"></a>

## UInterchangeMaterialInstanceNode::AddScalarParameterValue

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 46 · prototype

```
UE_API bool UInterchangeMaterialInstanceNode::AddScalarParameterValue(const FString & ParameterName,float AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414380)

<a id="sym-414968"></a>

## UInterchangeMaterialInstanceNode::GetScalarParameterValue

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 49 · prototype

```
UE_API bool UInterchangeMaterialInstanceNode::GetScalarParameterValue(const FString & ParameterName,float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414381)

<a id="sym-414969"></a>

## UInterchangeMaterialInstanceNode::AddVectorParameterValue

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 52 · prototype

```
UE_API bool UInterchangeMaterialInstanceNode::AddVectorParameterValue(const FString & ParameterName,const FLinearColor & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414382)

<a id="sym-414970"></a>

## UInterchangeMaterialInstanceNode::GetVectorParameterValue

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 55 · prototype

```
UE_API bool UInterchangeMaterialInstanceNode::GetVectorParameterValue(const FString & ParameterName,FLinearColor & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414383)

<a id="sym-414971"></a>

## UInterchangeMaterialInstanceNode::AddTextureParameterValue

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 58 · prototype

```
UE_API bool UInterchangeMaterialInstanceNode::AddTextureParameterValue(const FString & ParameterName,const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414384)

<a id="sym-414972"></a>

## UInterchangeMaterialInstanceNode::GetTextureParameterValue

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 61 · prototype

```
UE_API bool UInterchangeMaterialInstanceNode::GetTextureParameterValue(const FString & ParameterName,FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414385)

<a id="sym-414973"></a>

## UInterchangeMaterialInstanceNode::AddStaticSwitchParameterValue

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 64 · prototype

```
UE_API bool UInterchangeMaterialInstanceNode::AddStaticSwitchParameterValue(const FString & ParameterName,bool AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414386)

<a id="sym-414974"></a>

## UInterchangeMaterialInstanceNode::GetStaticSwitchParameterValue

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 67 · prototype

```
UE_API bool UInterchangeMaterialInstanceNode::GetStaticSwitchParameterValue(const FString & ParameterName,bool & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414387)

<a id="sym-414975"></a>

## UInterchangeMaterialInstanceNode::GetCustomBlendMode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 70 · prototype

```
UE_API bool UInterchangeMaterialInstanceNode::GetCustomBlendMode(int32 & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414388)

<a id="sym-414976"></a>

## UInterchangeMaterialInstanceNode::SetCustomBlendMode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 73 · prototype

```
UE_API bool UInterchangeMaterialInstanceNode::SetCustomBlendMode(int32 AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414389)

<a id="sym-414977"></a>

## UInterchangeMaterialInstanceNode::GetCustomTwoSided

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 76 · prototype

```
UE_API bool UInterchangeMaterialInstanceNode::GetCustomTwoSided(bool & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414390)

<a id="sym-414978"></a>

## UInterchangeMaterialInstanceNode::SetCustomTwoSided

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 79 · prototype

```
UE_API bool UInterchangeMaterialInstanceNode::SetCustomTwoSided(bool AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414391)

<a id="sym-414979"></a>

## UInterchangeMaterialInstanceNode::GetCustomEnableTessellation

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 82 · prototype

```
UE_API bool UInterchangeMaterialInstanceNode::GetCustomEnableTessellation(bool & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414392)

<a id="sym-414980"></a>

## UInterchangeMaterialInstanceNode::SetCustomEnableTessellation

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 85 · prototype

```
UE_API bool UInterchangeMaterialInstanceNode::SetCustomEnableTessellation(bool AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414393)

<a id="sym-414981"></a>

## UInterchangeMaterialInstanceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 89 · prototype

```
UInterchangeMaterialInstanceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(Parent)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414982"></a>

## UInterchangeMaterialInstanceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 90 · prototype

```
UInterchangeMaterialInstanceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(BlendMode)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414983"></a>

## UInterchangeMaterialInstanceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 91 · prototype

```
UInterchangeMaterialInstanceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(TwoSided)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414984"></a>

## UInterchangeMaterialInstanceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialInstanceNode.h, строка 92 · prototype

```
UInterchangeMaterialInstanceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(EnableTessellation)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414985"></a>

## UInterchangeMaterialReferenceNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialReferenceNode.h, строка 24 · prototype

```
UE_API FString UInterchangeMaterialReferenceNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414394)

<a id="sym-414986"></a>

## UInterchangeMaterialReferenceNode::GetCustomContentPath

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialReferenceNode.h, строка 29 · prototype

```
UE_API bool UInterchangeMaterialReferenceNode::GetCustomContentPath(FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414395)

Комментарий исходника

```
Gets the content path of the target material (e.g. "/Game/MyFolder/Red.Red")
```

<a id="sym-414987"></a>

## UInterchangeMaterialReferenceNode::SetCustomContentPath

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialReferenceNode.h, строка 33 · prototype

```
UE_API bool UInterchangeMaterialReferenceNode::SetCustomContentPath(const FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414396)

Комментарий исходника

```
Sets the content path of the target material (e.g. "/Game/MyFolder/Red.Red")
```

<a id="sym-414988"></a>

## UInterchangeMaterialReferenceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMaterialReferenceNode.h, строка 36 · prototype

```
UInterchangeMaterialReferenceNode::IMPLEMENT_NODE_ATTRIBUTE_KEY(ContentPath)
```

[Одноимённые определения макроса](macros.md#macro-659)

<a id="sym-414989"></a>

## UInterchangeMeshBundleNode::UInterchangeMeshBundleNode

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshBundleNode.h, строка 28 · prototype

```
UE_API UInterchangeMeshBundleNode::UInterchangeMeshBundleNode()
```

[Разбор связанной реализации](symbols-0415.md#sym-414397)

<a id="sym-414990"></a>

## UInterchangeMeshBundleNode::Serialize

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshBundleNode.h, строка 30 · prototype

```
UE_API void UInterchangeMeshBundleNode::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0415.md#sym-414398)

<a id="sym-414991"></a>

## UInterchangeMeshBundleNode::GetTypeName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshBundleNode.h, строка 32 · prototype

```
UE_API FString UInterchangeMeshBundleNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414399)

<a id="sym-414992"></a>

## UInterchangeMeshBundleNode::GetIconName

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshBundleNode.h, строка 33 · prototype

```
UE_API FName UInterchangeMeshBundleNode::GetIconName() const
```

[Разбор связанной реализации](symbols-0415.md#sym-414400)

<a id="sym-414993"></a>

## UInterchangeMeshBundleNode::AddMeshNodeTransform

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshBundleNode.h, строка 36 · prototype

```
UE_API bool UInterchangeMeshBundleNode::AddMeshNodeTransform(const FString & MeshNodeUid,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0415.md#sym-414401)

<a id="sym-414994"></a>

## UInterchangeMeshBundleNode::AddMeshNodeTransforms

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshBundleNode.h, строка 39 · prototype

```
UE_API bool UInterchangeMeshBundleNode::AddMeshNodeTransforms(const FString & MeshNodeUid,const TArray<FTransform> & Transforms)
```

[Разбор связанной реализации](symbols-0415.md#sym-414402)

<a id="sym-414995"></a>

## UInterchangeMeshBundleNode::GetMeshNodeUids

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshBundleNode.h, строка 42 · prototype

```
UE_API bool UInterchangeMeshBundleNode::GetMeshNodeUids(TArray<FString> & OutMeshNodeUids) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414403)

<a id="sym-414996"></a>

## UInterchangeMeshBundleNode::GetMeshNodeTransforms

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshBundleNode.h, строка 45 · prototype

```
UE_API bool UInterchangeMeshBundleNode::GetMeshNodeTransforms(const FString & MeshNodeUid,TArray<FTransform> & OutNodeTransforms) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414404)

<a id="sym-414997"></a>

## UInterchangeMeshBundleNode::RemoveMeshNodeUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshBundleNode.h, строка 48 · prototype

```
UE_API bool UInterchangeMeshBundleNode::RemoveMeshNodeUid(const FString & MeshLODNodeUid)
```

[Разбор связанной реализации](symbols-0415.md#sym-414405)

<a id="sym-414998"></a>

## UInterchangeMeshBundleNode::ResetMeshNodeUids

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshBundleNode.h, строка 51 · prototype

```
UE_API void UInterchangeMeshBundleNode::ResetMeshNodeUids()
```

[Разбор связанной реализации](symbols-0415.md#sym-414406)

<a id="sym-414999"></a>

## UInterchangeMeshBundleNode::GetCustomSkeletonDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshBundleNode.h, строка 55 · prototype

```
UE_API bool UInterchangeMeshBundleNode::GetCustomSkeletonDependencyUid(FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0415.md#sym-414407)

Комментарий исходника

```
Get the skeleton dependency UID for this bundle. Returns false if not set.
```

<a id="sym-415000"></a>

## UInterchangeMeshBundleNode::SetCustomSkeletonDependencyUid

Plugins/Interchange/Runtime/Source/Nodes/Public/InterchangeMeshBundleNode.h, строка 59 · prototype

```
UE_API bool UInterchangeMeshBundleNode::SetCustomSkeletonDependencyUid(const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-0415.md#sym-414408)

Комментарий исходника

```
Set the skeleton dependency UID. When set, this bundle represents a group of skinned meshes.
```

