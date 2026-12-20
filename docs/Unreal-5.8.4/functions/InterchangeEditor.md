# InterchangeEditor

[Все модули](README.md)

## `` InterchangeEditorScriptLibrary:CanResetActor ``

Проверяет возможность сброса актора.
@param Проверяемый актор
@return Возвращает возможность сброса актора.

Результат — `` bool ``.

Категория — Interchange Utilities | Reset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | const | — |

`` /Script/InterchangeEditor.InterchangeEditorScriptLibrary:CanResetActor ``

## `` InterchangeEditorScriptLibrary:CanResetWorld ``

Проверяет возможность сброса мира.
@param Проверяемый мир
@return Возвращает возможность сброса мира.

Результат — `` bool ``.

Категория — Interchange Utilities | Reset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` World `` | `` UWorld* `` | const | — |

`` /Script/InterchangeEditor.InterchangeEditorScriptLibrary:CanResetWorld ``

## `` InterchangeEditorScriptLibrary:LevelInstanceCommit ``

Применить/отменить изменения в акторе экземпляра уровня.
@param LevelInstance Актор для фиксации
@param bDiscardChanges Следует применить или отменить изменения
@return Успешно ли выполнена фиксация экземпляра уровня.

Результат — `` bool ``.

Категория — Interchange Utilities | Reset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelInstance `` | `` ALevelInstance* `` | — | — |
| `` bDiscardChanges `` | `` bool `` | — | — |

`` /Script/InterchangeEditor.InterchangeEditorScriptLibrary:LevelInstanceCommit ``

## `` InterchangeEditorScriptLibrary:LevelInstanceEnterEditMode ``

Сделать актора экземпляра уровня редактируемым.
@param LevelInstance Актор для редактирования
@return Удалось ли перевести экземпляр уровня в режим редактирования.

Результат — `` bool ``.

Категория — Interchange Utilities | Reset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelInstance `` | `` ALevelInstance* `` | — | — |

`` /Script/InterchangeEditor.InterchangeEditorScriptLibrary:LevelInstanceEnterEditMode ``

## `` InterchangeEditorScriptLibrary:LevelInstanceGetActors ``

Возвращает все акторы, содержащиеся в загруженном экземпляре уровня.
Не требует, чтобы экземпляр уровня находился в режиме редактирования.
Возвращает пустой массив, если экземпляр уровня не загружен.

@param LevelInstance Экземпляр уровня, из которого нужно получить акторы.
@return Возвращает массив акторов в экземпляре уровня.

Результат — `` TArray<AActor*> ``.

Категория — Interchange Utilities | Level Instance.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelInstance `` | `` ALevelInstance* `` | — | — |

`` /Script/InterchangeEditor.InterchangeEditorScriptLibrary:LevelInstanceGetActors ``

## `` InterchangeEditorScriptLibrary:LevelInstanceGetEditableActors ``

Возвращает массив акторов, которые можно изменять в редакторе, когда экземпляр уровня переведён в режим редактирования.
ПРИМЕЧАНИЕ: возвращается непустой массив, если LevelInstance находится в режиме редактирования.

@param LevelInstance для получения редактируемых акторов из него
@return Массив редактируемых акторов.

Результат — `` TArray<AActor*> ``.

Категория — Interchange Utilities | Reset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelInstance `` | `` ALevelInstance* `` | — | — |

`` /Script/InterchangeEditor.InterchangeEditorScriptLibrary:LevelInstanceGetEditableActors ``

## `` InterchangeEditorScriptLibrary:ResetActors ``

Выполняет сброс Interchange для акторов.
Сбрасывает все соответствующие акторы. Ничего не делает с акторами, которые невозможно сбросить.
@param Массив акторов, содержащий акторы для сброса

Результат — `` void ``.

Категория — Interchange Utilities | Reset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | — | — |

`` /Script/InterchangeEditor.InterchangeEditorScriptLibrary:ResetActors ``

## `` InterchangeEditorScriptLibrary:ResetLevelAsset ``

Выполняет сброс Interchange для ресурса уровня.
@param World — ресурс уровня для сброса.

Результат — `` void ``.

Категория — Interchange Utilities | Reset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` World `` | `` UWorld* `` | — | — |

`` /Script/InterchangeEditor.InterchangeEditorScriptLibrary:ResetLevelAsset ``

## `` InterchangeEditorScriptLibrary:ResetSceneImportAsset ``

Выполняет сброс Interchange для ресурса импорта сцены Interchange.
Сбрасывает все акторы, добавленные на уровень, и импортированные ресурсы.
@param SceneImportAsset для сброса

Результат — `` void ``.

Категория — Interchange Utilities | Reset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SceneImportAsset `` | `` UInterchangeSceneImportAsset* `` | — | — |

`` /Script/InterchangeEditor.InterchangeEditorScriptLibrary:ResetSceneImportAsset ``

