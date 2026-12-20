# StateTreeEditorModule

[Все модули](README.md)

## `` StateCentricViewSettings:IsStateCentricViewEnabled ``

Статическая версия включённой проверки на основе состояния, используется для скрытия на основе условия редактирования

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Static, Public.

`` /Script/StateTreeEditorModule.StateCentricViewSettings:IsStateCentricViewEnabled ``

## `` StateTreeEditorData:GetEditorData ``

@return Данные редактора для ресурса StateTree или nullptr, если недоступно.

Результат — `` UStateTreeEditorData* ``.

Категория — StateTree.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StateTree `` | `` UStateTree* `` | — | — |

`` /Script/StateTreeEditorModule.StateTreeEditorData:GetEditorData ``

## `` StateTreeEditorData:GetNodeDescription ``

Возвращает описание узла для интерфейса пользователя.
Обрабатывает логику переопределения имени, определяет необходимые данные для вызова GetDescription() и обрабатывает резервные варианты.
@return Описание узла.

Результат — `` FText ``.

Категория — StateTree.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FStateTreeEditorNode `` | out, reference, const | — |
| `` Formatting `` | `` EStateTreeNodeFormatting `` | const | `` Text `` |

`` /Script/StateTreeEditorModule.StateTreeEditorData:GetNodeDescription ``

## `` StateTreeEditorData:K2_GetExtension ``

Найти первое расширение требуемого типа.

Результат — `` UStateTreeEditorDataExtension* ``.

Категория — StateTree|Extension.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ExtensionType `` | `` TSubclassOf<UStateTreeEditorDataExtension> `` | — | — |

`` /Script/StateTreeEditorModule.StateTreeEditorData:K2_GetExtension ``

