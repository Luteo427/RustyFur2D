# ModelingComponents

[Все модули](README.md)

## `` CreateMeshObjectTypeProperties:GetCurrentCreateMeshType ``

Преобразование текущего выбора OutputType в тип, который может быть передан в UModelingObjectsCreationAPI

Результат — `` ECreateObjectTypeHint ``.

Флаги — Final, RequiredAPI, Native, Public, Const.

`` /Script/ModelingComponents.CreateMeshObjectTypeProperties:GetCurrentCreateMeshType ``

## `` CreateMeshObjectTypeProperties:GetOutputTypeNamesFunc ``

Эта функция возвращает список, который отображается для выбора OutputType

Результат — `` TArray<FString> ``.

Флаги — Final, RequiredAPI, Native, Public.

`` /Script/ModelingComponents.CreateMeshObjectTypeProperties:GetOutputTypeNamesFunc ``

## `` CreateMeshObjectTypeProperties:ShouldShowPropertySet ``

@return "true", если нам необходимо отобразить это свойство, установленное для инструмента, т. е. есть ли настройки, которые пользователь может изменить ("false", если возможен только один тип вывода, который не имеет настроек)

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public, Const.

`` /Script/ModelingComponents.CreateMeshObjectTypeProperties:ShouldShowPropertySet ``

## `` LineSetComponent:AddLines ``

Добавьте линии, которые будут отрисовываться, с помощью этого компонента.

Результат — `` int32 ``.

Категория — Line Set.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStart `` | `` TArray<FVector> `` | out, reference, const | — |
| `` InEnd `` | `` TArray<FVector> `` | out, reference, const | — |
| `` InColor `` | `` FColor `` | out, reference, const | `` (R=0,G=0,B=0,A=255) `` |
| `` InThickness `` | `` float `` | const | `` 1.000000 `` |
| `` InDepthBias `` | `` float `` | const | `` 0.000000 `` |

`` /Script/ModelingComponents.LineSetComponent:AddLines ``

## `` LineSetComponent:Clear ``

Очистить набор линий

Результат — `` void ``.

Категория — Line Set.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ModelingComponents.LineSetComponent:Clear ``

## `` LineSetComponent:SetLineMaterial ``

Указать материал, обрабатывающий линии

Результат — `` void ``.

Категория — Line Set.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLineMaterial `` | `` UMaterialInterface* `` | — | — |

`` /Script/ModelingComponents.LineSetComponent:SetLineMaterial ``

## `` MeshTopologySelectionMechanicProperties:InvertSelection ``

Инвертировать выделенную область. Если выделенная область пуста, получается тот же эффект, что и для значения "Выбрать все", и аналогично зависит от фильтра выделения.

Результат — `` void ``.

Категория — SelectionActions.

Флаги — Final, RequiredAPI, Native, Public.

`` /Script/ModelingComponents.MeshTopologySelectionMechanicProperties:InvertSelection ``

## `` MeshTopologySelectionMechanicProperties:SelectAll ``

Выбрать все элементы. Зависит от фильтра выбора, если вершины являются предпочтительными по сравнению с краями граней.

Результат — `` void ``.

Категория — SelectionActions.

Флаги — Final, RequiredAPI, Native, Public.

`` /Script/ModelingComponents.MeshTopologySelectionMechanicProperties:SelectAll ``

## `` ModelingObjectsCreationAPI:CreateMaterialObject ``

Создать новый объект материала, используя данные из CreateMaterialParams
@return Возвращает структуру данных результатов, содержащую код результата и информацию о новых созданных объектах

Результат — `` FCreateMaterialObjectResult ``.

Категория — Modeling Objects.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CreateMaterialParams `` | `` FCreateMaterialObjectParams `` | out, reference, const | — |

`` /Script/ModelingComponents.ModelingObjectsCreationAPI:CreateMaterialObject ``

## `` ModelingObjectsCreationAPI:CreateMeshObject ``

Создать новый объект сетки, используя данные из CreateMeshParams
@return возвращает структуру данных результатов, содержащую код результата и информацию о новых созданных объектах

Результат — `` FCreateMeshObjectResult ``.

Категория — Modeling Objects.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CreateMeshParams `` | `` FCreateMeshObjectParams `` | out, reference, const | — |

`` /Script/ModelingComponents.ModelingObjectsCreationAPI:CreateMeshObject ``

## `` ModelingObjectsCreationAPI:CreateNewActor ``

Создать новый объект материала, используя данные из CreateMaterialParams
@return структура данных результатов, содержащая код результата и информацию о любых новых созданных объектах

Результат — `` FCreateActorResult ``.

Категория — Modeling Objects.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CreateActorParams `` | `` FCreateActorParams `` | out, reference, const | — |

`` /Script/ModelingComponents.ModelingObjectsCreationAPI:CreateNewActor ``

## `` ModelingObjectsCreationAPI:CreateNewComponentOnActor ``

Создаёт новый компонент указанного актора запрошенного класса.
@return Возвращает структуру данных результатов, содержащую код результата и информацию о созданном компоненте.

Результат — `` FCreateComponentResult ``.

Категория — Modeling Objects.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CreateComponentParams `` | `` FCreateComponentParams `` | out, reference, const | — |

`` /Script/ModelingComponents.ModelingObjectsCreationAPI:CreateNewComponentOnActor ``

## `` ModelingObjectsCreationAPI:CreateTextureObject ``

Создать новый объект текстуры, используя данные из CreateTexParams
@return возвращает структуру данных результатов, содержащую код результата и информацию о новых созданных объектах

Результат — `` FCreateTextureObjectResult ``.

Категория — Modeling Objects.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CreateTexParams `` | `` FCreateTextureObjectParams `` | out, reference, const | — |

`` /Script/ModelingComponents.ModelingObjectsCreationAPI:CreateTextureObject ``

## `` OctreeDynamicMeshComponent:SetDynamicMesh ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — DynamicMesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewMesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/ModelingComponents.OctreeDynamicMeshComponent:SetDynamicMesh ``

## `` PointSetComponent:AddPoints ``

Добавьте точки, которые будут отрисовываться с помощью этого компонента.
@return Возвращает количество добавленных точек.

Результат — `` int32 ``.

Категория — Point Set.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Positions `` | `` TArray<FVector> `` | out, reference, const | — |
| `` InColor `` | `` FColor `` | out, reference, const | `` (R=0,G=0,B=0,A=255) `` |
| `` InSize `` | `` float `` | const | `` 2.000000 `` |
| `` InDepthBias `` | `` float `` | const | `` 0.000000 `` |

`` /Script/ModelingComponents.PointSetComponent:AddPoints ``

## `` PointSetComponent:Clear ``

Очистить все примитивы

Результат — `` void ``.

Категория — Point Set.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ModelingComponents.PointSetComponent:Clear ``

## `` PointSetComponent:SetPointMaterial ``

Указать материал, который обрабатывает точки

Результат — `` void ``.

Категория — Point Set.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointMaterial `` | `` UMaterialInterface* `` | — | — |

`` /Script/ModelingComponents.PointSetComponent:SetPointMaterial ``

## `` PolygonSelectionMechanicProperties:ConvertToBorder ``

Преобразует текущий выбор в выбор граничных вершин/углов.

Результат — `` void ``.

Категория — SelectionActions.

Флаги — Final, RequiredAPI, Native, Public.

`` /Script/ModelingComponents.PolygonSelectionMechanicProperties:ConvertToBorder ``

## `` PolygonSelectionMechanicProperties:FloodSelection ``

Расширяет выделение, чтобы охватить связанные компоненты.

Результат — `` void ``.

Категория — SelectionActions.

Флаги — Final, RequiredAPI, Native, Public.

`` /Script/ModelingComponents.PolygonSelectionMechanicProperties:FloodSelection ``

## `` PolygonSelectionMechanicProperties:GrowSelection ``

Увеличить текущее выделение. Если выбор пуст, ничего не происходит

Результат — `` void ``.

Категория — SelectionActions.

Флаги — Final, RequiredAPI, Native, Public.

`` /Script/ModelingComponents.PolygonSelectionMechanicProperties:GrowSelection ``

## `` PolygonSelectionMechanicProperties:ShrinkSelection ``

Уменьшить текущее выделение. Если выбор пуст, ничего не происходит

Результат — `` void ``.

Категория — SelectionActions.

Флаги — Final, RequiredAPI, Native, Public.

`` /Script/ModelingComponents.PolygonSelectionMechanicProperties:ShrinkSelection ``

## `` PolygroupLayersProperties:GetGroupLayersFunc ``

Предоставляет набор доступных слоёв групп

Результат — `` TArray<FString> ``.

Флаги — Final, Native, Public.

`` /Script/ModelingComponents.PolygroupLayersProperties:GetGroupLayersFunc ``

## `` PreviewGeometry:AddLineSet ``

Создать новый набор строк с заданным LineSetIdentifier и вернуть его

Результат — `` ULineSetComponent* ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LineSetIdentifier `` | `` FString `` | — | — |

`` /Script/ModelingComponents.PreviewGeometry:AddLineSet ``

## `` PreviewGeometry:AddPointSet ``

Создать новый набор точек с заданным PointSetIdentifier и вернуть его

Результат — `` UPointSetComponent* ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PointSetIdentifier `` | `` FString `` | — | — |

`` /Script/ModelingComponents.PreviewGeometry:AddPointSet ``

## `` PreviewGeometry:AddTriangleSet ``

Создать новый набор треугольников с заданным идентификатором TriangleSetIdentifier и вернуть его

Результат — `` UTriangleSetComponent* ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TriangleSetIdentifier `` | `` FString `` | — | — |

`` /Script/ModelingComponents.PreviewGeometry:AddTriangleSet ``

## `` PreviewGeometry:CreateInWorld ``

Создать сетку предпросмотра в мире с заданным преобразованием

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` World `` | `` UWorld* `` | — | — |
| `` WithTransform `` | `` FTransform `` | out, reference, const | — |

`` /Script/ModelingComponents.PreviewGeometry:CreateInWorld ``

## `` PreviewGeometry:Disconnect ``

Удалить и уничтожить сетку предпросмотра

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public.

`` /Script/ModelingComponents.PreviewGeometry:Disconnect ``

## `` PreviewGeometry:FindLineSet ``

@return LineSetComponent с заданным LineSetIdentifier, или nullptr при отсутствии

Результат — `` ULineSetComponent* ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LineSetIdentifier `` | `` FString `` | — | — |

`` /Script/ModelingComponents.PreviewGeometry:FindLineSet ``

## `` PreviewGeometry:FindPointSet ``

@return PointSetComponent с заданным PointSetIdentifier, или nullptr при отсутствии

Результат — `` UPointSetComponent* ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PointSetIdentifier `` | `` FString `` | — | — |

`` /Script/ModelingComponents.PreviewGeometry:FindPointSet ``

## `` PreviewGeometry:FindTriangleSet ``

@return TriangleSetComponent с заданным TriangleSetIdentifier, либо nullptr, если компонент не найден

Результат — `` UTriangleSetComponent* ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TriangleSetIdentifier `` | `` FString `` | — | — |

`` /Script/ModelingComponents.PreviewGeometry:FindTriangleSet ``

## `` PreviewGeometry:GetActor ``

@return актор геометрии предпросмотра, созданный этим классом

Результат — `` APreviewGeometryActor* ``.

Флаги — Final, Native, Public, Const.

`` /Script/ModelingComponents.PreviewGeometry:GetActor ``

## `` PreviewGeometry:RemoveAllLineSets ``

Удалить все LineSetComponents
@param bDestroy при значении true регистрация компонентов будет отменена, и они будут уничтожены.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bDestroy `` | `` bool `` | — | — |

`` /Script/ModelingComponents.PreviewGeometry:RemoveAllLineSets ``

## `` PreviewGeometry:RemoveAllPointSets ``

Удалить все PointSetComponents
@param bDestroy при значении true регистрация компонентов будет отменена, и они будут уничтожены.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bDestroy `` | `` bool `` | — | — |

`` /Script/ModelingComponents.PreviewGeometry:RemoveAllPointSets ``

## `` PreviewGeometry:RemoveAllTriangleSets ``

Удалить все TriangleSetComponents
@param bDestroy Если true, регистрация компонентов будет отменена, и они будут уничтожены.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bDestroy `` | `` bool `` | — | — |

`` /Script/ModelingComponents.PreviewGeometry:RemoveAllTriangleSets ``

## `` PreviewGeometry:RemoveLineSet ``

Удалить LineSetComponent с заданным LineSetIdentifier
@param bDestroy при значении true регистрация компонента будет отменена, и он будет уничтожен.
@return true, если LineSetComponent был обнаружен и удалён

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LineSetIdentifier `` | `` FString `` | — | — |
| `` bDestroy `` | `` bool `` | — | — |

`` /Script/ModelingComponents.PreviewGeometry:RemoveLineSet ``

## `` PreviewGeometry:RemovePointSet ``

Удалить PointSetComponent с заданным PointSetIdentifier
@param bDestroy при значении true регистрация компонента будет отменена, и он будет уничтожен.
@return true, если PointSetComponent был обнаружен и удалён

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PointSetIdentifier `` | `` FString `` | — | — |
| `` bDestroy `` | `` bool `` | — | — |

`` /Script/ModelingComponents.PreviewGeometry:RemovePointSet ``

## `` PreviewGeometry:RemoveTriangleSet ``

Удалить TriangleSetComponent с заданным TriangleSetIdentifier
@param bDestroy Если true, регистрация компонента будет отменена, и он будет уничтожен.
@return true, если TriangleSetComponent был обнаружен и удалён

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TriangleSetIdentifier `` | `` FString `` | — | — |
| `` bDestroy `` | `` bool `` | — | — |

`` /Script/ModelingComponents.PreviewGeometry:RemoveTriangleSet ``

## `` PreviewGeometry:SetAllLineSetsMaterial ``

Настроить материал всех LineSetComponents

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInterface* `` | — | — |

`` /Script/ModelingComponents.PreviewGeometry:SetAllLineSetsMaterial ``

## `` PreviewGeometry:SetAllPointSetsMaterial ``

Настроить материал всех PointSetComponents

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInterface* `` | — | — |

`` /Script/ModelingComponents.PreviewGeometry:SetAllPointSetsMaterial ``

## `` PreviewGeometry:SetLineSetMaterial ``

Настроить материал LineSetComponent с заданным LineSetIdentifier
@return true, если LineSetComponent был обнаружен и обновлён

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LineSetIdentifier `` | `` FString `` | — | — |
| `` NewMaterial `` | `` UMaterialInterface* `` | — | — |

`` /Script/ModelingComponents.PreviewGeometry:SetLineSetMaterial ``

## `` PreviewGeometry:SetLineSetVisibility ``

Настроить видимость LineSetComponent с заданным LineSetIdentifier
@return true, если LineSetComponent был обнаружен и обновлён

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LineSetIdentifier `` | `` FString `` | — | — |
| `` bVisible `` | `` bool `` | — | — |

`` /Script/ModelingComponents.PreviewGeometry:SetLineSetVisibility ``

## `` PreviewGeometry:SetPointSetMaterial ``

Настроить материал PointSetComponent с заданным PointSetIdentifier
@return true, если PointSetComponent был обнаружен и обновлён

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PointSetIdentifier `` | `` FString `` | — | — |
| `` NewMaterial `` | `` UMaterialInterface* `` | — | — |

`` /Script/ModelingComponents.PreviewGeometry:SetPointSetMaterial ``

## `` PreviewGeometry:SetPointSetVisibility ``

Настроить видимость PointSetComponent с заданным PointSetIdentifier
@return true, если PointSetComponent был обнаружен и обновлён

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PointSetIdentifier `` | `` FString `` | — | — |
| `` bVisible `` | `` bool `` | — | — |

`` /Script/ModelingComponents.PreviewGeometry:SetPointSetVisibility ``

## `` WeightMapSetProperties:GetWeightMapsFunc ``

эта функция вызывается, чтобы предоставить набор доступных карт весов

Результат — `` TArray<FString> ``.

Флаги — Final, RequiredAPI, Native, Public.

`` /Script/ModelingComponents.WeightMapSetProperties:GetWeightMapsFunc ``

