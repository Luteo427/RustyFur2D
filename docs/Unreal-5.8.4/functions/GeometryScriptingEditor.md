# GeometryScriptingEditor

[Все модули](README.md)

## `` GeneratedDynamicMeshActor:CopyPropertiesFromStaticMesh ``

Попытаться скопировать свойства актора из StaticMeshActor. При необходимости можно скопировать список материалов DynamicMeshComponent в StaticMeshComponent.
Эта функция полезна, например, при замене StaticMeshActor на DynamicMeshActor, поскольку она позволяет сохранить
многие настроенные параметры актора (например, назначенные элементы DataLayers)

Результат — `` void ``.

Категория — DynamicMeshActor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMeshActor `` | `` AStaticMeshActor* `` | — | — |
| `` bCopyComponentMaterials `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingEditor.GeneratedDynamicMeshActor:CopyPropertiesFromStaticMesh ``

## `` GeneratedDynamicMeshActor:CopyPropertiesToStaticMesh ``

Попытаться скопировать свойства актора в StaticMeshActor. При необходимости можно скопировать список материалов DynamicMeshComponent в StaticMeshComponent.
Эта функция полезна, например, при замене DynamicMeshActor на StaticMeshActor, поскольку она позволяет сохранить
многие настроенные параметры актора (например, назначенные элементы DataLayers)

Результат — `` void ``.

Категория — DynamicMeshActor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMeshActor `` | `` AStaticMeshActor* `` | — | — |
| `` bCopyComponentMaterials `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingEditor.GeneratedDynamicMeshActor:CopyPropertiesToStaticMesh ``

## `` GeneratedDynamicMeshActor:IncrementProgress ``

Вызывайте эту функцию из OnRebuildGeneratedMesh для обновления отслеживания хода выполнения.

Результат — `` void ``.

Категория — DynamicMeshActor|Progress.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NumSteps `` | `` int32 `` | — | — |
| `` Message `` | `` FString `` | — | — |

`` /Script/GeometryScriptingEditor.GeneratedDynamicMeshActor:IncrementProgress ``

## `` GeneratedDynamicMeshActor:MarkForMeshRebuild ``

Отметить этот актор как изменённый, чтобы запустить функцию OnRebuildGeneratedMesh

Результат — `` void ``.

Категория — DynamicMeshActor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bImmediate `` | `` bool `` | — | `` false `` |
| `` bImmediateEvenIfFrozen `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingEditor.GeneratedDynamicMeshActor:MarkForMeshRebuild ``

## `` GeneratedDynamicMeshActor:OnRebuildGeneratedMesh ``

Это событие будет инициировано для уведомления схемы о необходимости пересборки
сгенерированной сетки. Подклассы схемы GeneratedDynamicMeshActor должны пересобрать свои
сетки для этого события, вместо того чтобы делать это напрямую из сценария конструирования.

Результат — `` void ``.

Категория — Events.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryScriptingEditor.GeneratedDynamicMeshActor:OnRebuildGeneratedMesh ``

## `` GeometryScriptLibrary_CreateNewAssetFunctions:CreateNewSkeletalMeshAssetFromMesh ``

Создать новый ресурс SkeletalMesh из DynamicMesh и скелета.
Сохранить ресурс в местоположении AssetPathAndName.

Результат — `` USkeletalMesh* ``.

Категория — GeometryScript|AssetManagement.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromDynamicMesh `` | `` UDynamicMesh* `` | — | — |
| `` InSkeleton `` | `` USkeleton* `` | — | — |
| `` AssetPathAndName `` | `` FString `` | — | — |
| `` Options `` | `` FGeometryScriptCreateNewSkeletalMeshAssetOptions `` | — | — |
| `` Outcome `` | `` EGeometryScriptOutcomePins `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingEditor.GeometryScriptLibrary_CreateNewAssetFunctions:CreateNewSkeletalMeshAssetFromMesh ``

## `` GeometryScriptLibrary_CreateNewAssetFunctions:CreateNewSkeletalMeshAssetFromMeshLODs ``

Создать новый ресурс SkeletalMesh из сборника уровней детализации, представленных массивом DynamicMesh и скелетом.
Сохранить ресурс в местоположении AssetPathAndName.

Результат — `` USkeletalMesh* ``.

Категория — GeometryScript|AssetManagement.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromDynamicMeshLODs `` | `` TArray<UDynamicMesh*> `` | — | — |
| `` InSkeleton `` | `` USkeleton* `` | — | — |
| `` AssetPathAndName `` | `` FString `` | — | — |
| `` Options `` | `` FGeometryScriptCreateNewSkeletalMeshAssetOptions `` | — | — |
| `` Outcome `` | `` EGeometryScriptOutcomePins `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingEditor.GeometryScriptLibrary_CreateNewAssetFunctions:CreateNewSkeletalMeshAssetFromMeshLODs ``

## `` GeometryScriptLibrary_CreateNewAssetFunctions:CreateNewStaticMeshAssetFromMesh ``

Создать новый ресурс StaticMesh из DynamicMesh. Сохранить ресурс в местоположении AssetPathAndName.

Результат — `` UStaticMesh* ``.

Категория — GeometryScript|AssetManagement.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromDynamicMesh `` | `` UDynamicMesh* `` | — | — |
| `` AssetPathAndName `` | `` FString `` | — | — |
| `` Options `` | `` FGeometryScriptCreateNewStaticMeshAssetOptions `` | — | — |
| `` Outcome `` | `` EGeometryScriptOutcomePins `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingEditor.GeometryScriptLibrary_CreateNewAssetFunctions:CreateNewStaticMeshAssetFromMesh ``

## `` GeometryScriptLibrary_CreateNewAssetFunctions:CreateNewStaticMeshAssetFromMeshLODs ``

Создать новый ресурс StaticMesh из сборника уровней детализации, представленного массивом DynamicMesh.
Сохранить ресурс в местоположении AssetPathAndName.

Результат — `` UStaticMesh* ``.

Категория — GeometryScript|AssetManagement.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromDynamicMesh `` | `` TArray<UDynamicMesh*> `` | — | — |
| `` AssetPathAndName `` | `` FString `` | — | — |
| `` Options `` | `` FGeometryScriptCreateNewStaticMeshAssetOptions `` | — | — |
| `` Outcome `` | `` EGeometryScriptOutcomePins `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingEditor.GeometryScriptLibrary_CreateNewAssetFunctions:CreateNewStaticMeshAssetFromMeshLODs ``

## `` GeometryScriptLibrary_CreateNewAssetFunctions:CreateNewTexture2DAsset ``

В метаданных движка назначение этой функции не описано.

Результат — `` UTexture2D* ``.

Категория — GeometryScript|AssetManagement.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromTexture `` | `` UTexture2D* `` | — | — |
| `` AssetPathAndName `` | `` FString `` | — | — |
| `` Options `` | `` FGeometryScriptCreateNewTexture2DAssetOptions `` | — | — |
| `` Outcome `` | `` EGeometryScriptOutcomePins `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingEditor.GeometryScriptLibrary_CreateNewAssetFunctions:CreateNewTexture2DAsset ``

## `` GeometryScriptLibrary_CreateNewAssetFunctions:CreateNewVolumeFromMesh ``

Создать новую область на основе динамической сетки в указанном мире.

Результат — `` AVolume* ``.

Категория — GeometryScript|AssetManagement.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromDynamicMesh `` | `` UDynamicMesh* `` | — | — |
| `` CreateInWorld `` | `` UWorld* `` | out, reference | — |
| `` ActorTransform `` | `` FTransform `` | — | — |
| `` BaseActorName `` | `` FString `` | — | — |
| `` Options `` | `` FGeometryScriptCreateNewVolumeFromMeshOptions `` | — | — |
| `` Outcome `` | `` EGeometryScriptOutcomePins `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingEditor.GeometryScriptLibrary_CreateNewAssetFunctions:CreateNewVolumeFromMesh ``

## `` GeometryScriptLibrary_CreateNewAssetFunctions:CreateNewVolumeFromMesh_WorldContext ``

Создать новую область на основе динамической сетки в том же мире, что и вызывающая схема.

Результат — `` AVolume* ``.

Категория — GeometryScript|AssetManagement.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` FromDynamicMesh `` | `` UDynamicMesh* `` | — | — |
| `` ActorTransform `` | `` FTransform `` | — | — |
| `` BaseActorName `` | `` FString `` | — | — |
| `` Options `` | `` FGeometryScriptCreateNewVolumeFromMeshOptions `` | — | — |
| `` Outcome `` | `` EGeometryScriptOutcomePins `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingEditor.GeometryScriptLibrary_CreateNewAssetFunctions:CreateNewVolumeFromMesh_WorldContext ``

## `` GeometryScriptLibrary_CreateNewAssetFunctions:CreateUniqueNewAssetPathName ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — GeometryScript|AssetManagement.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetFolderPath `` | `` FString `` | — | — |
| `` BaseAssetName `` | `` FString `` | — | — |
| `` UniqueAssetPathAndName `` | `` FString `` | out | — |
| `` UniqueAssetName `` | `` FString `` | out | — |
| `` Options `` | `` FGeometryScriptUniqueAssetNameOptions `` | — | — |
| `` Outcome `` | `` EGeometryScriptOutcomePins `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingEditor.GeometryScriptLibrary_CreateNewAssetFunctions:CreateUniqueNewAssetPathName ``

## `` GeometryScriptLibrary_EditorDynamicMeshFunctions:BeginTrackedMeshChange ``

Сохранить текущее состояние TargetMesh, чтобы иметь возможность сгенерировать изменение, которое можно будет отменить или восстановить
после изменения TargetMesh с помощью EmitTrackedMeshChange().
@param ChangeTracker Выходная структура, содержащая состояние TargetMesh

Результат — `` UDynamicMesh* ``.

Категория — DynamicMesh|Changes.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` ChangeTracker `` | `` FDynamicMeshChangeContainer `` | out | — |

`` /Script/GeometryScriptingEditor.GeometryScriptLibrary_EditorDynamicMeshFunctions:BeginTrackedMeshChange ``

## `` GeometryScriptLibrary_EditorDynamicMeshFunctions:EmitTrackedMeshChange ``

Выполнить отмену/повтор изменения для изменённой TargetMesh с учётом информации ChangeTracker, которая
была сохранена (с помощью вызова BeginTrackedMeshChange) до изменения TargetMesh. Эта функция должна
вызываться в контексте транзакции (т. е. пары BeginTransaction/EndTransaction)

Результат — `` UDynamicMesh* ``.

Категория — DynamicMesh|Changes.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` ChangeTracker `` | `` FDynamicMeshChangeContainer `` | out, reference | — |

`` /Script/GeometryScriptingEditor.GeometryScriptLibrary_EditorDynamicMeshFunctions:EmitTrackedMeshChange ``

## `` GeometryScriptLibrary_EditorDynamicMeshFunctions:FetchDebugMesh ``

Забрать отладку, которую FDynamicMesh3 сохранила с DebugMeshName из глобального хранилища отладочных сеток, и копировать в ToTargetMesh.
Если DebugMeshName не существует, будет возвращён куб.
@param bClearDebugMesh если true, отладочная сетка будет удалена из глобального хранилища
@param bDebugMeshExists вернёт значение true, если DebugMeshName существовало

Результат — `` UDynamicMesh* ``.

Категория — DynamicMesh|Changes.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DebugMeshName `` | `` FString `` | — | — |
| `` ToTargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` bClearDebugMesh `` | `` bool `` | — | — |
| `` bDebugMeshExists `` | `` bool `` | out | — |

`` /Script/GeometryScriptingEditor.GeometryScriptLibrary_EditorDynamicMeshFunctions:FetchDebugMesh ``

## `` GeometryScriptLibrary_EditorDynamicMeshFunctions:StashDebugMesh ``

Сохранить копию TargetMesh с названием DebugMeshName.
Позже сетку можно восстановить с помощью FetchDebugMesh.
@warning Эта функция хранит сетку в глобальной структуре данных, вызывающей стороне следует избегать хранения большого количества сеток отладки

Результат — `` UDynamicMesh* ``.

Категория — DynamicMesh|Changes.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` DebugMeshName `` | `` FString `` | — | — |

`` /Script/GeometryScriptingEditor.GeometryScriptLibrary_EditorDynamicMeshFunctions:StashDebugMesh ``

## `` GeometryScriptLibrary_EditorTextureMapFunctions:ChannelPack ``

В метаданных движка назначение этой функции не описано.

Результат — `` FGeometryScriptChannelPackResult ``.

Категория — GeometryScript|TextureUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RChannelSource `` | `` FGeometryScriptChannelPackSource `` | — | — |
| `` GChannelSource `` | `` FGeometryScriptChannelPackSource `` | — | — |
| `` BChannelSource `` | `` FGeometryScriptChannelPackSource `` | — | — |
| `` AChannelSource `` | `` FGeometryScriptChannelPackSource `` | — | — |
| `` OutputSRGB `` | `` bool `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingEditor.GeometryScriptLibrary_EditorTextureMapFunctions:ChannelPack ``

## `` GeometryScriptLibrary_OpenSubdivFunctions:ApplyPolygroupCatmullClarkSubD ``

В метаданных движка назначение этой функции не описано.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|OpenSubdiv.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromDynamicMesh `` | `` UDynamicMesh* `` | — | — |
| `` Subdivisions `` | `` int32 `` | — | — |
| `` GroupLayer `` | `` FGeometryScriptGroupLayer `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingEditor.GeometryScriptLibrary_OpenSubdivFunctions:ApplyPolygroupCatmullClarkSubD ``

## `` GeometryScriptLibrary_OpenSubdivFunctions:ApplyTriangleLoopSubD ``

В метаданных движка назначение этой функции не описано.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|OpenSubdiv.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromDynamicMesh `` | `` UDynamicMesh* `` | — | — |
| `` Subdivisions `` | `` int32 `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingEditor.GeometryScriptLibrary_OpenSubdivFunctions:ApplyTriangleLoopSubD ``

