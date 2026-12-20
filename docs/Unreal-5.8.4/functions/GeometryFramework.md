# GeometryFramework

[Все модули](README.md)

## `` BaseDynamicMeshComponent:ClearOverrideRenderMaterial ``

Очистить любое активное переопределение материала при отрисовке

Результат — `` void ``.

Категория — Dynamic Mesh Component.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/GeometryFramework.BaseDynamicMeshComponent:ClearOverrideRenderMaterial ``

## `` BaseDynamicMeshComponent:ClearOverrideSecondaryWireframeRenderMaterial ``

Очистить любое активное переопределение материала при отрисовке с вторичным каркасным представлением

Результат — `` void ``.

Категория — Dynamic Mesh Component.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/GeometryFramework.BaseDynamicMeshComponent:ClearOverrideSecondaryWireframeRenderMaterial ``

## `` BaseDynamicMeshComponent:ClearOverrideWireframeRenderMaterial ``

Очистить любое активное переопределение материала при отрисовке с каркасным представлением

Результат — `` void ``.

Категория — Dynamic Mesh Component.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/GeometryFramework.BaseDynamicMeshComponent:ClearOverrideWireframeRenderMaterial ``

## `` BaseDynamicMeshComponent:ClearSecondaryRenderMaterial ``

Очистить любой вторичный материал при отрисовке

Результат — `` void ``.

Категория — Dynamic Mesh Component.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/GeometryFramework.BaseDynamicMeshComponent:ClearSecondaryRenderMaterial ``

## `` BaseDynamicMeshComponent:GetColorOverrideMode ``

@return Возвращает активный режим переопределения цвета

Результат — `` EDynamicMeshComponentColorOverrideMode ``.

Категория — Dynamic Mesh Component|Rendering.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/GeometryFramework.BaseDynamicMeshComponent:GetColorOverrideMode ``

## `` BaseDynamicMeshComponent:GetConstantOverrideColor ``

@return Возвращает активный цвет для режима переопределения постоянного цвета

Результат — `` FColor ``.

Категория — Dynamic Mesh Component|Rendering.

Флаги — Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/GeometryFramework.BaseDynamicMeshComponent:GetConstantOverrideColor ``

## `` BaseDynamicMeshComponent:GetDistanceFieldMode ``

В метаданных движка назначение этой функции не описано.

Результат — `` EDynamicMeshComponentDistanceFieldMode ``.

Категория — Dynamic Mesh Component.

Флаги — Native, Public, Const.

`` /Script/GeometryFramework.BaseDynamicMeshComponent:GetDistanceFieldMode ``

## `` BaseDynamicMeshComponent:GetDynamicMesh ``

@return дочернюю UDynamicMesh

Результат — `` UDynamicMesh* ``.

Категория — Dynamic Mesh Component.

Флаги — Native, Public, BlueprintCallable.

`` /Script/GeometryFramework.BaseDynamicMeshComponent:GetDynamicMesh ``

## `` BaseDynamicMeshComponent:GetEnableRaytracing ``

@return true, если поддержка трассировки лучей сейчас включена

Результат — `` bool ``.

Категория — Dynamic Mesh Component.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/GeometryFramework.BaseDynamicMeshComponent:GetEnableRaytracing ``

## `` BaseDynamicMeshComponent:GetEnableWireframeRenderPass ``

@return true, если включён проход отрисовки каркаса

Результат — `` bool ``.

Категория — Dynamic Mesh Component.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/GeometryFramework.BaseDynamicMeshComponent:GetEnableWireframeRenderPass ``

## `` BaseDynamicMeshComponent:GetFlatShadingEnabled ``

@return Будет или нет сетка отрисовываться с нормалями для каждого треугольника

Результат — `` bool ``.

Категория — Dynamic Mesh Component|Rendering.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/GeometryFramework.BaseDynamicMeshComponent:GetFlatShadingEnabled ``

## `` BaseDynamicMeshComponent:GetMeshDrawPath ``

@return Возвращает, будет эта сетка отрисовываться с использованием статичного или динамического пути

Результат — `` EDynamicMeshDrawPath ``.

Категория — Dynamic Mesh Component.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/GeometryFramework.BaseDynamicMeshComponent:GetMeshDrawPath ``

## `` BaseDynamicMeshComponent:GetOverrideRenderMaterial ``

@return Возвращает активное переопределение материала отрисовки для заданного MaterialIndex

Результат — `` UMaterialInterface* ``.

Категория — Dynamic Mesh Component.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialIndex `` | `` int32 `` | — | — |

`` /Script/GeometryFramework.BaseDynamicMeshComponent:GetOverrideRenderMaterial ``

## `` BaseDynamicMeshComponent:GetOverrideSecondaryWireframeRenderMaterial ``

@return Возвращает активное переопределение материала при отрисовке с вторичным каркасным представлением

Результат — `` UMaterialInterface* ``.

Категория — Dynamic Mesh Component.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/GeometryFramework.BaseDynamicMeshComponent:GetOverrideSecondaryWireframeRenderMaterial ``

## `` BaseDynamicMeshComponent:GetOverrideWireframeRenderMaterial ``

@return Возвращает активное переопределение материала при отрисовке с каркасным представлением

Результат — `` UMaterialInterface* ``.

Категория — Dynamic Mesh Component.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/GeometryFramework.BaseDynamicMeshComponent:GetOverrideWireframeRenderMaterial ``

## `` BaseDynamicMeshComponent:GetSecondaryBuffersVisibility ``

@return Возвращает true, если вторичные буферы в данный момент видимы

Результат — `` bool ``.

Категория — Dynamic Mesh Component.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/GeometryFramework.BaseDynamicMeshComponent:GetSecondaryBuffersVisibility ``

## `` BaseDynamicMeshComponent:GetSecondaryRenderMaterial ``

@return Возвращает активный вторичный материал при отрисовке

Результат — `` UMaterialInterface* ``.

Категория — Dynamic Mesh Component.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/GeometryFramework.BaseDynamicMeshComponent:GetSecondaryRenderMaterial ``

## `` BaseDynamicMeshComponent:GetShadowsEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Dynamic Mesh Component.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/GeometryFramework.BaseDynamicMeshComponent:GetShadowsEnabled ``

## `` BaseDynamicMeshComponent:GetVertexColorSpaceTransformMode ``

@return Возвращает активный режим переопределения цвета

Результат — `` EDynamicMeshVertexColorTransformMode ``.

Категория — Dynamic Mesh Component|Rendering.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/GeometryFramework.BaseDynamicMeshComponent:GetVertexColorSpaceTransformMode ``

## `` BaseDynamicMeshComponent:GetViewModeOverridesEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Dynamic Mesh Component.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/GeometryFramework.BaseDynamicMeshComponent:GetViewModeOverridesEnabled ``

## `` BaseDynamicMeshComponent:HasOverrideRenderMaterial ``

@return Возвращает true, если переопределение материала отрисовки включено для заданного MaterialIndex

Результат — `` bool ``.

Категория — Dynamic Mesh Component.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` k `` | `` int32 `` | — | — |

`` /Script/GeometryFramework.BaseDynamicMeshComponent:HasOverrideRenderMaterial ``

## `` BaseDynamicMeshComponent:SetColorOverrideMode ``

Настроить активное переопределение цвета

Результат — `` void ``.

Категория — Dynamic Mesh Component|Rendering.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewMode `` | `` EDynamicMeshComponentColorOverrideMode `` | — | — |

`` /Script/GeometryFramework.BaseDynamicMeshComponent:SetColorOverrideMode ``

## `` BaseDynamicMeshComponent:SetConstantOverrideColor ``

Настроить цвет, используемый в режиме "Постоянно переопределять цвет"

Результат — `` void ``.

Категория — Dynamic Mesh Component|Rendering.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewColor `` | `` FColor `` | — | — |

`` /Script/GeometryFramework.BaseDynamicMeshComponent:SetConstantOverrideColor ``

## `` BaseDynamicMeshComponent:SetDistanceFieldMode ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Dynamic Mesh Component.

Флаги — Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewDistFieldMode `` | `` EDynamicMeshComponentDistanceFieldMode `` | — | — |

`` /Script/GeometryFramework.BaseDynamicMeshComponent:SetDistanceFieldMode ``

## `` BaseDynamicMeshComponent:SetEnableFlatShading ``

Настроить цвет, используемый в режиме "Постоянно переопределять цвет"

Результат — `` void ``.

Категория — Dynamic Mesh Component|Rendering.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bEnable `` | `` bool `` | — | — |

`` /Script/GeometryFramework.BaseDynamicMeshComponent:SetEnableFlatShading ``

## `` BaseDynamicMeshComponent:SetEnableRaytracing ``

Включить/отключить поддержку трассировки лучей. Этот вызов требует много ресурсов,
поскольку сбрасывает очередь отрисовки и принудительно немедленно перестраивает SceneProxy.

Результат — `` void ``.

Категория — Dynamic Mesh Component.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSetEnabled `` | `` bool `` | — | — |

`` /Script/GeometryFramework.BaseDynamicMeshComponent:SetEnableRaytracing ``

## `` BaseDynamicMeshComponent:SetEnableWireframeRenderPass ``

Включить или выключить отрисовку каркасного представления

Результат — `` void ``.

Категория — Dynamic Mesh Component.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bEnable `` | `` bool `` | — | — |

`` /Script/GeometryFramework.BaseDynamicMeshComponent:SetEnableWireframeRenderPass ``

## `` BaseDynamicMeshComponent:SetMeshDrawPath ``

Задать значение, указывающее, будет эта сетка отрисовываться с использованием статичного или динамического пути

Результат — `` void ``.

Категория — Dynamic Mesh Component.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewDrawPath `` | `` EDynamicMeshDrawPath `` | — | — |

`` /Script/GeometryFramework.BaseDynamicMeshComponent:SetMeshDrawPath ``

## `` BaseDynamicMeshComponent:SetOverrideRenderMaterial ``

Задать активное переопределение материала при отрисовке. При этом должна произойти замена всех материалов в ходе отрисовки.

Результат — `` void ``.

Категория — Dynamic Mesh Component.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInterface* `` | — | — |

`` /Script/GeometryFramework.BaseDynamicMeshComponent:SetOverrideRenderMaterial ``

## `` BaseDynamicMeshComponent:SetOverrideSecondaryWireframeRenderMaterial ``

Задать активное переопределение материала при отрисовке с вторичным каркасным представлением

Результат — `` void ``.

Категория — Dynamic Mesh Component.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInterface* `` | — | — |

`` /Script/GeometryFramework.BaseDynamicMeshComponent:SetOverrideSecondaryWireframeRenderMaterial ``

## `` BaseDynamicMeshComponent:SetOverrideWireframeRenderMaterial ``

Задать активное переопределение материала при отрисовке с каркасным представлением

Результат — `` void ``.

Категория — Dynamic Mesh Component.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInterface* `` | — | — |

`` /Script/GeometryFramework.BaseDynamicMeshComponent:SetOverrideWireframeRenderMaterial ``

## `` BaseDynamicMeshComponent:SetSecondaryBuffersVisibility ``

Показать или скрыть дополнительные буферы треугольников. Не аннулирует SceneProxy.

Результат — `` void ``.

Категория — Dynamic Mesh Component.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSetVisible `` | `` bool `` | — | — |

`` /Script/GeometryFramework.BaseDynamicMeshComponent:SetSecondaryBuffersVisibility ``

## `` BaseDynamicMeshComponent:SetSecondaryRenderMaterial ``

Установить активный вторичный материал при отрисовке.

Результат — `` void ``.

Категория — Dynamic Mesh Component.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInterface* `` | — | — |

`` /Script/GeometryFramework.BaseDynamicMeshComponent:SetSecondaryRenderMaterial ``

## `` BaseDynamicMeshComponent:SetShadowsEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Dynamic Mesh Component.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bEnabled `` | `` bool `` | — | — |

`` /Script/GeometryFramework.BaseDynamicMeshComponent:SetShadowsEnabled ``

## `` BaseDynamicMeshComponent:SetVertexColorSpaceTransformMode ``

Настроить активный режим преобразования пространства цвета

Результат — `` void ``.

Категория — Dynamic Mesh Component|Rendering.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewMode `` | `` EDynamicMeshVertexColorTransformMode `` | — | — |

`` /Script/GeometryFramework.BaseDynamicMeshComponent:SetVertexColorSpaceTransformMode ``

## `` BaseDynamicMeshComponent:SetViewModeOverridesEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Dynamic Mesh Component.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bEnabled `` | `` bool `` | — | — |

`` /Script/GeometryFramework.BaseDynamicMeshComponent:SetViewModeOverridesEnabled ``

## `` DynamicMesh:GetTriangleCount ``

@return количество треугольников в сетке

Результат — `` int32 ``.

Категория — Dynamic Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/GeometryFramework.DynamicMesh:GetTriangleCount ``

## `` DynamicMesh:IsEmpty ``

@return true, если у сетки нет треугольников

Результат — `` bool ``.

Категория — Dynamic Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/GeometryFramework.DynamicMesh:IsEmpty ``

## `` DynamicMesh:Reset ``

Очистка внутренней сетки до состояния пустой сетки.
При этом *не создаётся* новая сетка, поэтому существующие указатели/ссылки сетки остаются действительными

Результат — `` UDynamicMesh* ``.

Категория — Dynamic Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/GeometryFramework.DynamicMesh:Reset ``

## `` DynamicMesh:ResetToCube ``

Очистить внутреннюю сетку до куба 100×100×100 с основанием в начале координат.
Используется вместо Reset(), если изначально пустая сетка нежелательна (например, для компонента)

Результат — `` UDynamicMesh* ``.

Категория — Dynamic Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/GeometryFramework.DynamicMesh:ResetToCube ``

## `` DynamicMeshActor:AllocateComputeMesh ``

Запросить вычисление сетки из пула, в результате чего возвращается предварительно распределённая сетка или добавляется, а затем возвращается новая. Если пул отключён, назначается и возвращается новая UDynamicMesh.

Результат — `` UDynamicMesh* ``.

Категория — DynamicMeshActor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/GeometryFramework.DynamicMeshActor:AllocateComputeMesh ``

## `` DynamicMeshActor:FreeAllComputeMeshes ``

Разблокировать все вычислительные сетки, размещённые в пуле, а затем отвязать их от самого пула, чтобы от них можно было автоматически освободиться

Результат — `` void ``.

Категория — DynamicMeshActor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/GeometryFramework.DynamicMeshActor:FreeAllComputeMeshes ``

## `` DynamicMeshActor:GetComputeMeshPool ``

Получить доступ к пулу вычислительных сеток

Результат — `` UDynamicMeshPool* ``.

Категория — DynamicMeshActor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/GeometryFramework.DynamicMeshActor:GetComputeMeshPool ``

## `` DynamicMeshActor:GetDynamicMeshComponent ``

В метаданных движка назначение этой функции не описано.

Результат — `` UDynamicMeshComponent* ``.

Категория — DynamicMeshActor.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/GeometryFramework.DynamicMeshActor:GetDynamicMeshComponent ``

## `` DynamicMeshActor:ReleaseAllComputeMeshes ``

Разблокировать все вычислительные сетки, выделенные пулом

Результат — `` void ``.

Категория — DynamicMeshActor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/GeometryFramework.DynamicMeshActor:ReleaseAllComputeMeshes ``

## `` DynamicMeshActor:ReleaseComputeMesh ``

Выпустить вычислительную сетку обратно в пул

Результат — `` bool ``.

Категория — DynamicMeshActor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryFramework.DynamicMeshActor:ReleaseComputeMesh ``

## `` DynamicMeshComponent:AllowsGeometrySelection ``

@return Возможность интерактивного выбора элементов геометрии (треугольников, рёбер и т. д.) динамической сетки.

Результат — `` bool ``.

Категория — Dynamic Mesh Component.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/GeometryFramework.DynamicMeshComponent:AllowsGeometrySelection ``

## `` DynamicMeshComponent:ConfigureMaterialSet ``

Задаёт новый список материалов для сетки. Динамический компонент сетки не имеет
имён ячеек, поэтому размер набора материалов должен соответствовать числу
идентификаторов различных материалов в атрибуте MaterialID сетки
@param bDeleteExtraSlots Если true, ячейки материала сверх максимума NewMaterialSet.Num() удаляются

Результат — `` void ``.

Категория — Dynamic Mesh Component.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewMaterialSet `` | `` TArray<UMaterialInterface*> `` | out, reference, const | — |
| `` bDeleteExtraSlots `` | `` bool `` | — | `` true `` |

`` /Script/GeometryFramework.DynamicMeshComponent:ConfigureMaterialSet ``

## `` DynamicMeshComponent:EnableComplexAsSimpleCollision ``

вызывает SetComplexAsSimpleCollisionEnabled(true, true)

Результат — `` void ``.

Категория — Dynamic Mesh Component.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/GeometryFramework.DynamicMeshComponent:EnableComplexAsSimpleCollision ``

## `` DynamicMeshComponent:GetTangentsType ``

В метаданных движка назначение этой функции не описано.

Результат — `` EDynamicMeshComponentTangentsMode ``.

Категория — Dynamic Mesh Component.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/GeometryFramework.DynamicMeshComponent:GetTangentsType ``

## `` DynamicMeshComponent:GetTangentsTypePure ``

чистая версия GetTangentsType для использования в качестве метода получения ниже (методы получения должны быть BlueprintPure)

Результат — `` EDynamicMeshComponentTangentsMode ``.

Категория — Dynamic Mesh Component.

Флаги — Final, Native, Private, BlueprintCallable, BlueprintPure, Const.

`` /Script/GeometryFramework.DynamicMeshComponent:GetTangentsTypePure ``

## `` DynamicMeshComponent:NotifyMeshModified ``

Уведомить компонент о том, что его DynamicMesh была изменена извне. Это приведёт к тому, что все данные отрисовки
для компонента будут повторно созданы в следующем кадре (на внутреннем уровне прокси сцены полностью уничтожается и воссоздаётся заново).

Нужно использовать эту функцию, если была изменена триангуляция сетки, были изменены группы полигонов или
назначения материалов либо если была изменена топология нормали/UV-развёртки/цвета (т. е. появились новые разделённые вершины).
Если были изменены только значения атрибутов вершин (положение, нормали, UV-развёртки, цвета), можно использовать
функцию уведомления атрибутов вершин для ускоренного обновления.

Результат — `` void ``.

Категория — Dynamic Mesh Component|Rendering.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/GeometryFramework.DynamicMeshComponent:NotifyMeshModified ``

## `` DynamicMeshComponent:NotifyMeshVertexAttributesModified ``

Уведомить компонент о том, что значения атрибутов вершин его DynamicMesh были изменены извне. Это приведёт к обновлению буферов
вершин отрисовки. Этот путь обновления более эффективен по сравнению с выполнением полного уведомления об обновлении сетки.

@warning запрещено вызывать эту функцию, если (1) триангуляция сетки также была изменена, (2) MaterialID треугольника были изменены,
или (3) какая-либо топология наложения атрибута (нормаль, цвет, UV-развёртка) была изменена, т. е. разделённые вершины были добавлены/удалены.
Поведение такой функции в этих случаях является неопределённым, что может привести к сбою. Если не уверены, используйте уведомление об обновлении сетки.

Результат — `` void ``.

Категория — Dynamic Mesh Component|Rendering.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bPositions `` | `` bool `` | — | `` true `` |
| `` bNormals `` | `` bool `` | — | `` true `` |
| `` bUVs `` | `` bool `` | — | `` true `` |
| `` bColors `` | `` bool `` | — | `` true `` |

`` /Script/GeometryFramework.DynamicMeshComponent:NotifyMeshVertexAttributesModified ``

## `` DynamicMeshComponent:SetAllowsGeometrySelection ``

Включить/отключить интерактивный выбор геометрических элементов для этой сетки. Полезно для отключения выбора геометрических фигур на процедурно генерируемых сетках, для которых выбор часто бывает недопустимым.

@param bInAllowsGeometrySelection Возможность интерактивного выбора элементов геометрии (треугольников, рёбер и т. д.) динамической сетки.

Результат — `` void ``.

Категория — Dynamic Mesh Component.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInAllowsGeometrySelection `` | `` bool `` | — | — |

`` /Script/GeometryFramework.DynamicMeshComponent:SetAllowsGeometrySelection ``

## `` DynamicMeshComponent:SetComplexAsSimpleCollisionEnabled ``

Если bEnabled=true, устанавливается bEnableComplexCollision=true и CollisionType=CTF_UseComplexAsSimple
Если bEnabled=true, устанавливается bEnableComplexCollision=false и CollisionType=CTF_UseDefault
@param bImmediateUpdate если установлено значении true, вызывается UpdateCollision(true)

Результат — `` void ``.

Категория — Dynamic Mesh Component.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bEnabled `` | `` bool `` | — | — |
| `` bImmediateUpdate `` | `` bool `` | — | `` true `` |

`` /Script/GeometryFramework.DynamicMeshComponent:SetComplexAsSimpleCollisionEnabled ``

## `` DynamicMeshComponent:SetDeferredCollisionUpdatesEnabled ``

Задать значение bDeferCollisionUpdates, если используется, коллизия не рассчитывается заново автоматически каждый раз при изменении сетки.
@param Если это свойство имеет значение bImmediateUpdate true, то при bEnabled=false вызывается UpdateCollision(true) для принудительного перерасчёта коллизии

Результат — `` void ``.

Категория — Dynamic Mesh Component.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bEnabled `` | `` bool `` | — | — |
| `` bImmediateUpdate `` | `` bool `` | — | `` true `` |

`` /Script/GeometryFramework.DynamicMeshComponent:SetDeferredCollisionUpdatesEnabled ``

## `` DynamicMeshComponent:SetDynamicMesh ``

Заменить текущую UDynamicMesh на новую и передать право собственности на NewMesh этому компоненту.
Это можно использовать, например, для назначения UDynamicMesh, созданной с NewObject в переходном пакете этому компоненту.
@warning Если NewMesh принадлежит другому DynamicMeshComponent, или внешне используется им, может возникать ошибка GLEO при сериализации такого компонента.

Результат — `` void ``.

Категория — Dynamic Mesh Component.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewMesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryFramework.DynamicMeshComponent:SetDynamicMesh ``

## `` DynamicMeshComponent:SetTangentsType ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Dynamic Mesh Component.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewTangentsType `` | `` EDynamicMeshComponentTangentsMode `` | — | — |

`` /Script/GeometryFramework.DynamicMeshComponent:SetTangentsType ``

## `` DynamicMeshComponent:UpdateCollision ``

Принудительно обновить данные коллизии/физики для этого компонента.
@param bOnlyIfPending обновить только если запланировано обновление коллизии, например, изменён основной DynamicMesh, и включена опция bDeferCollisionUpdates

Результат — `` void ``.

Категория — Dynamic Mesh Component.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bOnlyIfPending `` | `` bool `` | — | `` true `` |

`` /Script/GeometryFramework.DynamicMeshComponent:UpdateCollision ``

## `` DynamicMeshComponent:ValidateMaterialSlots ``

Вычислить максимальный MaterialID для DynamicMesh и убедиться, что ячейки материалов совпадают.
Передать оба аргумента как false, чтобы выполнить проверку.
@param bCreateIfMissing Если true, добавлять дополнительные (пустые) ячейки материалов для соответствия макс. MaterialID
@param bDeleteExtraSlots Если true, удалять дополнительные ячейки материалов, превышающие макс. MaterialID
@return Возвращает true, если после выполнения этой функции количество ячеек материалов равно макс. MaterialID

Результат — `` bool ``.

Категория — Dynamic Mesh Component.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bCreateIfMissing `` | `` bool `` | — | `` true `` |
| `` bDeleteExtraSlots `` | `` bool `` | — | `` true `` |

`` /Script/GeometryFramework.DynamicMeshComponent:ValidateMaterialSlots ``

## `` DynamicMeshPool:FreeAllMeshes ``

Освободить все GeneratedMeshes с возвратом в пул и разрешить очистить занимаемую ими память

Результат — `` void ``.

Категория — Dynamic Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/GeometryFramework.DynamicMeshPool:FreeAllMeshes ``

## `` DynamicMeshPool:RequestMesh ``

@return доступную UDynamicMesh из пула (или назначает новую сетку)

Результат — `` UDynamicMesh* ``.

Категория — Dynamic Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/GeometryFramework.DynamicMeshPool:RequestMesh ``

## `` DynamicMeshPool:ReturnAllMeshes ``

Выпустить все сетки GeneratedMesh обратно в пул

Результат — `` void ``.

Категория — Dynamic Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/GeometryFramework.DynamicMeshPool:ReturnAllMeshes ``

## `` DynamicMeshPool:ReturnMesh ``

Выпустить UDynamicMesh, возвращённую функцией RequestMesh(), обратно в пул

Результат — `` void ``.

Категория — Dynamic Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryFramework.DynamicMeshPool:ReturnMesh ``

## `` DynamicMeshProcessorBlueprint:ProcessDynamicMesh ``

Применяет некоторую обработку для изменения входной сетки
@param TargetMesh Сетка для обновления (на месте)
@param bFailed Устанавливается true, чтобы сообщить, что обработка не удалась

Результат — `` void ``.

Категория — MeshProcessor.

Флаги — RequiredAPI, Event, Public, HasOutParms, BlueprintCallable, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` bFailed `` | `` bool `` | out | — |

`` /Script/GeometryFramework.DynamicMeshProcessorBlueprint:ProcessDynamicMesh ``

## `` OnDynamicMeshModifiedBP__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryFramework.OnDynamicMeshModifiedBP__DelegateSignature ``

