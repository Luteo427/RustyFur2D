# Landscape

[Все модули](README.md)

## `` Landscape:ForceLayersFullUpdate ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Landscape.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

`` /Script/Landscape.Landscape:ForceLayersFullUpdate ``

## `` Landscape:GetEditLayerByNameBP ``

@return слой редактирования, название которого соответствуют параметрам этого ландшафта (только в редакторе: ничего не возвращает в среде выполнения)

Результат — `` ULandscapeEditLayerBase* ``.

Категория — Landscape|Editor.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLayerName `` | `` FName `` | out, reference, const | — |

`` /Script/Landscape.Landscape:GetEditLayerByNameBP ``

## `` Landscape:GetEditLayersBP ``

@return список слоёв редактирования для этого ландшафта (только в редакторе: ничего не возвращает в среде выполнения)

Результат — `` TArray<ULandscapeEditLayerBase*> ``.

Категория — Landscape|Editor.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Landscape.Landscape:GetEditLayersBP ``

## `` Landscape:GetGrassEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Landscape.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Landscape.Landscape:GetGrassEnabled ``

## `` Landscape:GetTargetLayerNames ``

Извлекает названия допустимых слоёв рисования для этого ландшафта (только в редакторе: ничего не возвращает в среде выполнения)
@Param bInIncludeVisibilityLayer Включать в список название слоя видимости или нет
@return Список названий слоёв рисования

Результат — `` TArray<FName> ``.

Категория — Landscape|Editor.

Флаги — Final, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInIncludeVisibilityLayer `` | `` bool `` | — | `` false `` |

`` /Script/Landscape.Landscape:GetTargetLayerNames ``

## `` Landscape:RenderHeightmap ``

Отрисовать итоговую карту неровностей в запрашиваемом окне вида сверху как единую -атласную- текстуру в указанной динамической текстуре 2D
 Может вызываться в среде выполнения.
@param InWorldTransform Преобразования мира в области, в которой будет выполнена отрисовка текстуры
@param InExtents Границы области, в которой будет выполнена отрисовка текстуры (относительно InWorldTransform). Если размер равен нулю, то будет экспортирован весь загруженный ландшафт.
@param OutRenderTarget Динамическая текстура, в которой будет выполнена отрисовка текстуры. Размер/формат динамической текстуры будет соблюдён.
@return False в случае ошибки (например, неверные входные данные, несовместимый формат динамической текстуры и т. п.)

Результат — `` bool ``.

Категория — Landscape|Runtime.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWorldTransform `` | `` FTransform `` | — | — |
| `` InExtents `` | `` FBox2D `` | — | — |
| `` OutRenderTarget `` | `` UTextureRenderTarget2D* `` | — | — |

`` /Script/Landscape.Landscape:RenderHeightmap ``

## `` Landscape:RenderWeightmap ``

Отрисовать итоговую карту веса для запрашиваемого слоя в запрашиваемом окне вида сверху как единую -атласную- текстуру в указанной динамической текстуре 2D
 Может вызываться в среде выполнения.
@param InWorldTransform Преобразования мира в области, в которой будет выполнена отрисовка текстуры
@param InExtents Границы области, в которой будет выполнена отрисовка текстуры (относительно InWorldTransform). Если размер равен нулю, то будет экспортирован весь загруженный ландшафт.
@param InWeightmapLayerName Слой карты веса, для которого запрашивается отрисовка
@param OutRenderTarget Динамическая текстура, в которой будет выполнена отрисовка текстуры. Размер/формат динамической текстуры будет соблюдён.
@return False в случае ошибки (например, неверные входные данные, несовместимый формат динамической текстуры и т. п.)

Результат — `` bool ``.

Категория — Landscape|Runtime.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWorldTransform `` | `` FTransform `` | — | — |
| `` InExtents `` | `` FBox2D `` | — | — |
| `` InWeightmapLayerName `` | `` FName `` | — | — |
| `` OutRenderTarget `` | `` UTextureRenderTarget2D* `` | — | — |

`` /Script/Landscape.Landscape:RenderWeightmap ``

## `` Landscape:RenderWeightmaps ``

Отрисовать итоговые карты веса для запрашиваемых слоёв в запрашиваемом окне вида сверху как единую -атласную- текстуру в указанной динамической текстуре (2D or 2DArray)
 Может вызываться в среде выполнения.
@param InWorldTransform Преобразования мира в области, в которой будет выполнена отрисовка текстуры
@param InExtents Границы области, в которой будет выполнена отрисовка текстуры (относительно InWorldTransform). Если размер равен нулю, то будет экспортирован весь загруженный ландшафт.
@param InWeightmapLayerNames Список слоёв карт веса, для которого запрашивается отрисовка
@param OutRenderTarget Динамическая текстура, в которой будет выполнена отрисовка текстуры. Размер/формат динамической текстуры будет соблюдён.
 - Если передаётся UTextureRenderTarget2D, запрошенные слои будут упакованы в RGBA-каналы по порядку (до количества каналов, доступных в формате динамической текстуры).
 - Если передаётся UTextureRenderTarget2DArray, то запрошенные слои будут упакованы в RGBA-каналы каждого среза (до количества каналов * срезов, доступных в зависимости от формата динамической текстуры и количества срезов).
@return False в случае ошибки (например, неверные входные данные, несовместимый формат динамической текстуры и т. п.)

Результат — `` bool ``.

Категория — Landscape|Runtime.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWorldTransform `` | `` FTransform `` | — | — |
| `` InExtents `` | `` FBox2D `` | — | — |
| `` InWeightmapLayerNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` OutRenderTarget `` | `` UTextureRenderTarget* `` | — | — |

`` /Script/Landscape.Landscape:RenderWeightmaps ``

## `` Landscape:SetGrassEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Landscape.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bEnabled `` | `` bool `` | — | — |
| `` bFlushGrassMaps `` | `` bool `` | — | `` true `` |

`` /Script/Landscape.Landscape:SetGrassEnabled ``

## `` LandscapeBlueprintBrushBase:GetBlueprintRenderDependencies ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — RequiredAPI, Event, Public, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutStreamableAssets `` | `` TArray<UObject*> `` | out | — |

`` /Script/Landscape.LandscapeBlueprintBrushBase:GetBlueprintRenderDependencies ``

## `` LandscapeBlueprintBrushBase:Initialize ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — RequiredAPI, Native, Event, Public, HasOutParms, HasDefaults, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLandscapeTransform `` | `` FTransform `` | out, reference, const | — |
| `` InLandscapeSize `` | `` FIntPoint `` | out, reference, const | — |
| `` InLandscapeRenderTargetSize `` | `` FIntPoint `` | out, reference, const | — |

`` /Script/Landscape.LandscapeBlueprintBrushBase:Initialize ``

## `` LandscapeBlueprintBrushBase:Render ``

В метаданных движка назначение этой функции не описано.

Результат — `` UTextureRenderTarget2D* ``.

Флаги — RequiredAPI, Native, Event, Public, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InIsHeightmap `` | `` bool `` | — | — |
| `` InCombinedResult `` | `` UTextureRenderTarget2D* `` | — | — |
| `` InWeightmapLayerName `` | `` FName `` | out, reference, const | — |

`` /Script/Landscape.LandscapeBlueprintBrushBase:Render ``

## `` LandscapeBlueprintBrushBase:RenderLayer ``

В метаданных движка назначение этой функции не описано.

Результат — `` UTextureRenderTarget2D* ``.

Флаги — RequiredAPI, Native, Event, Public, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameters `` | `` FLandscapeBrushParameters `` | out, reference, const | — |

`` /Script/Landscape.LandscapeBlueprintBrushBase:RenderLayer ``

## `` LandscapeBlueprintBrushBase:RequestLandscapeUpdate ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Landscape.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInUserTriggered `` | `` bool `` | — | `` false `` |

`` /Script/Landscape.LandscapeBlueprintBrushBase:RequestLandscapeUpdate ``

## `` LandscapeComponent:EditorGetPaintLayerWeightAtLocation ``

Получает значение веса слоя рисования ландшафта в заданной позиции с помощью LandscapeLayerInfo. Возвращает 0 в случае неудачи.

Результат — `` float ``.

Категория — Landscape|Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLocation `` | `` FVector `` | out, reference, const | — |
| `` PaintLayer `` | `` ULandscapeLayerInfoObject* `` | — | — |

`` /Script/Landscape.LandscapeComponent:EditorGetPaintLayerWeightAtLocation ``

## `` LandscapeComponent:EditorGetPaintLayerWeightByNameAtLocation ``

Получает значение веса слоя рисования ландшафта в заданной позиции с помощью названия слоя. Возвращает 0 в случае неудачи.

Результат — `` float ``.

Категория — Landscape|Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLocation `` | `` FVector `` | out, reference, const | — |
| `` InPaintLayerName `` | `` FName `` | const | — |

`` /Script/Landscape.LandscapeComponent:EditorGetPaintLayerWeightByNameAtLocation ``

## `` LandscapeComponent:GetGrassTypesBP ``

Возвращает типы травы, используемые материалом ландшафта на этом компоненте

Результат — `` TArray<ULandscapeGrassType*> ``.

Категория — Landscape|Grass.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Landscape.LandscapeComponent:GetGrassTypesBP ``

## `` LandscapeComponent:GetMaterialInstanceDynamic ``

Получает динамический экземпляр материала ландшафта для этого компонента

Результат — `` UMaterialInstanceDynamic* ``.

Категория — Landscape|Runtime|Material.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InIndex `` | `` int32 `` | — | — |

`` /Script/Landscape.LandscapeComponent:GetMaterialInstanceDynamic ``

## `` LandscapeComponent:SetForcedLOD ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — LandscapeComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InForcedLOD `` | `` int32 `` | — | — |

`` /Script/Landscape.LandscapeComponent:SetForcedLOD ``

## `` LandscapeComponent:SetLODBias ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — LandscapeComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLODBias `` | `` int32 `` | — | — |

`` /Script/Landscape.LandscapeComponent:SetLODBias ``

## `` LandscapeEditLayerBase:GetNameBP ``

@return название слоя редактирования (только для редактора. В среде выполнения возвращает недопустимое название)

Результат — `` FName ``.

Категория — Landscape|Editor.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Landscape.LandscapeEditLayerBase:GetNameBP ``

## `` LandscapeHeightfieldCollisionComponent:GetRenderComponent ``

Возвращает связанный компонент ландшафта

Результат — `` ULandscapeComponent* ``.

Категория — Landscape.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Landscape.LandscapeHeightfieldCollisionComponent:GetRenderComponent ``

## `` LandscapeProxy:ChangeComponentScreenSizeToUseSubSections ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Rendering.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InComponentScreenSizeToUseSubSections `` | `` float `` | — | — |

`` /Script/Landscape.LandscapeProxy:ChangeComponentScreenSizeToUseSubSections ``

## `` LandscapeProxy:ChangeLODDistanceFactor ``

Изменить коэффициент расстояния уровня детализации

Результат — `` void ``.

Категория — Rendering.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLODDistanceFactor `` | `` float `` | — | — |

`` /Script/Landscape.LandscapeProxy:ChangeLODDistanceFactor ``

## `` LandscapeProxy:DeleteUnusedLayers ``

Удалить все неиспользуемые слои в компонентах. Предупреждение: любое обновление компонента может привести к их повторному вводу.

Результат — `` void ``.

Категория — Landscape.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

`` /Script/Landscape.LandscapeProxy:DeleteUnusedLayers ``

## `` LandscapeProxy:EditorApplySpline ``

Изгиб ландшафта с использованием заданного сплайна
@param InSplineComponent — компонент, содержащий данные сплайна
@param StartWidth — ширина сплайна в начальном узле, в локальном пространстве компонента сплайна
@param EndWidth   — ширина сплайна в конечном узле, в локальном пространстве компонента сплайна
@param StartSideFalloff — ширина затухания по бокам сплайна у начальной точки, в локальном пространстве компонента сплайна
@param EndSideFalloff — ширина затухания по бокам сплайна у конечной точки, в локальном пространстве компонента сплайна
@param StartRoll — поворот, применяемый к сплайну у начальной точки, в градусах. 0 означает плоскость
@param EndRoll — крен, применяемый к сплайну на конечном узле, в градусах. 0 означает плоскость
@param NumSubdivisions — количество треугольников, которые необходимо разместить вдоль сплайна при наложении на ландшафт. Повышенные значения дают лучший результат, но установка чрезмерно высокого значения может замедлить процесс и вызвать появление артефактов
@param bRaiseHeights — Позволяет поднимать ландшафт до уровня сплайна. Если и bRaiseHeights, и bLowerHeights имеют значение false, высота ландшафта не будет меняться
@param bLowerHeights — Позволяет опускать ландшафт до уровня сплайна. Если и bRaiseHeights, и bLowerHeights имеют значение false, высота ландшафта не будет меняться
@param PaintLayer — LayerInfo для окрашивания либо отсутствие значения для пропуска окрашивания. Ландшафт должен быть настроен с той же информацией о слое в одном из своих слоёв, иначе это ничего не изменит!
@param EditLayerName — Название слоя редактирования ландшафта, который будет затронут (в режиме слоёв редактирования)

Результат — `` void ``.

Категория — Landscape|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSplineComponent `` | `` USplineComponent* `` | — | — |
| `` StartWidth `` | `` float `` | — | `` 200.000000 `` |
| `` EndWidth `` | `` float `` | — | `` 200.000000 `` |
| `` StartSideFalloff `` | `` float `` | — | `` 200.000000 `` |
| `` EndSideFalloff `` | `` float `` | — | `` 200.000000 `` |
| `` StartRoll `` | `` float `` | — | `` 0.000000 `` |
| `` EndRoll `` | `` float `` | — | `` 0.000000 `` |
| `` NumSubdivisions `` | `` int32 `` | — | `` 20 `` |
| `` bRaiseHeights `` | `` bool `` | — | `` true `` |
| `` bLowerHeights `` | `` bool `` | — | `` true `` |
| `` PaintLayer `` | `` ULandscapeLayerInfoObject* `` | — | `` None `` |
| `` EditLayerName `` | `` FName `` | — | — |

`` /Script/Landscape.LandscapeProxy:EditorApplySpline ``

## `` LandscapeProxy:EditorSetLandscapeMaterial ``

Метод задания для LandscapeMaterial Не действует за пределами редактора.

Результат — `` void ``.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewLandscapeMaterial `` | `` UMaterialInterface* `` | — | — |

`` /Script/Landscape.LandscapeProxy:EditorSetLandscapeMaterial ``

## `` LandscapeProxy:GetLandscapeActor ``

В метаданных движка назначение этой функции не описано.

Результат — `` ALandscape* ``.

Категория — Landscape|Runtime.

Флаги — Native, Public, BlueprintCallable.

`` /Script/Landscape.LandscapeProxy:GetLandscapeActor ``

## `` LandscapeProxy:LandscapeExportHeightmapToRenderTarget ``

Вывод карты неровностей в динамическую текстуру.
@param InRenderTarget — Действительный динамическая текстура с форматом RTF_RGBA16f, RTF_RGBA32f или RTF_RGBA8
@param InExportHeightIntoRGChannel — Укажите, следует ли экспортировать высоту, которая внутренне сохраняется как R и G (для 16 бит) в единый канал R динамической текстуры (формат должен быть RTF_RGBA16f или RTF_RGBA32f)
                                                                         Обратите внимание, что использование RTF_RGBA16f с InExportHeightIntoRGChannel == "false" может привести к потере точности.
@param InExportLandscapeProxies — Опция, также позволяющая экспортировать компоненты всех прокси актора ландшафта (если LandscapeProxy является актором ландшафта)

Результат — `` bool ``.

Категория — Rendering.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRenderTarget `` | `` UTextureRenderTarget2D* `` | — | — |
| `` InExportHeightIntoRGChannel `` | `` bool `` | — | `` false `` |
| `` InExportLandscapeProxies `` | `` bool `` | — | `` true `` |

`` /Script/Landscape.LandscapeProxy:LandscapeExportHeightmapToRenderTarget ``

## `` LandscapeProxy:LandscapeExportWeightmapToRenderTarget ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Public, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRenderTarget `` | `` UTextureRenderTarget2D* `` | — | — |
| `` InLayerName `` | `` FName `` | — | — |

`` /Script/Landscape.LandscapeProxy:LandscapeExportWeightmapToRenderTarget ``

## `` LandscapeProxy:LandscapeImportHeightmapFromRenderTarget ``

Перезаписывает карту неровностей ландшафта данными динамической текстуры.
@param InRenderTarget — действительная динамическая текстура с форматом RTF_RGBA16f, RTF_RGBA32f или RTF_RGBA8.
@param InImportHeightFromRGChannel — Актуально только при использовании формата RTF_RGBA16f или RTF_RGBA32f, указывает, следует ли импортировать высотные данные только из канала R динамической текстуры или из каналов R и G.
                                                                         Обратите внимание, что использование RTF_RGBA16f с InImportHeightFromRGChannel == "false" может привести к потере точности
Действует только в редакторе

Результат — `` bool ``.

Категория — Rendering.

Флаги — Final, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRenderTarget `` | `` UTextureRenderTarget2D* `` | — | — |
| `` InImportHeightFromRGChannel `` | `` bool `` | — | `` false `` |
| `` InEditLayerIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/Landscape.LandscapeProxy:LandscapeImportHeightmapFromRenderTarget ``

## `` LandscapeProxy:LandscapeImportWeightmapFromRenderTarget ``

Перезаписать карту веса ландшафта данными динамической текстуры.
Работает только в редакторе.

Результат — `` bool ``.

Категория — Rendering.

Флаги — Final, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRenderTarget `` | `` UTextureRenderTarget2D* `` | — | — |
| `` InLayerName `` | `` FName `` | — | — |
| `` InEditLayerIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/Landscape.LandscapeProxy:LandscapeImportWeightmapFromRenderTarget ``

## `` LandscapeProxy:SetLandscapeMaterialScalarParameterValue ``

Задать значение скалярного параметра MID (с плавающей запятой) для всех компонентов ландшафта.

Результат — `` void ``.

Категория — Landscape|Runtime|Material.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` float `` | — | — |

`` /Script/Landscape.LandscapeProxy:SetLandscapeMaterialScalarParameterValue ``

## `` LandscapeProxy:SetLandscapeMaterialTextureParameterValue ``

Задать значение скалярного параметра текстуры MID для всех компонентов ландшафта.

Результат — `` void ``.

Категория — Landscape|Runtime|Material.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` UTexture* `` | — | — |

`` /Script/Landscape.LandscapeProxy:SetLandscapeMaterialTextureParameterValue ``

## `` LandscapeProxy:SetLandscapeMaterialVectorParameterValue ``

Задать значение векторного параметра текстуры MID для всех компонентов ландшафта.

Результат — `` void ``.

Категория — Landscape|Runtime|Material.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` FLinearColor `` | — | — |

`` /Script/Landscape.LandscapeProxy:SetLandscapeMaterialVectorParameterValue ``

## `` LandscapeProxy:SetVirtualTextureRenderPassType ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InType `` | `` ERuntimeVirtualTextureMainPassType `` | — | — |

`` /Script/Landscape.LandscapeProxy:SetVirtualTextureRenderPassType ``

## `` LandscapeSplinesComponent:GetSplineMeshComponents ``

Получить список компонентов сетки сплайнов, представляющих этот сплайн ландшафта (только для редактора)

Результат — `` TArray<USplineMeshComponent*> ``.

Категория — LandscapeSplines.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/Landscape.LandscapeSplinesComponent:GetSplineMeshComponents ``

