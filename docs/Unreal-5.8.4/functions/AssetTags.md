# AssetTags

[Все модули](README.md)

## `` AssetTagsSubsystem:AddAssetDataToCollection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` AssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/AssetTags.AssetTagsSubsystem:AddAssetDataToCollection ``

## `` AssetTagsSubsystem:AddAssetDatasToCollection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` AssetDatas `` | `` TArray<FAssetData> `` | out, reference, const | — |

`` /Script/AssetTags.AssetTagsSubsystem:AddAssetDatasToCollection ``

## `` AssetTagsSubsystem:AddAssetPtrToCollection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` AssetPtr `` | `` UObject* `` | const | — |

`` /Script/AssetTags.AssetTagsSubsystem:AddAssetPtrToCollection ``

## `` AssetTagsSubsystem:AddAssetPtrsToCollection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` AssetPtrs `` | `` TArray<UObject*> `` | out, reference, const | — |

`` /Script/AssetTags.AssetTagsSubsystem:AddAssetPtrsToCollection ``

## `` AssetTagsSubsystem:AddAssetToCollection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` AssetPathName `` | `` FName `` | const | — |

`` /Script/AssetTags.AssetTagsSubsystem:AddAssetToCollection ``

## `` AssetTagsSubsystem:AddAssetsToCollection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` AssetPathNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/AssetTags.AssetTagsSubsystem:AddAssetsToCollection ``

## `` AssetTagsSubsystem:CollectionExists ``

Проверить, существует или нет данная коллекция.
Используется для доступа в игре. Во всех остальных случаях рекомендуется использовать подсистему сценариев диспетчера коллекций.

@param Name Название тестируемой коллекции.

@return Возвращает "true", если коллекция существует, иначе — "false".

Результат — `` bool ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |

`` /Script/AssetTags.AssetTagsSubsystem:CollectionExists ``

## `` AssetTagsSubsystem:CreateCollection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` ShareType `` | `` ECollectionScriptingShareType `` | const | — |

`` /Script/AssetTags.AssetTagsSubsystem:CreateCollection ``

## `` AssetTagsSubsystem:DestroyCollection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |

`` /Script/AssetTags.AssetTagsSubsystem:DestroyCollection ``

## `` AssetTagsSubsystem:EmptyCollection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |

`` /Script/AssetTags.AssetTagsSubsystem:EmptyCollection ``

## `` AssetTagsSubsystem:GetAssetsInCollection ``

Получить ресурсы в данной коллекции.
Используется для доступа в игре. Во всех остальных случаях рекомендуется использовать подсистему сценариев диспетчера коллекций.

@param Name Название тестируемой коллекции.

@return Возвращает ресурсы в данной коллекции.

Результат — `` TArray<FAssetData> ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |

`` /Script/AssetTags.AssetTagsSubsystem:GetAssetsInCollection ``

## `` AssetTagsSubsystem:GetCollections ``

Получить названия всех доступных коллекций.
Используется для доступа в игре. Во всех остальных случаях рекомендуется использовать подсистему сценариев диспетчера коллекций.

@return Возвращает названия всех доступных коллекций.

Результат — `` TArray<FName> ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/AssetTags.AssetTagsSubsystem:GetCollections ``

## `` AssetTagsSubsystem:GetCollectionsContainingAsset ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FName> ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPathName `` | `` FName `` | const | — |

`` /Script/AssetTags.AssetTagsSubsystem:GetCollectionsContainingAsset ``

## `` AssetTagsSubsystem:GetCollectionsContainingAssetData ``

Получить названия коллекций, содержащих заданный ресурс.
Используется для доступа в игре. Во всех остальных случаях рекомендуется использовать подсистему сценариев диспетчера коллекций.

@param AssetData Тестируемый ресурс.

@return Возвращает названия коллекций, содержащих данный ресурс.

Результат — `` TArray<FName> ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/AssetTags.AssetTagsSubsystem:GetCollectionsContainingAssetData ``

## `` AssetTagsSubsystem:GetCollectionsContainingAssetPtr ``

Получить названия коллекций, содержащих заданный ресурс.
Используется для доступа в игре. Во всех остальных случаях рекомендуется использовать подсистему сценариев диспетчера коллекций.

@param AssetPtr Тестируемый ресурс.

@return Возвращает названия коллекций, содержащих данный ресурс.

Результат — `` TArray<FName> ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPtr `` | `` UObject* `` | const | — |

`` /Script/AssetTags.AssetTagsSubsystem:GetCollectionsContainingAssetPtr ``

## `` AssetTagsSubsystem:K2_AddAssetToCollection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` AssetPath `` | `` FSoftObjectPath `` | out, reference, const | — |

`` /Script/AssetTags.AssetTagsSubsystem:K2_AddAssetToCollection ``

## `` AssetTagsSubsystem:K2_AddAssetsToCollection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` AssetPaths `` | `` TArray<FSoftObjectPath> `` | out, reference, const | — |

`` /Script/AssetTags.AssetTagsSubsystem:K2_AddAssetsToCollection ``

## `` AssetTagsSubsystem:K2_GetCollectionsContainingAsset ``

Получить названия коллекций, содержащих заданный ресурс.
Используется для доступа в игре. Во всех остальных случаях рекомендуется использовать подсистему сценариев диспетчера коллекций.

@param AssetPathName Тестируемый ресурс (путь к нему, например /Game/MyFolder/MyAsset.MyAsset).

@return Возвращает названия коллекций, содержащих данный ресурс.

Результат — `` TArray<FName> ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPath `` | `` FSoftObjectPath `` | out, reference, const | — |

`` /Script/AssetTags.AssetTagsSubsystem:K2_GetCollectionsContainingAsset ``

## `` AssetTagsSubsystem:K2_RemoveAssetFromCollection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` AssetPath `` | `` FSoftObjectPath `` | out, reference, const | — |

`` /Script/AssetTags.AssetTagsSubsystem:K2_RemoveAssetFromCollection ``

## `` AssetTagsSubsystem:K2_RemoveAssetsFromCollection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` AssetPaths `` | `` TArray<FSoftObjectPath> `` | out, reference, const | — |

`` /Script/AssetTags.AssetTagsSubsystem:K2_RemoveAssetsFromCollection ``

## `` AssetTagsSubsystem:RemoveAssetDataFromCollection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` AssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/AssetTags.AssetTagsSubsystem:RemoveAssetDataFromCollection ``

## `` AssetTagsSubsystem:RemoveAssetDatasFromCollection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` AssetDatas `` | `` TArray<FAssetData> `` | out, reference, const | — |

`` /Script/AssetTags.AssetTagsSubsystem:RemoveAssetDatasFromCollection ``

## `` AssetTagsSubsystem:RemoveAssetFromCollection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` AssetPathName `` | `` FName `` | const | — |

`` /Script/AssetTags.AssetTagsSubsystem:RemoveAssetFromCollection ``

## `` AssetTagsSubsystem:RemoveAssetPtrFromCollection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` AssetPtr `` | `` UObject* `` | const | — |

`` /Script/AssetTags.AssetTagsSubsystem:RemoveAssetPtrFromCollection ``

## `` AssetTagsSubsystem:RemoveAssetPtrsFromCollection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` AssetPtrs `` | `` TArray<UObject*> `` | out, reference, const | — |

`` /Script/AssetTags.AssetTagsSubsystem:RemoveAssetPtrsFromCollection ``

## `` AssetTagsSubsystem:RemoveAssetsFromCollection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` AssetPathNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/AssetTags.AssetTagsSubsystem:RemoveAssetsFromCollection ``

## `` AssetTagsSubsystem:RenameCollection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` NewName `` | `` FName `` | const | — |

`` /Script/AssetTags.AssetTagsSubsystem:RenameCollection ``

## `` AssetTagsSubsystem:ReparentCollection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AssetTags.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` NewParentName `` | `` FName `` | const | — |

`` /Script/AssetTags.AssetTagsSubsystem:ReparentCollection ``

