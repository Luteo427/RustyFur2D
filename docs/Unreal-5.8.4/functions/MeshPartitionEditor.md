# MeshPartitionEditor

[Все модули](README.md)

## `` BooleanModifier:UpdateFromMesh ``

Обновляет внутренние данные сетки из заданных входных данных панели "Сведения"

`` /Script/MeshPartitionEditor.BooleanModifier:UpdateFromMesh ``

## `` LatticeModifier:ClearLattice ``

Удалить все изменения решётки и сбросить до исходной конфигурации

`` /Script/MeshPartitionEditor.LatticeModifier:ClearLattice ``

## `` LatticeModifier:StartLatticeTool ``

Запустить интерактивный инструмент деформации решётки. ПРИМЕЧАНИЕ: для выполнения какого-либо действия должен быть активен режим моделирования

`` /Script/MeshPartitionEditor.LatticeModifier:StartLatticeTool ``

## `` MaterialExpressionMeshPartitionChannelSample:GetDefinitionChannels ``

Получить список каналов, доступных в связанном MeshPartitionDefinition

`` /Script/MeshPartitionEditor.MaterialExpressionMeshPartitionChannelSample:GetDefinitionChannels ``

## `` MeshProjectModifier:UpdateFromMesh ``

Обновляет внутренние данные сетки из заданных входных данных панели "Сведения"

`` /Script/MeshPartitionEditor.MeshProjectModifier:UpdateFromMesh ``

## `` ModifierComponent:BP_BindToNearestMeshPartition ``

Привязывает модификатор к ближайшему MeshPartition.
@return Возвращает ближайший прикреплённый актор привязанного разделения сетки. В противном случае — nullptr, если не найдено допустимое разбиение сетки.

`` /Script/MeshPartitionEditor.ModifierComponent:BP_BindToNearestMeshPartition ``

## `` ModifierComponent:BP_SetAffectedMegaMesh ``

Задаёт MeshPartition, на которую будет влиять этот модификатор.
@param InMeshParitition, на которое повлияет этот модификатор.

`` /Script/MeshPartitionEditor.ModifierComponent:BP_SetAffectedMegaMesh ``

## `` ModifierComponent:GetDefinitionPriorityLayers ``

Функция, собирающая текущий список приоритетных слоёв, объявленных в определении секции сетки.

`` /Script/MeshPartitionEditor.ModifierComponent:GetDefinitionPriorityLayers ``

## `` ModifierComponent:GetMegaMeshDefinitionChannels ``

Функция, собирающая текущий список каналов, объявленных в определении мегасетки
 Используется в пользовательском интерфейсе любого модификатора, предоставляющего выбор канала.

`` /Script/MeshPartitionEditor.ModifierComponent:GetMegaMeshDefinitionChannels ``

## `` ModifierComponent:GetPriorityLayer ``

Функция, получающая слой приоритета для этого модификатора из объявленных слоёв приоритета
в определении разбиения сетки.

`` /Script/MeshPartitionEditor.ModifierComponent:GetPriorityLayer ``

## `` ModifierComponent:SetPriorityLayer ``

Функция, задающая слой приоритета для этого модификатора из объявленных слоёв приоритета
в определении разбиения сетки.

`` /Script/MeshPartitionEditor.ModifierComponent:SetPriorityLayer ``

## `` ProjectMeshLayersModifier:ClearMesh ``

Полностью очистить сетку для формирования

`` /Script/MeshPartitionEditor.ProjectMeshLayersModifier:ClearMesh ``

## `` SplineModifier:UpdateSplineData ``

Выполнить повторную сборку состояния модификатора на основе сплайна. Примечание: использовать, если что-либо кажется странным или устаревшим!

`` /Script/MeshPartitionEditor.SplineModifier:UpdateSplineData ``

## `` SplineRemeshModifier:UpdateSplineData ``

Выполнить повторную сборку состояния модификатора на основе сплайна. Примечание: использовать, если что-либо кажется странным или устаревшим!

`` /Script/MeshPartitionEditor.SplineRemeshModifier:UpdateSplineData ``

## `` TexturePatchModifier:GetUnscaledCoverage ``

Указывает размер врезки с исходным масштабом (т. е. до применения преобразования врезки) в координатах мира, измеренный между
центрами крайних пикселей. Такой способ измерения покрытия позволяет вставки
влиять на тот же регион ландшафта, независимо от разрешения вставки.
Это также диапазон, в пределах которого билинейная интерполяция всегда имеет правильные значения, так что область за пределами
этого центрального участка обычно устанавливается как «мёртвая» граница, не влияющая на ландшафт.

`` /Script/MeshPartitionEditor.TexturePatchModifier:GetUnscaledCoverage ``

## `` TexturePatchModifier:MatchWeightAlphaBlendToHeight ``

Скопировать настройки альфа-смешивания из канала высоты во все слои веса

`` /Script/MeshPartitionEditor.TexturePatchModifier:MatchWeightAlphaBlendToHeight ``

## `` TexturePatchModifier:MatchWeightCurveToHeight ``

Скопировать настройки кривой из канала высоты во все слои веса

`` /Script/MeshPartitionEditor.TexturePatchModifier:MatchWeightCurveToHeight ``

## `` TexturePatchModifier:MatchWeightFalloffsToHeight ``

Скопировать настройки затухания из канала высоты во все слои веса

`` /Script/MeshPartitionEditor.TexturePatchModifier:MatchWeightFalloffsToHeight ``

## `` TexturePatchModifier:SetUnscaledCoverage ``

Задать охват врезки (описание см. в GetUnscaledCoverage).

`` /Script/MeshPartitionEditor.TexturePatchModifier:SetUnscaledCoverage ``

## `` TexturePatchModifier:UpdateFromTexture ``

Повторно запустить считывание данных из всех ресурсов текстур. Происходит автоматически,
 если изменяется ресурс текстуры, канал или флаг "использовать альфа-канал".

`` /Script/MeshPartitionEditor.TexturePatchModifier:UpdateFromTexture ``

## `` TexturePatchWeightEntry:CopyFalloffSettings ``

Копировать все параметры затухания из канала смещения во все каналы веса.

`` /Script/MeshPartitionEditor.TexturePatchWeightEntry:CopyFalloffSettings ``

