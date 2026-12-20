# DynamicMaterialEditor

[Все модули](README.md)

## `` DMMaterialEffect:FindIndex ``

Получает индекс этого эффекта в стеке эффектов.

`` /Script/DynamicMaterialEditor.DMMaterialEffect:FindIndex ``

## `` DMMaterialEffect:GetEffectTarget ``

Возвращает тип узлов, к которым применяется этот эффект.

`` /Script/DynamicMaterialEditor.DMMaterialEffect:GetEffectTarget ``

## `` DMMaterialEffectFunction:GetInputValue ``

Возвращает значение, используемое как ввод функции.

`` /Script/DynamicMaterialEditor.DMMaterialEffectFunction:GetInputValue ``

## `` DMMaterialEffectStack:ApplyPreset ``

Применить заданную готовую настройку к этому стеку. Не удаляет старые эффекты.

`` /Script/DynamicMaterialEditor.DMMaterialEffectStack:ApplyPreset ``

## `` DMMaterialEffectStack:CreatePreset ``

Создаёт готовую настройку на основе текущего этапа.

`` /Script/DynamicMaterialEditor.DMMaterialEffectStack:CreatePreset ``

## `` DMMaterialLayerObject:AreAllStagesEnabled ``

Проверяет включённое состояние и действительность обоих этапов.

`` /Script/DynamicMaterialEditor.DMMaterialLayerObject:AreAllStagesEnabled ``

## `` DMMaterialLayerObject:FindIndex ``

Найти индекс этого слоя в ячейке.

`` /Script/DynamicMaterialEditor.DMMaterialLayerObject:FindIndex ``

## `` DMMaterialLayerObject:GetFirstEnabledStage ``

Проверяет первый включённый и действительный этап.

`` /Script/DynamicMaterialEditor.DMMaterialLayerObject:GetFirstEnabledStage ``

## `` DMMaterialLayerObject:GetLastEnabledStage ``

Проверяет последний включённый и действительный этап.

`` /Script/DynamicMaterialEditor.DMMaterialLayerObject:GetLastEnabledStage ``

## `` DMMaterialLayerObject:IsTextureUVLinkEnabled ``

Связь UV-развёртки текстуры означает, что все сцены используют одну и ту же UV-развёртку текстуры базовой сцены, если она доступна.

`` /Script/DynamicMaterialEditor.DMMaterialLayerObject:IsTextureUVLinkEnabled ``

## `` DMMaterialLayerObject:SetStage ``

Заменяет указанный этап.

`` /Script/DynamicMaterialEditor.DMMaterialLayerObject:SetStage ``

## `` DMMaterialLayerObject:SetTextureUVLinkEnabled ``

Связь UV-развёртки текстуры означает, что все сцены используют одну и ту же UV-развёртку текстуры базовой сцены, если она доступна.

`` /Script/DynamicMaterialEditor.DMMaterialLayerObject:SetTextureUVLinkEnabled ``

## `` DMMaterialLayerObject:ToggleTextureUVLinkEnabled ``

Связь UV-развёртки текстуры означает, что все сцены используют одну и ту же UV-развёртку текстуры базовой сцены, если она доступна.

`` /Script/DynamicMaterialEditor.DMMaterialLayerObject:ToggleTextureUVLinkEnabled ``

## `` DMMaterialProperty:GetDescription ``

Описание этого свойства, основанное на EDMMaterialPropertyType типа enum.

`` /Script/DynamicMaterialEditor.DMMaterialProperty:GetDescription ``

## `` DMMaterialProperty:GetInputConnectionMap ``

@return Получить выражения, которые подключаются к этому свойству, с привязкой к каждому каналу.

`` /Script/DynamicMaterialEditor.DMMaterialProperty:GetInputConnectionMap ``

## `` DMMaterialProperty:GetInputConnectorType ``

@return Тип значения этого свойства. Будет либо VT_Float1, либо VT_Float3_RGB, либо VT_Float3_XYZ.

`` /Script/DynamicMaterialEditor.DMMaterialProperty:GetInputConnectorType ``

## `` DMMaterialProperty:GetOutputProcessor ``

Процесс вывода — это необязательная функция материала, применяемая между свойством и его вводами.
@return Текущий процессор вывода.

`` /Script/DynamicMaterialEditor.DMMaterialProperty:GetOutputProcessor ``

## `` DMMaterialProperty:IsMaterialPin ``

Свойство представляет контакт материала или нет. По умолчанию генерируются только
свойства материала с контактом.

`` /Script/DynamicMaterialEditor.DMMaterialProperty:IsMaterialPin ``

## `` DMMaterialProperty:ResetInputConnectionMap ``

Очистить карту соединений и пересчитать типы ввода.

`` /Script/DynamicMaterialEditor.DMMaterialProperty:ResetInputConnectionMap ``

## `` DMMaterialProperty:SetOutputProcessor ``

Процесс вывода — это необязательная функция материала, применяемая между свойством и его вводами.
@param InFunction Новый процессор вывода.

`` /Script/DynamicMaterialEditor.DMMaterialProperty:SetOutputProcessor ``

## `` DMMaterialSlot:AddDefaultLayer ``

Добавляет тип слоя по умолчанию для этой ячейки с учётом заданного свойства материала.

`` /Script/DynamicMaterialEditor.DMMaterialSlot:AddDefaultLayer ``

## `` DMMaterialSlot:AddLayer ``

Добавляет слой по умолчанию (с указанной базой) с учётом заданного свойства материала.

`` /Script/DynamicMaterialEditor.DMMaterialSlot:AddLayer ``

## `` DMMaterialSlot:AddLayerWithMask ``

Добавляет новый слой с указанной базой и слои маски.

`` /Script/DynamicMaterialEditor.DMMaterialSlot:AddLayerWithMask ``

## `` DMMaterialSlot:CanRemoveLayer ``

Нельзя удалить, если это последний остающийся слой.

`` /Script/DynamicMaterialEditor.DMMaterialSlot:CanRemoveLayer ``

## `` DMMaterialSlot:ChangeMaterialProperty ``

Изменяет свойство материала всех совпадающих слоёв на другое.

`` /Script/DynamicMaterialEditor.DMMaterialSlot:ChangeMaterialProperty ``

## `` DMMaterialSlot:GetAllOutputConnectorTypes ``

Возвращает все возможные типы соединителей вывода.

`` /Script/DynamicMaterialEditor.DMMaterialSlot:GetAllOutputConnectorTypes ``

## `` DMMaterialSlot:GetIndex ``

Возвращает индекс этой ячейки в модели.

`` /Script/DynamicMaterialEditor.DMMaterialSlot:GetIndex ``

## `` DMMaterialSlot:GetLastLayerForMaterialProperty ``

Полезно для определения типов вывода.

`` /Script/DynamicMaterialEditor.DMMaterialSlot:GetLastLayerForMaterialProperty ``

## `` DMMaterialSlot:GetOutputConnectorTypesForMaterialProperty ``

Возвращает типы вывода для последнего слоя с заданным свойством материала.

`` /Script/DynamicMaterialEditor.DMMaterialSlot:GetOutputConnectorTypesForMaterialProperty ``

## `` DMMaterialSlot:K2_GetSlotsReferencedBy ``

Возвращает массив ячеек, ссылающийся на эту ячейку.

`` /Script/DynamicMaterialEditor.DMMaterialSlot:K2_GetSlotsReferencedBy ``

## `` DMMaterialSlot:RemoveLayer ``

Удаляет слой, если это возможно.

`` /Script/DynamicMaterialEditor.DMMaterialSlot:RemoveLayer ``

## `` DMMaterialSlot:SetLayerMaterialPropertyAndReplaceOthers ``

Задаёт свойство материала данного слоя и изменяет все остальные слои, соответствующие этому свойству, на другие.

`` /Script/DynamicMaterialEditor.DMMaterialSlot:SetLayerMaterialPropertyAndReplaceOthers ``

## `` DMMaterialStage:ChangeInput_PreviousStage ``

Изменяет ввод заданного индекса ввода на вывод предыдущего этапа с заданным свойством материала.

`` /Script/DynamicMaterialEditor.DMMaterialStage:ChangeInput_PreviousStage ``

## `` DMMaterialStage:FindIndex ``

Возвращает индекс этой сцены в слое.

`` /Script/DynamicMaterialEditor.DMMaterialStage:FindIndex ``

## `` DMMaterialStage:GetInputConnectionMap ``

Определяет, что соединяется с чем на этом этапе источника.

`` /Script/DynamicMaterialEditor.DMMaterialStage:GetInputConnectionMap ``

## `` DMMaterialStage:IsCompatibleWithNextStage ``

@see См. IsCompatibleWithPreviousStage

`` /Script/DynamicMaterialEditor.DMMaterialStage:IsCompatibleWithNextStage ``

## `` DMMaterialStage:IsCompatibleWithPreviousStage ``

Возвращает true, если вывод предыдущей сцены может быть связан с этой сценой.
Теперь пользователь самостоятельно должен решать эту проблему, поскольку принудительные
исправления в "переходных состояниях" при изменении пользовательских настроек могут принести больше вреда, чем пользы.

`` /Script/DynamicMaterialEditor.DMMaterialStage:IsCompatibleWithPreviousStage ``

## `` DMMaterialStage:IsInputMapped ``

Возвращает true, если ввод указанного источника сопоставлен с вводом (или предыдущим этапом).

`` /Script/DynamicMaterialEditor.DMMaterialStage:IsInputMapped ``

## `` DMMaterialStage:ResetInputConnectionMap ``

Проверяет весь ассоциативный массив подключения ввода.

`` /Script/DynamicMaterialEditor.DMMaterialStage:ResetInputConnectionMap ``

## `` DMMaterialStage:VerifyAllInputMaps ``

Возвращает значение true, если были внесены какие-либо изменения.

`` /Script/DynamicMaterialEditor.DMMaterialStage:VerifyAllInputMaps ``

## `` DMMaterialStage:VerifyInputMap ``

Возвращает значение true, если были внесены какие-либо изменения.

`` /Script/DynamicMaterialEditor.DMMaterialStage:VerifyInputMap ``

## `` DMMaterialStageInputExpression:ChangeStageInput_Expression ``

Изменить тип ввода на этапе на выражение.
@param InInputIdx Индекс ввода источника.
@param InInputChannel Канал ввода, к которому этот ввод подключается.
@param InOutputIdx Выходной индекс нового ввода.
@param InOutputChannel Канал вывода для подключения.

`` /Script/DynamicMaterialEditor.DMMaterialStageInputExpression:ChangeStageInput_Expression ``

## `` DMMaterialStageInputFunction:ChangeStageInput_Function ``

Изменить тип ввода на этапе на функцию.
@param InInputIdx Индекс ввода источника.
@param InInputChannel Канал ввода, к которому этот ввод подключается.
@param InOutputIdx Выходной индекс нового ввода.
@param InOutputChannel Канал вывода для подключения.

`` /Script/DynamicMaterialEditor.DMMaterialStageInputFunction:ChangeStageInput_Function ``

## `` DMMaterialStageInputGradient:ChangeStageInput_Gradient ``

Изменить тип ввода на этапе на градиент.
@param InInputIdx Индекс ввода источника.
@param InInputChannel Канал ввода, к которому этот ввод подключается.
@param InOutputChannel Канал вывода для подключения.

`` /Script/DynamicMaterialEditor.DMMaterialStageInputGradient:ChangeStageInput_Gradient ``

## `` DMMaterialStageInputSlot:ChangeStageInput_Slot ``

Изменить тип ввода на этапе на вывод другой ячейки.
@param InInputIdx Индекс ввода источника.
@param InInputChannel Канал ввода, к которому этот ввод подключается.
@param InProperty Свойство используемой ячейки.
@param InOutputIdx Выходной индекс нового ввода.
@param InOutputChannel Канал вывода для подключения.

`` /Script/DynamicMaterialEditor.DMMaterialStageInputSlot:ChangeStageInput_Slot ``

## `` DMMaterialStageSource:GeneratePreviewMaterial ``

Генерирует материал, представляющий только этот узел.

`` /Script/DynamicMaterialEditor.DMMaterialStageSource:GeneratePreviewMaterial ``

## `` DMMaterialStageSource:GetStageDescription ``

Возвращает описание этапа, для которого это является источником.

`` /Script/DynamicMaterialEditor.DMMaterialStageSource:GetStageDescription ``

## `` DMMaterialStageThroughput:AllowsNestedInputs ``

Возвращает значение true, если входы этого узла имеют собственные входы.

`` /Script/DynamicMaterialEditor.DMMaterialStageThroughput:AllowsNestedInputs ``

## `` DMMaterialStageThroughput:CanInputConnectTo ``

Может заданный выходной соединитель подключаться к этому узлу или нет.
@param bInCheckSingleFloat При сбое начальной проверки совместимости будет вновь выполнять проверку на основании одиночного числа с плавающей запятой.

`` /Script/DynamicMaterialEditor.DMMaterialStageThroughput:CanInputConnectTo ``

## `` DMMaterialStageThroughput:IsInputRequired ``

Возвращает true, если для успешной компиляции этого узла требуется ввод.

`` /Script/DynamicMaterialEditor.DMMaterialStageThroughput:IsInputRequired ``

## `` DMMaterialStageThroughputLayerBlend:GetInputMask ``

Возвращает ввод, подключённый к вводу маски.

`` /Script/DynamicMaterialEditor.DMMaterialStageThroughputLayerBlend:GetInputMask ``

## `` DMMaterialStageThroughputLayerBlend:GetMaskChannelOverride ``

Фильтрует вывод узла ввода маски, используя указанный канал.

`` /Script/DynamicMaterialEditor.DMMaterialStageThroughputLayerBlend:GetMaskChannelOverride ``

## `` DMMaterialStageThroughputLayerBlend:SetMaskChannelOverride ``

Фильтрует вывод узла ввода маски, используя указанный канал.

`` /Script/DynamicMaterialEditor.DMMaterialStageThroughputLayerBlend:SetMaskChannelOverride ``

## `` DMMaterialStageThroughputLayerBlend:SetPremultiplyAlpha ``

Если true, выход отрисовки базового этапа будет умножен на значение этого этапа (затемнение там, где он полупрозрачен).

`` /Script/DynamicMaterialEditor.DMMaterialStageThroughputLayerBlend:SetPremultiplyAlpha ``

## `` DMMaterialStageThroughputLayerBlend:UsePremultiplyAlpha ``

Если true, выход отрисовки базового этапа будет умножен на значение этого этапа (затемнение там, где он полупрозрачен).

`` /Script/DynamicMaterialEditor.DMMaterialStageThroughputLayerBlend:UsePremultiplyAlpha ``

## `` DMMaterialSubStage:GetParentMostStage ``

Рекурсивно вызывает GetParentStage() для поиска внешней сцены.

`` /Script/DynamicMaterialEditor.DMMaterialSubStage:GetParentMostStage ``

## `` DMMaterialSubStage:GetParentStage ``

Возвращает родительскую сцену этой сцены, скорее всего не являющуюся её прямым родителем.

`` /Script/DynamicMaterialEditor.DMMaterialSubStage:GetParentStage ``

## `` DMMaterialSubStage:SetParentComponent ``

Указывает, какому объекту в иерархии непосредственно принадлежит этот компонент.

`` /Script/DynamicMaterialEditor.DMMaterialSubStage:SetParentComponent ``

## `` DMTextureSetFunctionLibrary:AddTextureSetToModel ``

Встраивает набор текстур в данные модели, доступные только в редакторе.
@param InEditorOnlyData Данные модели, доступные только в редакторе.
@param InTextureSet Встраиваемый набор.
@param bInReplaceSlots Дополнять или полностью заменять содержимое ячеек.
@return Возвращает true при успешном выполнении.

`` /Script/DynamicMaterialEditor.DMTextureSetFunctionLibrary:AddTextureSetToModel ``

## `` DynamicMaterialModelEditorOnlyData:AddSlot ``

Добавляет следующую доступную ячейку. Настоятельно рекомендуется использовать AddSlotForMaterialProperty(PropertyType).

`` /Script/DynamicMaterialEditor.DynamicMaterialModelEditorOnlyData:AddSlot ``

## `` DynamicMaterialModelEditorOnlyData:GetSlot ``

Получить ячейку по индексу. Настоятельно рекомендуется использовать GetSlotForMaterialProperty(PropertyType).

`` /Script/DynamicMaterialEditor.DynamicMaterialModelEditorOnlyData:GetSlot ``

## `` DynamicMaterialModelEditorOnlyData:GetSlotForEnabledMaterialProperty ``

Аналогично вышеуказанному методу, но возвращает только ячейка, если свойство материала включено.

`` /Script/DynamicMaterialEditor.DynamicMaterialModelEditorOnlyData:GetSlotForEnabledMaterialProperty ``

## `` DynamicMaterialModelEditorOnlyData:RemoveSlot ``

Удаляет следующую ячейку по индексу. Настоятельно рекомендуется использовать RemoveSlotForMaterialProperty(PropertyType).

`` /Script/DynamicMaterialEditor.DynamicMaterialModelEditorOnlyData:RemoveSlot ``

