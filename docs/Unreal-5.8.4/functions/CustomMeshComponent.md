# CustomMeshComponent

[Все модули](README.md)

## `` CustomMeshComponent:AddCustomMeshTriangles ``

Добавление к геометрии для использования на этой сетке из треугольников.  Это может привести к распределению.  Для сокращения распределения по возможности вместо этого используйте SetCustomMeshTriangles().

Результат — `` void ``.

Категория — Components|CustomMesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Triangles `` | `` TArray<FCustomMeshTriangle> `` | out, reference, const | — |

`` /Script/CustomMeshComponent.CustomMeshComponent:AddCustomMeshTriangles ``

## `` CustomMeshComponent:ClearCustomMeshTriangles ``

Удаляет всю геометрию из этой сетки треугольников.  Не отменяет выделение памяти, позволяя новой геометрии повторно использовать существующее выделение.

Результат — `` void ``.

Категория — Components|CustomMesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/CustomMeshComponent.CustomMeshComponent:ClearCustomMeshTriangles ``

## `` CustomMeshComponent:SetCustomMeshTriangles ``

Задать геометрию для использования на этой треугольной сетке

Результат — `` bool ``.

Категория — Components|CustomMesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Triangles `` | `` TArray<FCustomMeshTriangle> `` | out, reference, const | — |

`` /Script/CustomMeshComponent.CustomMeshComponent:SetCustomMeshTriangles ``

