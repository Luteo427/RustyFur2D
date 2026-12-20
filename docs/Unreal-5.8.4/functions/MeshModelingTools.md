# MeshModelingTools

[Все модули](README.md)

## `` ConvertToPolygonsToolProperties:GetGroupOptionsList ``

Предоставляет набор доступных слоёв групп

Результат — `` TArray<FString> ``.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.ConvertToPolygonsToolProperties:GetGroupOptionsList ``

## `` DisplaceMeshCommonProperties:GetWeightMapsFunc ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FString> ``.

Флаги — Final, RequiredAPI, Native, Public.

`` /Script/MeshModelingTools.DisplaceMeshCommonProperties:GetWeightMapsFunc ``

## `` DynamicSculptToolActions:DiscardAttributes ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — MeshEdits.

Флаги — Final, RequiredAPI, Native, Public.

`` /Script/MeshModelingTools.DynamicSculptToolActions:DiscardAttributes ``

## `` EditMeshPolygonsToolActions:Bevel ``

Выполнить скашивание рёберных петель вокруг выбранных лиц с вставкой выровненных по рёбрам лиц, на которые интерполируются нормали выбранных лиц

Результат — `` void ``.

Категория — FaceEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions:Bevel ``

## `` EditMeshPolygonsToolActions:CutFaces ``

Отсекает текущую группу выбранных граней. Дважды щёлкните в окне просмотра, чтобы установить линию отсечения.

Результат — `` void ``.

Категория — FaceEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions:CutFaces ``

## `` EditMeshPolygonsToolActions:Decompose ``

Разделить каждую из выбранных граней на отдельные многоугольники в каждом из треугольников

Результат — `` void ``.

Категория — FaceEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions:Decompose ``

## `` EditMeshPolygonsToolActions:Delete ``

Удалить текущий набор выбранных граней

Результат — `` void ``.

Категория — FaceEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions:Delete ``

## `` EditMeshPolygonsToolActions:Disconnect ``

Разделить выбранные грани по их границам

Результат — `` void ``.

Категория — FaceEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions:Disconnect ``

## `` EditMeshPolygonsToolActions:Duplicate ``

Дублировать выбранные грани на их границах

Результат — `` void ``.

Категория — FaceEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions:Duplicate ``

## `` EditMeshPolygonsToolActions:Extrude ``

Выдавить текущий набор выбранных граней, перемещая и сшивая их.

Результат — `` void ``.

Категория — FaceEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions:Extrude ``

## `` EditMeshPolygonsToolActions:Flip ``

Перевернуть нормали и ориентацию текущего набора выбранных граней

Результат — `` void ``.

Категория — FaceEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions:Flip ``

## `` EditMeshPolygonsToolActions:InsertEdge ``

Вставить новое ребро, соединяющее существующие рёбра или вершины на одной грани

Результат — `` void ``.

Категория — ShapeEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions:InsertEdge ``

## `` EditMeshPolygonsToolActions:InsertEdgeLoop ``

Вставить цепочку рёбер по квадратам (грани с четырьмя рёбрами) в сетку. Ввиду неоднозначности, рёбра не будут вставляться на грани неквадратных объектов.

Результат — `` void ``.

Категория — ShapeEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions:InsertEdgeLoop ``

## `` EditMeshPolygonsToolActions:Inset ``

Вставить текущий набор выбранных граней. Щёлкните в окне просмотра для подтверждения расстояния врезки.

(Операция врезки выполняет сшивку в меньшей версии выбранных граней в пределах существующих)

Результат — `` void ``.

Категория — FaceEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions:Inset ``

## `` EditMeshPolygonsToolActions:Merge ``

Объединить текущий набор выбранных граней в одну

Результат — `` void ``.

Категория — FaceEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions:Merge ``

## `` EditMeshPolygonsToolActions:Offset ``

Аналогично экструзии, но при этом вершины перемещаются по нормалям вершин, а не в одном направлении.

Результат — `` void ``.

Категория — FaceEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions:Offset ``

## `` EditMeshPolygonsToolActions:Outset ``

Вырезать текущий набор выбранных граней. Щёлкните в окне просмотра для подтверждения расстояния вырезки.

(Операция вырезки выполняет сшивку в большей версии выбранных граней в пределах существующих)

Результат — `` void ``.

Категория — FaceEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions:Outset ``

## `` EditMeshPolygonsToolActions:PushPull ``

Аналогично экструзии / смещению, но выполняется логическим способом, то есть грани могут отсекать сетку или соединять её части.

Результат — `` void ``.

Категория — FaceEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions:PushPull ``

## `` EditMeshPolygonsToolActions:RecalcNormals ``

Повторно рассчитать нормали для текущего набора выбранных граней

Результат — `` void ``.

Категория — FaceEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions:RecalcNormals ``

## `` EditMeshPolygonsToolActions:Retriangulate ``

Повторно триангулировать каждую из выбранных граней

Результат — `` void ``.

Категория — FaceEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions:Retriangulate ``

## `` EditMeshPolygonsToolActions:SimplifyByGroups ``

Упростить каждую группу многоугольников, удаляя вершины на общих прямых рёбрах и перестроив триангуляцию

Результат — `` void ``.

Категория — ShapeEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions:SimplifyByGroups ``

## `` EditMeshPolygonsToolActions_Triangles:CutFaces ``

Отсекает текущую группу выбранных граней. Дважды щёлкните в окне просмотра, чтобы установить линию отсечения.

Результат — `` void ``.

Категория — TriangleEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions_Triangles:CutFaces ``

## `` EditMeshPolygonsToolActions_Triangles:Delete ``

Удалить текущий набор выбранных граней

Результат — `` void ``.

Категория — TriangleEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions_Triangles:Delete ``

## `` EditMeshPolygonsToolActions_Triangles:Disconnect ``

Разделить выбранные грани по их границам

Результат — `` void ``.

Категория — TriangleEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions_Triangles:Disconnect ``

## `` EditMeshPolygonsToolActions_Triangles:Duplicate ``

Копировать выбранные грани

Результат — `` void ``.

Категория — TriangleEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions_Triangles:Duplicate ``

## `` EditMeshPolygonsToolActions_Triangles:Extrude ``

Выдавить текущий набор выбранных граней. Нажмите в окне просмотра для подтверждения высоты выдавливания.

Результат — `` void ``.

Категория — TriangleEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions_Triangles:Extrude ``

## `` EditMeshPolygonsToolActions_Triangles:Flip ``

Перевернуть нормали и ориентацию текущего набора выбранных граней

Результат — `` void ``.

Категория — TriangleEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions_Triangles:Flip ``

## `` EditMeshPolygonsToolActions_Triangles:Inset ``

Вставить текущий набор выбранных граней. Щёлкните в окне просмотра для подтверждения расстояния сужения границ.

Результат — `` void ``.

Категория — TriangleEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions_Triangles:Inset ``

## `` EditMeshPolygonsToolActions_Triangles:Offset ``

Аналогично экструзии, но при этом вершины перемещаются по нормалям вершин, а не в одном направлении.

Результат — `` void ``.

Категория — TriangleEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions_Triangles:Offset ``

## `` EditMeshPolygonsToolActions_Triangles:Outset ``

Расширить границы текущего набора выбранных граней. Щёлкните в окне просмотра для подтверждения расстояния для расширения границ.

Результат — `` void ``.

Категория — TriangleEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions_Triangles:Outset ``

## `` EditMeshPolygonsToolActions_Triangles:Poke ``

Вставить новую вершину в центре каждой из выбранных граней

Результат — `` void ``.

Категория — TriangleEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions_Triangles:Poke ``

## `` EditMeshPolygonsToolActions_Triangles:PushPull ``

Аналогично экструзии / смещению, но выполняется логическим способом, то есть грани могут отсекать сетку или соединять её части.

Результат — `` void ``.

Категория — TriangleEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions_Triangles:PushPull ``

## `` EditMeshPolygonsToolActions_Triangles:RecalcNormals ``

Повторно рассчитать нормали для текущего набора выбранных граней

Результат — `` void ``.

Категория — TriangleEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolActions_Triangles:RecalcNormals ``

## `` EditMeshPolygonsToolEdgeActions:Bevel ``

Применение фасок на выбранных рёбрах, замена их скошенными плоскостями

Результат — `` void ``.

Категория — EdgeEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolEdgeActions:Bevel ``

## `` EditMeshPolygonsToolEdgeActions:Bridge ``

Создать новую грань, на которой объединятся выбранные рёбра

Результат — `` void ``.

Категория — EdgeEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolEdgeActions:Bridge ``

## `` EditMeshPolygonsToolEdgeActions:Collapse ``

Свернуть выбранные рёбра, удаляя прилегающие треугольники и объединяя их вершины в одну

Результат — `` void ``.

Категория — EdgeEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolEdgeActions:Collapse ``

## `` EditMeshPolygonsToolEdgeActions:DeleteEdge ``

Удалить выбранное ребро, неявно объединяя все смежные грани

Результат — `` void ``.

Категория — EdgeEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolEdgeActions:DeleteEdge ``

## `` EditMeshPolygonsToolEdgeActions:Extrude ``

Дублировать и переместить вершины граничных рёбер наружу и соединить их с исходной границей для создания новых граней.

Результат — `` void ``.

Категория — EdgeEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolEdgeActions:Extrude ``

## `` EditMeshPolygonsToolEdgeActions:FillHole ``

Заполнить прилегающие отверстия любых выбранных граничных рёбер

Результат — `` void ``.

Категория — EdgeEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolEdgeActions:FillHole ``

## `` EditMeshPolygonsToolEdgeActions:Simplify ``

Упростить базовую триангуляцию вдоль выбранных рёбер, если это не меняет форму или UV-развёртку, а также не приводит к образованию треугольников низкого качества

Результат — `` void ``.

Категория — EdgeEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolEdgeActions:Simplify ``

## `` EditMeshPolygonsToolEdgeActions:Straighten ``

Обеспечивает прохождение каждого выбранного ребра группы полигонов по прямой между его конечными точками

Результат — `` void ``.

Категория — EdgeEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolEdgeActions:Straighten ``

## `` EditMeshPolygonsToolEdgeActions:Weld ``

Объединить границы выбранных рёбер, сместив первое ребро ко второму

Результат — `` void ``.

Категория — EdgeEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolEdgeActions:Weld ``

## `` EditMeshPolygonsToolEdgeActions:WeldCentered ``

Объединить границы выбранных рёбер, разместив полученное по центру

Результат — `` void ``.

Категория — EdgeEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolEdgeActions:WeldCentered ``

## `` EditMeshPolygonsToolEdgeActions_Triangles:Bridge ``

Создать новую грань, на которой объединятся выбранные рёбра

Результат — `` void ``.

Категория — EdgeEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolEdgeActions_Triangles:Bridge ``

## `` EditMeshPolygonsToolEdgeActions_Triangles:Collapse ``

Удаление выбранных рёбер, удаление прилегающих треугольников и слияние двух вершин в одну

Результат — `` void ``.

Категория — EdgeEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolEdgeActions_Triangles:Collapse ``

## `` EditMeshPolygonsToolEdgeActions_Triangles:Extrude ``

Дублировать и переместить граничные вершины наружу и соединить их с исходной границей для создания новых граней.

Результат — `` void ``.

Категория — EdgeEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolEdgeActions_Triangles:Extrude ``

## `` EditMeshPolygonsToolEdgeActions_Triangles:FillHole ``

Заполнить прилегающие отверстия любых выбранных граничных рёбер

Результат — `` void ``.

Категория — EdgeEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolEdgeActions_Triangles:FillHole ``

## `` EditMeshPolygonsToolEdgeActions_Triangles:Flip ``

Перевернуть выбранные рёбра (не границы и не швы), заменяя их новыми рёбрами в пересекающем направлении

Результат — `` void ``.

Категория — EdgeEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolEdgeActions_Triangles:Flip ``

## `` EditMeshPolygonsToolEdgeActions_Triangles:Split ``

Разделить выбранные рёбра, вставив новую вершину в середине каждого ребра

Результат — `` void ``.

Категория — EdgeEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolEdgeActions_Triangles:Split ``

## `` EditMeshPolygonsToolEdgeActions_Triangles:Weld ``

Объединить границы выбранных рёбер, сместив первое ребро ко второму

Результат — `` void ``.

Категория — EdgeEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolEdgeActions_Triangles:Weld ``

## `` EditMeshPolygonsToolEdgeActions_Triangles:WeldCentered ``

Объединить границы выбранных рёбер, разместив полученное по центру

Результат — `` void ``.

Категория — EdgeEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolEdgeActions_Triangles:WeldCentered ``

## `` EditMeshPolygonsToolUVActions:PlanarProjection ``

Назначить развёртку сетки в проекции плоскости

Результат — `` void ``.

Категория — UVs.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.EditMeshPolygonsToolUVActions:PlanarProjection ``

## `` ExistingMeshMaterialProperties:GetUVChannelNamesFunc ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FString> ``.

Флаги — Final, RequiredAPI, Native, Public, Const.

`` /Script/MeshModelingTools.ExistingMeshMaterialProperties:GetUVChannelNamesFunc ``

## `` HoleFillToolActions:Clear ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — SelectionEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.HoleFillToolActions:Clear ``

## `` HoleFillToolActions:SelectAll ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — SelectionEdits.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.HoleFillToolActions:SelectAll ``

## `` LatticeDeformerToolProperties:ClearConstraints ``

Очистить все точки деформатора с ограничениями

Результат — `` void ``.

Категория — Deformation.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.LatticeDeformerToolProperties:ClearConstraints ``

## `` LatticeDeformerToolProperties:Constrain ``

Ограничить выбранные точки деформатора

Результат — `` void ``.

Категория — Deformation.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.LatticeDeformerToolProperties:Constrain ``

## `` MeshAttributePaintToolProperties:GetAttributeNames ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FString> ``.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.MeshAttributePaintToolProperties:GetAttributeNames ``

## `` MeshConstraintProperties:IsPreventNormalFlipsEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Native, Protected, Const.

`` /Script/MeshModelingTools.MeshConstraintProperties:IsPreventNormalFlipsEnabled ``

## `` MeshConstraintProperties:IsPreventTinyTrianglesEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Native, Protected, Const.

`` /Script/MeshModelingTools.MeshConstraintProperties:IsPreventTinyTrianglesEnabled ``

## `` MeshGroupPaintToolFreezeActions:ClearAll ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Operations.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.MeshGroupPaintToolFreezeActions:ClearAll ``

## `` MeshGroupPaintToolFreezeActions:ClearCurrent ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Operations.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.MeshGroupPaintToolFreezeActions:ClearCurrent ``

## `` MeshGroupPaintToolFreezeActions:FloodFillCurrent ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Operations.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.MeshGroupPaintToolFreezeActions:FloodFillCurrent ``

## `` MeshGroupPaintToolFreezeActions:FreezeCurrent ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Freezing.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.MeshGroupPaintToolFreezeActions:FreezeCurrent ``

## `` MeshGroupPaintToolFreezeActions:FreezeOthers ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Freezing.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.MeshGroupPaintToolFreezeActions:FreezeOthers ``

## `` MeshGroupPaintToolFreezeActions:GrowCurrent ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Operations.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.MeshGroupPaintToolFreezeActions:GrowCurrent ``

## `` MeshGroupPaintToolFreezeActions:ShrinkCurrent ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Operations.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.MeshGroupPaintToolFreezeActions:ShrinkCurrent ``

## `` MeshGroupPaintToolFreezeActions:UnfreezeAll ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Freezing.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.MeshGroupPaintToolFreezeActions:UnfreezeAll ``

## `` MeshSculptLayerProperties:GetLayerName ``

Вернуть название слоя формирования по переданному индексу

Результат — `` FName ``.

Категория — MeshLayers.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InIndex `` | `` int32 `` | const | — |

`` /Script/MeshModelingTools.MeshSculptLayerProperties:GetLayerName ``

## `` MeshSculptLayerProperties:MoveLayer ``

Переместить слой по первому указанному индексу в место, указанное вторым индексом

Результат — `` void ``.

Категория — MeshLayers.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InInitIndex `` | `` int32 `` | const | — |
| `` InTargetIndex `` | `` int32 `` | — | — |

`` /Script/MeshModelingTools.MeshSculptLayerProperties:MoveLayer ``

## `` MeshSculptLayerProperties:RemoveLayerAtIndex ``

Удалить слой формирования по переданному индексу

Результат — `` bool ``.

Категория — MeshLayers.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` IndexOfLayerToRemove `` | `` int32 `` | const | — |

`` /Script/MeshModelingTools.MeshSculptLayerProperties:RemoveLayerAtIndex ``

## `` MeshSculptLayerProperties:SetActiveLayer ``

Устанавливает текущий активный слой формирования в соответствии с переданным индексом

Результат — `` void ``.

Категория — MeshLayers.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InIndex `` | `` int32 `` | const | — |

`` /Script/MeshModelingTools.MeshSculptLayerProperties:SetActiveLayer ``

## `` MeshSculptLayerProperties:SetLayerName ``

Задать в качестве названия слоя по указанному индексу переданное название

Результат — `` void ``.

Категория — MeshLayers.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InIndex `` | `` int32 `` | const | — |
| `` InLayerName `` | `` FName `` | const | — |

`` /Script/MeshModelingTools.MeshSculptLayerProperties:SetLayerName ``

## `` MeshSculptLayerProperties:SetLayerWeight ``

Задаёт в качестве значение веса слоя по указанному индексу переданное значение веса

Результат — `` void ``.

Категория — MeshLayers.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InIndex `` | `` int32 `` | const | — |
| `` InWeight `` | `` double `` | — | — |
| `` ChangeType `` | `` uint32 `` | const | — |

`` /Script/MeshModelingTools.MeshSculptLayerProperties:SetLayerWeight ``

## `` MeshSpaceDeformerToolActionPropertySet:ShiftToCenter ``

Переместить графический ориентир в центр объекта без изменения ориентации.

Результат — `` void ``.

Категория — Gizmo.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.MeshSpaceDeformerToolActionPropertySet:ShiftToCenter ``

## `` MeshUVChannelProperties:GetUVChannelNamesFunc ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FString> ``.

Флаги — Final, RequiredAPI, Native, Public, Const.

`` /Script/MeshModelingTools.MeshUVChannelProperties:GetUVChannelNamesFunc ``

## `` MeshVertexPaintToolQuickActions:EraseAll ``

Заполнить все цвета вершин текущим цветом ластика. Текущий фильтр канала по-прежнему применяется.

Результат — `` void ``.

Категория — QuickActions.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.MeshVertexPaintToolQuickActions:EraseAll ``

## `` MeshVertexPaintToolQuickActions:FillBlack ``

Заполнить все цвета вершин цветом (0,0,0,1). Текущий фильтр канала по-прежнему применяется.

Результат — `` void ``.

Категория — QuickActions.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.MeshVertexPaintToolQuickActions:FillBlack ``

## `` MeshVertexPaintToolQuickActions:FillWhite ``

Заполнить все цвета вершин цветом (1,1,1,1). Текущий фильтр канала по-прежнему применяется.

Результат — `` void ``.

Категория — QuickActions.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.MeshVertexPaintToolQuickActions:FillWhite ``

## `` MeshVertexPaintToolQuickActions:PaintAll ``

Заполнить все цвета вершин текущим цветом кисти. Текущий фильтр канала по-прежнему применяется.

Результат — `` void ``.

Категория — QuickActions.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.MeshVertexPaintToolQuickActions:PaintAll ``

## `` MeshVertexPaintToolUtilityActions:ApplySelectedOperation ``

Применить выбранную ниже операцию

Результат — `` void ``.

Категория — UtilityOperations.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.MeshVertexPaintToolUtilityActions:ApplySelectedOperation ``

## `` MeshVertexPaintToolUtilityActions:GetLODNamesFunc ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FString> ``.

Флаги — Final, Native, Public, Const.

`` /Script/MeshModelingTools.MeshVertexPaintToolUtilityActions:GetLODNamesFunc ``

## `` MeshVertexPaintToolUtilityActions:GetWeightMapsFunc ``

эта функция вызывается, чтобы предоставить набор доступных карт весов

Результат — `` TArray<FString> ``.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.MeshVertexPaintToolUtilityActions:GetWeightMapsFunc ``

## `` MeshWeightChannelDensityProperties:GetAttributeNames ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FName> ``.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.MeshWeightChannelDensityProperties:GetAttributeNames ``

## `` PolyEditTopologyProperties:RegenerateExtraCorners ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — TopologyOptions.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.PolyEditTopologyProperties:RegenerateExtraCorners ``

## `` SelectiveTessellationProperties:GetMaterialIDsFunc ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FString> ``.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.SelectiveTessellationProperties:GetMaterialIDsFunc ``

## `` UVProjectionToolEditActions:AutoFit ``

Автоматически сопоставить размеры проекции UV-развёртки на основании текущей ориентации проекции

Результат — `` void ``.

Категория — Actions.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.UVProjectionToolEditActions:AutoFit ``

## `` UVProjectionToolEditActions:AutoFitAlign ``

Автоматически ориентировать проекцию и затем автоматически сопоставить размеры проекции UV-развёртки

Результат — `` void ``.

Категория — Actions.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.UVProjectionToolEditActions:AutoFitAlign ``

## `` UVProjectionToolEditActions:Reset ``

Повторно инициализировать проекцию на основе свойства инициализации проекции UV-развёртки

Результат — `` void ``.

Категория — Actions.

Флаги — Final, Native, Public.

`` /Script/MeshModelingTools.UVProjectionToolEditActions:Reset ``

