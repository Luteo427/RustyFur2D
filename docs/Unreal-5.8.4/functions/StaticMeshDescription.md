# StaticMeshDescription

[Все модули](README.md)

## `` StaticMeshDescription:CreateCube ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Center `` | `` FVector `` | — | — |
| `` HalfExtents `` | `` FVector `` | — | — |
| `` PolygonGroup `` | `` FPolygonGroupID `` | — | — |
| `` PolygonID_PlusX `` | `` FPolygonID `` | out | — |
| `` PolygonID_MinusX `` | `` FPolygonID `` | out | — |
| `` PolygonID_PlusY `` | `` FPolygonID `` | out | — |
| `` PolygonID_MinusY `` | `` FPolygonID `` | out | — |
| `` PolygonID_PlusZ `` | `` FPolygonID `` | out | — |
| `` PolygonID_MinusZ `` | `` FPolygonID `` | out | — |

`` /Script/StaticMeshDescription.StaticMeshDescription:CreateCube ``

## `` StaticMeshDescription:GetVertexInstanceUV ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector2D ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexInstanceID `` | `` FVertexInstanceID `` | — | — |
| `` UVIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/StaticMeshDescription.StaticMeshDescription:GetVertexInstanceUV ``

## `` StaticMeshDescription:SetPolygonGroupMaterialSlotName ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonGroupID `` | `` FPolygonGroupID `` | — | — |
| `` SlotName `` | `` FName `` | out, reference, const | — |

`` /Script/StaticMeshDescription.StaticMeshDescription:SetPolygonGroupMaterialSlotName ``

## `` StaticMeshDescription:SetVertexInstanceUV ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — MeshDescription.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexInstanceID `` | `` FVertexInstanceID `` | — | — |
| `` UV `` | `` FVector2D `` | — | — |
| `` UVIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/StaticMeshDescription.StaticMeshDescription:SetVertexInstanceUV ``

