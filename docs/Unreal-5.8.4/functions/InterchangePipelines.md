# InterchangePipelines

[Все модули](README.md)

## `` InterchangeGenericAudioPipeline:CreateSoundWaveFactoryNode ``

Создаёт SoundWaveFactoryNode для заданного SoundWaveNode, если он ещё не существует.
Инициализирует узел фабрики, задаёт путь к пользовательскому каталогу и определяет целевые узлы
как для фабрики, так и для Sound Wave.

Результат — `` UInterchangeAudioSoundWaveFactoryNode* ``.

Категория — Interchange.

Флаги — Final, RequiredAPI, Native, Protected, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SoundWaveNode `` | `` UInterchangeAudioSoundWaveNode* `` | const | — |

`` /Script/InterchangePipelines.InterchangeGenericAudioPipeline:CreateSoundWaveFactoryNode ``

## `` InterchangePipelineMeshesUtilities:CreateInterchangePipelineMeshesUtilities ``

Создать экземпляр UInterchangePipelineMeshesUtilities.

Результат — `` UInterchangePipelineMeshesUtilities* ``.

Категория — Interchange | Pipeline | Meshes.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BaseNodeContainer `` | `` UInterchangeBaseNodeContainer* `` | — | — |

`` /Script/InterchangePipelines.InterchangePipelineMeshesUtilities:CreateInterchangePipelineMeshesUtilities ``

## `` InterchangePipelineMeshesUtilities:GetAllGeometryCacheGeometry ``

Получить уникальные идентификаторы всей геометрии из кэша.

Результат — `` void ``.

Категория — Interchange | Pipeline | Meshes.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshGeometryUids `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangePipelines.InterchangePipelineMeshesUtilities:GetAllGeometryCacheGeometry ``

## `` InterchangePipelineMeshesUtilities:GetAllGeometryCacheInstance ``

Получить уникальные идентификаторы всех экземпляров геометрии из кэша.

Результат — `` void ``.

Категория — Interchange | Pipeline | Meshes.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshInstanceUids `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangePipelines.InterchangePipelineMeshesUtilities:GetAllGeometryCacheInstance ``

## `` InterchangePipelineMeshesUtilities:GetAllMeshGeometry ``

Получить уникальные идентификаторы всех элементов геометрии сетки.

Результат — `` void ``.

Категория — Interchange | Pipeline | Meshes.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshGeometryUids `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangePipelines.InterchangePipelineMeshesUtilities:GetAllMeshGeometry ``

## `` InterchangePipelineMeshesUtilities:GetAllMeshGeometryNotInstanced ``

Получить уникальные идентификаторы всех элементов геометрии сетки без экземпляров.

Результат — `` void ``.

Категория — Interchange | Pipeline | Meshes.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshGeometryUids `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangePipelines.InterchangePipelineMeshesUtilities:GetAllMeshGeometryNotInstanced ``

## `` InterchangePipelineMeshesUtilities:GetAllMeshInstanceUids ``

Получить уникальные идентификаторы всех экземпляров сетки.

Результат — `` void ``.

Категория — Interchange | Pipeline | Meshes.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshInstanceUids `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangePipelines.InterchangePipelineMeshesUtilities:GetAllMeshInstanceUids ``

## `` InterchangePipelineMeshesUtilities:GetAllMeshInstanceUidsUsingMeshGeometryUid ``

Получить все уникальные идентификаторы экземпляров сетки, которые используют уникальный идентификатор геометрии сетки.

Результат — `` void ``.

Категория — Interchange | Pipeline | Meshes.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshGeometryUid `` | `` FString `` | — | — |
| `` MeshInstanceUids `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangePipelines.InterchangePipelineMeshesUtilities:GetAllMeshInstanceUidsUsingMeshGeometryUid ``

## `` InterchangePipelineMeshesUtilities:GetAllSkinnedMeshGeometry ``

Получить уникальные идентификаторы всех элементов геометрии сетки с оболочкой.

Результат — `` void ``.

Категория — Interchange | Pipeline | Meshes.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshGeometryUids `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangePipelines.InterchangePipelineMeshesUtilities:GetAllSkinnedMeshGeometry ``

## `` InterchangePipelineMeshesUtilities:GetAllSkinnedMeshInstance ``

Получить уникальные идентификаторы всех экземпляров сетки с оболочкой.

Результат — `` void ``.

Категория — Interchange | Pipeline | Meshes.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshInstanceUids `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangePipelines.InterchangePipelineMeshesUtilities:GetAllSkinnedMeshInstance ``

## `` InterchangePipelineMeshesUtilities:GetAllStaticMeshGeometry ``

Получить уникальные идентификаторы всех элементов геометрии статичной сетки.

Результат — `` void ``.

Категория — Interchange | Pipeline | Meshes.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshGeometryUids `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangePipelines.InterchangePipelineMeshesUtilities:GetAllStaticMeshGeometry ``

## `` InterchangePipelineMeshesUtilities:GetAllStaticMeshInstance ``

Получить уникальные идентификаторы всех экземпляров статичной сетки.

Результат — `` void ``.

Категория — Interchange | Pipeline | Meshes.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshInstanceUids `` | `` TArray<FString> `` | out | — |
| `` bAllowNotVisibles `` | `` bool `` | const | `` true `` |

`` /Script/InterchangePipelines.InterchangePipelineMeshesUtilities:GetAllStaticMeshInstance ``

## `` InterchangePipelineMeshesUtilities:GetMeshGeometryByUid ``

Получить сетку геометрии по уникальному идентификатору.

Результат — `` FInterchangeMeshGeometry ``.

Категория — Interchange | Pipeline | Meshes.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshGeometryUid `` | `` FString `` | — | — |

`` /Script/InterchangePipelines.InterchangePipelineMeshesUtilities:GetMeshGeometryByUid ``

## `` InterchangePipelineMeshesUtilities:GetMeshGeometrySkeletonRootUid ``

Вернуть уникальный идентификатор корневого узла скелета. Это уникальный идентификатор узла UInterchangeSceneNode специализированного типа "Шарнир".
Вернуть пустую строку, если параметр MeshGeometryUid не указывает ни на что.

Результат — `` FString ``.

Категория — Interchange | Pipeline | Meshes.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshGeometryUid `` | `` FString `` | — | — |

`` /Script/InterchangePipelines.InterchangePipelineMeshesUtilities:GetMeshGeometrySkeletonRootUid ``

## `` InterchangePipelineMeshesUtilities:GetMeshInstanceByUid ``

Получить экземпляр сетки по уникальному идентификатору.

Результат — `` FInterchangeMeshInstance ``.

Категория — Interchange | Pipeline | Meshes.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshInstanceUid `` | `` FString `` | — | — |

`` /Script/InterchangePipelines.InterchangePipelineMeshesUtilities:GetMeshInstanceByUid ``

## `` InterchangePipelineMeshesUtilities:GetMeshInstanceSkeletonRootUid ``

Вернуть уникальный идентификатор корневого узла скелета. Это уникальный идентификатор узла UInterchangeSceneNode специализированного типа "Шарнир".
Вернуть пустую строку, если параметр MeshInstanceUid не указывает ни на что.

Результат — `` FString ``.

Категория — Interchange | Pipeline | Meshes.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshInstanceUid `` | `` FString `` | — | — |

`` /Script/InterchangePipelines.InterchangePipelineMeshesUtilities:GetMeshInstanceSkeletonRootUid ``

## `` InterchangePipelineMeshesUtilities:IsValidMeshGeometryUid ``

Вернуть значение true при наличии FInterchangeMeshGeometry, соответствующей ключу MeshInstanceUid.

Результат — `` bool ``.

Категория — Interchange | Pipeline | Meshes.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshGeometryUid `` | `` FString `` | — | — |

`` /Script/InterchangePipelines.InterchangePipelineMeshesUtilities:IsValidMeshGeometryUid ``

## `` InterchangePipelineMeshesUtilities:IsValidMeshInstanceUid ``

Вернуть значение true при наличии FInterchangeMeshInstance, соответствующего ключу MeshInstanceUid.

Результат — `` bool ``.

Категория — Interchange | Pipeline | Meshes.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshInstanceUid `` | `` FString `` | — | — |

`` /Script/InterchangePipelines.InterchangePipelineMeshesUtilities:IsValidMeshInstanceUid ``

## `` InterchangePipelineMeshesUtilities:SetContext ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange | Pipeline | Meshes.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FInterchangePipelineMeshesUtilitiesContext `` | out, reference, const | — |

`` /Script/InterchangePipelines.InterchangePipelineMeshesUtilities:SetContext ``

