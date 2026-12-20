# UnrealEd

[Все модули](README.md)

## `` ActorGroupingUtils:AddSelectedToGroup ``

Активирует режим \'Добавить в группу\', дающий пользователю возможность выбрать группу, чтобы добавить в неё выбранное

Результат — `` void ``.

Категория — Editor Scripting | Actor Grouping.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/UnrealEd.ActorGroupingUtils:AddSelectedToGroup ``

## `` ActorGroupingUtils:CanGroupActors ``

Проверить, можно ли сгруппировать предоставленный список акторов

Результат — `` bool ``.

Категория — Editor Scripting | Actor Grouping.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorsToGroup `` | `` TArray<AActor*> `` | out, reference, const | — |

`` /Script/UnrealEd.ActorGroupingUtils:CanGroupActors ``

## `` ActorGroupingUtils:CanGroupSelectedActors ``

Проверить возможность группировки выбранных в акторов

Результат — `` bool ``.

Категория — Editor Scripting | Actor Grouping.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/UnrealEd.ActorGroupingUtils:CanGroupSelectedActors ``

## `` ActorGroupingUtils:Get ``

Удобный метод доступа к утилитам группировки в схемах или сценариях

Результат — `` UActorGroupingUtils* ``.

Категория — Editor Scripting | Actor Grouping.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/UnrealEd.ActorGroupingUtils:Get ``

## `` ActorGroupingUtils:GroupActors ``

Создаёт новую группу из предоставленного списка акторов, при этом акторы удаляются их тех групп, в которые они уже входят

Результат — `` AGroupActor* ``.

Категория — Editor Scripting | Actor Grouping.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorsToGroup `` | `` TArray<AActor*> `` | out, reference, const | — |

`` /Script/UnrealEd.ActorGroupingUtils:GroupActors ``

## `` ActorGroupingUtils:GroupSelected ``

Создаёт новую группу из выбранных акторов, при этом акторы удаляются их тех групп, в которые они уже входят

Результат — `` AGroupActor* ``.

Категория — Editor Scripting | Actor Grouping.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/UnrealEd.ActorGroupingUtils:GroupSelected ``

## `` ActorGroupingUtils:IsGroupingActive ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | Actor Grouping.

Флаги — Final, Native, Static, Public, BlueprintCallable.

`` /Script/UnrealEd.ActorGroupingUtils:IsGroupingActive ``

## `` ActorGroupingUtils:LockSelectedGroups ``

Блокирует любые группы в выбранных элементах

Результат — `` void ``.

Категория — Editor Scripting | Actor Grouping.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/UnrealEd.ActorGroupingUtils:LockSelectedGroups ``

## `` ActorGroupingUtils:RemoveSelectedFromGroup ``

Удаляет выбранные группы и акторы из их непосредственных родителей.
Если удаляются все акторы и подгруппы, родительская группа уничтожается.

Результат — `` void ``.

Категория — Editor Scripting | Actor Grouping.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/UnrealEd.ActorGroupingUtils:RemoveSelectedFromGroup ``

## `` ActorGroupingUtils:SetGroupingActive ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Actor Grouping.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInGroupingActive `` | `` bool `` | — | — |

`` /Script/UnrealEd.ActorGroupingUtils:SetGroupingActive ``

## `` ActorGroupingUtils:UngroupActors ``

Распускает любые группы, к которым принадлежат предоставленные акторы, и не пытается поддерживать иерархию

Результат — `` void ``.

Категория — Editor Scripting | Actor Grouping.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorsToUngroup `` | `` TArray<AActor*> `` | out, reference, const | — |

`` /Script/UnrealEd.ActorGroupingUtils:UngroupActors ``

## `` ActorGroupingUtils:UngroupSelected ``

Распускает группы в выбранных элементах, не пытаясь сохранить иерархию

Результат — `` void ``.

Категория — Editor Scripting | Actor Grouping.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/UnrealEd.ActorGroupingUtils:UngroupSelected ``

## `` ActorGroupingUtils:UnlockSelectedGroups ``

Разблокирует группы в выбранных элементах

Результат — `` void ``.

Категория — Editor Scripting | Actor Grouping.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/UnrealEd.ActorGroupingUtils:UnlockSelectedGroups ``

## `` AssetEditorOpenDebugObjectDynamic__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DebugObject `` | `` UObject* `` | — | — |

`` /Script/UnrealEd.AssetEditorOpenDebugObjectDynamic__DelegateSignature ``

## `` AssetEditorSubsystem:CloseAllEditorsForAsset ``

Закрыть все активные редакторы для указанного ресурса и вернуть количество закрытых редакторов

Результат — `` int32 ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Asset `` | `` UObject* `` | — | — |

`` /Script/UnrealEd.AssetEditorSubsystem:CloseAllEditorsForAsset ``

## `` AssetEditorSubsystem:OpenEditorForAssets ``

Пытается открыть редактор для всех указанных ресурсов.
Если какие-либо ресурсы уже открыты, для них не будет создаваться новый редактор.
Если все ресурсы одного типа, вспомогательное действие AssetTypeAction (если оно существует) отвечает за детали того, как следует обрабатывать одновременное открытие нескольких ресурсов.

Результат — `` bool ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Assets `` | `` TArray<UObject*> `` | out, reference, const | — |
| `` OpenedMethod `` | `` EAssetTypeActivationOpenedMethod `` | const | `` Edit `` |

`` /Script/UnrealEd.AssetEditorSubsystem:OpenEditorForAssets ``

## `` AssetEditorToolkitMenuContext:GetEditingObjects ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<UObject*> ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/UnrealEd.AssetEditorToolkitMenuContext:GetEditingObjects ``

## `` AssetImportTask:GetObjects ``

Получить список импортированных объектов.
Учтите, что если импорт выполнялся асинхронно, эта функция будет заблокирована до готовности результатов.
Для проверки готовности асинхронных результатов используйте функцию IsAsyncImportComplete().

Результат — `` TArray<UObject*> ``.

Категория — Asset Import Task.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/UnrealEd.AssetImportTask:GetObjects ``

## `` AssetImportTask:IsAsyncImportComplete ``

Запрашивает, завершена или нет эта задача асинхронного импорта и готовы ли результаты для чтения.
В случае блокирующего импорта всегда возвращается значение true.

Результат — `` bool ``.

Категория — Asset Import Task.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/UnrealEd.AssetImportTask:IsAsyncImportComplete ``

## `` CollectionManagerScriptingSubsystem:AddAssetDataToCollection ``

Добавить заданный ресурс в заданную коллекцию.

@param Collection Коллекция, которую нужно изменить. Будет создаваться при отсутствии.
@param AssetData Добавляемый ресурс.

@return True, если коллекция была изменена, иначе — false (подробности ошибки приведены в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Collection `` | `` FCollectionScriptingRef `` | out, reference, const | — |
| `` AssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:AddAssetDataToCollection ``

## `` CollectionManagerScriptingSubsystem:AddAssetDatasToCollection ``

Добавить заданные ресурсы в заданную коллекцию.

@param Collection Коллекция, которую нужно изменить. Будет создаваться при отсутствии.
@param AssetDatas Добавляемые ресурсы.

@return True, если коллекция была изменена, иначе — false (подробности ошибки приведены в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Collection `` | `` FCollectionScriptingRef `` | out, reference, const | — |
| `` AssetDatas `` | `` TArray<FAssetData> `` | out, reference, const | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:AddAssetDatasToCollection ``

## `` CollectionManagerScriptingSubsystem:AddAssetPtrToCollection ``

Добавить заданный ресурс в заданную коллекцию.

@param Collection Коллекция, которую нужно изменить. Будет создаваться при отсутствии.
@param AssetPtr Добавляемый ресурс.

@return True, если коллекция была изменена, иначе — false (подробности ошибки приведены в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Collection `` | `` FCollectionScriptingRef `` | out, reference, const | — |
| `` AssetPtr `` | `` UObject* `` | const | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:AddAssetPtrToCollection ``

## `` CollectionManagerScriptingSubsystem:AddAssetPtrsToCollection ``

Добавить заданные ресурсы в заданную коллекцию.

@param Collection Коллекция, которую нужно изменить. Будет создаваться при отсутствии.
@param AssetPtrs Добавляемые ресурсы.

@return True, если коллекция была изменена, иначе — false (подробности ошибки приведены в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Collection `` | `` FCollectionScriptingRef `` | out, reference, const | — |
| `` AssetPtrs `` | `` TArray<UObject*> `` | out, reference, const | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:AddAssetPtrsToCollection ``

## `` CollectionManagerScriptingSubsystem:AddAssetToCollection ``

Добавить заданный ресурс в заданную коллекцию.

@param Collection Коллекция, которую нужно изменить. Будет создаваться при отсутствии.
@param AssetPath Добавляемый ресурс (например, его путь) /Game/MyFolder/MyAsset.MyAsset).

@return True, если коллекция была изменена, иначе — false (подробности ошибки приведены в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Collection `` | `` FCollectionScriptingRef `` | out, reference, const | — |
| `` AssetPath `` | `` FSoftObjectPath `` | out, reference, const | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:AddAssetToCollection ``

## `` CollectionManagerScriptingSubsystem:AddAssetsToCollection ``

Добавить заданные ресурсы в заданную коллекцию.

@param Collection Коллекция, которую нужно изменить. Будет создаваться при отсутствии.
@param AssetPaths Добавляемые ресурсы (например, их пути) /Game/MyFolder/MyAsset.MyAsset).

@return True, если коллекция была изменена, иначе — false (подробности ошибки приведены в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Collection `` | `` FCollectionScriptingRef `` | out, reference, const | — |
| `` AssetPaths `` | `` TArray<FSoftObjectPath> `` | out, reference, const | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:AddAssetsToCollection ``

## `` CollectionManagerScriptingSubsystem:ClearCollectionColor ``

Удалить цвет выбранной коллекции.

@param Collection Коллекция, для которой удаляется цвет.

@return Возвращает true, если коллекция существует и цвет удалён, иначе — false (подробности ошибки приведены в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Collection `` | `` FCollectionScriptingRef `` | out, reference, const | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:ClearCollectionColor ``

## `` CollectionManagerScriptingSubsystem:CollectionExists ``

Проверить, существует или нет данная коллекция в указанном контейнере (должны совпадать как название, так и тип общего доступа).

@param Container Контейнер для поиска. "None" по умолчанию соответствует контейнеру базовой игры.
@param Collection Название коллекции, которую нужно искать.
@param ShareType Тип общего доступа коллекции, которую нужно искать.

@return Возвращает true, если коллекция существует, иначе — false (если false вызвано ошибкой, подробности см. в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Container `` | `` FCollectionScriptingContainerSource `` | const | — |
| `` Collection `` | `` FName `` | const | — |
| `` ShareType `` | `` ECollectionScriptingShareType `` | const | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:CollectionExists ``

## `` CollectionManagerScriptingSubsystem:CreateCollection ``

Создать новую коллекцию с данным названием и типом общего доступа в указанном контейнере коллекции.

@param Container Контейнер, в котором должна быть создана коллекция. "None" по умолчанию соответствует контейнеру базовой игры.
@param Collection Название, присваиваемое коллекции.
@param ShareType Определяет статус коллекции как локальной, частной или общей
@param OutNewCollection Вновь созданная коллекция.

@return True, если коллекция была создана, иначе — false (подробности ошибки см. в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Container `` | `` FCollectionScriptingContainerSource `` | const | — |
| `` Collection `` | `` FName `` | const | — |
| `` ShareType `` | `` ECollectionScriptingShareType `` | const | — |
| `` OutNewCollection `` | `` FCollectionScriptingRef `` | out | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:CreateCollection ``

## `` CollectionManagerScriptingSubsystem:CreateOrEmptyCollection ``

Создать новую коллекцию с данным названием и типом общего доступа в указанном контейнере коллекции, если она ещё не существует, либо очистить существующую коллекцию.

@param Container Контейнер, в котором должна быть создана или найдена коллекция. "Нет" по умолчанию соответствует контейнеру базовой игры.
@param Collection Название коллекции, которую нужно создать или очистить.
@param ShareType Определяет статус коллекции как локальной, частной или общей
@param OutNewOrEmptyCollection Коллекция, которая была создана или очищена.

@return True, если коллекция была создана или очищена, иначе — false (подробности ошибки см. в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Container `` | `` FCollectionScriptingContainerSource `` | const | — |
| `` Collection `` | `` FName `` | const | — |
| `` ShareType `` | `` ECollectionScriptingShareType `` | const | — |
| `` OutNewOrEmptyCollection `` | `` FCollectionScriptingRef `` | out | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:CreateOrEmptyCollection ``

## `` CollectionManagerScriptingSubsystem:DestroyCollection ``

Уничтожить данную коллекцию.

@param Collection Коллекция, которую нужно уничтожить.

@return True, если коллекция была уничтожена, иначе — false (подробности ошибки см. в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Collection `` | `` FCollectionScriptingRef `` | out, reference, const | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:DestroyCollection ``

## `` CollectionManagerScriptingSubsystem:EmptyCollection ``

Удалить все ресурсы из данной коллекции.

@param Collection Коллекция, которую нужно изменить.

@return true, если коллекция была изменена, иначе — false (подробности ошибки приведены в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Collection `` | `` FCollectionScriptingRef `` | out, reference, const | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:EmptyCollection ``

## `` CollectionManagerScriptingSubsystem:GetAssetsInCollection ``

Получить ресурсы в данной коллекции.

@param Collection Коллекция, из которой нужно получить ресурсы.
@param OutAssets Ресурсы, найденные в коллекции.

@return Возвращает true, если коллекция существует, иначе — false (подробности ошибки приведены в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Collection `` | `` FCollectionScriptingRef `` | out, reference, const | — |
| `` OutAssets `` | `` TArray<FAssetData> `` | out | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:GetAssetsInCollection ``

## `` CollectionManagerScriptingSubsystem:GetBaseGameCollectionContainer ``

Получить контейнер коллекции базовой игры.

@return Возвращает контейнер коллекции базовой игры.

Результат — `` FCollectionScriptingContainerSource ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:GetBaseGameCollectionContainer ``

## `` CollectionManagerScriptingSubsystem:GetCollectionColor ``

Получить цвет заданной коллекции.

@param Collection Коллекция, для которой получается цвет.
@param OutColor Цвет коллекции.

@return Возвращает true, если коллекция существует и для неё задан цвет, иначе — false (подробности ошибки приведены в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Collection `` | `` FCollectionScriptingRef `` | out, reference, const | — |
| `` OutColor `` | `` FLinearColor `` | out | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:GetCollectionColor ``

## `` CollectionManagerScriptingSubsystem:GetCollectionContainers ``

Получает все доступные контейнеры коллекций.

@return Возвращает массив всех контейнеров коллекции.

Результат — `` TArray<FCollectionScriptingContainerSource> ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:GetCollectionContainers ``

## `` CollectionManagerScriptingSubsystem:GetCollections ``

Получить все доступные коллекции в указанном контейнере.

@param Container Контейнер, из которого нужно получить коллекции. "Нет" по умолчанию соответствует контейнеру базовой игры.
@param OutCollections Коллекции, найденные в контейнере.

@return Возвращает true, если OutCollections содержит минимум одну коллекцию, иначе — false (подробности ошибки приведены в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Container `` | `` FCollectionScriptingContainerSource `` | const | — |
| `` OutCollections `` | `` TArray<FCollectionScriptingRef> `` | out | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:GetCollections ``

## `` CollectionManagerScriptingSubsystem:GetCollectionsByName ``

Получает указанные коллекции в заданном контейнере (совпадение только по названию).

@param Container Контейнер для поиска. "Нет" по умолчанию соответствует контейнеру базовой игры.
@param Collection Коллекция, которую нужно искать.
@param OutCollections Найденные коллекции.

@return Возвращает true, если OutCollections содержит минимум одну коллекцию, иначе — false (подробности ошибки приведены в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Container `` | `` FCollectionScriptingContainerSource `` | const | — |
| `` Collection `` | `` FName `` | const | — |
| `` OutCollections `` | `` TArray<FCollectionScriptingRef> `` | out | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:GetCollectionsByName ``

## `` CollectionManagerScriptingSubsystem:GetCollectionsContainingAsset ``

Получить коллекции в указанном контейнере, содержащих заданный ресурс.

@param Container Контейнер для поиска коллекций, содержащих заданный ресурс. "None" по умолчанию соответствует контейнеру базовой игры.
@param AssetPath Тестируемый ресурс (путь к нему, например /Game/MyFolder/MyAsset.MyAsset).
@param OutCollections Массив коллекций, содержащих данный ресурс.

@return Возвращает true, если контейнер существует, иначе — false (подробности ошибки приведены в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Container `` | `` FCollectionScriptingContainerSource `` | const | — |
| `` AssetPath `` | `` FSoftObjectPath `` | out, reference, const | — |
| `` OutCollections `` | `` TArray<FCollectionScriptingRef> `` | out | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:GetCollectionsContainingAsset ``

## `` CollectionManagerScriptingSubsystem:GetCollectionsContainingAssetData ``

Получить коллекции в указанном контейнере, содержащих заданный ресурс.

@param Container Контейнер для поиска коллекций, содержащих заданный ресурс. "None" по умолчанию соответствует контейнеру базовой игры.
@param AssetData Тестируемый ресурс.
@param OutCollections Массив коллекций, содержащих данный ресурс.

@return Возвращает true, если контейнер существует, иначе — false (подробности ошибки приведены в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Container `` | `` FCollectionScriptingContainerSource `` | const | — |
| `` AssetData `` | `` FAssetData `` | out, reference, const | — |
| `` OutCollections `` | `` TArray<FCollectionScriptingRef> `` | out | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:GetCollectionsContainingAssetData ``

## `` CollectionManagerScriptingSubsystem:GetCollectionsContainingAssetPtr ``

Получить коллекции в указанном контейнере, содержащих заданный ресурс.

@param Container Контейнер для поиска коллекций, содержащих заданный ресурс. "None" по умолчанию соответствует контейнеру базовой игры.
@param AssetPtr Тестируемый ресурс.
@param OutCollections Массив коллекций, содержащих данный ресурс.

@return Возвращает true, если контейнер существует, иначе — false (подробности ошибки приведены в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Container `` | `` FCollectionScriptingContainerSource `` | const | — |
| `` AssetPtr `` | `` UObject* `` | const | — |
| `` OutCollections `` | `` TArray<FCollectionScriptingRef> `` | out | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:GetCollectionsContainingAssetPtr ``

## `` CollectionManagerScriptingSubsystem:RemoveAssetDataFromCollection ``

Удалить заданный ресурс из заданного набора.

@param Collection Коллекция, которую нужно изменить.
@param AssetData Удаляемый ресурс.

@return true, если коллекция была изменена, иначе — false (подробности ошибки приведены в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Collection `` | `` FCollectionScriptingRef `` | out, reference, const | — |
| `` AssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:RemoveAssetDataFromCollection ``

## `` CollectionManagerScriptingSubsystem:RemoveAssetDatasFromCollection ``

Удалить заданные ресурсы из заданного набора.

@param Collection Коллекция, которую нужно изменить.
@param AssetDatas Удаляемые ресурсы.

@return true, если коллекция была изменена, иначе — false (подробности ошибки приведены в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Collection `` | `` FCollectionScriptingRef `` | out, reference, const | — |
| `` AssetDatas `` | `` TArray<FAssetData> `` | out, reference, const | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:RemoveAssetDatasFromCollection ``

## `` CollectionManagerScriptingSubsystem:RemoveAssetFromCollection ``

Удалить заданный ресурс из заданного набора.

@param Collection Коллекция, которую нужно изменить.
@param AssetPath Удаляемый ресурс (путь к нему, например: /Game/MyFolder/MyAsset.MyAsset).

@return true, если коллекция была изменена, иначе — false (подробности ошибки приведены в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Collection `` | `` FCollectionScriptingRef `` | out, reference, const | — |
| `` AssetPath `` | `` FSoftObjectPath `` | out, reference, const | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:RemoveAssetFromCollection ``

## `` CollectionManagerScriptingSubsystem:RemoveAssetPtrFromCollection ``

Удалить заданный ресурс из заданного набора.

@param Collection Коллекция, которую нужно изменить.
@param AssetPtr Удаляемый ресурс.

@return true, если коллекция была изменена, иначе — false (подробности ошибки приведены в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Collection `` | `` FCollectionScriptingRef `` | out, reference, const | — |
| `` AssetPtr `` | `` UObject* `` | const | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:RemoveAssetPtrFromCollection ``

## `` CollectionManagerScriptingSubsystem:RemoveAssetPtrsFromCollection ``

Удалить заданные ресурсы из заданного набора.

@param Collection Коллекция, которую нужно изменить.
@param AssetPtrs Удаляемые ресурсы.

@return true, если коллекция была изменена, иначе — false (подробности ошибки приведены в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Collection `` | `` FCollectionScriptingRef `` | out, reference, const | — |
| `` AssetPtrs `` | `` TArray<UObject*> `` | out, reference, const | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:RemoveAssetPtrsFromCollection ``

## `` CollectionManagerScriptingSubsystem:RemoveAssetsFromCollection ``

Удалить заданные ресурсы из заданного набора.

@param Collection Коллекция, которую нужно изменить.
@param AssetPaths Удаляемые ресурсы (например, их пути) /Game/MyFolder/MyAsset.MyAsset).

@return true, если коллекция была изменена, иначе — false (подробности ошибки приведены в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Collection `` | `` FCollectionScriptingRef `` | out, reference, const | — |
| `` AssetPaths `` | `` TArray<FSoftObjectPath> `` | out, reference, const | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:RemoveAssetsFromCollection ``

## `` CollectionManagerScriptingSubsystem:RenameCollection ``

Переименовать данный набор.

@param Collection Коллекция, которую нужно переименовать.
@param NewName Новое название коллекции.
@param NewShareType Новый тип общего доступа, присваиваемый коллекции (локальный, частный или общий).

@return True, если набор был переименован, иначе — false (подробности ошибки см. в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Collection `` | `` FCollectionScriptingRef `` | out, reference, const | — |
| `` NewName `` | `` FName `` | const | — |
| `` NewShareType `` | `` ECollectionScriptingShareType `` | const | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:RenameCollection ``

## `` CollectionManagerScriptingSubsystem:ReparentCollection ``

Сменить родительский набор указанного набора.

@param Collection Коллекция, которую нужно переподчинить.
@param NewParentCollection Новая родительская коллекция, либо "Нет", чтобы сделать коллекцию корневой.

@return True, если коллекция была переподчинена, в противном случае — false (подробности ошибки см. в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Collection `` | `` FCollectionScriptingRef `` | out, reference, const | — |
| `` NewParentCollection `` | `` FCollectionScriptingRef `` | const | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:ReparentCollection ``

## `` CollectionManagerScriptingSubsystem:SetCollectionColor ``

Задать цвет указанной коллекции.

@param Collection Коллекция, для которой задаётся цвет.
@param Color Новый цвет коллекции.

@return Возвращает true, если коллекция существует и задан цвет, иначе — false (подробности ошибки приведены в журнале выходных данных).

Результат — `` bool ``.

Категория — CollectionManager.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Collection `` | `` FCollectionScriptingRef `` | out, reference, const | — |
| `` Color `` | `` FLinearColor `` | out, reference, const | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:SetCollectionColor ``

## `` CollectionManagerScriptingSubsystem:SyncBrowserToCollections ``

Выбирает наборы в последнем использованном Каталоге ресурсов (вызвав при необходимости)
Это асинхронная операция, которая может занять несколько кадров для обработки запроса

@param Collections Список наборов, с которыми требуется синхронизация в Каталоге ресурсов

Результат — `` void ``.

Категория — CollectionManager | Content Browser.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Collections `` | `` TArray<FCollectionScriptingRef> `` | out, reference, const | — |

`` /Script/UnrealEd.CollectionManagerScriptingSubsystem:SyncBrowserToCollections ``

## `` CookFunctionLibrary:CookAsset ``

Записывает сконвертированную в формат платформы версию пакета предоставленного объекта в папку Saved в подпапке,
определяемой параметром DestinationSubfolder. С помощью CookCommandlineArgs можно передать дополнительные аргументы
(например, -unversioned). Эта функция является экспериментальной и может не полностью соответствовать
поведению консольной команды конвертации в формат платформы.

Результат — `` void ``.

Категория — Development.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | — | — |
| `` ForPlatform `` | `` FString `` | — | — |
| `` DestinationSubfolder `` | `` FString `` | — | — |
| `` CookCommandlineArgs `` | `` FString `` | — | — |

`` /Script/UnrealEd.CookFunctionLibrary:CookAsset ``

## `` EditorActorSubsystem:ClearActorSelectionSet ``

Удалить все акторы из выбранного набора

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/UnrealEd.EditorActorSubsystem:ClearActorSelectionSet ``

## `` EditorActorSubsystem:ConvertActors ``

Заменить всех акторов уровня новым актором типа ActorClass. Уничтожить всех предоставленных акторов.
@param       Actors                                  Список подлежащих замене акторов.
@param       ActorClass                              Класс/схема нового создаваемого актора.
@param       StaticMeshPackagePath   Если список содержит кисти и получает запрос на измерение их в StaticMesh, то StaticMeshPackagePath — путь пакета, в котором будет создаваться StaticMesh. т. е. /Game/MyFolder/

Результат — `` TArray<AActor*> ``.

Категория — Editor Scripting | Dataprep.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` ActorClass `` | `` TSubclassOf<AActor> `` | — | — |
| `` StaticMeshPackagePath `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorActorSubsystem:ConvertActors ``

## `` EditorActorSubsystem:DeleteSelectedActors ``

Удалить всех выбранных акторов в данном мире
@param       InWorld         Мир, в котором находятся выбранные акторы.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWorld `` | `` UWorld* `` | — | — |

`` /Script/UnrealEd.EditorActorSubsystem:DeleteSelectedActors ``

## `` EditorActorSubsystem:DestroyActor ``

Уничтожить актор в редакторе мира. Уведомить редактор о том, что актор уничтожен.
@param       ActorToDestroy  Уничтожаемый актор.
@return      True, если операция завершается успешно.

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorToDestroy `` | `` AActor* `` | — | — |

`` /Script/UnrealEd.EditorActorSubsystem:DestroyActor ``

## `` EditorActorSubsystem:DestroyActors ``

Уничтожить акторы в редакторе мира. Уведомить редактор о том, что актор уничтожен.
@param        ActorsToDestroy         Уничтожаемые акторы.
@return       True, если операция завершается успешно.

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorsToDestroy `` | `` TArray<AActor*> `` | out, reference, const | — |

`` /Script/UnrealEd.EditorActorSubsystem:DestroyActors ``

## `` EditorActorSubsystem:DuplicateActor ``

Копировать актор из редактора мира.
@param       ActorToDuplicate        Копируемый актор.
@param       ToWorld                         Мир, в который будет помещён скопированный актор.
@param       Offset                          Пересчитываемая величина смещения скопированного актора.
@return      Скопированный актор либо none, если операция не прошла успешно

Результат — `` AActor* ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorToDuplicate `` | `` AActor* `` | — | — |
| `` ToWorld `` | `` UWorld* `` | — | `` None `` |
| `` Offset `` | `` FVector `` | — | — |

`` /Script/UnrealEd.EditorActorSubsystem:DuplicateActor ``

## `` EditorActorSubsystem:DuplicateActors ``

Копировать акторы из редактора мира.
@param       ActorsToDuplicate       Копируемые акторы.
@param       ToWorld                         Мир, в который будут помещены скопированные акторы.
@param       Offset                          Пересчитываемая величина смещения скопированных акторов.
@return      Скопированные акторы либо пустой элемент, если операция не прошла успешно

Результат — `` TArray<AActor*> ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorsToDuplicate `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` ToWorld `` | `` UWorld* `` | — | `` None `` |
| `` Offset `` | `` FVector `` | — | — |

`` /Script/UnrealEd.EditorActorSubsystem:DuplicateActors ``

## `` EditorActorSubsystem:DuplicateSelectedActors ``

Дублировать всех выбранных акторов в данном мире
@param       InWorld         Мир, в котором находятся выбранные акторы.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWorld `` | `` UWorld* `` | — | — |

`` /Script/UnrealEd.EditorActorSubsystem:DuplicateSelectedActors ``

## `` EditorActorSubsystem:GetActorReference ``

Пытается найти актора, указанного в PathToActor в текущем мире редактора
@param        PathToActor     Путь к актору (например, PersistentLevel.PlayerStart)
@return       Ссылка на актор, или отсутствующее значение, если ссылка не найдена.

Результат — `` AActor* ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PathToActor `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorActorSubsystem:GetActorReference ``

## `` EditorActorSubsystem:GetAllLevelActors ``

Найти всех загруженных акторов в редакторе мира. Исключить актора, ожидающего устранения, в игре в редакторе, PreviewEditor, ...
@return      Возвращает список найденных акторов

Результат — `` TArray<AActor*> ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/UnrealEd.EditorActorSubsystem:GetAllLevelActors ``

## `` EditorActorSubsystem:GetAllLevelActorsComponents ``

Найти все загруженные ActorComponent во владении актора в редакторе мира. Исключить актора, ожидающего устранения, в игре в редакторе, PreviewEditor, ...
@return      Возвращает список найденных ActorComponent

Результат — `` TArray<UActorComponent*> ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/UnrealEd.EditorActorSubsystem:GetAllLevelActorsComponents ``

## `` EditorActorSubsystem:GetSelectedLevelActors ``

Найти всех загруженных акторов, которые были выбраны в редакторе мира. Исключить актора, ожидающего устранения, в игре в редакторе, PreviewEditor, ...
@param       ActorClass      Класс актора для поиска.
@return      Возвращает список найденных акторов

Результат — `` TArray<AActor*> ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/UnrealEd.EditorActorSubsystem:GetSelectedLevelActors ``

## `` EditorActorSubsystem:InvertSelection ``

Инвертировать выбор в данном мире
@param       InWorld         Мир, в котором находятся выбранные элементы.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWorld `` | `` UWorld* `` | — | — |

`` /Script/UnrealEd.EditorActorSubsystem:InvertSelection ``

## `` EditorActorSubsystem:SelectAll ``

Выбрать всех акторов и модели BSP в указанном мире, за исключением скрытых.
 @param       InWorld         Мир, в котором находятся выбираемые акторы.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWorld `` | `` UWorld* `` | — | — |

`` /Script/UnrealEd.EditorActorSubsystem:SelectAll ``

## `` EditorActorSubsystem:SelectAllChildren ``

Выбрать все дочерние акторы текущего выбора.

@param   bRecurseChildren    True для рекурсивного прохода через всех потомков дочерних элементов

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bRecurseChildren `` | `` bool `` | — | — |

`` /Script/UnrealEd.EditorActorSubsystem:SelectAllChildren ``

## `` EditorActorSubsystem:SelectNothing ``

Не выбирает ничего в редакторе (ещё один способ очистить выделенный элемент(-ы))

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/UnrealEd.EditorActorSubsystem:SelectNothing ``

## `` EditorActorSubsystem:SetActorSelectionState ``

Задать состояние выборки для выбранного актора

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` bShouldBeSelected `` | `` bool `` | — | — |

`` /Script/UnrealEd.EditorActorSubsystem:SetActorSelectionState ``

## `` EditorActorSubsystem:SetActorTransform ``

Задаёт преобразование мира, в котором находится данный актор, если это возможно.
@returns false, если невозможно задать преобразование мира.

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InActor `` | `` AActor* `` | — | — |
| `` InWorldTransform `` | `` FTransform `` | out, reference, const | — |

`` /Script/UnrealEd.EditorActorSubsystem:SetActorTransform ``

## `` EditorActorSubsystem:SetComponentTransform ``

Задаёт преобразование мира, в котором находится данный компонент, если это возможно.
@returns false, если невозможно задать преобразование мира.

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSceneComponent `` | `` USceneComponent* `` | — | — |
| `` InWorldTransform `` | `` FTransform `` | out, reference, const | — |

`` /Script/UnrealEd.EditorActorSubsystem:SetComponentTransform ``

## `` EditorActorSubsystem:SetSelectedLevelActors ``

Очистить текущий выбор редактора мира и выбрать предоставленных акторов. Исключить актора, ожидающего устранения, в игре в редакторе, PreviewEditor, ...
@param       ActorsToSelect  Актор, которого необходимо выбрать в редакторе мира.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorsToSelect `` | `` TArray<AActor*> `` | out, reference, const | — |

`` /Script/UnrealEd.EditorActorSubsystem:SetSelectedLevelActors ``

## `` EditorActorSubsystem:SpawnActorFromClass ``

Создаёт актора и размещает его в редакторе мира. Может создаваться на основе схемы или класса.
Актор будет создан на текущем уровне и будет выбран.
@param       ActorClass              Ресурс, который будет по возможности использоваться для размещения актора.
@param       Location                Местоположение нового актора.
@return      Созданный актор.

Результат — `` AActor* ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorClass `` | `` TSubclassOf<AActor> `` | — | — |
| `` Location `` | `` FVector `` | — | — |
| `` Rotation `` | `` FRotator `` | — | — |
| `` bTransient `` | `` bool `` | — | `` false `` |

`` /Script/UnrealEd.EditorActorSubsystem:SpawnActorFromClass ``

## `` EditorActorSubsystem:SpawnActorFromObject ``

Создаёт актора и размещает его в редакторе мира. Актор может быть создан на основе фабрики, архетипа, схемы, класса или ресурса.
Актор будет создан на текущем уровне и будет выбран.
@param       ObjectToUse             Ресурс, который будет по возможности использоваться для размещения актора.
@param       Location                Местоположение нового актора.
@return      Созданный актор.

Результат — `` AActor* ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectToUse `` | `` UObject* `` | — | — |
| `` Location `` | `` FVector `` | — | — |
| `` Rotation `` | `` FRotator `` | — | — |
| `` bTransient `` | `` bool `` | — | `` false `` |

`` /Script/UnrealEd.EditorActorSubsystem:SpawnActorFromObject ``

## `` EditorAssetSubsystem:AddOnExtractAssetFromFile ``

Вызывается, чтобы добавить обратный вызов для извлечения ресурса из файла,
например, из операции перетаскивания.

Результат — `` void ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Delegate `` | `` FOnExtractAssetFromFileDynamic `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:AddOnExtractAssetFromFile ``

## `` EditorAssetSubsystem:CheckoutAsset ``

Извлечь ресурс.
@param       AssetToCheckout         Путь к ресурсу, который необходимо извлечь.
@return      True, если операция завершается успешно.

Результат — `` bool ``.

Категория — Editor Scripting | Asset | Revision Control.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetToCheckout `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:CheckoutAsset ``

## `` EditorAssetSubsystem:CheckoutDirectory ``

Извлечь все ресурсы в каталоге. При необходимости будет выполнена загрузка ресурсов.
Будут извлечены все объекты, находящиеся в каталоге. Перед извлечением ресурсы будут загружены.
@param       DirectoryPath                     Каталог ресурсов, которые необходимо извлечь.
@param       bRecursive                      Если AssetPath является папкой, поиск будет выполняться рекурсивно и ресурсы будут извлечены из вложенных папок.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset | Revision Control.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DirectoryPath `` | `` FString `` | — | — |
| `` bRecursive `` | `` bool `` | — | `` true `` |

`` /Script/UnrealEd.EditorAssetSubsystem:CheckoutDirectory ``

## `` EditorAssetSubsystem:CheckoutLoadedAsset ``

Извлечь ресурс, соответствующий объекту.
@param       AssetToCheckout         Ресурс для извлечения.
@return      True, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset | Revision Control.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetToCheckout `` | `` UObject* `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:CheckoutLoadedAsset ``

## `` EditorAssetSubsystem:CheckoutLoadedAssets ``

Извлечь ресурсы.
@param       AssetsToCheckout                Извлекаемые ресурсы.
@return      True, если операция завершится успешно.

Результат — `` bool ``.

Категория — Editor Scripting | Asset | Revision Control.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetsToCheckout `` | `` TArray<UObject*> `` | out, reference, const | — |

`` /Script/UnrealEd.EditorAssetSubsystem:CheckoutLoadedAssets ``

## `` EditorAssetSubsystem:ConsolidateAssets ``

Консолидирует ресурсы, заменяя все ссылки/использования данных AssetsToConsolidate ссылками на AssetToConsolidateTo.
Можно использовать, если вы хотите заменить все ссылки на ресурсы единым ресурсом.
Функция в первую очередь пытается напрямую заменить все соответствующие ссылки в объектах, которые уже загружены и находятся в памяти.
После этого она удаляет AssetsToConsolidate, оставляя за объектом перенаправление на AssetToConsolidateTo.
@param       AssetToConsolidateTo    Ресурс, на который AssetsToConsolidate перенаправляет ссылки после завершения операции.
@param       AssetsToConsolidate             Все ссылки на эти ресурсы изменяются и ведут на AssetToConsolidateTo.
@note        Эта функция УДАЛЯЕТ все AssetsToConsolidate.
@note        Изменённые объекты сохраняются при успешном выполнении операции.
@return      True, если операция завершается успешно.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetToConsolidateTo `` | `` UObject* `` | — | — |
| `` AssetsToConsolidate `` | `` TArray<UObject*> `` | out, reference, const | — |

`` /Script/UnrealEd.EditorAssetSubsystem:ConsolidateAssets ``

## `` EditorAssetSubsystem:DeleteAsset ``

Удалить пакет, в котором находится ресурс. Будут удалены все объекты, находящиеся в пакете.
Это принудительное удаление. При этом не проверяется наличие ссылок на ресурс на других уровнях либо от других акторов.
Будут закрыты все редакторы ресурса, а также может быть очищен буфер транзакций (история отмен действий).
Функция попытается пометить файл как удалённый. Перед удалением ресурс будет загружен.
@param       AssetPathToDelete         Путь к ресурсу, который необходимо удалить.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPathToDelete `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:DeleteAsset ``

## `` EditorAssetSubsystem:DeleteDirectory ``

Удалить пакеты в каталоге. Если каталог оказывается пустым, удалить каталог.
Это принудительное удаление. При этом не проверяется наличие ссылок на ресурсы на других уровнях либо от других акторов.
Будут закрыты все редакторы ресурса, а также может быть очищен буфер транзакций (история отмен действий).
Функция попытается пометить файл как удалённый. Перед удалением ресурсы будут загружены.
Поиск всегда выполняется рекурсивно. Функция попытается удалить вложенные папки.
@param       DirectoryPath           Каталог, который будет помечен для удаления и удалён.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DirectoryPath `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:DeleteDirectory ``

## `` EditorAssetSubsystem:DeleteLoadedAsset ``

Удаление уже загруженного ресурса.
Это принудительное удаление. При этом не проверяется наличие ссылок на ресурс на других уровнях либо от других акторов.
Будут закрыты все редакторы ресурса, а также может быть очищен буфер транзакций (история отмен действий).
Функция попытается пометить файл как удалённый.
@param       AssetToDelete                   Ресурс, который требуется удалить.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetToDelete `` | `` UObject* `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:DeleteLoadedAsset ``

## `` EditorAssetSubsystem:DeleteLoadedAssets ``

Удаление уже загруженных ресурсов.
Это принудительное удаление. При этом не проверяется наличие ссылок на ресурсы на других уровнях либо от других акторов.
Будут закрыты все редакторы ресурса, а также может быть очищен буфер транзакций (история отмен действий).
Функция попытается пометить файлы как удалённые.
@param       AssetsToDelete                   Загруженные ресурсы, которые требуется удалить.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetsToDelete `` | `` TArray<UObject*> `` | out, reference, const | — |

`` /Script/UnrealEd.EditorAssetSubsystem:DeleteLoadedAssets ``

## `` EditorAssetSubsystem:DoAssetsExist ``

Проверить существование ресурсов в реестре ресурсов.
@param       AssetPaths              Пути ресурсов, наличие которых необходимо проверить.
@return      Возвращает true, если все ресурсы существуют и являются действительными.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPaths `` | `` TArray<FString> `` | out, reference, const | — |

`` /Script/UnrealEd.EditorAssetSubsystem:DoAssetsExist ``

## `` EditorAssetSubsystem:DoesAssetExist ``

Проверить существование ресурса в реестре ресурсов.
@param       AssetPath               Путь к ресурсу, существование которого необходимо проверить.
@return      Возвращает true, если ресурс существует и является действительным.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPath `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:DoesAssetExist ``

## `` EditorAssetSubsystem:DoesDirectoryContainAssets ``

Проверить, содержатся ли ресурсы в каталоге.
@param       DirectoryPath           Длинный путь к каталогу.
@return      True при наличии ресурсов.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DirectoryPath `` | `` FString `` | — | — |
| `` bRecursive `` | `` bool `` | — | `` true `` |

`` /Script/UnrealEd.EditorAssetSubsystem:DoesDirectoryContainAssets ``

## `` EditorAssetSubsystem:DoesDirectoryExist ``

Проверить существование каталога.
@param       DirectoryPath           Длинный путь к каталогу.
@return       Возвращает true, если каталог существует и действителен.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DirectoryPath `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:DoesDirectoryExist ``

## `` EditorAssetSubsystem:DuplicateAsset ``

Копировать ресурс. Функция пытается извлечь файл. Перед копированием ресурс загружается.
@param       SourceAssetPath                 Путь к ресурсу, который нужно скопировать.
@param       DestinationAssetPath    Путь к скопированному ресурсу.
@return      Скопированный объект, если операция завершена успешно.

Результат — `` UObject* ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceAssetPath `` | `` FString `` | — | — |
| `` DestinationAssetPath `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:DuplicateAsset ``

## `` EditorAssetSubsystem:DuplicateDirectory ``

Копировать каталог и ресурсы в нём.
Функция пытается извлечь файлы. Перед копированием ресурсы загружаются.
@param       SourceDirectoryPath                     Каталог ресурсов, которые необходимо скопировать.
@param       DestinationDirectoryPath        Каталог скопированного ресурса.
@return      Скопированный объект, если операция завершена успешно.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceDirectoryPath `` | `` FString `` | — | — |
| `` DestinationDirectoryPath `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:DuplicateDirectory ``

## `` EditorAssetSubsystem:DuplicateLoadedAsset ``

Копировать ресурс, который уже загружен. Функция пытается извлечь файл.
@param       SourceAsset                             Ресурс, который нужно скопировать.
@param       DestinationAssetPath    Путь к скопированному ресурсу.
@return      Скопированный объект, если операция завершена успешно

Результат — `` UObject* ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceAsset `` | `` UObject* `` | — | — |
| `` DestinationAssetPath `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:DuplicateLoadedAsset ``

## `` EditorAssetSubsystem:FindAssetData ``

Вернуть AssetData для ресурса, который затем можно будет использовать с библиотекой AssetRegistryHelpers.
@param       AssetPath       Путь к ресурсу, из которого нужно извлечь данные.
@return      Найденные данные AssetData.

Результат — `` FAssetData ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPath `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:FindAssetData ``

## `` EditorAssetSubsystem:FindPackageReferencersForAsset ``

Найти ссылки пакета для ресурса. Будет выполняться поиск только слабых и сильных зависимостей.
Слабыми являются зависимости, которые необязательно загружать для используемого объекта.
Сильными являются зависимости, необходимые для корректного использования исходного ресурса, которые должны быть загружены одновременно.
Могут существовать другие ссылки. Ресурс может в данный момент использоваться в памяти другим ресурсом, редактором или кодом.
Зависимости пакета кэшируются вместе с ресурсом. Могут возникать ошибочные срабатывания, пока все ресурсы не будут загружены и заново сохранены.
@param       AssetPath                               Путь к искомому ресурсу.
@param       bLoadAssetsToConfirm    Ресурс и потенциальные ссылающиеся элементы будут загружены для подтверждения зависимостей.
@return      Пути к пакетам ссылающихся элементов.

Результат — `` TArray<FString> ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPath `` | `` FString `` | — | — |
| `` bLoadAssetsToConfirm `` | `` bool `` | — | `` false `` |

`` /Script/UnrealEd.EditorAssetSubsystem:FindPackageReferencersForAsset ``

## `` EditorAssetSubsystem:GetAllAssetsByMetaDataTags ``

Получает все ресурсы с заданными тегами.

@params RequiredTags Теги, которые должны иметь ресурсы
@params AllowedClasses Типы классов, которые должны иметь содержащие ресурсы

Результат — `` TArray<FAssetData> ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RequiredTags `` | `` TSet<FName> `` | out, reference, const | — |
| `` AllowedClasses `` | `` TSet<UClass*> `` | out, reference, const | — |

`` /Script/UnrealEd.EditorAssetSubsystem:GetAllAssetsByMetaDataTags ``

## `` EditorAssetSubsystem:GetAssetFilenameLengthForCooking ``

Возвращает длину названия рассчитанного пакета, сконвертированного в формат платформы, и путь к нему

Результат — `` int32 ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPath `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:GetAssetFilenameLengthForCooking ``

## `` EditorAssetSubsystem:GetLoadedAssetFilenameLengthForCooking ``

Возвращает длину названия рассчитанного пакета, сконвертированного в формат платформы, и путь к нему

Результат — `` int32 ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Asset `` | `` UObject* `` | const | — |

`` /Script/UnrealEd.EditorAssetSubsystem:GetLoadedAssetFilenameLengthForCooking ``

## `` EditorAssetSubsystem:GetMetadataTag ``

Получить значение, связанное с данным тегом метаданных загруженного ресурса.
@param       Object          Объект, из которого мы извлекаем метаданные.
@param       Tag                     Тег, используемый для поиска метаданных.
@return      Значение строки, связанное с тегом.

Результат — `` FString ``.

Категория — Editor Scripting | Asset | Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | — | — |
| `` Tag `` | `` FName `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:GetMetadataTag ``

## `` EditorAssetSubsystem:GetMetadataTagValues ``

Получить все теги/значения из метаданных загруженного ресурса.
@param       Object          Объект, из которого мы извлекаем метаданные.
@return Список всех тегов и значений.

Результат — `` TMap<FName,FString> ``.

Категория — Editor Scripting | Asset | Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:GetMetadataTagValues ``

## `` EditorAssetSubsystem:GetPathNameForLoadedAsset ``

Вернуть действительное значение AssetPath для загруженного ресурса.
Аналогично GetPathName(). Формат: /Game/MyFolder/MyAsset.MyAsset
@param       LoadedAsset             Загруженный ресурс, для которого будет получен путь.
@return      Если значение действительно, возвращает путь загруженного ресурса.

Результат — `` FString ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LoadedAsset `` | `` UObject* `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:GetPathNameForLoadedAsset ``

## `` EditorAssetSubsystem:GetTagValues ``

Получает все TagValues (из реестра ресурса), связанные с (незагруженным) ресурсом, в виде значения строки.
@param       AssetPath               Путь к ресурсу, который мы пытаемся найти.
@return      Список всех TagNames и TagValues.

Результат — `` TMap<FName,FString> ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPath `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:GetTagValues ``

## `` EditorAssetSubsystem:ListAssets ``

Возвращает список всех ресурсов, найденных в DirectoryPath.
@param       DirectoryPath           Путь к каталогу ресурса, от которого требуется получить список.
@param       bRecursive                      Поиск будет выполняться рекурсивно, во вложенных папках.
@param       bIncludeFolder          Результат будет включать имя папки.
@return      Список найденных ресурсов.

Результат — `` TArray<FString> ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DirectoryPath `` | `` FString `` | — | — |
| `` bRecursive `` | `` bool `` | — | `` true `` |
| `` bIncludeFolder `` | `` bool `` | — | `` false `` |

`` /Script/UnrealEd.EditorAssetSubsystem:ListAssets ``

## `` EditorAssetSubsystem:ListAssetsByTagValue ``

Возвращает список всех ресурсов, имеющих пару «тег/значение».
@param TagName       Тег, связанный с запрошенными ресурсами.
@param TagValue      Значение, связанное с запрошенными ресурсами.
@return      Список найденных ресурсов.

Результат — `` TArray<FString> ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagName `` | `` FName `` | — | — |
| `` TagValue `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:ListAssetsByTagValue ``

## `` EditorAssetSubsystem:LoadAsset ``

Загрузить ресурс. Подтверждает загрузку объекта и загружает его только при необходимости.
@param       AssetPath               Путь к загружаемому ресурсу
@return      Найденный или загруженный ресурс.

Результат — `` UObject* ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPath `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:LoadAsset ``

## `` EditorAssetSubsystem:LoadBlueprintClass ``

Загружает ресурс схемы и возвращает его сгенерированный класс. Подтверждает загрузку объекта и загружает его только при необходимости.
@param       AssetPath               Путь к ресурсу схемы.
@return      Найденный или загруженный класс.

Результат — `` UClass* ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPath `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:LoadBlueprintClass ``

## `` EditorAssetSubsystem:MakeDirectory ``

Создать каталог на диске.
@param       DirectoryPath           Длинный путь к каталогу.
@return      True, если операция завершится успешно.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DirectoryPath `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:MakeDirectory ``

## `` EditorAssetSubsystem:OnExtractAssetFromFileDynamic__DelegateSignature ``

Dynamic version of FOnExtractAssetFromFile.

Результат — `` void ``.

Флаги — Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Files `` | `` TArray<FString> `` | out, reference, const | — |
| `` AssetDataArray `` | `` TArray<FAssetData> `` | out | — |

`` /Script/UnrealEd.EditorAssetSubsystem:OnExtractAssetFromFileDynamic__DelegateSignature ``

## `` EditorAssetSubsystem:RemoveMetadataTag ``

Удалить тег из метаданных загруженного ресурса.
@param       Object          Объект, из которого мы извлекаем метаданные.
@param       Tag                     Тег, который нужно удалить из метаданных.

Результат — `` void ``.

Категория — Editor Scripting | Asset | Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | — | — |
| `` Tag `` | `` FName `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:RemoveMetadataTag ``

## `` EditorAssetSubsystem:RemoveOnExtractAssetFromFile ``

Функция вызывается для удаления обратного вызова, добавленного с AddOnExtractAssetFromFile.

Результат — `` void ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Delegate `` | `` FOnExtractAssetFromFileDynamic `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:RemoveOnExtractAssetFromFile ``

## `` EditorAssetSubsystem:RenameAsset ``

Переименовать ресурс. Эквивалентно операции перемещения.
Функция пытается извлечь файл. Перед переименованием ресурс будет загружен.
@param       SourceAssetPath                 Путь к ресурсу, который нужно скопировать.
@param       DestinationAssetPath    Путь к переименованному ресурсу.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceAssetPath `` | `` FString `` | — | — |
| `` DestinationAssetPath `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:RenameAsset ``

## `` EditorAssetSubsystem:RenameDirectory ``

Переименовать каталог. Эквивалентно операции перемещения (перемещает все содержащиеся ресурсы).
Функция пытается извлечь файлы. Перед переименованием ресурсы будут загружены.
@param       SourceDirectoryPath                     Каталог ресурсов, от которых выполняется переименование.
@param       DestinationDirectoryPath        Каталог переименованного ресурса.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceDirectoryPath `` | `` FString `` | — | — |
| `` DestinationDirectoryPath `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:RenameDirectory ``

## `` EditorAssetSubsystem:RenameLoadedAsset ``

Переименование уже загруженного ресурса. Эквивалентно операции перемещения.
Функция пытается извлечь файл.
@param       SourceAsset                             Ресурс, который нужно скопировать.
@param       DestinationAssetPath    Путь к скопированному ресурсу.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceAsset `` | `` UObject* `` | — | — |
| `` DestinationAssetPath `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:RenameLoadedAsset ``

## `` EditorAssetSubsystem:SaveAsset ``

Сохранить пакеты, в которых находятся ресурсы. Будут сохранены все динамические объекты, находящиеся в пакете.
Функция пытается сначала извлечь файл. Перед сохранением ресурс будет загружен.
@param       AssetToSave            Путь к ресурсу, который необходимо сохранить.
@param       bOnlyIfIsDirty          Извлекать и сохранять ресурс, только если он не скомпилирован.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetToSave `` | `` FString `` | — | — |
| `` bOnlyIfIsDirty `` | `` bool `` | — | `` true `` |

`` /Script/UnrealEd.EditorAssetSubsystem:SaveAsset ``

## `` EditorAssetSubsystem:SaveDirectory ``

Сохранить пакеты, в которых находятся динамические ресурсы, в каталоге. Будут сохранены все объекты, находящиеся в каталоге.
Функция пытается сначала извлечь файл. Перед сохранением ресурсы будут загружены.
@param       DirectoryPath           Каталог, который будет извлечён и сохранён.
@param       bOnlyIfIsDirty          Извлекает только нескомпилированный ресурс.
@param       bRecursive                      Поиск будет выполняться рекурсивно и ресурсы будут сохранены во вложенных папках.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DirectoryPath `` | `` FString `` | — | — |
| `` bOnlyIfIsDirty `` | `` bool `` | — | `` true `` |
| `` bRecursive `` | `` bool `` | — | `` true `` |

`` /Script/UnrealEd.EditorAssetSubsystem:SaveDirectory ``

## `` EditorAssetSubsystem:SaveLoadedAsset ``

Сохранить пакет, в котором находится ресурс. Будут сохранены все динамические объекты, находящиеся в пакете. Функция пытается извлечь файл.
@param       AssetToSave                     Ресурс, который требуется сохранить.
@param       bOnlyIfIsDirty          Извлекает только нескомпилированный ресурс.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetToSave `` | `` UObject* `` | — | — |
| `` bOnlyIfIsDirty `` | `` bool `` | — | `` true `` |

`` /Script/UnrealEd.EditorAssetSubsystem:SaveLoadedAsset ``

## `` EditorAssetSubsystem:SaveLoadedAssets ``

Сохранить пакеты, в которых находятся ресурсы. Будут сохранены все динамические объекты, находящиеся в пакетах. Функция пытается извлечь файлы.
@param       AssetsToSave            Ресурсы, которые необходимо сохранить.
@param       bOnlyIfIsDirty          Извлекает только нескомпилированный ресурс.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetsToSave `` | `` TArray<UObject*> `` | out, reference, const | — |
| `` bOnlyIfIsDirty `` | `` bool `` | — | `` true `` |

`` /Script/UnrealEd.EditorAssetSubsystem:SaveLoadedAssets ``

## `` EditorAssetSubsystem:SetDirtyFlag ``

Задать для ресурса флаг пакет "не скомпилирован"
@param       Object                  Объект, для которого необходимо задать состояние "не скомпилирован.
@param       bDirtyState             Нескомпилированное состояние, true означает, что пакет необходимо сохранить.
@return      True, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | — | — |
| `` bDirtyState `` | `` bool `` | const | — |

`` /Script/UnrealEd.EditorAssetSubsystem:SetDirtyFlag ``

## `` EditorAssetSubsystem:SetMetadataTag ``

Задать значение, связанное с данным тегом метаданных загруженного ресурса.
@param       Object          Объект, из которого мы извлекаем метаданные.
@param       Tag                     Тег, используемый для задания метаданных.
@param       Value           Значение строки, связанное с тегом.

Результат — `` void ``.

Категория — Editor Scripting | Asset | Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | — | — |
| `` Tag `` | `` FName `` | — | — |
| `` Value `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:SetMetadataTag ``

## `` EditorAssetSubsystem:SortByMetaData ``

Сортирует ресурсы на основании типа их метаданных.
Поддерживаемые типы: FString, int, float, FDateTime.

@param Assets Сортируемые ресурсы
@param MetaDataTag Тег, на основе которого выполняется сортировка
@param MetaDataType Тип метаданных MetaDataTag
@param SortOrder Сортировать по возрастанию или по убыванию
@return Были или нет отсортированы данные, например, false, если не все ресурсы имеют MetaDataTag.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Assets `` | `` TArray<FAssetData> `` | out, reference | — |
| `` MetaDataTag `` | `` FName `` | — | — |
| `` MetaDataType `` | `` EEditorAssetMetaDataSortType `` | — | — |
| `` SortOrder `` | `` EEditorAssetSortOrder `` | — | — |

`` /Script/UnrealEd.EditorAssetSubsystem:SortByMetaData ``

## `` EditorLevelUtils:CreateNewStreamingLevel ``

Создаёт новый уровень потоковой трансляции в текущем мире

@param       LevelStreamingClass                                     Альтернативный тип класса потоковой трансляции, используемый в уровне.
@param       NewLevelPath                                            Дополнительный путь к формату пути пакета уровня ("например, /Game/MyLevel").  Если пусто, то пользователь получит подсказку о том, что нужно сохранить изменения.
@param       bMoveSelectedActorsIntoNewLevel         Если true, переместить выбранных акторов в новый уровень.

@return      Возвращает вновь созданный уровень или, в случае ошибки, NULL

Результат — `` ULevelStreaming* ``.

Категория — Editor Scripting | Level Creation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelStreamingClass `` | `` TSubclassOf<ULevelStreaming> `` | — | — |
| `` NewLevelPath `` | `` FString `` | — | — |
| `` bMoveSelectedActorsIntoNewLevel `` | `` bool `` | — | `` false `` |

`` /Script/UnrealEd.EditorLevelUtils:CreateNewStreamingLevel ``

## `` EditorLevelUtils:GetLevels ``

Возвращает все уровни мира.

@param       World                           Мир, который содержит уровни
@return                                              Набор всех уровней

Результат — `` TArray<ULevel*> ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` World `` | `` UWorld* `` | — | — |

`` /Script/UnrealEd.EditorLevelUtils:GetLevels ``

## `` EditorLevelUtils:K2_AddLevelToWorld ``

Добавляет именованный пакет уровня в мир.  Действие не выполняется, если уровень уже существует в мире.

Уровни не сохраняются при добавлении в мир. Их можно сохранить при помощи функции "Сохранить карту"

@param       InWorld                         Мир, в который будет добавлен уровень.
@param       LevelPackageName        Название (например, /Game/MyLevel") добавляемого пакета уровня.
@param       LevelStreamingClass     Тип класса потоковой трансляции для использования на уровне.

@return                                                              Возвращает новый уровень, либо NULL, если уровень невозможно добавить.

Результат — `` ULevelStreaming* ``.

Категория — Editor Scripting | Level Creation.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` World `` | `` UWorld* `` | — | — |
| `` LevelPackageName `` | `` FString `` | — | — |
| `` LevelStreamingClass `` | `` TSubclassOf<ULevelStreaming> `` | — | — |

`` /Script/UnrealEd.EditorLevelUtils:K2_AddLevelToWorld ``

## `` EditorLevelUtils:K2_AddLevelToWorldWithTransform ``

Добавляет именованный пакет уровня в мир в указанной позиции.  Действие не выполняется, если уровень уже существует в мире.

@param       InWorld                         Мир, в который добавляется уровень.
@param       LevelPackageName        Название (например, /Game/MyLevel") добавляемого пакета уровня.
@param       LevelStreamingClass     Тип класса потоковой трансляции для использования на уровне.
@param       LevelTransform          Происхождение нового уровня в мире.

@return                                                              Возвращает новый уровень, либо NULL, если уровень невозможно добавить.

Результат — `` ULevelStreaming* ``.

Категория — Editor Scripting | Level Creation.

Флаги — Final, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` World `` | `` UWorld* `` | — | — |
| `` LevelPackageName `` | `` FString `` | — | — |
| `` LevelStreamingClass `` | `` TSubclassOf<ULevelStreaming> `` | — | — |
| `` LevelTransform `` | `` FTransform `` | out, reference, const | — |

`` /Script/UnrealEd.EditorLevelUtils:K2_AddLevelToWorldWithTransform ``

## `` EditorLevelUtils:K2_RemoveLevelFromWorld ``

Удаляет заданный уровень из мира. Обратите внимание, что это работает только для подуровней основного уровня.

Уровни не сохраняются при добавлении в мир. Их можно сохранить с помощью функции "Сохранить карту".

@param       InLevel                             Ресурс уровня, который нужно удалить из мира.
@param       bClearSelection                 Если true, это приведёт к очистке выбора редактора.
@param       bResetTransactionBuffer Если true, это приведёт к сбросу буфера транзакций (например, очистка истории отмен)

@return                                                      True, если уровень успешно удалён.

Результат — `` bool ``.

Категория — Editor Scripting | Level Creation.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevel `` | `` ULevel* `` | — | — |
| `` bClearSelection `` | `` bool `` | — | `` true `` |
| `` bResetTransactionBuffer `` | `` bool `` | — | `` true `` |

`` /Script/UnrealEd.EditorLevelUtils:K2_RemoveLevelFromWorld ``

## `` EditorLevelUtils:MakeLevelCurrent ``

Назначает указанный подгружаемый уровень текущим уровнем для редактирования.
Текущим уровнем считается уровень, в котором появляются акторы при вызове SpawnActor.

@return      true    Если уровень был удалён.

Результат — `` void ``.

Категория — Editor Scripting | Level Creation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStreamingLevel `` | `` ULevelStreaming* `` | — | — |

`` /Script/UnrealEd.EditorLevelUtils:MakeLevelCurrent ``

## `` EditorLevelUtils:MoveActorsToLevel ``

Перемещает указанный список акторов на отдельный уровень потоковой трансляции. Будут выбраны новые акторы

@param       ActorsToMove                    Список акторов, которых нужно переместить
@param       DestStreamingLevel              Целевой уровень потоковой трансляции в текущем мире, в который будут перемещены акторы
@param       bWarnAboutReferences    Показывать ли режимное предупреждение о том, что соответствующие акторы не смогут действовать после перемещения
@return                                                      Количество перемещаемых на новый уровень акторов

Результат — `` int32 ``.

Категория — Editor Scripting | Level Creation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorsToMove `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` DestStreamingLevel `` | `` ULevelStreaming* `` | — | — |
| `` bWarnAboutReferences `` | `` bool `` | — | `` true `` |
| `` bWarnAboutRenaming `` | `` bool `` | — | `` true `` |

`` /Script/UnrealEd.EditorLevelUtils:MoveActorsToLevel ``

## `` EditorLevelUtils:MoveSelectedActorsToLevel ``

Перемещает выбранных акторов на отдельный уровень потоковой трансляции. Будут выбраны новые акторы

@param       DestStreamingLevel              Целевой уровень потоковой трансляции в текущем мире, в который будут перемещены акторы
@param       bWarnAboutReferences    Показывать ли режимное предупреждение о том, что соответствующие акторы не смогут действовать после перемещения
@return                                                      Количество перемещаемых на новый уровень акторов

Результат — `` int32 ``.

Категория — Editor Scripting | Level Creation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DestLevel `` | `` ULevelStreaming* `` | — | — |
| `` bWarnAboutReferences `` | `` bool `` | — | `` true `` |

`` /Script/UnrealEd.EditorLevelUtils:MoveSelectedActorsToLevel ``

## `` EditorLevelUtils:SetLevelVisibility ``

Задаёт видимость уровня в редакторе. Менее эффективно, чем SetLevelsVisibility, для одновременного управления видимостью на различных уровнях.

@param       Level                                  Уровень, к которому применяются изменения.
@param       bShouldBeVisible                Новый статус видимости уровня.
@param       bForceLayersVisible             Если true, и уровень видим, то все слои уровня становятся видимыми.
@param       ModifyMode                              Значение режима ELevelVisibilityDirtyMode.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Level `` | `` ULevel* `` | — | — |
| `` bShouldBeVisible `` | `` bool `` | const | — |
| `` bForceLayersVisible `` | `` bool `` | const | — |
| `` ModifyMode `` | `` ELevelVisibilityDirtyMode `` | const | `` ModifyOnChange `` |

`` /Script/UnrealEd.EditorLevelUtils:SetLevelVisibility ``

## `` EditorLevelUtils:SetLevelsVisibility ``

Задаёт видимость уровня в редакторе. Более эффективно, чем SetLevelsVisibility, для одновременного управления видимостью на различных уровнях.

@param       Levels                                  Уровни, к которым применяются изменения.
@param       bShouldBeVisible                Новый статус видимости каждого уровня.
@param       bForceLayersVisible             Если true, и уровень видим, то все слои уровня становятся видимыми.
@param       ModifyMode                              Значение режима ELevelVisibilityDirtyMode.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Levels `` | `` TArray<ULevel*> `` | out, reference, const | — |
| `` bShouldBeVisible `` | `` TArray<bool> `` | out, reference, const | — |
| `` bForceLayersVisible `` | `` bool `` | const | — |
| `` ModifyMode `` | `` ELevelVisibilityDirtyMode `` | const | `` ModifyOnChange `` |

`` /Script/UnrealEd.EditorLevelUtils:SetLevelsVisibility ``

## `` EditorLoadingAndSavingUtils:ExportScene ``

Экспортирует текущую сцену

Результат — `` void ``.

Категория — Editor Scripting | Editor Loading and Saving.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bExportSelectedActorsOnly `` | `` bool `` | — | — |

`` /Script/UnrealEd.EditorLoadingAndSavingUtils:ExportScene ``

## `` EditorLoadingAndSavingUtils:FullyLoadAssets ``

Полностью загружает заданные ресурсы, чтобы в UE больше не было блокировки записи в файлы на диске.

@param Массив ресурсов для полной загрузки.

Результат — `` void ``.

Категория — Editor Scripting | Editor Loading and Saving.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Assets `` | `` TArray<UObject*> `` | out, reference, const | — |

`` /Script/UnrealEd.EditorLoadingAndSavingUtils:FullyLoadAssets ``

## `` EditorLoadingAndSavingUtils:FullyLoadPackages ``

Полностью загружает заданные пакеты, чтобы в UE больше не было блокировки записи в файлы на диске.

@param Массив пакетов для полной загрузки.

Результат — `` void ``.

Категория — Editor Scripting | Editor Loading and Saving.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Packages `` | `` TArray<UPackage*> `` | out, reference, const | — |

`` /Script/UnrealEd.EditorLoadingAndSavingUtils:FullyLoadPackages ``

## `` EditorLoadingAndSavingUtils:GetDirtyContentPackages ``

Добавляет в массив все нескомпилированные на данный момент пакеты контента.

@param OutDirtyPackages Массив, в который добавляются нескомпилированные пакеты.

Результат — `` void ``.

Категория — Editor Scripting | Editor Loading and Saving.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutDirtyPackages `` | `` TArray<UPackage*> `` | out | — |

`` /Script/UnrealEd.EditorLoadingAndSavingUtils:GetDirtyContentPackages ``

## `` EditorLoadingAndSavingUtils:GetDirtyMapPackages ``

Добавляет в массив все нескомпилированные на данный момент пакеты с картами.

@param OutDirtyPackages Массив, в который добавляются нескомпилированные пакеты.

Результат — `` void ``.

Категория — Editor Scripting | Editor Loading and Saving.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutDirtyPackages `` | `` TArray<UPackage*> `` | out | — |

`` /Script/UnrealEd.EditorLoadingAndSavingUtils:GetDirtyMapPackages ``

## `` EditorLoadingAndSavingUtils:ImportScene ``

Импортирует файл (FBX или OBJ) и создаёт акторов в текущем уровне

Результат — `` void ``.

Категория — Editor Scripting | Editor Loading and Saving.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Filename `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorLoadingAndSavingUtils:ImportScene ``

## `` EditorLoadingAndSavingUtils:LoadMap ``

Загружает указанную карту.  Не предлагает пользователю сохранить текущую карту.

@param       Filename                Имя файла пакета уровня, включая путь.
@return                                      true, если карта загружена успешно.

Результат — `` UWorld* ``.

Категория — Editor Scripting | Editor Loading and Saving.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Filename `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorLoadingAndSavingUtils:LoadMap ``

## `` EditorLoadingAndSavingUtils:LoadMapWithDialog ``

Подсказывает пользователю сохранить при необходимости текущую карту, затем открывает диалоговое окно загрузки и
загружает новую карту, если пользователь её выбрал.

Результат — `` UWorld* ``.

Категория — Editor Scripting | Editor Loading and Saving.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/UnrealEd.EditorLoadingAndSavingUtils:LoadMapWithDialog ``

## `` EditorLoadingAndSavingUtils:NewBlankMap ``

В метаданных движка назначение этой функции не описано.

Результат — `` UWorld* ``.

Категория — Editor Scripting | Editor Loading and Saving.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSaveExistingMap `` | `` bool `` | — | — |

`` /Script/UnrealEd.EditorLoadingAndSavingUtils:NewBlankMap ``

## `` EditorLoadingAndSavingUtils:NewMapFromTemplate ``

В метаданных движка назначение этой функции не описано.

Результат — `` UWorld* ``.

Категория — Editor Scripting | Editor Loading and Saving.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PathToTemplateLevel `` | `` FString `` | — | — |
| `` bSaveExistingMap `` | `` bool `` | — | — |

`` /Script/UnrealEd.EditorLoadingAndSavingUtils:NewMapFromTemplate ``

## `` EditorLoadingAndSavingUtils:ReloadPackages ``

Вспомогательная функция, которая пытается перезагрузить указанные пакеты верхнего уровня.

@param       PackagesToReload                Список пакетов для перезагрузки.
@param       bOutAnyPackagesReloaded true, если набор загруженных пакетов изменён
@param       OutErrorMessage                 Сообщение об ошибке, указывающее на какие-либо проблемы с перезагрузкой пакетов
@param       InteractionMode                 Функции разрешено задавать пользователю вопросы (например, о загрузке нескомпилированных пакетов)

Результат — `` void ``.

Категория — Editor Scripting | Editor Loading and Saving.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PackagesToReload `` | `` TArray<UPackage*> `` | out, reference, const | — |
| `` bOutAnyPackagesReloaded `` | `` bool `` | out | — |
| `` OutErrorMessage `` | `` FText `` | out | — |
| `` InteractionMode `` | `` EReloadPackagesInteractionMode `` | const | `` Interactive `` |

`` /Script/UnrealEd.EditorLoadingAndSavingUtils:ReloadPackages ``

## `` EditorLoadingAndSavingUtils:SaveCurrentLevel ``

Сохраняет активный уровень, при необходимости предлагая выполнить проверку.

@return      Возвращает true в случае успеха, false в случае неудачи

Результат — `` bool ``.

Категория — Editor Scripting | Editor Loading and Saving.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/UnrealEd.EditorLoadingAndSavingUtils:SaveCurrentLevel ``

## `` EditorLoadingAndSavingUtils:SaveDirtyPackages ``

Просматривает все загруженные в данный момент пакеты и сохраняет их, если для них установлен флаг "bDirty".
Предполагать, что все нескомпилированные пакеты должны быть сохранены и выведены из системы контроля исходного кода (если включено).

@param       bSaveMapPackages                        true, если пакеты карты должны быть сохранены.
@param       bSaveContentPackages            true, если должны быть сохранены пакеты контента.
@return                                                              Возвращает true в случае успеха, false в случае неудачи.

Результат — `` bool ``.

Категория — Editor Scripting | Editor Loading and Saving.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSaveMapPackages `` | `` bool `` | const | — |
| `` bSaveContentPackages `` | `` bool `` | const | — |

`` /Script/UnrealEd.EditorLoadingAndSavingUtils:SaveDirtyPackages ``

## `` EditorLoadingAndSavingUtils:SaveDirtyPackagesWithDialog ``

Просматривает все загруженные в данный момент пакеты и сохраняет их, если для них установлен флаг "bDirty".
Предлагает пользователю выбрать, какие нескомпилированные пакеты требуется сохранить, и извлекает их из системы контроля исходного кода (если включено).


@param       bSaveMapPackages                        true, если пакеты карты должны быть сохранены
@param       bSaveContentPackages            true, если должны быть сохранены пакеты контента.
@return                                                              true — в случае успеха, false — в случае неудачи.

Результат — `` bool ``.

Категория — Editor Scripting | Editor Loading and Saving.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSaveMapPackages `` | `` bool `` | const | — |
| `` bSaveContentPackages `` | `` bool `` | const | — |

`` /Script/UnrealEd.EditorLoadingAndSavingUtils:SaveDirtyPackagesWithDialog ``

## `` EditorLoadingAndSavingUtils:SaveMap ``

Сохраняет указанную карту, при успехе возвращает true.

@param       World                   Мир, который нужно сохранить.
@param       AssetPath               Действительный путь к каталогу и имя ресурса.  Например, "/Game/MyMap"

@return                                      Значение true, если карта была успешно сохранена.

Результат — `` bool ``.

Категория — Editor Scripting | Editor Loading and Saving.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` World `` | `` UWorld* `` | — | — |
| `` AssetPath `` | `` FString `` | — | — |

`` /Script/UnrealEd.EditorLoadingAndSavingUtils:SaveMap ``

## `` EditorLoadingAndSavingUtils:SavePackages ``

Сохранить все пакеты.
Предполагать, что все нескомпилированные пакеты должны быть сохранены и выведены из системы контроля исходного кода (если включено).

@param               PackagesToSave                          Список сохраняемых пакетов.  Поддерживаются пакеты карты и пакеты контента
@param                bCheckDirty                                     Если true, будут сохранены только нескомпилированные в PackagesToSave пакеты
@return                                                                       Возвращает true в случае успеха, false в случае неудачи.

Результат — `` bool ``.

Категория — Editor Scripting | Editor Loading and Saving.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PackagesToSave `` | `` TArray<UPackage*> `` | out, reference, const | — |
| `` bOnlyDirty `` | `` bool `` | — | — |

`` /Script/UnrealEd.EditorLoadingAndSavingUtils:SavePackages ``

## `` EditorLoadingAndSavingUtils:SavePackagesWithDialog ``

Сохранить все пакеты. Опционально предлагает пользователю выбрать пакеты для сохранения.
Предлагает пользователю выбрать, какие нескомпилированные пакеты требуется сохранить, и извлекает их из системы контроля исходного кода (если включено).

@param                PackagesToSave                          Список пакетов для сохранения.  Поддерживаются пакеты карты и пакеты контента
@param                bCheckDirty                                     Если true, будут сохранены только нескомпилированные в PackagesToSave пакеты
@return                                                                       true — в случае успеха, false — в случае неудачи.

Результат — `` bool ``.

Категория — Editor Scripting | Editor Loading and Saving.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PackagesToSave `` | `` TArray<UPackage*> `` | out, reference, const | — |
| `` bOnlyDirty `` | `` bool `` | — | — |

`` /Script/UnrealEd.EditorLoadingAndSavingUtils:SavePackagesWithDialog ``

## `` EditorLoadingAndSavingUtils:UnloadPackages ``

Выгружает список пакетов

@param PackagesToUnload Массив пакетов, выгружаемых из памяти.

Результат — `` void ``.

Категория — Editor Scripting | Editor Loading and Saving.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PackagesToUnload `` | `` TArray<UPackage*> `` | out, reference, const | — |
| `` bOutAnyPackagesUnloaded `` | `` bool `` | out | — |
| `` OutErrorMessage `` | `` FText `` | out | — |

`` /Script/UnrealEd.EditorLoadingAndSavingUtils:UnloadPackages ``

## `` EditorSubsystemBlueprintLibrary:DisablePreviewPlatform ``

Отключить платформу предпросмотра.

Результат — `` void ``.

Категория — Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/UnrealEd.EditorSubsystemBlueprintLibrary:DisablePreviewPlatform ``

## `` EditorSubsystemBlueprintLibrary:GetEditorSubsystem ``

Получить подсистему локального игрока от локального игрока, связанного с предоставленным контекстом

Результат — `` UEditorSubsystem* ``.

Категория — Editor Subsystems.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Class `` | `` TSubclassOf<UEditorSubsystem> `` | — | — |

`` /Script/UnrealEd.EditorSubsystemBlueprintLibrary:GetEditorSubsystem ``

## `` EditorSubsystemBlueprintLibrary:GetPreviewPlatformName ``

Получает название платформы предпросмотра

Результат — `` FName ``.

Категория — Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/UnrealEd.EditorSubsystemBlueprintLibrary:GetPreviewPlatformName ``

## `` EditorSubsystemBlueprintLibrary:GetPreviewPlatformOptions ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FName> ``.

Флаги — Final, Native, Public, Const.

`` /Script/UnrealEd.EditorSubsystemBlueprintLibrary:GetPreviewPlatformOptions ``

## `` EditorSubsystemBlueprintLibrary:SetPreviewPlatform ``

Определяет платформу предпросмотра

Результат — `` void ``.

Категория — Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PreviewShaderPlatformName `` | `` FName `` | — | — |

`` /Script/UnrealEd.EditorSubsystemBlueprintLibrary:SetPreviewPlatform ``

## `` EditorSubsystemBlueprintLibrary:TogglePreviewPlatform ``

Переключить платформу предпросмотра.

Результат — `` void ``.

Категория — Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/UnrealEd.EditorSubsystemBlueprintLibrary:TogglePreviewPlatform ``

## `` Factory:ScriptFactoryCanImport ``

Может или нет эта фабрика импортировать указанный файл. (Реализовано в сценарии)

@return true, если файл поддерживается, в противном случае false.

Результат — `` bool ``.

Категория — Miscellaneous.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Filename `` | `` FString `` | — | — |

`` /Script/UnrealEd.Factory:ScriptFactoryCanImport ``

## `` Factory:ScriptFactoryCreateFile ``

Импортировать объекты с помощью задачи посредством сценария

@param InTask
@return Возвращает значение "true", если сценарий реализуется

Результат — `` bool ``.

Категория — Miscellaneous.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTask `` | `` UAssetImportTask* `` | — | — |

`` /Script/UnrealEd.Factory:ScriptFactoryCreateFile ``

## `` FbxImportUI:ResetToDefault ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Miscellaneous.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/UnrealEd.FbxImportUI:ResetToDefault ``

## `` ImportSubsystem:OnAssetPostImport_Dyn__DelegateSignature ``

delegate type fired when new assets have been (re-)imported. Note: InCreatedObject can be NULL if import failed. Params: UFactory* InFactory, UObject* InCreatedObject

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFactory `` | `` UFactory* `` | — | — |
| `` InCreatedObject `` | `` UObject* `` | — | — |

`` /Script/UnrealEd.ImportSubsystem:OnAssetPostImport_Dyn__DelegateSignature ``

## `` ImportSubsystem:OnAssetPostLODImport_Dyn__DelegateSignature ``

delegate type fired when new LOD have been imported to an asset.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InObject `` | `` UObject* `` | — | — |
| `` InLODIndex `` | `` int32 `` | — | — |

`` /Script/UnrealEd.ImportSubsystem:OnAssetPostLODImport_Dyn__DelegateSignature ``

## `` ImportSubsystem:OnAssetPreImport_Dyn__DelegateSignature ``

delegate type fired when new assets are being (re-)imported. Params: UFactory* InFactory, UClass* InClass, UObject* InParent, const FName& Name, const TCHAR* Type

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFactory `` | `` UFactory* `` | — | — |
| `` InClass `` | `` UClass* `` | — | — |
| `` InParent `` | `` UObject* `` | — | — |
| `` Name `` | `` FName `` | out, reference, const | — |
| `` Type `` | `` FString `` | const | — |

`` /Script/UnrealEd.ImportSubsystem:OnAssetPreImport_Dyn__DelegateSignature ``

## `` ImportSubsystem:OnAssetReimport_Dyn__DelegateSignature ``

delegate type fired when new assets have been reimported. Note: InCreatedObject can be NULL if import failed. Params: UObject* InCreatedObject

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCreatedObject `` | `` UObject* `` | — | — |

`` /Script/UnrealEd.ImportSubsystem:OnAssetReimport_Dyn__DelegateSignature ``

## `` LayersSubsystem:AddActorToLayer ``

Добавляет актор в именованный слой.

@param       Actor          Актор для добавления в именованный слой
@param       LayerName       Название слоя, в который необходимо добавить актор
@return                              "true", если актор был добавлен в слой.  Возвращается значение "false", если актор уже принадлежит слою.

Результат — `` bool ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` LayerName `` | `` FName `` | out, reference, const | — |

`` /Script/UnrealEd.LayersSubsystem:AddActorToLayer ``

## `` LayersSubsystem:AddActorToLayers ``

Добавляет соответствующий актор в именованные слои.

@param       Actor          Актор, добавляемый в предоставленные слои
@param       LayerNames      Действительный список названий слоёв.
@return                              true, если хотя бы в один предоставленный слой был добавлен актор.

Результат — `` bool ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` LayerNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/UnrealEd.LayersSubsystem:AddActorToLayers ``

## `` LayersSubsystem:AddActorsToLayer ``

Добавление акторов в именованный слой

@param       Actors          Акторы для добавления в именованный слой
@param       LayerName       Название слоя, в который необходимо выполнить добавление
@return                              "true", если хотя бы один актор был добавлен в слой.  Возвращается значение "false", если все акторы уже принадлежат слою.

Результат — `` bool ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` LayerName `` | `` FName `` | out, reference, const | — |

`` /Script/UnrealEd.LayersSubsystem:AddActorsToLayer ``

## `` LayersSubsystem:AddActorsToLayers ``

Добавить акторы в именованные слои

@param       Actors          Акторы, добавляемые в именованные слои
@param       LayerNames      Действительный список названий слоёв.
@return                              true, если хотя бы в один слой был добавлен хотя бы один актор.  возвращает false, если все акторы уже принадлежат ко всем указанным слоям.

Результат — `` bool ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` LayerNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/UnrealEd.LayersSubsystem:AddActorsToLayers ``

## `` LayersSubsystem:AddAllLayerNamesTo ``

Получает все известные слои и добавляет их имена в указанный массив

@param OutLayers[OUT] Массив вывода для хранения всех известных слоёв

Результат — `` void ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutLayerNames `` | `` TArray<FName> `` | out | — |

`` /Script/UnrealEd.LayersSubsystem:AddAllLayerNamesTo ``

## `` LayersSubsystem:AddAllLayersTo ``

Получает все известные слои и добавляет их в указанный массив

@param OutLayers[OUT] Массив вывода для хранения всех известных слоёв

Результат — `` void ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutLayers `` | `` TArray<ULayer*> `` | out | — |

`` /Script/UnrealEd.LayersSubsystem:AddAllLayersTo ``

## `` LayersSubsystem:AddLevelLayerInformation ``

Агрегирует любую информацию о слоях, связанных с уровнем и его содержимым

@param  Level   Процесс

Результат — `` void ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Level `` | `` ULevel* `` | — | — |

`` /Script/UnrealEd.LayersSubsystem:AddLevelLayerInformation ``

## `` LayersSubsystem:AddSelectedActorsToLayer ``

Добавляет выбранные акторы в именованный слой.

@param       LayerName       Название слоя.
@return                              "true", если был добавлен хотя бы один актор.  false возвращается, если все выбранные акторы уже принадлежат именованному слою.

Результат — `` bool ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LayerName `` | `` FName `` | out, reference, const | — |

`` /Script/UnrealEd.LayersSubsystem:AddSelectedActorsToLayer ``

## `` LayersSubsystem:AddSelectedActorsToLayers ``

Добавляет выбранные акторы в именованные слои.

@param       LayerNames      Действительный список названий слоёв.
@return                              "true", если был добавлен хотя бы один актор.  false возвращается, если все выбранные акторы уже принадлежат именованным слоям.

Результат — `` bool ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LayerNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/UnrealEd.LayersSubsystem:AddSelectedActorsToLayers ``

## `` LayersSubsystem:AppendActorsFromLayer ``

Добавляет все акторы, связанные с указанным слоем.

@param  LayerName                       Слой, для которого необходимо найти акторы.
@param  InOutActors                     Список, в который будут добавлены найденные акторы.

Результат — `` void ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LayerName `` | `` FName `` | out, reference, const | — |
| `` InOutActors `` | `` TArray<AActor*> `` | out | — |

`` /Script/UnrealEd.LayersSubsystem:AppendActorsFromLayer ``

## `` LayersSubsystem:AppendActorsFromLayers ``

Добавляет всех акторов, связанных С ЛЮБЫМ из указанных слоёв.

@param  LayerNames                      Слои, для которых необходимо найти акторы.
@param  InOutActors                     Список, в который будут добавлены найденные акторы.

Результат — `` void ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LayerNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` InOutActors `` | `` TArray<AActor*> `` | out | — |

`` /Script/UnrealEd.LayersSubsystem:AppendActorsFromLayers ``

## `` LayersSubsystem:CreateLayer ``

Создаёт объект ULayer для именованного слоя

@param       LayerName       Название создаваемого слоя
@return                              Новый созданный объект ULayer для именованного слоя

Результат — `` ULayer* ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LayerName `` | `` FName `` | out, reference, const | — |

`` /Script/UnrealEd.LayersSubsystem:CreateLayer ``

## `` LayersSubsystem:DeleteLayer ``

Удаляет указанный слой, отвязывая от него всех акторов

@param LayerToDelete         Допустимое название слоя

Результат — `` void ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LayerToDelete `` | `` FName `` | out, reference, const | — |

`` /Script/UnrealEd.LayersSubsystem:DeleteLayer ``

## `` LayersSubsystem:DeleteLayers ``

Удаляет все указанные слои, отвязывая от них всех акторов.

@param LayersToDelete         Допустимый список названий слоёв.

Результат — `` void ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LayersToDelete `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/UnrealEd.LayersSubsystem:DeleteLayers ``

## `` LayersSubsystem:DisassociateActorFromLayers ``

Отключает слои актора от системы слоёв, обычно используется перед удалением актора

@param  Actor  Актор, который следует отключить от системы слоёв

Результат — `` bool ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |

`` /Script/UnrealEd.LayersSubsystem:DisassociateActorFromLayers ``

## `` LayersSubsystem:DisassociateActorsFromLayers ``

Отключает акторов от системы слоёв, обычно используется перед удалением акторов

@param  Actors  Акторы, которые следует отключить от системы слоёв

Результат — `` bool ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |

`` /Script/UnrealEd.LayersSubsystem:DisassociateActorsFromLayers ``

## `` LayersSubsystem:EditorMapChange ``

Обработчик делегата для FEditorDelegates::MapChange. Выполняет внутренний вызов LayersChanged.Broadcast.

Результат — `` void ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/UnrealEd.LayersSubsystem:EditorMapChange ``

## `` LayersSubsystem:EditorRefreshLayerBrowser ``

Обработчик делегата для FEditorDelegates::RefreshLayerBrowser. Внутренне вызывает UpdateAllActorsVisibility для обновления акторов каждого слоя.

Результат — `` void ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/UnrealEd.LayersSubsystem:EditorRefreshLayerBrowser ``

## `` LayersSubsystem:GetActorsFromLayer ``

Получает все акторы, связанные с указанным слоем. Является аналогом AppendActorsFromLayer с тем отличием, что возвращает, а не добавляет акторов.

@param  LayerName                       Слой, для которого необходимо найти акторы.
@return                                         Список для назначения найденных акторов.

Результат — `` TArray<AActor*> ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LayerName `` | `` FName `` | out, reference, const | — |

`` /Script/UnrealEd.LayersSubsystem:GetActorsFromLayer ``

## `` LayersSubsystem:GetActorsFromLayers ``

Получает всех акторов, связанных с ЛЮБЫМ из указанных слоёв. Является аналогом AppendActorsFromLayers с тем отличием, что возвращает, а не добавляет акторов.

@param  LayerNames                      Слои, для которых необходимо найти акторы.
@return                                         Список для назначения найденных акторов.

Результат — `` TArray<AActor*> ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LayerNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/UnrealEd.LayersSubsystem:GetActorsFromLayers ``

## `` LayersSubsystem:GetLayer ``

Получает объект ULayer именованного слоя

@param       LayerName       Название слоя, объект ULayer которого возвращается
@return                              Объект ULayer предоставленного названия слоя

Результат — `` ULayer* ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LayerName `` | `` FName `` | out, reference, const | — |

`` /Script/UnrealEd.LayersSubsystem:GetLayer ``

## `` LayersSubsystem:GetSelectedActors ``

Найти и вернуть выбранные акторы.

@return                              Выбранный актор AActor в качестве TArray.

Результат — `` TArray<AActor*> ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/UnrealEd.LayersSubsystem:GetSelectedActors ``

## `` LayersSubsystem:GetWorld ``

Получить текущий объект UWorld.

@return                                              Объект UWorld*

Результат — `` UWorld* ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/UnrealEd.LayersSubsystem:GetWorld ``

## `` LayersSubsystem:InitializeNewActorLayers ``

Синхронизирует новые созданные слои актора с системой слоёв

@param Actor   Актор, который необходимо инициализировать

Результат — `` bool ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |

`` /Script/UnrealEd.LayersSubsystem:InitializeNewActorLayers ``

## `` LayersSubsystem:IsActorValidForLayer ``

Контроль нахождения указанного актора в соответствующем состоянии для взаимодействия со слоями

@param  Actor   Проверяемый актор

Результат — `` bool ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |

`` /Script/UnrealEd.LayersSubsystem:IsActorValidForLayer ``

## `` LayersSubsystem:IsLayer ``

Проверяет, существует ли объект ULayer указанного названия слоя.

@param       LayerName               Название слоя, ULayer Object которого необходимо получить
@return                                      Если true, найден верный ULayer Object; если false, то верный ULayer Object не найден

Результат — `` bool ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LayerName `` | `` FName `` | out, reference, const | — |

`` /Script/UnrealEd.LayersSubsystem:IsLayer ``

## `` LayersSubsystem:MakeAllLayersVisible ``

Установить true для видимости всех слоёв

Результат — `` void ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/UnrealEd.LayersSubsystem:MakeAllLayersVisible ``

## `` LayersSubsystem:RemoveActorFromLayer ``

Удаляет актора из указанного слоя.

@param       Actor                  Актор, который необходимо удалить из указанного слоя.
@param       LayerToRemove       Название слоя для удаления актора.
@return                                      Возвращает true, если актор был удалён из слоя.  Возвращает false, если актор уже принадлежит слою.

Результат — `` bool ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` LayerToRemove `` | `` FName `` | out, reference, const | — |
| `` bUpdateStats `` | `` bool `` | const | `` true `` |

`` /Script/UnrealEd.LayersSubsystem:RemoveActorFromLayer ``

## `` LayersSubsystem:RemoveActorFromLayers ``

Удаляет соответствующий актор из именованных слоёв.

@param       Actor          Актор, удаляемый из предоставленных слоёв
@param       LayerNames      Действительный список названий слоёв.
@return                              true, если хотя бы из одного предоставленного слоя был удалён актор.

Результат — `` bool ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` LayerNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` bUpdateStats `` | `` bool `` | const | `` true `` |

`` /Script/UnrealEd.LayersSubsystem:RemoveActorFromLayers ``

## `` LayersSubsystem:RemoveActorsFromLayer ``

Удаляет актора из указанного слоя.

@param       Actors                  Акторы для удаления из указанного слоя.
@param       LayerToRemove       Название слоя для удаления актора.
@return                                      Возвращает true, если хотя бы один актор был удалён из слоя.  Возвращается значение false, если все акторы уже принадлежат слою.

Результат — `` bool ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` LayerName `` | `` FName `` | out, reference, const | — |
| `` bUpdateStats `` | `` bool `` | const | `` true `` |

`` /Script/UnrealEd.LayersSubsystem:RemoveActorsFromLayer ``

## `` LayersSubsystem:RemoveActorsFromLayers ``

Удалить акторы в именованные слои

@param       Actors          Акторы, удаляемые из именованных слоёв
@param       LayerNames      Действительный список названий слоёв.
@return                              true, если хотя бы из одного слоя был удалён хотя бы один актор.  возвращает false, если ни один актор не принадлежат к каким-либо указанным слоям.

Результат — `` bool ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` LayerNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` bUpdateStats `` | `` bool `` | const | `` true `` |

`` /Script/UnrealEd.LayersSubsystem:RemoveActorsFromLayers ``

## `` LayersSubsystem:RemoveLevelLayerInformation ``

Очищает любую информацию о слоях, связанных с уровнем и его содержимым

@param  Level   Процесс

Результат — `` void ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Level `` | `` ULevel* `` | — | — |

`` /Script/UnrealEd.LayersSubsystem:RemoveLevelLayerInformation ``

## `` LayersSubsystem:RemoveSelectedActorsFromLayer ``

Удаляет выбранных акторов из именованного слоя.

@param       LayerName       Название слоя.
@return                              "true", если был добавлен хотя бы один актор.  false возвращается, если все выбранные акторы уже принадлежат именованному слою.

Результат — `` bool ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LayerName `` | `` FName `` | out, reference, const | — |

`` /Script/UnrealEd.LayersSubsystem:RemoveSelectedActorsFromLayer ``

## `` LayersSubsystem:RemoveSelectedActorsFromLayers ``

Удаляет выбранных акторов из именованных слоёв.

@param       LayerNames      Действительный список названий слоёв.
@return                              true, если был удалён хотя бы один актор.

Результат — `` bool ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LayerNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/UnrealEd.LayersSubsystem:RemoveSelectedActorsFromLayers ``

## `` LayersSubsystem:RenameLayer ``

Переименовывает предоставленный исходно именованный слой на предоставленное новое название

@param       OriginalLayerName       Название слоя, который нужно переименовать.
@param       NewLayerName            Новое название для переименуемого слоя

Результат — `` bool ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OriginalLayerName `` | `` FName `` | out, reference, const | — |
| `` NewLayerName `` | `` FName `` | out, reference, const | — |

`` /Script/UnrealEd.LayersSubsystem:RenameLayer ``

## `` LayersSubsystem:SelectActorsInLayer ``

Выбирает/отменяет выбор акторов, принадлежащих именованному слою.

@param       LayerName                                               Допустимое название слоя.
@param       bSelect                                                 Если true, акторы выбираются; если false, выбор акторов отменяется.
@param       bNotify                                                 Если true, редактор будет уведомлён об изменении выбора; если false, редактор не будет уведомлён.
@param       bSelectEvenIfHidden     [опционально]      Если true, даже скрытые акторы будут выбраны; если false, скрытые акторы не будут выбраны.
@return                                                                      Возвращает true, если выбор был сделан/отменён хотя бы для одного актора.

Результат — `` bool ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LayerName `` | `` FName `` | out, reference, const | — |
| `` bSelect `` | `` bool `` | const | — |
| `` bNotify `` | `` bool `` | const | — |
| `` bSelectEvenIfHidden `` | `` bool `` | const | `` false `` |

`` /Script/UnrealEd.LayersSubsystem:SelectActorsInLayer ``

## `` LayersSubsystem:SelectActorsInLayers ``

Выбирает/отменяет выбор акторов, принадлежащих именованным слоям.

@param       LayerNames                                              Действительный список названий слоёв.
@param       bSelect                                                 Если true, акторы выбираются; если false, выбор акторов отменяется.
@param       bNotify                                                 Если true, редактор будет уведомлён об изменении выбора; если false, редактор не будет уведомлён.
@param       bSelectEvenIfHidden     [опционально]      Если true, даже скрытые акторы будут выбраны; если false, скрытые акторы не будут выбраны.
@return                                                                      Возвращает true, если выбор был сделан/отменён хотя бы для одного актора.

Результат — `` bool ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LayerNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` bSelect `` | `` bool `` | const | — |
| `` bNotify `` | `` bool `` | const | — |
| `` bSelectEvenIfHidden `` | `` bool `` | const | `` false `` |

`` /Script/UnrealEd.LayersSubsystem:SelectActorsInLayers ``

## `` LayersSubsystem:SetLayerVisibility ``

Изменяет видимость именованного слоя на указанное состояние

@param       LayerName       Название слоя, на который осуществляется воздействие.
@param       bIsVisible      Если true, то слой будет видимым; если false, слой не будет видимым.

Результат — `` void ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LayerName `` | `` FName `` | out, reference, const | — |
| `` bIsVisible `` | `` bool `` | const | — |

`` /Script/UnrealEd.LayersSubsystem:SetLayerVisibility ``

## `` LayersSubsystem:SetLayersVisibility ``

Изменяет видимость именованных слоёв на заданное состояние

@param       LayerNames      Названия слоёв, на которые осуществляется воздействие
@param       bIsVisible      Если true, то слои будут видны; если false, слои не будут видны

Результат — `` void ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LayerNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` bIsVisible `` | `` bool `` | const | — |

`` /Script/UnrealEd.LayersSubsystem:SetLayersVisibility ``

## `` LayersSubsystem:ToggleLayerVisibility ``

Переключает видимость именованного слоя

@param LayerName     Название слоя, для которого выполняется переключение

Результат — `` void ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LayerName `` | `` FName `` | out, reference, const | — |

`` /Script/UnrealEd.LayersSubsystem:ToggleLayerVisibility ``

## `` LayersSubsystem:ToggleLayersVisibility ``

Переключает видимость всех именованных слоёв.

@param       LayerNames      Названия слоёв, для которых выполняется переключение

Результат — `` void ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LayerNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/UnrealEd.LayersSubsystem:ToggleLayersVisibility ``

## `` LayersSubsystem:TryGetLayer ``

Пытается получить объект ULayer для указанного названия слоя.

@param       LayerName       Название слоя, для которого нужно получить объект ULayer
@param       OutLayer[OUT]   Устанавливается на объект ULayer именованного слоя. Установить на Invalid, если объект ULayer не существует.
@return                                      Если true, то найден действительный объект ULayer и установлен на OutLayer; если false, действительный объект ULayer не был найден, недействительный установлен на OutLayer

Результат — `` bool ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LayerName `` | `` FName `` | out, reference, const | — |
| `` OutLayer `` | `` ULayer* `` | out | — |

`` /Script/UnrealEd.LayersSubsystem:TryGetLayer ``

## `` LayersSubsystem:UpdateActorAllViewsVisibility ``

Обновляет видимость для данного актора в каждом представлении по видам.

@param Actor         Обновляемый актор

Результат — `` void ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |

`` /Script/UnrealEd.LayersSubsystem:UpdateActorAllViewsVisibility ``

## `` LayersSubsystem:UpdateActorVisibility ``

Изменяет видимость соответствующих акторов в окне просмотра

@param       Actor                                           Актор, к которому применяется изменение
@param       bOutSelectionChanged [OUT]      Изменился ли выбор в редакторах
@param       bOutActorModified [OUT]         Был ли изменён актор
@param       bNotifySelectionChange          Если true, то редактор получает сигнал об изменении выбора, а если false, то редактор не получает такого сигнала
@param       bRedrawViewports                        Если true, то окна просмотра будут отрисованы заново, если false, то не будут

Результат — `` bool ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` bOutSelectionChanged `` | `` bool `` | out | — |
| `` bOutActorModified `` | `` bool `` | out | — |
| `` bNotifySelectionChange `` | `` bool `` | const | — |
| `` bRedrawViewports `` | `` bool `` | const | — |

`` /Script/UnrealEd.LayersSubsystem:UpdateActorVisibility ``

## `` LayersSubsystem:UpdateAllActorsVisibility ``

Изменяет видимость всех акторов в окне просмотра

@param       bNotifySelectionChange          Если true, то редактор получает сигнал об изменении выбора, а если false, то редактор не получает такого сигнала
@param       bRedrawViewports                        Если true, то окна просмотра будут отрисованы заново, а если false, то не будут

Результат — `` bool ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bNotifySelectionChange `` | `` bool `` | const | — |
| `` bRedrawViewports `` | `` bool `` | const | — |

`` /Script/UnrealEd.LayersSubsystem:UpdateAllActorsVisibility ``

## `` LayersSubsystem:UpdateAllViewVisibility ``

Обновляет видимость для всех акторов для всех представлений.

@param LayerThatChanged  Если был изменён один слой (переключён во всплывающем окне и т.д.), нужно изменить только те акторы, которые используют этот слой.

Результат — `` void ``.

Категория — Layers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LayerThatChanged `` | `` FName `` | out, reference, const | — |

`` /Script/UnrealEd.LayersSubsystem:UpdateAllViewVisibility ``

## `` MaterialImportHelpers:FindExistingMaterial ``

В метаданных движка назначение этой функции не описано.

Результат — `` UMaterialInterface* ``.

Категория — Editor Scripting | Materials.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BasePath `` | `` FString `` | — | — |
| `` MaterialFullName `` | `` FString `` | — | — |
| `` bRecursivePaths `` | `` bool `` | const | — |
| `` OutError `` | `` FText `` | out | — |

`` /Script/UnrealEd.MaterialImportHelpers:FindExistingMaterial ``

## `` MaterialImportHelpers:FindExistingMaterialFromSearchLocation ``

В метаданных движка назначение этой функции не описано.

Результат — `` UMaterialInterface* ``.

Категория — Editor Scripting | Materials.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialFullName `` | `` FString `` | — | — |
| `` BasePackagePath `` | `` FString `` | — | — |
| `` SearchLocation `` | `` EMaterialSearchLocation `` | — | — |
| `` OutError `` | `` FText `` | out | — |

`` /Script/UnrealEd.MaterialImportHelpers:FindExistingMaterialFromSearchLocation ``

## `` OnActorLabelChanged__DelegateSignature ``

delegate type for when an actor changes its label.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |

`` /Script/UnrealEd.OnActorLabelChanged__DelegateSignature ``

## `` OnDeleteActorsBegin__DelegateSignature ``

delegate type for before delete actors is handled

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/UnrealEd.OnDeleteActorsBegin__DelegateSignature ``

## `` OnDeleteActorsEnd__DelegateSignature ``

delegate type for after delete actors is handled

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/UnrealEd.OnDeleteActorsEnd__DelegateSignature ``

## `` OnDuplicateActorsBegin__DelegateSignature ``

delegate type for before edit duplicate actors is handled

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/UnrealEd.OnDuplicateActorsBegin__DelegateSignature ``

## `` OnDuplicateActorsEnd__DelegateSignature ``

delegate type for after edit duplicate actors is handled

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/UnrealEd.OnDuplicateActorsEnd__DelegateSignature ``

## `` OnEditCopyActorsBegin__DelegateSignature ``

delegate type for before edit copy actors is handled

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/UnrealEd.OnEditCopyActorsBegin__DelegateSignature ``

## `` OnEditCopyActorsEnd__DelegateSignature ``

delegate type for after edit copy actors is handled

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/UnrealEd.OnEditCopyActorsEnd__DelegateSignature ``

## `` OnEditCutActorsBegin__DelegateSignature ``

delegate type for before edit cut actors is handled

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/UnrealEd.OnEditCutActorsBegin__DelegateSignature ``

## `` OnEditCutActorsEnd__DelegateSignature ``

delegate type for after edit cut actors is handled

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/UnrealEd.OnEditCutActorsEnd__DelegateSignature ``

## `` OnEditNewActorsDropped__DelegateSignature ``

delegate type for triggering when new actors are dropped on to the viewport via drag and drop

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DroppedObjects `` | `` TArray<UObject*> `` | out, reference, const | — |
| `` DroppedActors `` | `` TArray<AActor*> `` | out, reference, const | — |

`` /Script/UnrealEd.OnEditNewActorsDropped__DelegateSignature ``

## `` OnEditNewActorsPlaced__DelegateSignature ``

delegate type for triggering when new actors are placed on to the viewport. Triggers before NewActorsDropped if placement is caused by a drop action

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjToUse `` | `` UObject* `` | — | — |
| `` PlacedActors `` | `` TArray<AActor*> `` | out, reference, const | — |

`` /Script/UnrealEd.OnEditNewActorsPlaced__DelegateSignature ``

## `` OnEditPasteActorsBegin__DelegateSignature ``

delegate type for before edit paste actors is handled

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/UnrealEd.OnEditPasteActorsBegin__DelegateSignature ``

## `` OnEditPasteActorsEnd__DelegateSignature ``

delegate type for after edit paste actors is handled

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/UnrealEd.OnEditPasteActorsEnd__DelegateSignature ``

## `` PackageTools:FilenameToPackageName ``

Пытается конвертировать данное относительное или абсолютное имя файла в длинное имя пакета или путь, который начинается с корневой строки, например "/Game"
Применяется как к именам пакетов, так и каталогов, и не проходит валидацию, если уже существует на диске.
@param Filename Имя файла, которое нужно конвертировать.
@return Итоговое длинное имя пакета, если заданное имя файла может быть размещено в длинном корневом пути пакета, в противном случае — пустая строка.

Результат — `` FString ``.

Категория — Editor Scripting | Package Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Filename `` | `` FString `` | — | — |

`` /Script/UnrealEd.PackageTools:FilenameToPackageName ``

## `` PackageTools:PackageNameToFilename ``

Преобразует длинное имя пакета в имя файла.
Также может вызываться для путей пакетов, в этом случае не следует указывать расширение.
В случае ошибки возвращает пустую строку.
@param PackageName Длинное имя пакета
@param Extension Расширение пакета.
@return Имя файла пакета, при ошибке — пустая строка.

Результат — `` FString ``.

Категория — Editor Scripting | Package Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PackageName `` | `` FString `` | — | — |
| `` Extension `` | `` FString `` | — | — |

`` /Script/UnrealEd.PackageTools:PackageNameToFilename ``

## `` PackageTools:SanitizePackageName ``

Заменяет все недопустимые символы в имени пакета на _

Результат — `` FString ``.

Категория — Editor Scripting | Package Tools.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPackageName `` | `` FString `` | — | — |

`` /Script/UnrealEd.PackageTools:SanitizePackageName ``

## `` PropertyEditorTestActor:GetOptionsFunc ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FString> ``.

Флаги — Final, Native, Private, Const.

`` /Script/UnrealEd.PropertyEditorTestActor:GetOptionsFunc ``

## `` ReimportFbxSceneFactory:ScriptReimportHelper ``

Вспомогательный сценарий, позволяющий повторно импортировать сцену fbx из языка сценариев
       @param Obj: должен иметь один из следующих типов
UFbxSceneImportData
UStaticMesh, USkeletalMesh, UAnimSequence: должен быть импортирован вместе с импортом сцены, чтобы AssetImportData указывал на UFbxSceneImportData

Результат — `` void ``.

Категория — Editor Scripting | Fbx Scene Reimport.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Obj `` | `` UObject* `` | — | — |

`` /Script/UnrealEd.ReimportFbxSceneFactory:ScriptReimportHelper ``

## `` TextureAssetActionsBlueprintFns:CompressTextureSourceWithJPEG ``

Сжать источник текстуры с использованием JPEG.  Это уменьшает размер uasset на диске, но снижает качество и замедляет обращение к нему.

JPEG не уменьшает размер игрового ресурса на диске, только исходный uasset.  JPEG можно использовать только для простых двухмерных текстур.

Работает только на 8-битных исходных текстурах.  Вы можете по желанию использовать ConvertTo8bitTextureSource перед этим.

Действует только на текстурах размером больше величины FilterThresholdValue. Используйте FilterThresholdValue = 0 для отключения фильтрации по размеру.

Возвращает успешное завершение операции при выполнении действия, возвращает сообщение о том, что операция уже выполнялась, если действие не требовалось выполнять в связи с тем, что текстура уже отвечала требованиям.
Возвращает сообщение об ошибке, если операцию не удалось применить в связи с тем, что текстура другого типа или в связи с возникновением непредвиденной ошибки во время обработки.

Результат — `` ETextureAssetActionsBlueprintReturn ``.

Категория — TextureAssetActions.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Texture `` | `` UTexture* `` | — | — |
| `` FilterThresholdValue `` | `` int32 `` | — | — |

`` /Script/UnrealEd.TextureAssetActionsBlueprintFns:CompressTextureSourceWithJPEG ``

## `` TextureAssetActionsBlueprintFns:ConvertTo8bitTextureSource ``

Изменяет размер источника текстуры с учётом 8-разрядного цветового канала, если он не был изменён.  Текстуры HDR преобразуются в 16F (если было 32F).

Если для bNormalMapsKeep16bits установлено значение true, карты нормалей, в которых источник содержал >= 16 бит на цветовой канал, сохраняют 16 бит на канал (вместо 8).

Возвращает успешное завершение операции при выполнении действия, возвращает сообщение о том, что операция уже выполнялась, если действие не требовалось выполнять в связи с тем, что текстура уже отвечала требованиям.
Возвращает сообщение об ошибке, если операцию не удалось применить в связи с тем, что текстура другого типа или в связи с возникновением непредвиденной ошибки во время обработки.

Результат — `` ETextureAssetActionsBlueprintReturn ``.

Категория — TextureAssetActions.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Texture `` | `` UTexture* `` | — | — |
| `` bNormalMapsKeep16bits `` | `` bool `` | — | — |

`` /Script/UnrealEd.TextureAssetActionsBlueprintFns:ConvertTo8bitTextureSource ``

## `` TextureAssetActionsBlueprintFns:ResizeTextureSource ``

Изменяет размер источника текстуры, который становится меньше размера ResizeToLessOrEqualToTargetSize или равным ему

Смещение уровня детализации текстуры автоматически адаптируется для сохранения по возможности выходного размера.

Действует только на текстурах размером больше величины ResizeToLessOrEqualToTargetSize.

Возвращает успешное завершение операции при выполнении действия, возвращает сообщение о том, что операция уже выполнялась, если действие не требовалось выполнять в связи с тем, что текстура уже отвечала требованиям.
Возвращает сообщение об ошибке, если операцию не удалось применить в связи с тем, что текстура другого типа или в связи с возникновением непредвиденной ошибки во время обработки.

Результат — `` ETextureAssetActionsBlueprintReturn ``.

Категория — TextureAssetActions.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Texture `` | `` UTexture* `` | — | — |
| `` ResizeToLessOrEqualToTargetSize `` | `` int32 `` | — | — |

`` /Script/UnrealEd.TextureAssetActionsBlueprintFns:ResizeTextureSource ``

## `` TextureAssetActionsBlueprintFns:ResizeTextureSourceToPowerOfTwo ``

Изменяет размер источника текстуры до степени двух, если он не был изменён.

Действует только на текстурах размером больше величины FilterThresholdValue. Используйте FilterThresholdValue = 0 для отключения фильтрации по размеру.

Возвращает успешное завершение операции при выполнении действия, возвращает сообщение о том, что операция уже выполнялась, если действие не требовалось выполнять в связи с тем, что текстура уже отвечала требованиям.
Возвращает сообщение об ошибке, если операцию не удалось применить в связи с тем, что текстура другого типа или в связи с возникновением непредвиденной ошибки во время обработки.

Результат — `` ETextureAssetActionsBlueprintReturn ``.

Категория — TextureAssetActions.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Texture `` | `` UTexture* `` | — | — |
| `` FilterThresholdValue `` | `` int32 `` | — | — |

`` /Script/UnrealEd.TextureAssetActionsBlueprintFns:ResizeTextureSourceToPowerOfTwo ``

## `` UDIMTextureFunctionLibrary:MakeUDIMVirtualTextureFromTexture2Ds ``

Выполнить виртуальную текстуру UDIM из списка обычных 2D-текстур
@param OutputPathName                 Имя пути текстуры UDIM (например, /Game/MyTexture)
@param SourceTextures                 Список обычных 2D-текстур, подлежащих упаковке в атлас
@param BlockCoords                    Координаты соответствующей текстуры в атласе
@param bKeepExistingSettings  Сохранять существующие настройки, если имеется текстура с таким же именем пути. В ином случае настройки будут скопированы из первой исходной текстуры
@param bCheckOutAndSave               Извлекать и сохранять текстуру UDIM
@return Возвращает UTexture2D*                   Указатель на текстуру UDIM или нулевое значение, если не удалось выполнить операцию

Результат — `` UTexture2D* ``.

Категория — Utilities.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputPathName `` | `` FString `` | — | — |
| `` SourceTextures `` | `` TArray<UTexture2D*> `` | out, reference, const | — |
| `` BlockCoords `` | `` TArray<FIntPoint> `` | out, reference, const | — |
| `` bKeepExistingSettings `` | `` bool `` | — | `` false `` |
| `` bCheckOutAndSave `` | `` bool `` | — | `` false `` |

`` /Script/UnrealEd.UDIMTextureFunctionLibrary:MakeUDIMVirtualTextureFromTexture2Ds ``

## `` UnrealEditorSubsystem:GetEditorWorld ``

Найти мир в редакторе мира. Далее может использоваться как WorldContext другими библиотеками, например, GameplayStatics.
@return      Мир, используемый редактором мира.

Результат — `` UWorld* ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/UnrealEd.UnrealEditorSubsystem:GetEditorWorld ``

## `` UnrealEditorSubsystem:GetGameWorld ``

В метаданных движка назначение этой функции не описано.

Результат — `` UWorld* ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/UnrealEd.UnrealEditorSubsystem:GetGameWorld ``

## `` UnrealEditorSubsystem:GetLevelViewportCameraInfo ``

Получает информацию о положении камеры для основного окна просмотра редактора уровня.  В сборках, не предназначенных для редактора, эти значения будут обнулены
Модуль UnrealEd используется вместо редактора уровня, так как он использует FLevelEditorViewportClient, который находится в этом модуле

@param       CameraLocation  (вывод) Текущее местоположение камеры окна просмотра редактора уровня или ноль, если оно не обнаружено
@param       CameraRotation  (вывод) Текущее значение вращения камеры окна просмотра редактора уровня или ноль, если оно не обнаружено
@return      Удалось ли получить камеру для окна просмотра редактора уровня

Результат — `` bool ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CameraLocation `` | `` FVector `` | out | — |
| `` CameraRotation `` | `` FRotator `` | out | — |

`` /Script/UnrealEd.UnrealEditorSubsystem:GetLevelViewportCameraInfo ``

## `` UnrealEditorSubsystem:GetLevelViewportSize ``

Возвращает размер основного окна просмотра редактора уровня.
@param Size (out)   Размеры окна просмотра (в пикселях).
@return      True, если есть основное окно просмотра редактора уровня.

Результат — `` bool ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Size `` | `` FIntPoint `` | out | — |

`` /Script/UnrealEd.UnrealEditorSubsystem:GetLevelViewportSize ``

## `` UnrealEditorSubsystem:ScreenToWorld ``

Преобразует заданную двухмерную координату пространства экрана в точку и направление в трёхмерном пространстве мира, используя основное окно просмотра редактора уровней.
@param ScreenPosition        Двухмерное пространство экрана для депроекции. (в пикселях)
@param WorldPosition         (выход) Соответствующее трёхмерное положение в пространстве мира.
@param WorldDirection        (выход) Вектор направления в мировом пространстве от камеры в данной двухмерной точке.
@return                                      True, если удалось спроецировать положение. В противном случае — false.

Результат — `` bool ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ScreenPosition `` | `` FVector2D `` | out, reference, const | — |
| `` WorldPosition `` | `` FVector `` | out | — |
| `` WorldDirection `` | `` FVector `` | out | — |

`` /Script/UnrealEd.UnrealEditorSubsystem:ScreenToWorld ``

## `` UnrealEditorSubsystem:SetLevelViewportCameraInfo ``

Задаёт информацию о положении камеры для основного окна просмотра редактора уровня.
Модуль UnrealEd используется вместо редактора уровня, так как он использует FLevelEditorViewportClient, который находится в этом модуле

@param        CameraLocation  Местоположение, куда будет перемещена камера.
@param        CameraRotation  Вращение, которое будет задано для камеры.

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CameraLocation `` | `` FVector `` | — | — |
| `` CameraRotation `` | `` FRotator `` | — | — |

`` /Script/UnrealEd.UnrealEditorSubsystem:SetLevelViewportCameraInfo ``

## `` UnrealEditorSubsystem:WorldToScreen ``

Преобразует заданную точку в трёхмерном пространстве в двухмерную координату пространства экрана при помощи основного окна просмотра редактора уровней.
@param WorldPosition         Позиция в мире для проекции.
@param ScreenPosition        (выход) Соответствующая двухмерная позиция в пространстве экрана (в пикселях)
@return                                      True, если удалось спроецировать положение. В противном случае — false.

Результат — `` bool ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldPosition `` | `` FVector `` | out, reference, const | — |
| `` ScreenPosition `` | `` FVector2D `` | out | — |

`` /Script/UnrealEd.UnrealEditorSubsystem:WorldToScreen ``

