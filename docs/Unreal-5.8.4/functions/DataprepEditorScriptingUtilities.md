# DataprepEditorScriptingUtilities

[Все модули](README.md)

## `` EditorDataprepAssetLibrary:AddAction ``

Добавить действие в ресурс dataprep
@param DataprepAsset Ресурс dataprep, в который будет добавлено действие
@return Возвращает новое действие
@note действие добавляется в конце списка действий

`` /Script/DataprepEditorScriptingUtilities.EditorDataprepAssetLibrary:AddAction ``

## `` EditorDataprepAssetLibrary:AddActionByDuplication ``

Добавить действие в ресурс dataprep
@param DataprepAsset Ресурс dataprep, в который будет добавлено действие
@param ActionToDuplicate Действие, которое будет копировано
@return Возвращает новое действие
@note действие добавляется в конце списка действий

`` /Script/DataprepEditorScriptingUtilities.EditorDataprepAssetLibrary:AddActionByDuplication ``

## `` EditorDataprepAssetLibrary:AddProducer ``

Добавить продюсер в ресурс dataprep (Продюсер будет действовать, как если бы его вызвали из редактора dataprep; если интерфейс не нужен, следует использовать автоматизированную версию)
@param DataprepAssetInterface Ресурс dataprep, к которому будет добавлен продюсер.
@param ProducerClass Тип добавляемого продюсера
@return Возвращает созданный продюсер

`` /Script/DataprepEditorScriptingUtilities.EditorDataprepAssetLibrary:AddProducer ``

## `` EditorDataprepAssetLibrary:AddProducerAutomated ``

Добавить продюсер в ресурс dataprep
@param DataprepAssetInterface Ресурс dataprep, к которому будет добавлен продюсер.
@param ProducerClass Тип добавляемого продюсера
@return Возвращает созданный продюсер

`` /Script/DataprepEditorScriptingUtilities.EditorDataprepAssetLibrary:AddProducerAutomated ``

## `` EditorDataprepAssetLibrary:AddStep ``

Добавить шаг к действию dataprep
@param DataprepAction Действие dataprep, к которому будет добавлен шаг
@param StepType Тип добавляемого шага. Это может быть функция выборки (для фильтров) или operation.z
@return Возвращает объект нового шага

`` /Script/DataprepEditorScriptingUtilities.EditorDataprepAssetLibrary:AddStep ``

## `` EditorDataprepAssetLibrary:AddStepByDuplication ``

Добавить шаг к действию dataprep за счёт копирования объекта шага
@param DataprepAction Действие dataprep, к которому будет добавлен шаг
@param StepObject Шаг, который будет копироваться в действие
@return Возвращает объект нового шага

`` /Script/DataprepEditorScriptingUtilities.EditorDataprepAssetLibrary:AddStepByDuplication ``

## `` EditorDataprepAssetLibrary:ExecuteDataprep ``

Запускает логистов ресурса Dataprep, выполняет его рецепт, затем запускает потребителя для вывода результатов.
@param       DataprepAssetInterface          Запускаемый ресурс Dataprep.
@param       LogReportingMethod              Выбрать способ включения данных журнала из логистов, операций и потребителя (это повлияет только на включение данных в журнал из dataprep).
@param       ProgressReportingMethod         Способ сообщения об изменении хода выполнения.
@return      Возвращает значение true в случае успешного выполнения.

`` /Script/DataprepEditorScriptingUtilities.EditorDataprepAssetLibrary:ExecuteDataprep ``

## `` EditorDataprepAssetLibrary:GetAction ``

Получить действие из ресурса dataprep.
@param DataprepAsset Ресурс dataprep, из которого будет извлечено действие
@param Index Индекс действия в ресурсе dataprep

`` /Script/DataprepEditorScriptingUtilities.EditorDataprepAssetLibrary:GetAction ``

## `` EditorDataprepAssetLibrary:GetActionCount ``

Получить количество действий ресурса dataprep
@param DataprepAsset Ресурс dataprep, для которого нужно получить количество действий
@return Возвращает количество действий ресурса dataprep

`` /Script/DataprepEditorScriptingUtilities.EditorDataprepAssetLibrary:GetActionCount ``

## `` EditorDataprepAssetLibrary:GetConsumer ``

Получить доступ к потребителю ресурса dataprep
@param DataprepAssetInterface Ресурс dataprep, из которого будет извлечён потребитель

`` /Script/DataprepEditorScriptingUtilities.EditorDataprepAssetLibrary:GetConsumer ``

## `` EditorDataprepAssetLibrary:GetProducer ``

Получить продюсер из ресурса dataprep.
@param DataprepAssetInterface Ресурс dataprep, из которого будет извлечён продюсер
@param Index Индекс продюсера в ресурсе dataprep

`` /Script/DataprepEditorScriptingUtilities.EditorDataprepAssetLibrary:GetProducer ``

## `` EditorDataprepAssetLibrary:GetProducersCount ``

Получить количество продюсеров ресурса dataprep
@param DataprepAssetInterface Ресурс dataprep, для которого нужно получить количество продюсеров
@return Возвращает количество продюсеров ресурса dataprep

`` /Script/DataprepEditorScriptingUtilities.EditorDataprepAssetLibrary:GetProducersCount ``

## `` EditorDataprepAssetLibrary:GetStepObject ``

Вернуть объект шага из действия dataprep
@param DataprepAction Действие dataprep, с помощью которого объект шага будет извлекать данные
@param Index Индекс шага
@return Возвращает извлечённый объект шага (обычно операция dataprep или фильтр)

`` /Script/DataprepEditorScriptingUtilities.EditorDataprepAssetLibrary:GetStepObject ``

## `` EditorDataprepAssetLibrary:GetStepsCount ``

Получить количество шагов действия Dataprep
@param DataprepAction Действие Dataprep, для которого считается количество шагов
@return Количество шагов действия Dataprep

`` /Script/DataprepEditorScriptingUtilities.EditorDataprepAssetLibrary:GetStepsCount ``

## `` EditorDataprepAssetLibrary:MoveStep ``

Переместить шаг действия dataprep
@param DataprepAction Действие dataprep, на котором будет перемещён шаг
@param StepIndex Индекс перемещаемого шага
@param DestinationIndex Индекс, по которому будет перемещён шаг

`` /Script/DataprepEditorScriptingUtilities.EditorDataprepAssetLibrary:MoveStep ``

## `` EditorDataprepAssetLibrary:RemoveAction ``

Удалить действие из ресурса dataprep
@param DataprepAsset Ресурс dataprep, из которого будет удалено действие
@param Index Индекс удаляемого действия

`` /Script/DataprepEditorScriptingUtilities.EditorDataprepAssetLibrary:RemoveAction ``

## `` EditorDataprepAssetLibrary:RemoveProducer ``

Удалить продюсер из ресурса dataprep
@param DataprepAssetInterface Ресурс dataprep, из которого будет удалён продюсер
@param Index Индекс удаляемого продюсера

`` /Script/DataprepEditorScriptingUtilities.EditorDataprepAssetLibrary:RemoveProducer ``

## `` EditorDataprepAssetLibrary:RemoveStep ``

Удалить шаг из действия
@param DataprepAction Действие dataprep, из которого будет удалён шаг
@param Index Индекс удаляемого шага

`` /Script/DataprepEditorScriptingUtilities.EditorDataprepAssetLibrary:RemoveStep ``

## `` EditorDataprepAssetLibrary:SwapActions ``

Поменять действия ресурса dataprep
@param DataprepAsset Ресурс dataprep, на котором будут сменены действия
@param FirstActionIndex Индекс первого действия
@param SecondActionIndex Индекс второго действия

`` /Script/DataprepEditorScriptingUtilities.EditorDataprepAssetLibrary:SwapActions ``

## `` EditorDataprepAssetLibrary:SwapSteps ``

Поменять шаги действия dataprep
@param DataprepAction Действие dataprep, на котором будет заменён шаг
@param FirstIndex Индекс первого шага
@param SecondIndex Индекс второго шага

`` /Script/DataprepEditorScriptingUtilities.EditorDataprepAssetLibrary:SwapSteps ``

