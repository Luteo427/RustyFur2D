# MeshDescription

[Все модули](README.md)

## `` MeshDescriptionBase:ComputePolygonTriangulation ``

Создаёт треугольники и внутренние рёбра для указанного полигона

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonID `` | `` FPolygonID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:ComputePolygonTriangulation ``

## `` MeshDescriptionBase:CreateEdge ``

Добавляет новое ребро к сетке и возвращает его идентификатор

Результат — `` FEdgeID ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexID0 `` | `` FVertexID `` | — | — |
| `` VertexID1 `` | `` FVertexID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:CreateEdge ``

## `` MeshDescriptionBase:CreateEdgeWithID ``

Добавить новый край к сетке с данным идентификатором

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EdgeID `` | `` FEdgeID `` | — | — |
| `` VertexID0 `` | `` FVertexID `` | — | — |
| `` VertexID1 `` | `` FVertexID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:CreateEdgeWithID ``

## `` MeshDescriptionBase:CreatePolygon ``

Добавляет новый полигон к сетке и возвращает его идентификатор. При этом также создаются недостающие ребра и все составные треугольники.

Результат — `` FPolygonID ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonGroupID `` | `` FPolygonGroupID `` | — | — |
| `` VertexInstanceIDs `` | `` TArray<FVertexInstanceID> `` | out | — |
| `` NewEdgeIDs `` | `` TArray<FEdgeID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:CreatePolygon ``

## `` MeshDescriptionBase:CreatePolygonGroup ``

Добавляет новую группу полигонов к сетке и возвращает её идентификатор

Результат — `` FPolygonGroupID ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MeshDescription.MeshDescriptionBase:CreatePolygonGroup ``

## `` MeshDescriptionBase:CreatePolygonGroupWithID ``

Добавить новую группу полигонов к сетке с данным идентификатором

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonGroupID `` | `` FPolygonGroupID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:CreatePolygonGroupWithID ``

## `` MeshDescriptionBase:CreatePolygonWithID ``

Добавляет в сетку новый многоугольник с заданным идентификатором. При этом также создаются недостающие ребра и все составные треугольники.

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonID `` | `` FPolygonID `` | — | — |
| `` PolygonGroupID `` | `` FPolygonGroupID `` | — | — |
| `` VertexInstanceIDs `` | `` TArray<FVertexInstanceID> `` | out | — |
| `` NewEdgeIDs `` | `` TArray<FEdgeID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:CreatePolygonWithID ``

## `` MeshDescriptionBase:CreateTriangle ``

Добавляет новый треугольник к сетке и возвращает его идентификатор. При этом также создаются охватывающий полигон и недостающие ребра.

Результат — `` FTriangleID ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonGroupID `` | `` FPolygonGroupID `` | — | — |
| `` VertexInstanceIDs `` | `` TArray<FVertexInstanceID> `` | out, reference, const | — |
| `` NewEdgeIDs `` | `` TArray<FEdgeID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:CreateTriangle ``

## `` MeshDescriptionBase:CreateTriangleWithID ``

Добавляет в сетку новый треугольник с заданным идентификатором. При этом также создаются охватывающий многоугольник и недостающие ребра.

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TriangleID `` | `` FTriangleID `` | — | — |
| `` PolygonGroupID `` | `` FPolygonGroupID `` | — | — |
| `` VertexInstanceIDs `` | `` TArray<FVertexInstanceID> `` | out, reference, const | — |
| `` NewEdgeIDs `` | `` TArray<FEdgeID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:CreateTriangleWithID ``

## `` MeshDescriptionBase:CreateVertex ``

Добавляет новую вершину к сетке и возвращает её идентификатор

Результат — `` FVertexID ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MeshDescription.MeshDescriptionBase:CreateVertex ``

## `` MeshDescriptionBase:CreateVertexInstance ``

Добавляет новый экземпляр вершины к сетке и возвращает его идентификатор

Результат — `` FVertexInstanceID ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexID `` | `` FVertexID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:CreateVertexInstance ``

## `` MeshDescriptionBase:CreateVertexInstanceWithID ``

Добавляет новый экземпляр вершины к сетке с заданным идентификатором

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexInstanceID `` | `` FVertexInstanceID `` | — | — |
| `` VertexID `` | `` FVertexID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:CreateVertexInstanceWithID ``

## `` MeshDescriptionBase:CreateVertexWithID ``

Добавляет новую вершину к сетке с заданным идентификатором

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexID `` | `` FVertexID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:CreateVertexWithID ``

## `` MeshDescriptionBase:DeleteEdge ``

Удаляет ребро из сетки

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EdgeID `` | `` FEdgeID `` | — | — |
| `` OrphanedVertices `` | `` TArray<FVertexID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:DeleteEdge ``

## `` MeshDescriptionBase:DeletePolygon ``

Удаляет многоугольник из сетки

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonID `` | `` FPolygonID `` | — | — |
| `` OrphanedEdges `` | `` TArray<FEdgeID> `` | out | — |
| `` OrphanedVertexInstances `` | `` TArray<FVertexInstanceID> `` | out | — |
| `` OrphanedPolygonGroups `` | `` TArray<FPolygonGroupID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:DeletePolygon ``

## `` MeshDescriptionBase:DeletePolygonGroup ``

Удаляет группу многоугольников из сетки

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonGroupID `` | `` FPolygonGroupID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:DeletePolygonGroup ``

## `` MeshDescriptionBase:DeleteTriangle ``

Удаляет треугольник из сетки

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TriangleID `` | `` FTriangleID `` | — | — |
| `` OrphanedEdges `` | `` TArray<FEdgeID> `` | out | — |
| `` OrphanedVertexInstances `` | `` TArray<FVertexInstanceID> `` | out | — |
| `` OrphanedPolygonGroupsPtr `` | `` TArray<FPolygonGroupID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:DeleteTriangle ``

## `` MeshDescriptionBase:DeleteVertex ``

Удаляет вершину из сетки

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexID `` | `` FVertexID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:DeleteVertex ``

## `` MeshDescriptionBase:DeleteVertexInstance ``

Удаляет экземпляр вершины из сетки

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexInstanceID `` | `` FVertexInstanceID `` | — | — |
| `` OrphanedVertices `` | `` TArray<FVertexID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:DeleteVertexInstance ``

## `` MeshDescriptionBase:Empty ``

Очистить описание сетки

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MeshDescription.MeshDescriptionBase:Empty ``

## `` MeshDescriptionBase:GetEdgeConnectedPolygons ``

Возвращает полигоны, связанные с этим ребром

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EdgeID `` | `` FEdgeID `` | — | — |
| `` OutConnectedPolygonIDs `` | `` TArray<FPolygonID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetEdgeConnectedPolygons ``

## `` MeshDescriptionBase:GetEdgeConnectedTriangles ``

Возвращает ссылку на массив идентификаторов треугольников, связанных с этим ребром

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EdgeID `` | `` FEdgeID `` | — | — |
| `` OutConnectedTriangleIDs `` | `` TArray<FTriangleID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetEdgeConnectedTriangles ``

## `` MeshDescriptionBase:GetEdgeCount ``

Возвращает количество рёбер

Результат — `` int32 ``.

Категория — MeshDescription.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MeshDescription.MeshDescriptionBase:GetEdgeCount ``

## `` MeshDescriptionBase:GetEdgeVertex ``

Возвращает идентификатор вершины, соответствующий одной из конечных точек ребра

Результат — `` FVertexID ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EdgeID `` | `` FEdgeID `` | — | — |
| `` VertexNumber `` | `` int32 `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetEdgeVertex ``

## `` MeshDescriptionBase:GetEdgeVertices ``

Возвращает идентификаторы пары вершин, определяющих ребро

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EdgeID `` | `` FEdgeID `` | const | — |
| `` OutVertexIDs `` | `` TArray<FVertexID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetEdgeVertices ``

## `` MeshDescriptionBase:GetNumEdgeConnectedPolygons ``

Возвращает количество полигонов, связанных с этим ребром

Результат — `` int32 ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EdgeID `` | `` FEdgeID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetNumEdgeConnectedPolygons ``

## `` MeshDescriptionBase:GetNumEdgeConnectedTriangles ``

Возвращает количество треугольников, связанных с этим ребром

Результат — `` int32 ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EdgeID `` | `` FEdgeID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetNumEdgeConnectedTriangles ``

## `` MeshDescriptionBase:GetNumPolygonGroupPolygons ``

Возвращает количество полигонов в этой группе полигонов

Результат — `` int32 ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonGroupID `` | `` FPolygonGroupID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetNumPolygonGroupPolygons ``

## `` MeshDescriptionBase:GetNumPolygonInternalEdges ``

Возвращает количество внутренних рёбер в этой группе полигонов

Результат — `` int32 ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonID `` | `` FPolygonID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetNumPolygonInternalEdges ``

## `` MeshDescriptionBase:GetNumPolygonTriangles ``

Вернуть количество треугольников, составляющих этот полигон

Результат — `` int32 ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonID `` | `` FPolygonID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetNumPolygonTriangles ``

## `` MeshDescriptionBase:GetNumPolygonVertices ``

Возвращает количество вершин данного полигона

Результат — `` int32 ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonID `` | `` FPolygonID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetNumPolygonVertices ``

## `` MeshDescriptionBase:GetNumVertexConnectedEdges ``

Возвращает количество рёбер, связанных с этой вершиной

Результат — `` int32 ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexID `` | `` FVertexID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetNumVertexConnectedEdges ``

## `` MeshDescriptionBase:GetNumVertexConnectedPolygons ``

Возвращает количество полигонов, связанных с этой вершиной

Результат — `` int32 ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexID `` | `` FVertexID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetNumVertexConnectedPolygons ``

## `` MeshDescriptionBase:GetNumVertexConnectedTriangles ``

Возвращает количество треугольников, связанных с этой вершиной

Результат — `` int32 ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexID `` | `` FVertexID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetNumVertexConnectedTriangles ``

## `` MeshDescriptionBase:GetNumVertexInstanceConnectedPolygons ``

Возвращает количество полигонов, связанных с этим экземпляром вершины.

Результат — `` int32 ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexInstanceID `` | `` FVertexInstanceID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetNumVertexInstanceConnectedPolygons ``

## `` MeshDescriptionBase:GetNumVertexInstanceConnectedTriangles ``

Возвращает количество треугольников, связанных с этим экземпляром вершины

Результат — `` int32 ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexInstanceID `` | `` FVertexInstanceID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetNumVertexInstanceConnectedTriangles ``

## `` MeshDescriptionBase:GetNumVertexVertexInstances ``

Возвращает количество экземпляров вершины, созданных из этой вершины

Результат — `` int32 ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexID `` | `` FVertexID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetNumVertexVertexInstances ``

## `` MeshDescriptionBase:GetPolygonAdjacentPolygons ``

Заполняет переданный массив прилегающими полигонами

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonID `` | `` FPolygonID `` | — | — |
| `` OutPolygonIDs `` | `` TArray<FPolygonID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetPolygonAdjacentPolygons ``

## `` MeshDescriptionBase:GetPolygonCount ``

Возвращает количество полигонов

Результат — `` int32 ``.

Категория — MeshDescription.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MeshDescription.MeshDescriptionBase:GetPolygonCount ``

## `` MeshDescriptionBase:GetPolygonGroupCount ``

Возвращает количество групп полигонов

Результат — `` int32 ``.

Категория — MeshDescription.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MeshDescription.MeshDescriptionBase:GetPolygonGroupCount ``

## `` MeshDescriptionBase:GetPolygonGroupPolygons ``

Возвращает полигоны, связанные с данной группой полигонов

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonGroupID `` | `` FPolygonGroupID `` | — | — |
| `` OutPolygonIDs `` | `` TArray<FPolygonID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetPolygonGroupPolygons ``

## `` MeshDescriptionBase:GetPolygonInternalEdges ``

Заполнить предоставленный массив списком внутренних рёбер полигона (которые разделяют
          составные треугольники).

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonID `` | `` FPolygonID `` | — | — |
| `` OutEdgeIDs `` | `` TArray<FEdgeID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetPolygonInternalEdges ``

## `` MeshDescriptionBase:GetPolygonPerimeterEdges ``

Возвращает рёбра, образующие периметр полигона

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonID `` | `` FPolygonID `` | — | — |
| `` OutEdgeIDs `` | `` TArray<FEdgeID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetPolygonPerimeterEdges ``

## `` MeshDescriptionBase:GetPolygonPolygonGroup ``

Вернуть группу полигонов, связанную с полигоном

Результат — `` FPolygonGroupID ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonID `` | `` FPolygonID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetPolygonPolygonGroup ``

## `` MeshDescriptionBase:GetPolygonTriangles ``

Вернуть ссылку на массив идентификаторов треугольников, составляющих этот полигон

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonID `` | `` FPolygonID `` | — | — |
| `` OutTriangleIDs `` | `` TArray<FTriangleID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetPolygonTriangles ``

## `` MeshDescriptionBase:GetPolygonVertexInstances ``

Возвращает ссылку на массив идентификаторов VertexInstance, образующих периметр этого полигона

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonID `` | `` FPolygonID `` | — | — |
| `` OutVertexInstanceIDs `` | `` TArray<FVertexInstanceID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetPolygonVertexInstances ``

## `` MeshDescriptionBase:GetPolygonVertices ``

Возвращает вершины, образующие периметр полигона

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonID `` | `` FPolygonID `` | — | — |
| `` OutVertexIDs `` | `` TArray<FVertexID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetPolygonVertices ``

## `` MeshDescriptionBase:GetTriangleAdjacentTriangles ``

Возвращает треугольники, соседние с этим

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TriangleID `` | `` FTriangleID `` | — | — |
| `` OutTriangleIDs `` | `` TArray<FTriangleID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetTriangleAdjacentTriangles ``

## `` MeshDescriptionBase:GetTriangleCount ``

Возвращает количество треугольников

Результат — `` int32 ``.

Категория — MeshDescription.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MeshDescription.MeshDescriptionBase:GetTriangleCount ``

## `` MeshDescriptionBase:GetTriangleEdges ``

Возвращает рёбра, определяющие этот треугольник

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TriangleID `` | `` FTriangleID `` | — | — |
| `` OutEdgeIDs `` | `` TArray<FEdgeID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetTriangleEdges ``

## `` MeshDescriptionBase:GetTrianglePolygon ``

Получить полигон, содержащий этот треугольник

Результат — `` FPolygonID ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TriangleID `` | `` FTriangleID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetTrianglePolygon ``

## `` MeshDescriptionBase:GetTrianglePolygonGroup ``

Получить группу полигонов, содержащую этот треугольник

Результат — `` FPolygonGroupID ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TriangleID `` | `` FTriangleID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetTrianglePolygonGroup ``

## `` MeshDescriptionBase:GetTriangleVertexInstance ``

Получить указанный экземпляр вершины по индексу

Результат — `` FVertexInstanceID ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TriangleID `` | `` FTriangleID `` | — | — |
| `` Index `` | `` int32 `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetTriangleVertexInstance ``

## `` MeshDescriptionBase:GetTriangleVertexInstances ``

Получает экземпляры вершины, определяющие данный треугольник

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TriangleID `` | `` FTriangleID `` | — | — |
| `` OutVertexInstanceIDs `` | `` TArray<FVertexInstanceID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetTriangleVertexInstances ``

## `` MeshDescriptionBase:GetTriangleVertices ``

Возвращает вершины, определяющие данный треугольник

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TriangleID `` | `` FTriangleID `` | — | — |
| `` OutVertexIDs `` | `` TArray<FVertexID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetTriangleVertices ``

## `` MeshDescriptionBase:GetVertexAdjacentVertices ``

Возвращает вершины, смежные с данной вершиной

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexID `` | `` FVertexID `` | — | — |
| `` OutAdjacentVertexIDs `` | `` TArray<FVertexID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetVertexAdjacentVertices ``

## `` MeshDescriptionBase:GetVertexConnectedEdges ``

Возвращает ссылку на массив идентификаторов ребёр, связанных с этой вершиной

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexID `` | `` FVertexID `` | — | — |
| `` OutEdgeIDs `` | `` TArray<FEdgeID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetVertexConnectedEdges ``

## `` MeshDescriptionBase:GetVertexConnectedPolygons ``

Возвращает полигоны, связанные с этой вершиной

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexID `` | `` FVertexID `` | — | — |
| `` OutConnectedPolygonIDs `` | `` TArray<FPolygonID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetVertexConnectedPolygons ``

## `` MeshDescriptionBase:GetVertexConnectedTriangles ``

Возвращает треугольники, связанные с этой вершиной

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexID `` | `` FVertexID `` | — | — |
| `` OutConnectedTriangleIDs `` | `` TArray<FTriangleID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetVertexConnectedTriangles ``

## `` MeshDescriptionBase:GetVertexCount ``

Возвращает количество вершин

Результат — `` int32 ``.

Категория — MeshDescription.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MeshDescription.MeshDescriptionBase:GetVertexCount ``

## `` MeshDescriptionBase:GetVertexInstanceConnectedPolygons ``

Возвращает полигоны, связанные с этим экземпляром вершины

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexInstanceID `` | `` FVertexInstanceID `` | — | — |
| `` OutConnectedPolygonIDs `` | `` TArray<FPolygonID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetVertexInstanceConnectedPolygons ``

## `` MeshDescriptionBase:GetVertexInstanceConnectedTriangles ``

Возвращает ссылку на массив идентификаторов треугольников, связанных с этим экземпляром вершины

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexInstanceID `` | `` FVertexInstanceID `` | — | — |
| `` OutConnectedTriangleIDs `` | `` TArray<FTriangleID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetVertexInstanceConnectedTriangles ``

## `` MeshDescriptionBase:GetVertexInstanceCount ``

Возвращает количество экземпляров вершин

Результат — `` int32 ``.

Категория — MeshDescription.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MeshDescription.MeshDescriptionBase:GetVertexInstanceCount ``

## `` MeshDescriptionBase:GetVertexInstanceForPolygonVertex ``

Возвращает экземпляр вершины, соответствующий заданной вершине на заданном многоугольнике, либо INDEX_NONE

Результат — `` FVertexInstanceID ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonID `` | `` FPolygonID `` | — | — |
| `` VertexID `` | `` FVertexID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetVertexInstanceForPolygonVertex ``

## `` MeshDescriptionBase:GetVertexInstanceForTriangleVertex ``

Возвращает экземпляр вершины, соответствующий заданной вершине на заданном треугольнике, либо INDEX_NONE

Результат — `` FVertexInstanceID ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TriangleID `` | `` FTriangleID `` | — | — |
| `` VertexID `` | `` FVertexID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetVertexInstanceForTriangleVertex ``

## `` MeshDescriptionBase:GetVertexInstancePairEdge ``

Возвращает идентификатор ребра, определённый двумя заданными идентификаторами экземпляров вершин, если таковой существует; в противном случае — INDEX_NONE

Результат — `` FEdgeID ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexInstanceID0 `` | `` FVertexInstanceID `` | — | — |
| `` VertexInstanceID1 `` | `` FVertexInstanceID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetVertexInstancePairEdge ``

## `` MeshDescriptionBase:GetVertexInstanceVertex ``

Возвращает идентификатор вершины, связанный с заданным экземпляром вершины

Результат — `` FVertexID ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexInstanceID `` | `` FVertexInstanceID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetVertexInstanceVertex ``

## `` MeshDescriptionBase:GetVertexPairEdge ``

Возвращает идентификатор ребра, определённый двумя заданными идентификаторами вершин, если таковой существует; в противном случае — INDEX_NONE

Результат — `` FEdgeID ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexID0 `` | `` FVertexID `` | — | — |
| `` VertexID1 `` | `` FVertexID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetVertexPairEdge ``

## `` MeshDescriptionBase:GetVertexPosition ``

Получает положение вершины

Результат — `` FVector ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexID `` | `` FVertexID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetVertexPosition ``

## `` MeshDescriptionBase:GetVertexVertexInstances ``

Возвращает ссылку на массив идентификаторов VertexInstance, являющихся производными этой вершины

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexID `` | `` FVertexID `` | — | — |
| `` OutVertexInstanceIDs `` | `` TArray<FVertexInstanceID> `` | out | — |

`` /Script/MeshDescription.MeshDescriptionBase:GetVertexVertexInstances ``

## `` MeshDescriptionBase:IsEdgeInternal ``

Определяет статус этого ребра как внутреннего ребра между треугольниками полигона

Результат — `` bool ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EdgeID `` | `` FEdgeID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:IsEdgeInternal ``

## `` MeshDescriptionBase:IsEdgeInternalToPolygon ``

Определяет статус этого ребра как внутреннего ребра между треугольниками определённого полигона

Результат — `` bool ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EdgeID `` | `` FEdgeID `` | — | — |
| `` PolygonID `` | `` FPolygonID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:IsEdgeInternalToPolygon ``

## `` MeshDescriptionBase:IsEdgeValid ``

Сообщает о допустимости переданного идентификатора ребра

Результат — `` bool ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EdgeID `` | `` FEdgeID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:IsEdgeValid ``

## `` MeshDescriptionBase:IsEmpty ``

Возвращает значение, указывающее, есть у сетки описание или нет

Результат — `` bool ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MeshDescription.MeshDescriptionBase:IsEmpty ``

## `` MeshDescriptionBase:IsPolygonGroupValid ``

Сообщает о допустимости переданного идентификатора группы полигонов

Результат — `` bool ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonGroupID `` | `` FPolygonGroupID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:IsPolygonGroupValid ``

## `` MeshDescriptionBase:IsPolygonValid ``

Сообщает о допустимости переданного идентификатора полигона

Результат — `` bool ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonID `` | `` FPolygonID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:IsPolygonValid ``

## `` MeshDescriptionBase:IsTrianglePartOfNgon ``

Определяет, является ли этот треугольник частью n-угольника

Результат — `` bool ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TriangleID `` | `` FTriangleID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:IsTrianglePartOfNgon ``

## `` MeshDescriptionBase:IsTriangleValid ``

Сообщает о допустимости переданного идентификатора треугольника

Результат — `` bool ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TriangleID `` | `` FTriangleID `` | const | — |

`` /Script/MeshDescription.MeshDescriptionBase:IsTriangleValid ``

## `` MeshDescriptionBase:IsVertexInstanceValid ``

Сообщает о допустимости переданного идентификатора экземпляра вершины

Результат — `` bool ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexInstanceID `` | `` FVertexInstanceID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:IsVertexInstanceValid ``

## `` MeshDescriptionBase:IsVertexOrphaned ``

Возвращает, является ли данная вершина потерянной (не являющейся частью какого-либо многоугольника)

Результат — `` bool ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexID `` | `` FVertexID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:IsVertexOrphaned ``

## `` MeshDescriptionBase:IsVertexValid ``

Сообщает о допустимости переданного идентификатора вершины

Результат — `` bool ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexID `` | `` FVertexID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:IsVertexValid ``

## `` MeshDescriptionBase:ReserveNewEdges ``

Резервирует место для данного количества новых краёв

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NumberOfNewEdges `` | `` int32 `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:ReserveNewEdges ``

## `` MeshDescriptionBase:ReserveNewPolygonGroups ``

Резервирует место для данного количества новых групп полигонов

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NumberOfNewPolygonGroups `` | `` int32 `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:ReserveNewPolygonGroups ``

## `` MeshDescriptionBase:ReserveNewPolygons ``

Резервирует место для данного количества новых полигонов

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NumberOfNewPolygons `` | `` int32 `` | const | — |

`` /Script/MeshDescription.MeshDescriptionBase:ReserveNewPolygons ``

## `` MeshDescriptionBase:ReserveNewTriangles ``

Резервирует место для данного количества новых треугольников

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NumberOfNewTriangles `` | `` int32 `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:ReserveNewTriangles ``

## `` MeshDescriptionBase:ReserveNewVertexInstances ``

Резервирует место для данного количества новых экземпляров вершин

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NumberOfNewVertexInstances `` | `` int32 `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:ReserveNewVertexInstances ``

## `` MeshDescriptionBase:ReserveNewVertices ``

Резервирует место для данного количества новых вершин

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NumberOfNewVertices `` | `` int32 `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:ReserveNewVertices ``

## `` MeshDescriptionBase:ReversePolygonFacing ``

Обратить порядок обхода вершин этого полигона

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonID `` | `` FPolygonID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:ReversePolygonFacing ``

## `` MeshDescriptionBase:SetPolygonPolygonGroup ``

Задаёт группу полигонов, связанную с полигоном

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonID `` | `` FPolygonID `` | — | — |
| `` PolygonGroupID `` | `` FPolygonGroupID `` | — | — |

`` /Script/MeshDescription.MeshDescriptionBase:SetPolygonPolygonGroup ``

## `` MeshDescriptionBase:SetPolygonVertexInstances ``

Установить экземпляр вершины с заданным индексом вокруг многоугольника в новое значение

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonID `` | `` FPolygonID `` | — | — |
| `` VertexInstanceIDs `` | `` TArray<FVertexInstanceID> `` | out, reference, const | — |

`` /Script/MeshDescription.MeshDescriptionBase:SetPolygonVertexInstances ``

## `` MeshDescriptionBase:SetVertexPosition ``

Задаёт положение вершины

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexID `` | `` FVertexID `` | — | — |
| `` Position `` | `` FVector `` | out, reference, const | — |

`` /Script/MeshDescription.MeshDescriptionBase:SetVertexPosition ``

