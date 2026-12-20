# GeometryScriptingCore

[Все модули](README.md)

## `` GeometryScriptLibrary_BoxFunctions:FindBoxBoxIntersection ``

Найти кубоид, созданный пересечением Box1 и Box2
@param bIsIntersecting если кубоиды не пересекаются, возвращается значение false, в противном случае — true

Результат — `` FBox ``.

Категория — GeometryScript|Shapes|Box.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Box1 `` | `` FBox `` | — | — |
| `` Box2 `` | `` FBox `` | — | — |
| `` bIsIntersecting `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_BoxFunctions:FindBoxBoxIntersection ``

## `` GeometryScriptLibrary_BoxFunctions:FindClosestPointOnBox ``

Найти точку на поверхностях кубоида, наиболее близкую к точке ввода.
Если точка находится внутри кубоида, выполняется её возврат, то есть расположенные внутри кубоида точки не проецируются на его поверхность
@param bIsInside Если точка находится внутри кубоида, возвращает true, в противном случае — false

Результат — `` FVector ``.

Категория — GeometryScript|Shapes|Box.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Box `` | `` FBox `` | — | — |
| `` Point `` | `` FVector `` | — | — |
| `` bIsInside `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_BoxFunctions:FindClosestPointOnBox ``

## `` GeometryScriptLibrary_BoxFunctions:GetBoxBoxDistance ``

Вычислить минимальное расстояние между Box1 и Box2

Результат — `` double ``.

Категория — GeometryScript|Shapes|Box.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Box1 `` | `` FBox `` | — | — |
| `` Box2 `` | `` FBox `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_BoxFunctions:GetBoxBoxDistance ``

## `` GeometryScriptLibrary_BoxFunctions:GetBoxCenterSize ``

Получить центральную точку и размеры X/Y/Z кубоида (полные размеры, а не границы)

Результат — `` void ``.

Категория — GeometryScript|Shapes|Box.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Box `` | `` FBox `` | — | — |
| `` Center `` | `` FVector `` | out | — |
| `` Dimensions `` | `` FVector `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_BoxFunctions:GetBoxCenterSize ``

## `` GeometryScriptLibrary_BoxFunctions:GetBoxCorner ``

Получить положение угла кубоида. Углы индексируются от 0 до 7, с
упорядочиванием, где 0 — это мин. угол, 1/2/3 — +Z/+Y/+X от мин. угла,
7 — это макс. угол, а 4/5/6 — это –Z/–Y/–X от макс. угла.

Результат — `` FVector ``.

Категория — GeometryScript|Shapes|Box.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Box `` | `` FBox `` | — | — |
| `` CornerIndex `` | `` int32 `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_BoxFunctions:GetBoxCorner ``

## `` GeometryScriptLibrary_BoxFunctions:GetBoxFaceCenter ``

Получить положение центра грани кубоида. Грани индексируются от 0 до 5,
с упорядочиванием, где 0/1 — это грани MinZ/MaxZ, 2/3 — это MinY/MaxY, а 4/5 — это MinX/MaxX
@param FaceNormal вернул вектор нормали обозначенной грани

Результат — `` FVector ``.

Категория — GeometryScript|Shapes|Box.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Box `` | `` FBox `` | — | — |
| `` FaceIndex `` | `` int32 `` | — | — |
| `` FaceNormal `` | `` FVector `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_BoxFunctions:GetBoxFaceCenter ``

## `` GeometryScriptLibrary_BoxFunctions:GetBoxPointDistance ``

Вычислить минимальное расстояние между кубоидом и точкой

Результат — `` double ``.

Категория — GeometryScript|Shapes|Box.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Box `` | `` FBox `` | — | — |
| `` Point `` | `` FVector `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_BoxFunctions:GetBoxPointDistance ``

## `` GeometryScriptLibrary_BoxFunctions:GetBoxVolumeArea ``

Получить объём и площадь поверхности кубоида

Результат — `` void ``.

Категория — GeometryScript|Shapes|Box.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Box `` | `` FBox `` | — | — |
| `` Volume `` | `` double `` | out | — |
| `` SurfaceArea `` | `` double `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_BoxFunctions:GetBoxVolumeArea ``

## `` GeometryScriptLibrary_BoxFunctions:GetExpandedBox ``

Получить кубоид ввода, расширенный за счёт параметра ExpandBy в сторону минимума и максимума.
Размеры ограничены относительно центральной точки, если любой из параметров ExpandBy превышает половину размера кубоида

Результат — `` FBox ``.

Категория — GeometryScript|Shapes|Box.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Box `` | `` FBox `` | — | — |
| `` ExpandBy `` | `` FVector `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_BoxFunctions:GetExpandedBox ``

## `` GeometryScriptLibrary_BoxFunctions:GetTransformedBox ``

Применить преобразование ввода к углам кубоида ввода и вернуть новый кубоид, содержащий эти точки

Результат — `` FBox ``.

Категория — GeometryScript|Shapes|Box.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Box `` | `` FBox `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_BoxFunctions:GetTransformedBox ``

## `` GeometryScriptLibrary_BoxFunctions:MakeBoxFromCenterExtents ``

Создайте кубоид из центральной точки и размеров X/Y/Z (размеры представляют собой полуразмеры)

Результат — `` FBox ``.

Категория — GeometryScript|Shapes|Box.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Center `` | `` FVector `` | — | — |
| `` Extents `` | `` FVector `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_BoxFunctions:MakeBoxFromCenterExtents ``

## `` GeometryScriptLibrary_BoxFunctions:MakeBoxFromCenterSize ``

Создайте кубоид из центральной точки и измерений X/Y/Z (не *размеров*, которые представляют собой полуразмеры)

Результат — `` FBox ``.

Категория — GeometryScript|Shapes|Box.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Center `` | `` FVector `` | — | — |
| `` Dimensions `` | `` FVector `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_BoxFunctions:MakeBoxFromCenterSize ``

## `` GeometryScriptLibrary_BoxFunctions:TestBoxBoxIntersection ``

Проверка на пересечение Box1 и Box2

Результат — `` bool ``.

Категория — GeometryScript|Shapes|Box.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Box1 `` | `` FBox `` | — | — |
| `` Box2 `` | `` FBox `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_BoxFunctions:TestBoxBoxIntersection ``

## `` GeometryScriptLibrary_BoxFunctions:TestBoxSphereIntersection ``

Проверить, пересекает ли кубоид сферу, определяемую SphereCenter и SphereRadius

Результат — `` bool ``.

Категория — GeometryScript|Shapes|Box.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Box `` | `` FBox `` | — | — |
| `` SphereCenter `` | `` FVector `` | — | — |
| `` SphereRadius `` | `` double `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_BoxFunctions:TestBoxSphereIntersection ``

## `` GeometryScriptLibrary_BoxFunctions:TestPointInsideBox ``

Возвращает значение true, если точка находится в пределах кубоида, в противном случае — false
@param bConsiderOnBoxAsInside Если true, точка на грани кубоида считается находящейся "внутри", в противном случае — "снаружи"

Результат — `` bool ``.

Категория — GeometryScript|Shapes|Box.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Box `` | `` FBox `` | — | — |
| `` Point `` | `` FVector `` | — | — |
| `` bConsiderOnBoxAsInside `` | `` bool `` | — | `` true `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_BoxFunctions:TestPointInsideBox ``

## `` GeometryScriptLibrary_CollisionFunctions:ApproximateConvexHullsWithSimplerCollisionShapes ``

Попытаться аппроксимировать оболочки сложной формы к заданной модели простой коллизии. Обновляет переданную модель простой коллизии.
Оболочки сложной формы, которые не удаётся должным образом аппроксимировать (согласно допускам в настройках ApproximateOptions), останутся без изменений.

@param SimpleCollision               Коллизия для аппроксимации оболочек сложной формы
@param ConvexSimplifyOptions Настройки, определяющие способы аппроксимации оболочек сложной формы
@param bHasApproximated              Указывает, были ли оболочки сложной формы заменены на более простые приближенные формы

Результат — `` void ``.

Категория — GeometryScript|Collision.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SimpleCollision `` | `` FGeometryScriptSimpleCollision `` | out, reference | — |
| `` ApproximateOptions `` | `` FGeometryScriptConvexHullApproximationOptions `` | out, reference, const | — |
| `` bHasApproximated `` | `` bool `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_CollisionFunctions:ApproximateConvexHullsWithSimplerCollisionShapes ``

## `` GeometryScriptLibrary_CollisionFunctions:CombineSimpleCollision ``

Добавить простые формы коллизий из AppendCollision в CollisionToUpdate

Результат — `` void ``.

Категория — GeometryScript|Collision.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CollisionToUpdate `` | `` FGeometryScriptSimpleCollision `` | out, reference | — |
| `` AppendCollision `` | `` FGeometryScriptSimpleCollision `` | out, reference, const | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_CollisionFunctions:CombineSimpleCollision ``

## `` GeometryScriptLibrary_CollisionFunctions:CombineSimpleCollisionArray ``

Объединить формы коллизий SimpleCollisionArray в единую SimpleCollision

Результат — `` void ``.

Категория — GeometryScript|Collision.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SimpleCollisionArray `` | `` TArray<FGeometryScriptSimpleCollision> `` | out, reference, const | — |
| `` SimpleCollision `` | `` FGeometryScriptSimpleCollision `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_CollisionFunctions:CombineSimpleCollisionArray ``

## `` GeometryScriptLibrary_CollisionFunctions:ComputeNavigableConvexDecomposition ``

Рассчитывает разбиение сложной поверхности входящей сетки с возможностью навигации, т. е. разбиение сложной фигуры,
подходящее для персонажа заданного размера (или больше)

@param TargetMesh    Сетка, разбиваемая на сложные оболочки
@param Options               Настройки, управляющие разбиением сложной фигуры
@return                              Полученные сложные оболочки в качестве простых форм коллизии

Результат — `` FGeometryScriptSimpleCollision ``.

Категория — GeometryScript|Collision.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | const | — |
| `` Options `` | `` FNavigableConvexDecompositionOptions `` | out, reference, const | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_CollisionFunctions:ComputeNavigableConvexDecomposition ``

## `` GeometryScriptLibrary_CollisionFunctions:ComputeNegativeSpace ``

Вычислить отрицательное пространство поверхности входной сетки, которое нужно сохранить при объединении форм простых коллизий

@param MeshBVH                               Структура BVH динамической сетки поверхности, для которой вычисляется отрицательное пространство
@param NegativeSpaceOptions  Настройки, определяющие способы генерации отрицательного пространства
@return                                              Набор сфер, покрывающих отрицательное пространство входной фигуры

Результат — `` FGeometryScriptSphereCovering ``.

Категория — GeometryScript|Collision.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshBVH `` | `` FGeometryScriptDynamicMeshBVH `` | out, reference, const | — |
| `` NegativeSpaceOptions `` | `` FComputeNegativeSpaceOptions `` | out, reference, const | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_CollisionFunctions:ComputeNegativeSpace ``

## `` GeometryScriptLibrary_CollisionFunctions:Conv_GeometryScriptSphereCoveringToSphereArray ``

@return Массив сфер в заданном покрытии сферы

Результат — `` TArray<FSphere> ``.

Категория — GeometryScript|Collision.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SphereCovering `` | `` FGeometryScriptSphereCovering `` | out, reference, const | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_CollisionFunctions:Conv_GeometryScriptSphereCoveringToSphereArray ``

## `` GeometryScriptLibrary_CollisionFunctions:Conv_SphereArrayToGeometryScriptSphereCovering ``

@return Покрытие сферы, содержащее сферы из заданного массива сфер

Результат — `` FGeometryScriptSphereCovering ``.

Категория — GeometryScript|Collision.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Spheres `` | `` TArray<FSphere> `` | out, reference, const | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_CollisionFunctions:Conv_SphereArrayToGeometryScriptSphereCovering ``

## `` GeometryScriptLibrary_CollisionFunctions:GenerateCollisionFromMesh ``

Генерировать формы простых столкновений для формы входной динамической сетки

Результат — `` FGeometryScriptSimpleCollision ``.

Категория — GeometryScript|Collision.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromDynamicMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptCollisionFromMeshOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_CollisionFunctions:GenerateCollisionFromMesh ``

## `` GeometryScriptLibrary_CollisionFunctions:GetSimpleCollisionFromComponent ``

Получить простую коллизию из компонента примитива

Результат — `` FGeometryScriptSimpleCollision ``.

Категория — GeometryScript|Collision.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` UPrimitiveComponent* `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_CollisionFunctions:GetSimpleCollisionFromComponent ``

## `` GeometryScriptLibrary_CollisionFunctions:GetSimpleCollisionFromStaticMesh ``

Получить простую коллизию из статичной сетки

Результат — `` FGeometryScriptSimpleCollision ``.

Категория — GeometryScript|Collision.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_CollisionFunctions:GetSimpleCollisionFromStaticMesh ``

## `` GeometryScriptLibrary_CollisionFunctions:GetSimpleCollisionShapeCount ``

Подсчёт количества форм простых коллизий

Результат — `` int32 ``.

Категория — GeometryScript|Collision.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SimpleCollision `` | `` FGeometryScriptSimpleCollision `` | out, reference, const | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_CollisionFunctions:GetSimpleCollisionShapeCount ``

## `` GeometryScriptLibrary_CollisionFunctions:MergeSimpleCollisionShapes ``

Попытаться объединить формы коллизий, чтобы создать представление с меньшим общим количеством форм.

@param SimpleCollision               Коллизия для упрощения путём объединения форм
@param MergeOptions                  Настройки, определяющие способы объединения форм
@param bHasMerged                    Указывает, были ли формы объединены
@return                                              Простая коллизия с формами коллизий, объединёнными согласно настройкам

Результат — `` FGeometryScriptSimpleCollision ``.

Категория — GeometryScript|Collision.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SimpleCollision `` | `` FGeometryScriptSimpleCollision `` | out, reference, const | — |
| `` MergeOptions `` | `` FGeometryScriptMergeSimpleCollisionOptions `` | out, reference, const | — |
| `` bHasMerged `` | `` bool `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_CollisionFunctions:MergeSimpleCollisionShapes ``

## `` GeometryScriptLibrary_CollisionFunctions:ResetDynamicMeshCollision ``

Удаляет простые коллизии из компонента динамической сетки.

Результат — `` void ``.

Категория — GeometryScript|Collision.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` UDynamicMeshComponent* `` | — | — |
| `` bEmitTransaction `` | `` bool `` | — | `` false `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_CollisionFunctions:ResetDynamicMeshCollision ``

## `` GeometryScriptLibrary_CollisionFunctions:ResetSimpleCollision ``

Очищает формы простой коллизии

Результат — `` void ``.

Категория — GeometryScript|Collision.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SimpleCollision `` | `` FGeometryScriptSimpleCollision `` | out, reference | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_CollisionFunctions:ResetSimpleCollision ``

## `` GeometryScriptLibrary_CollisionFunctions:SetDynamicMeshCollisionFromMesh ``

Генерировать простые формы коллизий для компонента динамической сетки на основе входной динамической сетки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Collision.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromDynamicMesh `` | `` UDynamicMesh* `` | — | — |
| `` ToDynamicMeshComponent `` | `` UDynamicMeshComponent* `` | — | — |
| `` Options `` | `` FGeometryScriptCollisionFromMeshOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_CollisionFunctions:SetDynamicMeshCollisionFromMesh ``

## `` GeometryScriptLibrary_CollisionFunctions:SetSimpleCollisionOfDynamicMeshComponent ``

Установить простую коллизию для компонента динамической сетки

Результат — `` void ``.

Категория — GeometryScript|Collision.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SimpleCollision `` | `` FGeometryScriptSimpleCollision `` | out, reference, const | — |
| `` DynamicMeshComponent `` | `` UDynamicMeshComponent* `` | — | — |
| `` Options `` | `` FGeometryScriptSetSimpleCollisionOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_CollisionFunctions:SetSimpleCollisionOfDynamicMeshComponent ``

## `` GeometryScriptLibrary_CollisionFunctions:SetSimpleCollisionOfStaticMesh ``

Установить простую коллизию для статичной сетки

Результат — `` void ``.

Категория — GeometryScript|Collision.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SimpleCollision `` | `` FGeometryScriptSimpleCollision `` | out, reference, const | — |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptSetSimpleCollisionOptions `` | — | — |
| `` StaticMeshCollisionOptions `` | `` FGeometryScriptSetStaticMeshCollisionOptions `` | — | `` () `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_CollisionFunctions:SetSimpleCollisionOfStaticMesh ``

## `` GeometryScriptLibrary_CollisionFunctions:SetStaticMeshCollisionFromComponent ``

Копировать геометрию простой коллизии из исходного компонента в ресурс статичной сетки.

Результат — `` void ``.

Категория — GeometryScript|Collision.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMeshAsset `` | `` UStaticMesh* `` | — | — |
| `` SourceComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` Options `` | `` FGeometryScriptSetSimpleCollisionOptions `` | — | `` () `` |
| `` StaticMeshCollisionOptions `` | `` FGeometryScriptSetStaticMeshCollisionOptions `` | — | `` () `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_CollisionFunctions:SetStaticMeshCollisionFromComponent ``

## `` GeometryScriptLibrary_CollisionFunctions:SetStaticMeshCollisionFromMesh ``

Генерирует простые формы коллизии для ресурса статичной сетки на основе входной динамической сетки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Collision.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromDynamicMesh `` | `` UDynamicMesh* `` | — | — |
| `` ToStaticMeshAsset `` | `` UStaticMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptCollisionFromMeshOptions `` | — | — |
| `` StaticMeshCollisionOptions `` | `` FGeometryScriptSetStaticMeshCollisionOptions `` | — | `` () `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_CollisionFunctions:SetStaticMeshCollisionFromMesh ``

## `` GeometryScriptLibrary_CollisionFunctions:SetStaticMeshCustomComplexCollision ``

Задать статичную сетку как настраиваемое столкновение для другой статичной сетки.
Примечание. Работает, если доступны данные только для редактора.

@return Возвращает true при успешном выполнении.

Результат — `` bool ``.

Категория — GeometryScript|Collision.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMeshAsset `` | `` UStaticMesh* `` | — | — |
| `` StaticMeshCollisionAsset `` | `` UStaticMesh* `` | — | — |
| `` bEmitTransaction `` | `` bool `` | — | — |
| `` bMarkCollisionAsCustomized `` | `` bool `` | — | `` true `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_CollisionFunctions:SetStaticMeshCustomComplexCollision ``

## `` GeometryScriptLibrary_CollisionFunctions:SimplifyConvexHulls ``

Упростить оболочки сложной формы заданной модели простой коллизии. Обновляет переданную модель простой коллизии.

@param SimpleCollision               Коллизия для упрощения оболочек сложной формы
@param ConvexSimplifyOptions Настройки, определяющие способы упрощения оболочек сложной формы
@param bHasSimplified                Констатирует изменение оболочек сложной формы

Результат — `` void ``.

Категория — GeometryScript|Collision.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SimpleCollision `` | `` FGeometryScriptSimpleCollision `` | out, reference | — |
| `` SimplifyOptions `` | `` FGeometryScriptConvexHullSimplificationOptions `` | out, reference, const | — |
| `` bHasSimplified `` | `` bool `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_CollisionFunctions:SimplifyConvexHulls ``

## `` GeometryScriptLibrary_CollisionFunctions:StaticMeshHasCustomizedCollision ``

@return Возвращает true, если для статичной сетки настроена пользовательская коллизия. Возвращает значение false, если данные редактора отсутствуют.

Результат — `` bool ``.

Категория — GeometryScript|Collision.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMeshAsset `` | `` UStaticMesh* `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_CollisionFunctions:StaticMeshHasCustomizedCollision ``

## `` GeometryScriptLibrary_CollisionFunctions:TransformSimpleCollisionShapes ``

Преобразовать простые формы коллизии
@param bSuccess      Указывает точность преобразования всех форм коллизии. В случае сбоя формы всё равно копируются и применяется максимально возможное преобразование.

Результат — `` FGeometryScriptSimpleCollision ``.

Категория — GeometryScript|Collision.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SimpleCollision `` | `` FGeometryScriptSimpleCollision `` | out, reference, const | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` TransformOptions `` | `` FGeometryScriptTransformCollisionOptions `` | out, reference, const | — |
| `` bSuccess `` | `` bool `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_CollisionFunctions:TransformSimpleCollisionShapes ``

## `` GeometryScriptLibrary_ContainmentFunctions:ComputeMeshConvexDecomposition ``

Вычислить разбиение сложной оболочки для заданной TargetMesh. Если запрошено несколько фигур,
будет возвращено несколько фигур, в сумме примерно равных сетке. Если включены настройки упрощения,
не гарантируется, что в оболочках содержится вся сетка.

@warning На эту функцию может потребоваться довольно большой выделенный объём памяти. Ожидается, что результаты изменятся в будущем по мере улучшения алгоритма разбиения сложных фигур
@param CopyToMesh Динамическая сетка, в которой сложные оболочки хранятся как одна комбинированная сетка. Примечание: SplitMeshByComponents может разделить этот результат на составляющие его сложные фигуры.
@param CopyToMeshOut Комбинированная сетка из сложных оболочек. Примечание: SplitMeshByComponents может разделить этот результат на составляющие его сложные фигуры.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Containment|Experimental.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` CopyToMesh `` | `` UDynamicMesh* `` | out, reference | — |
| `` CopyToMeshOut `` | `` UDynamicMesh* `` | out | — |
| `` Options `` | `` FGeometryScriptConvexDecompositionOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ContainmentFunctions:ComputeMeshConvexDecomposition ``

## `` GeometryScriptLibrary_ContainmentFunctions:ComputeMeshConvexHull ``

Рассчитать сложную оболочку данной целевой сетки или часть сетки, если предусмотрено необязательное выделение. Результат передаётся в сетку оболочки
@param CopyToMesh    Динамическая сетка, в которой хранится геометрия сложной оболочки.
@param CopyToMeshOut Полученная сложная оболочка.
@param Selection Выбор поверхностей/вершин сетки, содержащийся в оболочке сложной формы. Если не задано, используется вся сетка.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Containment.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` CopyToMesh `` | `` UDynamicMesh* `` | out, reference | — |
| `` CopyToMeshOut `` | `` UDynamicMesh* `` | out | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Options `` | `` FGeometryScriptConvexHullOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ContainmentFunctions:ComputeMeshConvexHull ``

## `` GeometryScriptLibrary_ContainmentFunctions:ComputeMeshOrientedBox ``

Вычислить ориентированный кубоид, подходящий для указанной целевой сетки либо, при необходимости, для выбранной части сетки

@param Selection — выборка граней/вершин сетки, которые нужно включить в ориентированный кубоид. Если не задано, используется вся сетка.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Containment.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` OrientedBoxOut `` | `` FOrientedBox `` | out | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Options `` | `` FGeometryScriptFitOrientedBoxOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ContainmentFunctions:ComputeMeshOrientedBox ``

## `` GeometryScriptLibrary_ContainmentFunctions:ComputeMeshSweptHull ``

Рассчитать оболочку с пересечением данной целевой сетки для данной 3D-плоскости, определённой с помощью ProjectionFrame и передать результат в сетку оболочки.
Оболочка с пересечением — это линейное пересечение двухмерной оболочки сложной формы, построенной по проекции вершин сетки на плоскость (точное пересечение содержит расширения сетки вдоль нормали к плоскости)
@param CopyToMesh     Динамическая сетка, в которой хранится геометрия оболочки с пересечением.
@param CopyToMeshOut Полученная оболочка с пересечением.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Containment.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` CopyToMesh `` | `` UDynamicMesh* `` | out, reference | — |
| `` CopyToMeshOut `` | `` UDynamicMesh* `` | out | — |
| `` ProjectionFrame `` | `` FTransform `` | — | — |
| `` Options `` | `` FGeometryScriptSweptHullOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ContainmentFunctions:ComputeMeshSweptHull ``

## `` GeometryScriptLibrary_ListUtilityFunctions:ClearColorList ``

Сбрасывает все элементы в списке цветов на указанный цвет очистки.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ColorList `` | `` FGeometryScriptColorList `` | out, reference | — |
| `` ClearColor `` | `` FLinearColor `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:ClearColorList ``

## `` GeometryScriptLibrary_ListUtilityFunctions:ClearIndexList ``

Установить каждое значение в списке индексов по заданному значению удаления.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` IndexList `` | `` FGeometryScriptIndexList `` | out, reference | — |
| `` ClearValue `` | `` int32 `` | — | `` 0 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:ClearIndexList ``

## `` GeometryScriptLibrary_ListUtilityFunctions:ClearScalarList ``

Сбрасывает все элементы в списке скаляров на цвет очистки.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ScalarList `` | `` FGeometryScriptScalarList `` | out, reference | — |
| `` ClearValue `` | `` double `` | — | `` 0.000000 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:ClearScalarList ``

## `` GeometryScriptLibrary_ListUtilityFunctions:ClearUVList ``

Сбрасывает все элементы в списке векторов на данное значение очистки UV-развёртки.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UVList `` | `` FGeometryScriptUVList `` | out, reference | — |
| `` ClearUV `` | `` FVector2D `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:ClearUVList ``

## `` GeometryScriptLibrary_ListUtilityFunctions:ClearVectorList ``

Сбрасывает все элементы в списке векторов на цвет очистки.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorList `` | `` FGeometryScriptVectorList `` | out, reference | — |
| `` ClearValue `` | `` FVector `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:ClearVectorList ``

## `` GeometryScriptLibrary_ListUtilityFunctions:ConvertArrayToColorList ``

Конвертирует массив FLinearColor (массив значений цвета) в список значений цвета.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ColorArray `` | `` TArray<FLinearColor> `` | out, reference, const | — |
| `` ColorList `` | `` FGeometryScriptColorList `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:ConvertArrayToColorList ``

## `` GeometryScriptLibrary_ListUtilityFunctions:ConvertArrayToIndexList ``

Заполняет список индексов указанного типа целочисленными значениями, хранящимися в массиве индексов.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` IndexArray `` | `` TArray<int32> `` | out, reference, const | — |
| `` IndexList `` | `` FGeometryScriptIndexList `` | out | — |
| `` IndexType `` | `` EGeometryScriptIndexType `` | — | `` Any `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:ConvertArrayToIndexList ``

## `` GeometryScriptLibrary_ListUtilityFunctions:ConvertArrayToScalarList ``

Преобразует массив двоек (массив скаляров) в список скаляров.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorArray `` | `` TArray<double> `` | out, reference, const | — |
| `` ScalarList `` | `` FGeometryScriptScalarList `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:ConvertArrayToScalarList ``

## `` GeometryScriptLibrary_ListUtilityFunctions:ConvertArrayToTriangleList ``

Конвертирует массив треугольников, состоящий из наборов по три целочисленных значения, в список треугольников.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TriangleArray `` | `` TArray<FIntVector> `` | out, reference, const | — |
| `` TriangleList `` | `` FGeometryScriptTriangleList `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:ConvertArrayToTriangleList ``

## `` GeometryScriptLibrary_ListUtilityFunctions:ConvertArrayToUVList ``

Конвертирует массив FVector2D (массив UV-развёрток) в список UV-развёрток.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UVArray `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` UVList `` | `` FGeometryScriptUVList `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:ConvertArrayToUVList ``

## `` GeometryScriptLibrary_ListUtilityFunctions:ConvertArrayToVectorList ``

Конвертирует массив FVectors (массив векторов) в список векторов.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorArray `` | `` TArray<FVector> `` | out, reference, const | — |
| `` VectorList `` | `` FGeometryScriptVectorList `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:ConvertArrayToVectorList ``

## `` GeometryScriptLibrary_ListUtilityFunctions:ConvertColorListToArray ``

Конвертирует список значений цвета в массив FLinearColor (массив значений цвета).

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ColorList `` | `` FGeometryScriptColorList `` | — | — |
| `` ColorArray `` | `` TArray<FLinearColor> `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:ConvertColorListToArray ``

## `` GeometryScriptLibrary_ListUtilityFunctions:ConvertIndexListToArray ``

Заполняет массив индексов целочисленными значениями, хранящимися в списке индексов.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` IndexList `` | `` FGeometryScriptIndexList `` | — | — |
| `` IndexArray `` | `` TArray<int32> `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:ConvertIndexListToArray ``

## `` GeometryScriptLibrary_ListUtilityFunctions:ConvertScalarListToArray ``

Преобразует список скаляров в массив скаляров (массив двоек).

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ScalarList `` | `` FGeometryScriptScalarList `` | — | — |
| `` ScalarArray `` | `` TArray<double> `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:ConvertScalarListToArray ``

## `` GeometryScriptLibrary_ListUtilityFunctions:ConvertTriangleListToArray ``

Конвертирует список треугольников в массив треугольников, заполняя его соответствующими наборами по три целочисленных значения.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TriangleList `` | `` FGeometryScriptTriangleList `` | — | — |
| `` TriangleArray `` | `` TArray<FIntVector> `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:ConvertTriangleListToArray ``

## `` GeometryScriptLibrary_ListUtilityFunctions:ConvertUVListToArray ``

Конвертирует список UV-развёрток в массив элементов типа FVector2Ds (массив UV-развёрток).

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UVList `` | `` FGeometryScriptUVList `` | — | — |
| `` UVArray `` | `` TArray<FVector2D> `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:ConvertUVListToArray ``

## `` GeometryScriptLibrary_ListUtilityFunctions:ConvertVectorListToArray ``

Конвертирует список векторов в массив элементов типа FVectors (массив векторов).

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorList `` | `` FGeometryScriptVectorList `` | — | — |
| `` VectorArray `` | `` TArray<FVector> `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:ConvertVectorListToArray ``

## `` GeometryScriptLibrary_ListUtilityFunctions:DuplicateColorList ``

Дублирует содержимое списка цветов в список дубликатов.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ColorList `` | `` FGeometryScriptColorList `` | — | — |
| `` DuplicateList `` | `` FGeometryScriptColorList `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:DuplicateColorList ``

## `` GeometryScriptLibrary_ListUtilityFunctions:DuplicateIndexList ``

Обновляет список дубликатов, чтобы он был идентичен списку индексов.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` IndexList `` | `` FGeometryScriptIndexList `` | — | — |
| `` DuplicateList `` | `` FGeometryScriptIndexList `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:DuplicateIndexList ``

## `` GeometryScriptLibrary_ListUtilityFunctions:DuplicateScalarList ``

Копирует содержимое списка скаляров в список дубликатов.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ScalarList `` | `` FGeometryScriptScalarList `` | — | — |
| `` DuplicateList `` | `` FGeometryScriptScalarList `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:DuplicateScalarList ``

## `` GeometryScriptLibrary_ListUtilityFunctions:DuplicateUVList ``

Дублирует содержимое списка UV-развёртки в список дубликатов.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UVList `` | `` FGeometryScriptUVList `` | — | — |
| `` DuplicateList `` | `` FGeometryScriptUVList `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:DuplicateUVList ``

## `` GeometryScriptLibrary_ListUtilityFunctions:DuplicateVectorList ``

Копирует содержимое списка векторов в список векторов дубликатов.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorList `` | `` FGeometryScriptVectorList `` | — | — |
| `` DuplicateList `` | `` FGeometryScriptVectorList `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:DuplicateVectorList ``

## `` GeometryScriptLibrary_ListUtilityFunctions:ExtractColorListChannel ``

Заполняет список скаляров значениями, которые соответствуют каналу 0, 1, 2 или 3 списка цветов.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ColorList `` | `` FGeometryScriptColorList `` | — | — |
| `` ScalarList `` | `` FGeometryScriptScalarList `` | out | — |
| `` ChannelIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:ExtractColorListChannel ``

## `` GeometryScriptLibrary_ListUtilityFunctions:ExtractColorListChannels ``

Заполняет список векторов из списка цветов. Каналы в списке цветов сопоставляются с компонентами векторов с помощью индексов каналов X, Y и Z.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ColorList `` | `` FGeometryScriptColorList `` | — | — |
| `` VectorList `` | `` FGeometryScriptVectorList `` | out | — |
| `` XChannelIndex `` | `` int32 `` | — | `` 0 `` |
| `` YChannelIndex `` | `` int32 `` | — | `` 1 `` |
| `` ZChannelIndex `` | `` int32 `` | — | `` 2 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:ExtractColorListChannels ``

## `` GeometryScriptLibrary_ListUtilityFunctions:ExtractUVListComponent ``

Заполняет список скаляров значениями, которые соответствуют компоненту U или V из списка UV-развёрток.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UVList `` | `` FGeometryScriptUVList `` | — | — |
| `` ScalarList `` | `` FGeometryScriptScalarList `` | out | — |
| `` ComponentIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:ExtractUVListComponent ``

## `` GeometryScriptLibrary_ListUtilityFunctions:ExtractVectorListComponent ``

Заполняет список скаляров значениями, которые соответствуют компоненту U или V из списка векторов.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorList `` | `` FGeometryScriptVectorList `` | — | — |
| `` ScalarList `` | `` FGeometryScriptScalarList `` | out | — |
| `` ComponentIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:ExtractVectorListComponent ``

## `` GeometryScriptLibrary_ListUtilityFunctions:ExtractVectorListComponentsAsUVs ``

Заполняет список UV-развёрток значениями, которые соответствуют компонентам X, Y или Z из списка векторов.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorList `` | `` FGeometryScriptVectorList `` | — | — |
| `` UVList `` | `` FGeometryScriptUVList `` | out | — |
| `` UComponentIndex `` | `` int32 `` | — | `` 0 `` |
| `` VComponentIndex `` | `` int32 `` | — | `` 1 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:ExtractVectorListComponentsAsUVs ``

## `` GeometryScriptLibrary_ListUtilityFunctions:GetColorListItem ``

Возвращает элемент FLinearColor, хранящийся в списке цветов в указанном месте.
Если индекс недействителен для этого списка цветов, будет возвращаться FLinearColor::White, а для bIsValidIndex устанавливается значение false.

Результат — `` FLinearColor ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ColorList `` | `` FGeometryScriptColorList `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` bIsValidIndex `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:GetColorListItem ``

## `` GeometryScriptLibrary_ListUtilityFunctions:GetColorListLastIndex ``

Возвращает индекс последнего элемента в списке цветов.
Если список цветов пуст или недействителен, возвращается значение –1.

Результат — `` int32 ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ColorList `` | `` FGeometryScriptColorList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:GetColorListLastIndex ``

## `` GeometryScriptLibrary_ListUtilityFunctions:GetColorListLength ``

Возвращает количество элементов в списке цветов.

Результат — `` int32 ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ColorList `` | `` FGeometryScriptColorList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:GetColorListLength ``

## `` GeometryScriptLibrary_ListUtilityFunctions:GetIndexListItem ``

Возвращает элемент, связанный с индексом в списке индексов.
Если индекс недействителен для этого списка индексов, будет возвращаться значение –1, а для bIsValidIndex будет установлено значение false.

Результат — `` int32 ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` IndexList `` | `` FGeometryScriptIndexList `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` bIsValidIndex `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:GetIndexListItem ``

## `` GeometryScriptLibrary_ListUtilityFunctions:GetIndexListLastIndex ``

Возвращает индекс последнего элемента в списке индексов.
Обратите внимание, что если список пуст или недействителен, возвращается значение –1.

Результат — `` int32 ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` IndexList `` | `` FGeometryScriptIndexList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:GetIndexListLastIndex ``

## `` GeometryScriptLibrary_ListUtilityFunctions:GetIndexListLength ``

Возвращает количество элементов в списке индексов.

Результат — `` int32 ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` IndexList `` | `` FGeometryScriptIndexList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:GetIndexListLength ``

## `` GeometryScriptLibrary_ListUtilityFunctions:GetScalarListItem ``

Возвращает скалярное значение, связанное с индексом в списке скалярных значений.
Если индекс недействителен для этого списка скалярных значений, будет возвращаться значение 0,0, а для bIsValidIndex устанавливается значение false.

Результат — `` double ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ScalarList `` | `` FGeometryScriptScalarList `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` bIsValidIndex `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:GetScalarListItem ``

## `` GeometryScriptLibrary_ListUtilityFunctions:GetScalarListLastIndex ``

Возвращает индекс последнего скаляра в списке скаляров.
Если список скаляров пуст или недействителен, возвращается значение –1

Результат — `` int32 ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ScalarList `` | `` FGeometryScriptScalarList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:GetScalarListLastIndex ``

## `` GeometryScriptLibrary_ListUtilityFunctions:GetScalarListLength ``

Возвращает количество элементов в списке скалярных значений.

Результат — `` int32 ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ScalarList `` | `` FGeometryScriptScalarList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:GetScalarListLength ``

## `` GeometryScriptLibrary_ListUtilityFunctions:GetTriangleListItem ``

Возвращает триоль целых чисел, связанную с индексом треугольника в списке треугольников.
Если треугольник недействителен для этого списка треугольников, возвращается триоль (–1, –1, –1), а для bIsValidIndex устанавливается значение false.

Результат — `` FIntVector ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TriangleList `` | `` FGeometryScriptTriangleList `` | — | — |
| `` Triangle `` | `` int32 `` | — | — |
| `` bIsValidTriangle `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:GetTriangleListItem ``

## `` GeometryScriptLibrary_ListUtilityFunctions:GetTriangleListLastTriangle ``

Возвращает индекс последнего элемента в списке треугольников.
Если список треугольников пуст или недействителен, возвращается значение 0.

Результат — `` int32 ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TriangleList `` | `` FGeometryScriptTriangleList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:GetTriangleListLastTriangle ``

## `` GeometryScriptLibrary_ListUtilityFunctions:GetTriangleListLength ``

Возвращает количество треугольников в списке треугольников.

Результат — `` int32 ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TriangleList `` | `` FGeometryScriptTriangleList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:GetTriangleListLength ``

## `` GeometryScriptLibrary_ListUtilityFunctions:GetUVListItem ``

Возвращает элемент FVector2D, хранящийся в списке UV-развёрток в указанном месте.
Если индекс недействителен для этого списка UV-развёрток, будет возвращаться нулевой вектор, а для bIsValidIndex устанавливается значение false.

Результат — `` FVector2D ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UVList `` | `` FGeometryScriptUVList `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` bIsValidIndex `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:GetUVListItem ``

## `` GeometryScriptLibrary_ListUtilityFunctions:GetUVListLastIndex ``

Возвращает индекс последнего элемента в списке UV-развёрток.
Если список UV-развёрток пуст или недействителен, возвращается значение –1.

Результат — `` int32 ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UVList `` | `` FGeometryScriptUVList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:GetUVListLastIndex ``

## `` GeometryScriptLibrary_ListUtilityFunctions:GetUVListLength ``

Возвращает количество элементов в списке UV-развёрток.

Результат — `` int32 ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UVList `` | `` FGeometryScriptUVList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:GetUVListLength ``

## `` GeometryScriptLibrary_ListUtilityFunctions:GetVectorListItem ``

Возвращает элемент FVector, хранящийся в списке векторов в указанном месте.
если индекс недействителен для этого списка векторов, будет возвращаться нулевой вектор, а для bIsValidIndex устанавливается значение false.

Результат — `` FVector ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorList `` | `` FGeometryScriptVectorList `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` bIsValidIndex `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:GetVectorListItem ``

## `` GeometryScriptLibrary_ListUtilityFunctions:GetVectorListLastIndex ``

Возвращает индекс последнего элемента в списке векторов.
Если список векторов пуст или недействителен, возвращается значение –1.

Результат — `` int32 ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorList `` | `` FGeometryScriptVectorList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:GetVectorListLastIndex ``

## `` GeometryScriptLibrary_ListUtilityFunctions:GetVectorListLength ``

Возвращает количество элементов в списке векторов.

Результат — `` int32 ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorList `` | `` FGeometryScriptVectorList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:GetVectorListLength ``

## `` GeometryScriptLibrary_ListUtilityFunctions:SetColorListChannelFromScalars ``

Задаёт указанный цветовой канал в списке цветов из соответствующих значений в списке скаляров, изменяя при необходимости размер списка цветов

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ColorList `` | `` FGeometryScriptColorList `` | out, reference | — |
| `` ScalarList `` | `` FGeometryScriptScalarList `` | — | — |
| `` ColorChannel `` | `` int32 `` | — | `` 0 `` |
| `` DefaultColor `` | `` FLinearColor `` | — | `` (R=0.000000,G=0.000000,B=0.000000,A=1.000000) `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:SetColorListChannelFromScalars ``

## `` GeometryScriptLibrary_ListUtilityFunctions:SetColorListChannelsFromUVs ``

Задаёт указанные цветовые каналы в списке цветов из соответствующих значений в списке UV-развёрток, изменяя при необходимости размер списка цветов

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ColorList `` | `` FGeometryScriptColorList `` | out, reference | — |
| `` UVList `` | `` FGeometryScriptUVList `` | — | — |
| `` UToChannelIndex `` | `` int32 `` | — | `` 0 `` |
| `` VToChannelIndex `` | `` int32 `` | — | `` 1 `` |
| `` DefaultColor `` | `` FLinearColor `` | — | `` (R=0.000000,G=0.000000,B=0.000000,A=1.000000) `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:SetColorListChannelsFromUVs ``

## `` GeometryScriptLibrary_ListUtilityFunctions:SetColorListChannelsFromVectors ``

Задаёт указанные цветовые каналы в списке цветов из соответствующих значений в списке векторов, изменяя при необходимости размер списка цветов

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ColorList `` | `` FGeometryScriptColorList `` | out, reference | — |
| `` VectorList `` | `` FGeometryScriptVectorList `` | — | — |
| `` XToChannelIndex `` | `` int32 `` | — | `` 0 `` |
| `` YToChannelIndex `` | `` int32 `` | — | `` 1 `` |
| `` ZToChannelIndex `` | `` int32 `` | — | `` 2 `` |
| `` DefaultColor `` | `` FLinearColor `` | — | `` (R=0.000000,G=0.000000,B=0.000000,A=1.000000) `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:SetColorListChannelsFromVectors ``

## `` GeometryScriptLibrary_ListUtilityFunctions:SetColorListItem ``

Обновляет значение FLinearColor, хранящееся в списке цветов в указанном месте.
Если индекс недействителен, операция будет признана неудачной и для bValidIndex будет установлено значение false.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ColorList `` | `` FGeometryScriptColorList `` | out, reference | — |
| `` Index `` | `` int32 `` | — | — |
| `` NewColor `` | `` FLinearColor `` | — | — |
| `` bIsValidIndex `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:SetColorListItem ``

## `` GeometryScriptLibrary_ListUtilityFunctions:SetIndexListItem ``

Обновляет значение, связанное с индексом в списке индексов.
Если индекс недействителен, операция будет признана неудачной и для bValidIndex будет установлено значение false при возврате результата.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` IndexList `` | `` FGeometryScriptIndexList `` | out, reference | — |
| `` Index `` | `` int32 `` | — | — |
| `` NewValue `` | `` int32 `` | — | — |
| `` bIsValidIndex `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:SetIndexListItem ``

## `` GeometryScriptLibrary_ListUtilityFunctions:SetScalarListItem ``

Обновляет значение, связанное с индексом в списке скаляров.
Если индекс недействителен, операция будет признана неудачной и для bValidIndex будет установлено значение false.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ScalarList `` | `` FGeometryScriptScalarList `` | out, reference | — |
| `` Index `` | `` int32 `` | — | — |
| `` NewValue `` | `` double `` | — | — |
| `` bIsValidIndex `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:SetScalarListItem ``

## `` GeometryScriptLibrary_ListUtilityFunctions:SetUVListComponentFromScalars ``

Задаёт указанный компонент списка UV-развёрток из соответствующих значений в списке скаляров, изменяя при необходимости размер списка UV-развёрток

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UVList `` | `` FGeometryScriptUVList `` | out, reference | — |
| `` ScalarList `` | `` FGeometryScriptScalarList `` | — | — |
| `` UVComponent `` | `` int32 `` | — | `` 0 `` |
| `` DefaultUV `` | `` FVector2D `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:SetUVListComponentFromScalars ``

## `` GeometryScriptLibrary_ListUtilityFunctions:SetUVListItem ``

Обновляет значение FVector2D, сохранённое в списке UV-развёртки в указанном месте.
Если индекс недействителен, операция будет признана неудачной и для bValidIndex при возврате результата будет установлено значение false.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UVList `` | `` FGeometryScriptUVList `` | out, reference | — |
| `` Index `` | `` int32 `` | — | — |
| `` NewUV `` | `` FVector2D `` | — | — |
| `` bIsValidIndex `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:SetUVListItem ``

## `` GeometryScriptLibrary_ListUtilityFunctions:SetVectorListComponentFromScalars ``

Задаёт указанный компонент списка векторов из соответствующих значений в списке скаляров, изменяя при необходимости размер списка векторов

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorList `` | `` FGeometryScriptVectorList `` | out, reference | — |
| `` ScalarList `` | `` FGeometryScriptScalarList `` | — | — |
| `` VectorComponent `` | `` int32 `` | — | `` 0 `` |
| `` DefaultVector `` | `` FVector `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:SetVectorListComponentFromScalars ``

## `` GeometryScriptLibrary_ListUtilityFunctions:SetVectorListComponentsFromUVs ``

Задаёт указанные компоненты списка векторов из соответствующих значений в списке UV-развёрток, изменяя при необходимости размер списка векторов

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorList `` | `` FGeometryScriptVectorList `` | out, reference | — |
| `` UVList `` | `` FGeometryScriptUVList `` | — | — |
| `` UToVectorComponent `` | `` int32 `` | — | `` 0 `` |
| `` VToVectorComponent `` | `` int32 `` | — | `` 1 `` |
| `` DefaultVector `` | `` FVector `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:SetVectorListComponentsFromUVs ``

## `` GeometryScriptLibrary_ListUtilityFunctions:SetVectorListItem ``

Обновляет значение FVector, сохранённое в списке вектора в указанном месте.
Если индекс недействителен, операция будет признана неудачной и для bValidIndex будет установлено значение false.

Результат — `` void ``.

Категория — GeometryScript|ListUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorList `` | `` FGeometryScriptVectorList `` | out, reference | — |
| `` Index `` | `` int32 `` | — | — |
| `` NewValue `` | `` FVector `` | — | — |
| `` bIsValidIndex `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_ListUtilityFunctions:SetVectorListItem ``

## `` GeometryScriptLibrary_MeshBakeFunctions:BakeTexture ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<UTexture2D*> ``.

Категория — GeometryScript|Bake.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TargetTransform `` | `` FTransform `` | — | — |
| `` TargetOptions `` | `` FGeometryScriptBakeTargetMeshOptions `` | — | — |
| `` SourceMesh `` | `` UDynamicMesh* `` | — | — |
| `` SourceTransform `` | `` FTransform `` | — | — |
| `` SourceOptions `` | `` FGeometryScriptBakeSourceMeshOptions `` | — | — |
| `` BakeTypes `` | `` TArray<FGeometryScriptBakeTypeOptions> `` | out, reference, const | — |
| `` BakeOptions `` | `` FGeometryScriptBakeTextureOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBakeFunctions:BakeTexture ``

## `` GeometryScriptLibrary_MeshBakeFunctions:BakeTextureFromRenderCaptures ``

В метаданных движка назначение этой функции не описано.

Результат — `` FGeometryScriptRenderCaptureTextures ``.

Категория — GeometryScript|Bake.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TargetLocalToWorld `` | `` FTransform `` | — | — |
| `` TargetOptions `` | `` FGeometryScriptBakeTargetMeshOptions `` | — | — |
| `` SourceActors `` | `` TArray<AActor*> `` | const | — |
| `` BakeOptions `` | `` FGeometryScriptBakeRenderCaptureOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBakeFunctions:BakeTextureFromRenderCaptures ``

## `` GeometryScriptLibrary_MeshBakeFunctions:BakeVertex ``

В метаданных движка назначение этой функции не описано.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Bake.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TargetTransform `` | `` FTransform `` | — | — |
| `` TargetOptions `` | `` FGeometryScriptBakeTargetMeshOptions `` | — | — |
| `` SourceMesh `` | `` UDynamicMesh* `` | — | — |
| `` SourceTransform `` | `` FTransform `` | — | — |
| `` SourceOptions `` | `` FGeometryScriptBakeSourceMeshOptions `` | — | — |
| `` BakeTypes `` | `` FGeometryScriptBakeOutputType `` | — | — |
| `` BakeOptions `` | `` FGeometryScriptBakeVertexOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBakeFunctions:BakeVertex ``

## `` GeometryScriptLibrary_MeshBakeFunctions:ConvertBakeResolutionToInt ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — GeometryScript|Bake.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BakeResolution `` | `` EGeometryScriptBakeResolution `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBakeFunctions:ConvertBakeResolutionToInt ``

## `` GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeAmbientOcclusion ``

В метаданных движка назначение этой функции не описано.

Результат — `` FGeometryScriptBakeTypeOptions ``.

Категория — GeometryScript|Bake.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OcclusionRays `` | `` int32 `` | — | `` 16 `` |
| `` MaxDistance `` | `` float `` | — | `` 0.000000 `` |
| `` SpreadAngle `` | `` float `` | — | `` 180.000000 `` |
| `` BiasAngle `` | `` float `` | — | `` 15.000000 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeAmbientOcclusion ``

## `` GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeBentNormal ``

В метаданных движка назначение этой функции не описано.

Результат — `` FGeometryScriptBakeTypeOptions ``.

Категория — GeometryScript|Bake.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OcclusionRays `` | `` int32 `` | — | `` 16 `` |
| `` MaxDistance `` | `` float `` | — | `` 0.000000 `` |
| `` SpreadAngle `` | `` float `` | — | `` 180.000000 `` |
| `` NormalSpace `` | `` EGeometryScriptBakeNormalSpace `` | — | `` Tangent `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeBentNormal ``

## `` GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeConstant ``

В метаданных движка назначение этой функции не описано.

Результат — `` FGeometryScriptBakeTypeOptions ``.

Категория — GeometryScript|Bake.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` float `` | — | `` 0.000000 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeConstant ``

## `` GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeCurvature ``

В метаданных движка назначение этой функции не описано.

Результат — `` FGeometryScriptBakeTypeOptions ``.

Категория — GeometryScript|Bake.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CurvatureType `` | `` EGeometryScriptBakeCurvatureTypeMode `` | — | `` Mean `` |
| `` ColorMapping `` | `` EGeometryScriptBakeCurvatureColorMode `` | — | `` Grayscale `` |
| `` ColorRangeMultiplier `` | `` float `` | — | `` 1.000000 `` |
| `` MinRangeMultiplier `` | `` float `` | — | `` 0.000000 `` |
| `` Clamping `` | `` EGeometryScriptBakeCurvatureClampMode `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeCurvature ``

## `` GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeFaceNormal ``

В метаданных движка назначение этой функции не описано.

Результат — `` FGeometryScriptBakeTypeOptions ``.

Категория — GeometryScript|Bake.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeFaceNormal ``

## `` GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeHeight ``

В метаданных движка назначение этой функции не описано.

Результат — `` FGeometryScriptBakeTypeOptions ``.

Категория — GeometryScript|Bake.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RangeMode `` | `` EGeometryScriptBakeHeightRangeMode `` | — | `` Absolute `` |
| `` InnerDistance `` | `` float `` | — | `` -1.000000 `` |
| `` OuterDistance `` | `` float `` | — | `` 1.000000 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeHeight ``

## `` GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeMaterialID ``

В метаданных движка назначение этой функции не описано.

Результат — `` FGeometryScriptBakeTypeOptions ``.

Категория — GeometryScript|Bake.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeMaterialID ``

## `` GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeMultiTexture ``

В метаданных движка назначение этой функции не описано.

Результат — `` FGeometryScriptBakeTypeOptions ``.

Категория — GeometryScript|Bake.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialIDSourceTextures `` | `` TArray<UTexture2D*> `` | out, reference, const | — |
| `` SourceUVLayer `` | `` int32 `` | — | `` 0 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeMultiTexture ``

## `` GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeObjectNormal ``

В метаданных движка назначение этой функции не описано.

Результат — `` FGeometryScriptBakeTypeOptions ``.

Категория — GeometryScript|Bake.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeObjectNormal ``

## `` GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypePosition ``

В метаданных движка назначение этой функции не описано.

Результат — `` FGeometryScriptBakeTypeOptions ``.

Категория — GeometryScript|Bake.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypePosition ``

## `` GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeTangentNormal ``

В метаданных движка назначение этой функции не описано.

Результат — `` FGeometryScriptBakeTypeOptions ``.

Категория — GeometryScript|Bake.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeTangentNormal ``

## `` GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeTexture ``

В метаданных движка назначение этой функции не описано.

Результат — `` FGeometryScriptBakeTypeOptions ``.

Категория — GeometryScript|Bake.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceTexture `` | `` UTexture2D* `` | — | `` None `` |
| `` SourceUVLayer `` | `` int32 `` | — | `` 0 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeTexture ``

## `` GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeUVShell ``

В метаданных движка назначение этой функции не описано.

Результат — `` FGeometryScriptBakeTypeOptions ``.

Категория — GeometryScript|Bake.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceUVLayer `` | `` int32 `` | — | `` 0 `` |
| `` WireframeThickness `` | `` float `` | — | `` 1.000000 `` |
| `` WireframeColor `` | `` FLinearColor `` | — | `` (R=0.000000,G=0.000000,B=1.000000,A=1.000000) `` |
| `` ShellColor `` | `` FLinearColor `` | — | `` (R=0.500000,G=0.500000,B=0.500000,A=1.000000) `` |
| `` BackgroundColor `` | `` FLinearColor `` | — | `` (R=0.000000,G=0.000000,B=0.000000,A=0.000000) `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeUVShell ``

## `` GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeVertexColor ``

В метаданных движка назначение этой функции не описано.

Результат — `` FGeometryScriptBakeTypeOptions ``.

Категория — GeometryScript|Bake.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBakeFunctions:MakeBakeTypeVertexColor ``

## `` GeometryScriptLibrary_MeshBasicEditFunctions:AddTriangleToMesh ``

Добавляет треугольник (триоль идентификаторов вершин) в сетку и обновляет список новых индексов полученным идентификатором треугольника.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshEdits.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` NewTriangle `` | `` FIntVector `` | — | — |
| `` NewTriangleIndex `` | `` int32 `` | out | — |
| `` NewTriangleGroupID `` | `` int32 `` | — | `` 0 `` |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBasicEditFunctions:AddTriangleToMesh ``

## `` GeometryScriptLibrary_MeshBasicEditFunctions:AddTrianglesToMesh ``

Добавляет список треугольников в сетку и заполняет список новых индексов соответствующими идентификаторами новых треугольников.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshEdits.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` NewTrianglesList `` | `` FGeometryScriptTriangleList `` | — | — |
| `` NewIndicesList `` | `` FGeometryScriptIndexList `` | out | — |
| `` NewTriangleGroupID `` | `` int32 `` | — | `` 0 `` |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBasicEditFunctions:AddTrianglesToMesh ``

## `` GeometryScriptLibrary_MeshBasicEditFunctions:AddVertexToMesh ``

Добавляет новую вершину в сетку и возвращает новый идентификатор вершины (NewVertexIndex).

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshEdits.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` NewPosition `` | `` FVector `` | — | — |
| `` NewVertexIndex `` | `` int32 `` | out | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBasicEditFunctions:AddVertexToMesh ``

## `` GeometryScriptLibrary_MeshBasicEditFunctions:AddVerticesToMesh ``

Добавляет список вершин в сетку и заполняет NewIndicesList соответствующими идентификаторами новых вершин.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshEdits.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` NewPositionsList `` | `` FGeometryScriptVectorList `` | — | — |
| `` NewIndicesList `` | `` FGeometryScriptIndexList `` | out | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBasicEditFunctions:AddVerticesToMesh ``

## `` GeometryScriptLibrary_MeshBasicEditFunctions:AppendBuffersToMesh ``

Добавляет набор вершин/треугольников к сетке с нормалями, UV-развёртками и цветами; возвращает новые индексы треугольников

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshEdits.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Buffers `` | `` FGeometryScriptSimpleMeshBuffers `` | out, reference, const | — |
| `` NewTriangleIndicesList `` | `` FGeometryScriptIndexList `` | out | — |
| `` MaterialID `` | `` int32 `` | — | `` 0 `` |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBasicEditFunctions:AppendBuffersToMesh ``

## `` GeometryScriptLibrary_MeshBasicEditFunctions:AppendMesh ``

Применить преобразование добавления к сетке добавления, а затем добавить его геометрию к целевой сетке.
@param AppendOptions Управление способом обработки таких элементов, как атрибуты сетки, когда одна сетка добавляется к другой.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshEdits.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` AppendMesh `` | `` UDynamicMesh* `` | — | — |
| `` AppendTransform `` | `` FTransform `` | — | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |
| `` AppendOptions `` | `` FGeometryScriptAppendMeshOptions `` | — | `` () `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBasicEditFunctions:AppendMesh ``

## `` GeometryScriptLibrary_MeshBasicEditFunctions:AppendMeshRepeated ``

Повторно применить AppendTransform к AppendMesh, каждый раз добавляя геометрию в TargetMesh.
@param RepeatCount Количество раз, сколько нужно повторить цикл преобразование-добавление
@param bApplyTransformToFirstInstance При значении true AppendTransform применяется перед первым добавлением сетки, в противном случае — применяется после
@param AppendOptions Управление способом обработки таких элементов, как атрибуты сетки, когда одна сетка добавляется к другой

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshEdits.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` AppendMesh `` | `` UDynamicMesh* `` | — | — |
| `` AppendTransform `` | `` FTransform `` | — | — |
| `` RepeatCount `` | `` int32 `` | — | `` 1 `` |
| `` bApplyTransformToFirstInstance `` | `` bool `` | — | `` true `` |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |
| `` AppendOptions `` | `` FGeometryScriptAppendMeshOptions `` | — | `` () `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBasicEditFunctions:AppendMeshRepeated ``

## `` GeometryScriptLibrary_MeshBasicEditFunctions:AppendMeshRepeatedWithMaterials ``

Повторно применить AppendTransform к AppendMesh, каждый раз добавляя геометрию в TargetMesh.
Кроме того, комбинирует списки материалов целевой и добавочной сеток, а также обновляет получаемые материалы сетки для ссылки на комбинированный список.
@param RepeatCount Количество раз, сколько нужно повторить цикл преобразование-добавление
@param bApplyTransformToFirstInstance При значении true AppendTransform применяется перед первым добавлением сетки, в противном случае — применяется после
@param AppendOptions Управление способом обработки таких элементов, как атрибуты сетки, когда одна сетка добавляется к другой

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshEdits.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TargetMeshMaterialList `` | `` TArray<UMaterialInterface*> `` | out, reference, const | — |
| `` AppendMesh `` | `` UDynamicMesh* `` | — | — |
| `` AppendMeshMaterialList `` | `` TArray<UMaterialInterface*> `` | out, reference, const | — |
| `` ResultMeshMaterialList `` | `` TArray<UMaterialInterface*> `` | out | — |
| `` AppendTransform `` | `` FTransform `` | — | — |
| `` RepeatCount `` | `` int32 `` | — | `` 1 `` |
| `` bApplyTransformToFirstInstance `` | `` bool `` | — | `` true `` |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |
| `` AppendOptions `` | `` FGeometryScriptAppendMeshOptions `` | — | `` () `` |
| `` bCompactAppendedMaterials `` | `` bool `` | — | `` true `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBasicEditFunctions:AppendMeshRepeatedWithMaterials ``

## `` GeometryScriptLibrary_MeshBasicEditFunctions:AppendMeshTransformed ``

Для каждого преобразования в AppendTransforms применить преобразование к AppendMesh, а затем добавить его геометрию в TargetMesh.
@param ConstantTransform Постоянное преобразование будет применяться после каждого преобразования добавления
@param bConstantTransformIsRelative Если true, постоянное преобразование применяется "в кадре" преобразования добавления; в противном случае оно применяется как второстепенное преобразование в локальных координатах (например, вращение вокруг оси X AppendTransform, а не вокруг локальной оси X)
@param AppendOptions Управление способом обработки таких элементов, как атрибуты сетки, когда одна сетка добавляется к другой

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshEdits.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` AppendMesh `` | `` UDynamicMesh* `` | — | — |
| `` AppendTransforms `` | `` TArray<FTransform> `` | out, reference, const | — |
| `` ConstantTransform `` | `` FTransform `` | — | — |
| `` bConstantTransformIsRelative `` | `` bool `` | — | `` true `` |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |
| `` AppendOptions `` | `` FGeometryScriptAppendMeshOptions `` | — | `` () `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBasicEditFunctions:AppendMeshTransformed ``

## `` GeometryScriptLibrary_MeshBasicEditFunctions:AppendMeshTransformedWithMaterials ``

Для каждого преобразования в AppendTransforms применить преобразование к AppendMesh, а затем добавить его геометрию в TargetMesh.
Кроме того, комбинирует списки материалов целевой и добавочной сеток, а также обновляет получаемые материалы сетки для ссылки на комбинированный список.
@param ConstantTransform Постоянное преобразование будет применяться после каждого добавочного преобразования
@param bConstantTransformIsRelative Если true, постоянное преобразование применяется "в кадре" добавочного преобразования; в противном случае оно применяется как второстепенное преобразование в локальных координатах (например, вращение вокруг оси X AppendTransform, а не вокруг локальной оси X)
@param AppendOptions Управление способом обработки таких элементов, как атрибуты сетки, когда одна сетка добавляется к другой

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshEdits.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TargetMeshMaterialList `` | `` TArray<UMaterialInterface*> `` | out, reference, const | — |
| `` AppendMesh `` | `` UDynamicMesh* `` | — | — |
| `` AppendMeshMaterialList `` | `` TArray<UMaterialInterface*> `` | out, reference, const | — |
| `` ResultMeshMaterialList `` | `` TArray<UMaterialInterface*> `` | out | — |
| `` AppendTransforms `` | `` TArray<FTransform> `` | out, reference, const | — |
| `` ConstantTransform `` | `` FTransform `` | — | — |
| `` bConstantTransformIsRelative `` | `` bool `` | — | `` true `` |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |
| `` AppendOptions `` | `` FGeometryScriptAppendMeshOptions `` | — | `` () `` |
| `` bCompactAppendedMaterials `` | `` bool `` | — | `` true `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBasicEditFunctions:AppendMeshTransformedWithMaterials ``

## `` GeometryScriptLibrary_MeshBasicEditFunctions:AppendMeshWithMaterials ``

Применить добавочное преобразование к добавочной сетке, а затем добавить его геометрию к целевой сетке.
Кроме того, комбинирует списки материалов целевой и добавочной сеток, а также обновляет получаемые материалы сетки для ссылки на комбинированный список.
@param AppendOptions Управление способом обработки таких элементов, как атрибуты сетки, когда одна сетка добавляется к другой.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshEdits.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TargetMeshMaterialList `` | `` TArray<UMaterialInterface*> `` | out, reference, const | — |
| `` AppendMesh `` | `` UDynamicMesh* `` | — | — |
| `` AppendMeshMaterialList `` | `` TArray<UMaterialInterface*> `` | out, reference, const | — |
| `` ResultMeshMaterialList `` | `` TArray<UMaterialInterface*> `` | out | — |
| `` AppendTransform `` | `` FTransform `` | — | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |
| `` AppendOptions `` | `` FGeometryScriptAppendMeshOptions `` | — | `` () `` |
| `` bCompactAppendedMaterials `` | `` bool `` | — | `` true `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBasicEditFunctions:AppendMeshWithMaterials ``

## `` GeometryScriptLibrary_MeshBasicEditFunctions:DeleteSelectedTrianglesFromMesh ``

Удаляет указанные треугольники, определённые выбором сетки, из сетки.
При возврате значение переменной NumDeleted будет содержать фактическое количество удалённых треугольников.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshEdits.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` NumDeleted `` | `` int32 `` | out | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBasicEditFunctions:DeleteSelectedTrianglesFromMesh ``

## `` GeometryScriptLibrary_MeshBasicEditFunctions:DeleteTriangleFromMesh ``

Удаляет треугольник из сетки по идентификатору треугольника.
Если удаление не удалось, например если указанный треугольник не является элементом сетки, флаг bWasTriangleDelete получит значение false.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshEdits.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleID `` | `` int32 `` | — | — |
| `` bWasTriangleDeleted `` | `` bool `` | out | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBasicEditFunctions:DeleteTriangleFromMesh ``

## `` GeometryScriptLibrary_MeshBasicEditFunctions:DeleteTrianglesFromMesh ``

Удаляет список треугольников из сетки.
При возврате значение переменной NumDeleted будет содержать фактическое количество удалённых треугольников.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshEdits.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleList `` | `` FGeometryScriptIndexList `` | — | — |
| `` NumDeleted `` | `` int32 `` | out | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBasicEditFunctions:DeleteTrianglesFromMesh ``

## `` GeometryScriptLibrary_MeshBasicEditFunctions:DeleteVertexFromMesh ``

Удаляет вершину из сетки, как указано в VertexID.
Если удаление не удалось, например если указанная вершина не является элементом сетки, флаг bWasVertexDeleted получит значение false.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshEdits.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` VertexID `` | `` int32 `` | — | — |
| `` bWasVertexDeleted `` | `` bool `` | out | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBasicEditFunctions:DeleteVertexFromMesh ``

## `` GeometryScriptLibrary_MeshBasicEditFunctions:DeleteVerticesFromMesh ``

Удаляет список вершин из сетки.
При возврате значение переменной NumDeleted будет содержать фактическое количество удалённых вершин.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshEdits.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` VertexList `` | `` FGeometryScriptIndexList `` | — | — |
| `` NumDeleted `` | `` int32 `` | out | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBasicEditFunctions:DeleteVerticesFromMesh ``

## `` GeometryScriptLibrary_MeshBasicEditFunctions:DiscardMeshAttributes ``

В метаданных движка назначение этой функции не описано.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshEdits.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBasicEditFunctions:DiscardMeshAttributes ``

## `` GeometryScriptLibrary_MeshBasicEditFunctions:MergeMeshVertexPair ``

Попытаться объединить две вершины и сообщить, удалось их объединить или нет.
Обратите внимание: объединение некоторых можно предотвратить, так как они создаются на рёбрах, которые не входят в множество сетки и не поддерживаются.

@param TargetMesh Сетка, на которой объединяются вершины
@param VertexKeep Вершина, остающаяся после объединения
@param VertexDiscard Вершина, не остающаяся после объединения
@param Options Настройки объединения, управляющие тем, какие объединения допускаются
@param bSuccess Флаг, указывающий, что объединения завершено успешно
@param InterpParam Настройки интерполяции позиции, в которую смещается остающаяся вершина — Lerp(VertexKeep Position, VertexDiscard Position, InterpParam)
@param bDeferChangeNotifications Будет или нет задержка уведомления об изменениях после этой операции

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshEdits.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` VertexKeep `` | `` int32 `` | — | — |
| `` VertexDiscard `` | `` int32 `` | — | — |
| `` Options `` | `` FGeometryScriptMergeVertexOptions `` | — | — |
| `` bSuccess `` | `` bool `` | out | — |
| `` InterpParam `` | `` double `` | — | `` 0.500000 `` |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBasicEditFunctions:MergeMeshVertexPair ``

## `` GeometryScriptLibrary_MeshBasicEditFunctions:MergeMeshVerticesInSelections ``

Попытаться объединить вершины в одном выделении с ближайшими к ним вершинами во втором выделении в пределах порогового расстояния.
Обратите внимание: объединение некоторых можно предотвратить, так как они создаются на рёбрах, которые не входят в множество сетки и не поддерживаются.

@param TargetMesh Сетка, на которой объединяются вершины
@param SelectionKeep Выделенные вершины, которые будут объединены с SelectionDiscard, рассматриваются как "остающиеся" для целей интерполяции.
@param SelectionDiscard Выделенные вершины, которые будут объединены с SelectionKeep. Примечание. Если вершина присутствует в обоих выделениях, она будет рассматриваться, как если бы она находилась только в SelectionKeep.
@param Options Настройки объединения, управляющие тем, какие объединения допускаются
@param NumMerged Количество объединённых вершин
@param InterpParam Настройки интерполяции позиции, в которую смещается остающаяся вершина — Lerp(VertexKeep Position, VertexDiscard Position, InterpParam)
@param DistanceThreshold Пороговое значение, дальше которого вершины объединяться не будут
@param bDeferChangeNotifications Будет или нет задержка уведомления об изменениях после этой операции

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshEdits.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` SelectionKeep `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` SelectionDiscard `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Options `` | `` FGeometryScriptMergeVertexOptions `` | — | — |
| `` NumMerged `` | `` int32 `` | out | — |
| `` InterpParam `` | `` double `` | — | `` 0.500000 `` |
| `` DistanceThreshold `` | `` double `` | — | `` 1.000000 `` |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBasicEditFunctions:MergeMeshVerticesInSelections ``

## `` GeometryScriptLibrary_MeshBasicEditFunctions:SetAllMeshVertexPositions ``

Установить все положения вершин в TargetMesh в указанные положения.
@param PositionList Новые положения вершин. Размер должен быть меньше или равен MaxVertexID в TargetMesh (т. е. зазоры возможны).

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshEdits.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PositionList `` | `` FGeometryScriptVectorList `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBasicEditFunctions:SetAllMeshVertexPositions ``

## `` GeometryScriptLibrary_MeshBasicEditFunctions:SetVertexPosition ``

В метаданных движка назначение этой функции не описано.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshEdits.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` VertexID `` | `` int32 `` | — | — |
| `` NewPosition `` | `` FVector `` | — | — |
| `` bIsValidVertex `` | `` bool `` | out | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBasicEditFunctions:SetVertexPosition ``

## `` GeometryScriptLibrary_MeshBoneWeightFunctions:BlendBoneWeights ``

Смешивает два значения веса кости, используя значение альфа-канала в диапазоне от 0 до 1 включительно. Если значение альфа-канала равно 0, то используются значения веса из BoneWeightsA,
а если 1, то только значения веса из BoneWeightsB. Любое значение в пределах этих значений веса линейно интерполируется.
Каждый вес кости из любого массива с тем же индексом кости интерполируется линейно. Считается, что любой вес кости, которого нет в
BoneWeightsA или BoneWeightsB, существует и имеет значение 0. После смешивания результат повторно нормализуется и сортируется.
Значения, которые ниже порога влияния или превышают лимит веса кости по умолчанию (в данный момент стоит 12), отбрасываются.
@param BoneWeightsA Список значений веса костей для смешивания, при котором его влияние является наибольшим при значении альфа-канала 0 и наименьшим при значении альфа-канала 1.
@param BoneWeightsB Список значений веса костей для смешивания, при котором его влияние является наибольшим при значении альфа-канала 1 и наименьшим при значении альфа-канала 0.
@param Alpha Коэффициент смешивания в диапазоне от 0 до 1 включительно. Значения за пределами этого диапазона ограничиваются.
@param Result Результат смешивания двух массивов значений веса костей.

Результат — `` void ``.

Категория — GeometryScript|MeshQueries|BoneWeights.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoneWeightsA `` | `` TArray<FGeometryScriptBoneWeight> `` | out, reference, const | — |
| `` BoneWeightsB `` | `` TArray<FGeometryScriptBoneWeight> `` | out, reference, const | — |
| `` Alpha `` | `` float `` | — | — |
| `` Result `` | `` TArray<FGeometryScriptBoneWeight> `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBoneWeightFunctions:BlendBoneWeights ``

## `` GeometryScriptLibrary_MeshBoneWeightFunctions:ComputeSmoothBoneWeights ``

Рассчитывает для заданной сетки гладкие привязки оболочки к заданному скелету.
@param Skeleton Скелет для расчёта привязки значений веса оболочки.
@param Options Настройки, задающие алгоритм привязки.
@param Profile Профиль значения веса оболочки, обновляемый с помощью гладких привязок.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries|BoneWeights.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Skeleton `` | `` USkeleton* `` | — | — |
| `` Options `` | `` FGeometryScriptSmoothBoneWeightsOptions `` | — | — |
| `` Profile `` | `` FGeometryScriptBoneWeightProfile `` | — | `` () `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBoneWeightFunctions:ComputeSmoothBoneWeights ``

## `` GeometryScriptLibrary_MeshBoneWeightFunctions:CopyBonesFromMesh ``

Копировать атрибуты костей (скелет) из SourceMesh в TargetMesh.
@param SourceMesh Сетка, из которой копируются атрибуты костей.
@param TargetMesh Сетка, в которую копируются атрибуты костей.
@param Options Объект настройки для управления способом копирования.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries|BoneWeights.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceMesh `` | `` UDynamicMesh* `` | — | — |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptCopyBonesFromMeshOptions `` | — | `` () `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBoneWeightFunctions:CopyBonesFromMesh ``

## `` GeometryScriptLibrary_MeshBoneWeightFunctions:CopyBonesFromSkeleton ``

Копировать атрибуты костей (скелет) из SourceSkeleton в TargetMesh.
@param SourceSkeleton Ресурс скелета, из которой копируются атрибуты костей.
@param TargetMesh Сетка, в которую копируются атрибуты костей.
@param Options Объект настройки для управления способом копирования.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries|BoneWeights.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceSkeleton `` | `` USkeleton* `` | — | — |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptCopyBonesFromMeshOptions `` | — | `` () `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBoneWeightFunctions:CopyBonesFromSkeleton ``

## `` GeometryScriptLibrary_MeshBoneWeightFunctions:DiscardBonesFromMesh ``

Отменить атрибуты костей (скелета) из TargetMesh.
@param TargetMesh Сетка, в которой отменяются атрибуты костей.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries|BoneWeights.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBoneWeightFunctions:DiscardBonesFromMesh ``

## `` GeometryScriptLibrary_MeshBoneWeightFunctions:GetAllBonesInfo ``

Получить массив костей, представляющих скелет. Каждая запись содержит информацию о кости.

@param TargetMesh Сетка, содержащая атрибуты кости.
@param BonesInfo Информация о скелете.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries|BoneWeights.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` BonesInfo `` | `` TArray<FGeometryScriptBoneInfo> `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBoneWeightFunctions:GetAllBonesInfo ``

## `` GeometryScriptLibrary_MeshBoneWeightFunctions:GetBoneChildren ``

Получить информацию о дочерних элементах кости.

@param TargetMesh Сетка, содержащая атрибуты кости.
@param BoneName Название кости.
@param bRecursive Если true, также рекурсивно добавляются дочерние элементы на более низких уровнях иерархии.
@param bIsValidBoneName Установить значение true, если TargetMesh содержит кость с заданным названием, в противном случае — значение false.
@param ChildrenInfo Информация о дочерних элементах.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries|BoneWeights.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` BoneName `` | `` FName `` | — | — |
| `` bRecursive `` | `` bool `` | — | — |
| `` bIsValidBoneName `` | `` bool `` | out | — |
| `` ChildrenInfo `` | `` TArray<FGeometryScriptBoneInfo> `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBoneWeightFunctions:GetBoneChildren ``

## `` GeometryScriptLibrary_MeshBoneWeightFunctions:GetBoneIndex ``

В метаданных движка назначение этой функции не описано.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries|BoneWeights.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` BoneName `` | `` FName `` | — | — |
| `` bIsValidBoneName `` | `` bool `` | out | — |
| `` BoneIndex `` | `` int32 `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBoneWeightFunctions:GetBoneIndex ``

## `` GeometryScriptLibrary_MeshBoneWeightFunctions:GetBoneInfo ``

Получить информацию о кости.

@param TargetMesh Сетка, содержащая атрибуты кости.
@param BoneName Название кости.
@param bIsValidBoneName Установить значение true, если TargetMesh содержит кость с заданным названием, в противном случае — значение false.
@param BoneInfo Информация о кости.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries|BoneWeights.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` BoneName `` | `` FName `` | — | — |
| `` bIsValidBoneName `` | `` bool `` | out | — |
| `` BoneInfo `` | `` FGeometryScriptBoneInfo `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBoneWeightFunctions:GetBoneInfo ``

## `` GeometryScriptLibrary_MeshBoneWeightFunctions:GetLargestVertexBoneWeight ``

Вернуть вес кости/оболочки с максимальным весом в заданной вершине TargetMesh
@param VertexID Запрашиваемая вершина
@param BoneWeight Индекс и вес кости, который, как оказалось, имеет максимальный вес
@param bHasValidBoneWeights Возвращается значение true, если вершина имеет значения веса костей в заданном профиле и был найден наибольший вес
@param Profile Идентификатор профиля веса кости/оболочки

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries|BoneWeights.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` VertexID `` | `` int32 `` | — | — |
| `` BoneWeight `` | `` FGeometryScriptBoneWeight `` | out | — |
| `` bHasValidBoneWeights `` | `` bool `` | out | — |
| `` Profile `` | `` FGeometryScriptBoneWeightProfile `` | — | `` () `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBoneWeightFunctions:GetLargestVertexBoneWeight ``

## `` GeometryScriptLibrary_MeshBoneWeightFunctions:GetMaxBoneWeightIndex ``

Определить индекс веса самой большой кости из имеющихся на сетке
@param bHasBoneWeights будет возвращено со значением true, если запрашиваемый профиль веса кости существует
@param MaxBoneIndex здесь будет возвращаться максимальный индекс кости, или –1, если индексы костей отсутствуют
@param Profile идентификатор для профиля веса кости/образа

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries|BoneWeights.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` bHasBoneWeights `` | `` bool `` | out | — |
| `` MaxBoneIndex `` | `` int32 `` | out | — |
| `` Profile `` | `` FGeometryScriptBoneWeightProfile `` | — | `` () `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBoneWeightFunctions:GetMaxBoneWeightIndex ``

## `` GeometryScriptLibrary_MeshBoneWeightFunctions:GetRootBoneName ``

Получить название корневой кости.

@param TargetMesh Сетка, содержащая атрибуты кости.
@param BoneName Название корневой кости.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries|BoneWeights.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` BoneName `` | `` FName `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBoneWeightFunctions:GetRootBoneName ``

## `` GeometryScriptLibrary_MeshBoneWeightFunctions:GetVertexBoneWeights ``

Вернуть массив значений веса костей/оболочки в заданной вершине TargetMesh
@param VertexID Запрашиваемая вершина
@param BoneWeights Выходной массив пар "индекс/вес" костей для заданной вершины
@param bHasValidBoneWeights возвращается со значением true, если вершина имеет значения веса костей в заданном профиле, т. е. массив BoneWeights является действительным
@param Profile Идентификатор профиля значений веса костей/оболочки

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries|BoneWeights.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` VertexID `` | `` int32 `` | — | — |
| `` BoneWeights `` | `` TArray<FGeometryScriptBoneWeight> `` | out | — |
| `` bHasValidBoneWeights `` | `` bool `` | out | — |
| `` Profile `` | `` FGeometryScriptBoneWeightProfile `` | — | `` () `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBoneWeightFunctions:GetVertexBoneWeights ``

## `` GeometryScriptLibrary_MeshBoneWeightFunctions:MeshCopyBoneWeights ``

Копирует все значения веса костей из исходного профиля в целевой профиль в той же сетке, заменяя все
значения веса, существовавшие в целевом профиле. Если исходный профиль или целевой профиль не существовали,
для bProfileExisted будет задано значение false, и значения веса не будут копироваться.
@param bProfileExisted возвращает значение true, если существуют оба запрошенных профиля веса костей
@param TargetProfile Профиль веса образа, в который выполняется копирование.
@param SourceProfile Профиль веса образа, из которого выполняется копирование.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries|BoneWeights.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` bProfileExisted `` | `` bool `` | out | — |
| `` TargetProfile `` | `` FGeometryScriptBoneWeightProfile `` | — | — |
| `` SourceProfile `` | `` FGeometryScriptBoneWeightProfile `` | — | `` () `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBoneWeightFunctions:MeshCopyBoneWeights ``

## `` GeometryScriptLibrary_MeshBoneWeightFunctions:MeshCreateBoneWeights ``

Создать новый атрибут BoneWeights для TargetMesh, если он ещё не существует. Если он существует
и в качестве значения параметра bReplaceExistingProfile передано true, атрибут будет удалён и добавлен снова, чтобы сбросить его.
@param bProfileExisted возвращается со значением true, если запрашиваемый профиль значений веса костей уже существует
@param bReplaceExistingProfile Если этот параметр имеет значение true и профиль уже существует, то он сбрасывается
@param Идентификатор профиля значений веса костей/оболочки

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries|BoneWeights.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` bProfileExisted `` | `` bool `` | out | — |
| `` bReplaceExistingProfile `` | `` bool `` | — | `` false `` |
| `` Profile `` | `` FGeometryScriptBoneWeightProfile `` | — | `` () `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBoneWeightFunctions:MeshCreateBoneWeights ``

## `` GeometryScriptLibrary_MeshBoneWeightFunctions:MeshHasBoneWeights ``

Проверяет, установлен ли в TargetMesh атрибут значений веса костей/оболочки для каждой вершины
@param bHasBoneWeights возвращается со значением true, если запрашиваемый профиль значений веса костей существует
@param Profile Идентификатор профиля значений веса костей/оболочки

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries|BoneWeights.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` bHasBoneWeights `` | `` bool `` | out | — |
| `` Profile `` | `` FGeometryScriptBoneWeightProfile `` | — | `` () `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBoneWeightFunctions:MeshHasBoneWeights ``

## `` GeometryScriptLibrary_MeshBoneWeightFunctions:PruneBoneWeights ``

Обрезает заданные кости от любого назначения веса кости в заданном профиле.
Значения веса костей переназначаются в зависимости от типа переназначения, заданного в настройках.
Если обрезаемые кости представляют единственный источник веса костей на вершине,
в качестве такого источника назначается родительская кость.
Кости обрезаются поочерёдно от листьев к корням, чтобы назначение значений
веса было прогрессивным в случае обрезки нескольких костей на одной ветви.
@param BonesToPrune Список удаляемых костей.
@param Options Настройки, задающие алгоритм обрезки.
@param Profile Профиль веса оболочки, на основании которого обрезаются кости.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries|BoneWeights.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` BonesToPrune `` | `` TArray<FName> `` | out, reference, const | — |
| `` Options `` | `` FGeometryScriptPruneBoneWeightsOptions `` | — | — |
| `` Profile `` | `` FGeometryScriptBoneWeightProfile `` | — | `` () `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBoneWeightFunctions:PruneBoneWeights ``

## `` GeometryScriptLibrary_MeshBoneWeightFunctions:SetAllVertexBoneWeights ``

Установить для всех вершин TargetMesh указанные значения веса костей/оболочки
@param BoneWeights Входной массив пар "индекс/вес" костей для вершин
@param Идентификатор профиля значений веса костей/оболочки

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries|BoneWeights.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` BoneWeights `` | `` TArray<FGeometryScriptBoneWeight> `` | out, reference, const | — |
| `` Profile `` | `` FGeometryScriptBoneWeightProfile `` | — | `` () `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBoneWeightFunctions:SetAllVertexBoneWeights ``

## `` GeometryScriptLibrary_MeshBoneWeightFunctions:SetVertexBoneWeights ``

Установить значения веса костей/оболочки в заданной вершине TargetMesh
@param VertexID Вершина для обновления
@param BoneWeights Входной массив пар "индекс/вес" костей для вершины
@param bIsValidVertexID возвращается со значением true, если идентификатор вершины действителен
@param Идентификатор профиля значений веса костей/оболочки

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries|BoneWeights.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` VertexID `` | `` int32 `` | — | — |
| `` BoneWeights `` | `` TArray<FGeometryScriptBoneWeight> `` | out, reference, const | — |
| `` bIsValidVertexID `` | `` bool `` | out | — |
| `` Profile `` | `` FGeometryScriptBoneWeightProfile `` | — | `` () `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBoneWeightFunctions:SetVertexBoneWeights ``

## `` GeometryScriptLibrary_MeshBoneWeightFunctions:TransferBoneWeightsFromMesh ``

Переносит значения веса костей из SourceMesh в TargetMesh. Предполагается, что сетки совмещены. В противном случае
они совмещаются с помощью функции сценария геометрии TransformMesh.

@param SourceMesh Сетка, из которой переносятся значения веса.
@param TargetMesh Сетка, в которую переносятся значения веса.
@param Options Параметры, задающие алгоритм переноса значений веса.
@param Выбранный необязательный вложенный набор вершин целевой сетки, в который переносится вес.
Если значение остаётся пустым, вес оболочки будет переноситься во все вершины целевой сетки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries|BoneWeights.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceMesh `` | `` UDynamicMesh* `` | — | — |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptTransferBoneWeightsOptions `` | — | `` () `` |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | `` () `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBoneWeightFunctions:TransferBoneWeightsFromMesh ``

## `` GeometryScriptLibrary_MeshBooleanFunctions:ApplyMeshBoolean ``

Применяет логическую операцию (объединение, пересечение или вычитание) к целевой динамической сетке с учётом значения инструмента динамической сетки.
@param TargetMesh  Динамическая сетка, в которую вносятся изменения
@param TargetTransform  Используется для размещения TargetMesh
@param ToolMesh  Динамическая сетка, выступающая в качестве инструмента для рассечения
@param ToolTransform Используется для размещения ToolMesh
@param Operation Выбирает определённую логическую операцию
@param Options Выбирает дополнительные параметры, применяемые к результату

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Booleans.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TargetTransform `` | `` FTransform `` | — | — |
| `` ToolMesh `` | `` UDynamicMesh* `` | — | — |
| `` ToolTransform `` | `` FTransform `` | — | — |
| `` Operation `` | `` EGeometryScriptBooleanOperation `` | — | — |
| `` Options `` | `` FGeometryScriptMeshBooleanOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBooleanFunctions:ApplyMeshBoolean ``

## `` GeometryScriptLibrary_MeshBooleanFunctions:ApplyMeshIsoCurves ``

Вставить рёбра вдоль кривой, где интерполированные значения для каждой вершины соответствуют заданному изозначению

@param TargetMesh Обновляемая динамическая сетка.
@param Options Настройки обработки, выполняемой после вставки рёбер кривой
@param PerVertexValue Значения для интерполяции — должно быть по одному на каждую вершину
@param IsoValue Значение, при котором следует вставлять новую кривую

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Booleans.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptMeshIsoCurveOptions `` | — | — |
| `` PerVertexValue `` | `` FGeometryScriptScalarList `` | out, reference, const | — |
| `` IsoValue `` | `` float `` | — | `` 0.500000 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBooleanFunctions:ApplyMeshIsoCurves ``

## `` GeometryScriptLibrary_MeshBooleanFunctions:ApplyMeshMirror ``

Отражает сетку относительно плоскости с возможностью обрезки и склейки треугольников.
@param TargetMesh Динамическая сетка, которая будет обновлена операцией отражения.
@param MirrorFrame Определяет плоскость, используемую для отражения TargetMesh.
@param Options Выбирает дополнительную операцию очистки после применения отражения.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Booleans.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` MirrorFrame `` | `` FTransform `` | — | — |
| `` Options `` | `` FGeometryScriptMeshMirrorOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBooleanFunctions:ApplyMeshMirror ``

## `` GeometryScriptLibrary_MeshBooleanFunctions:ApplyMeshPlaneCut ``

Применяет к сетке обрезку по плоскости с возможным заполнением образовавшихся отверстий.
@param TargetMesh Динамическая сетка, которая будет обновлена в результате обрезки
@param CutFrame Определяет плоскость, используемую для обрезки TargetMesh
@param Options Выбирает дополнительные операции очистки после применения обрезки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Booleans.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` CutFrame `` | `` FTransform `` | — | — |
| `` Options `` | `` FGeometryScriptMeshPlaneCutOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBooleanFunctions:ApplyMeshPlaneCut ``

## `` GeometryScriptLibrary_MeshBooleanFunctions:ApplyMeshPlaneSlice ``

Разрезает сетку на две части с возможным заполнением отверстий.
@param TargetMesh Динамическая сетка, которая будет обновлена в результате разреза.
@param CutFrame определяет плоскость, используемую для разрезания TargetMesh.
@param Options Выбирает дополнительную операцию очистки после обрезки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Booleans.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` CutFrame `` | `` FTransform `` | — | — |
| `` Options `` | `` FGeometryScriptMeshPlaneSliceOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBooleanFunctions:ApplyMeshPlaneSlice ``

## `` GeometryScriptLibrary_MeshBooleanFunctions:ApplyMeshSelfUnion ``

Логическое объединение сеток (Mesh-Boolean-Union) — это объект для восстановления самопересечений, удаления геометрии со значениями с плавающей запятой и т. д.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Booleans.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptMeshSelfUnionOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshBooleanFunctions:ApplyMeshSelfUnion ``

## `` GeometryScriptLibrary_MeshComparisonFunctions:IsIntersectingMesh ``

Возвращает значение true, если две входные сетки (с опциональными преобразованиями) геометрически пересекаются.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Comparison.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TargetTransform `` | `` FTransform `` | — | — |
| `` OtherMesh `` | `` UDynamicMesh* `` | — | — |
| `` OtherTransform `` | `` FTransform `` | — | — |
| `` bIsIntersecting `` | `` bool `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshComparisonFunctions:IsIntersectingMesh ``

## `` GeometryScriptLibrary_MeshComparisonFunctions:IsSameMeshAs ``

Возвращает значение true, если две входные сетки эквивалентны согласно критериям, определённым параметрами ввода. Если false, DifferenceInfo предоставляет информацию по первому найденному различию.
@param DifferenceInfo Если сетки различаются, предоставляет информацию по первому найденному различию.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Comparison.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` OtherMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptIsSameMeshOptions `` | — | — |
| `` bIsSameMesh `` | `` bool `` | out | — |
| `` DifferenceInfo `` | `` FGeometryScriptMeshDifferenceInfo `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshComparisonFunctions:IsSameMeshAs ``

## `` GeometryScriptLibrary_MeshComparisonFunctions:MeasureDistancesBetweenMeshes ``

Измеряет мин./макс. и средние расстояния между ближайшими точками двух сеток.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Comparison.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` OtherMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptMeasureMeshDistanceOptions `` | — | — |
| `` MaxDistance `` | `` double `` | out | — |
| `` MinDistance `` | `` double `` | out | — |
| `` AverageDistance `` | `` double `` | out | — |
| `` RootMeanSqrDeviation `` | `` double `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshComparisonFunctions:MeasureDistancesBetweenMeshes ``

## `` GeometryScriptLibrary_MeshDecompositionFunctions:CopyMeshSelectionToMesh ``

Извлечь треугольники, определённые выделением, из TargetMesh и скопировать/добавить их в StoreToSubmesh
@param bAppendToExisting Если имеет значение false (по умолчанию), то StoreToSubmesh очищается; в противном случае треугольники добавляются
@param bPreserveGroupIDs Если true, то GroupID треугольников на TargetMesh сохраняется в StoreToSubmesh. В противном случае отводятся новые GroupID.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Decomposition.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` StoreToSubmesh `` | `` UDynamicMesh* `` | out, reference | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` StoreToSubmeshOut `` | `` UDynamicMesh* `` | out | — |
| `` bAppendToExisting `` | `` bool `` | — | `` false `` |
| `` bPreserveGroupIDs `` | `` bool `` | — | `` false `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshDecompositionFunctions:CopyMeshSelectionToMesh ``

## `` GeometryScriptLibrary_MeshDecompositionFunctions:CopyMeshToMesh ``

Настроить CopyToMesh как идентичную сетку из CopyFromMesh

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Decomposition.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CopyFromMesh `` | `` UDynamicMesh* `` | — | — |
| `` CopyToMesh `` | `` UDynamicMesh* `` | out, reference | — |
| `` CopyToMeshOut `` | `` UDynamicMesh* `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshDecompositionFunctions:CopyMeshToMesh ``

## `` GeometryScriptLibrary_MeshDecompositionFunctions:GetSubMeshFromMesh ``

Вместо этой функции следует использовать CopyMeshSelectionToMesh

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Decomposition.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` StoreToSubmesh `` | `` UDynamicMesh* `` | out, reference | — |
| `` TriangleList `` | `` FGeometryScriptIndexList `` | — | — |
| `` StoreToSubmeshOut `` | `` UDynamicMesh* `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshDecompositionFunctions:GetSubMeshFromMesh ``

## `` GeometryScriptLibrary_MeshDecompositionFunctions:SortMeshesByArea ``

Сортировать сетки по площади поверхности

@param Meshes Сортируемые сетки
@param bStableSort Указывает, сохранять или нет упорядочивание для сеток с одинаковой площадью поверхности
@param SortOrder Указывает, сортировать по возрастанию или убыванию площади поверхности

Результат — `` void ``.

Категория — GeometryScript|Decomposition.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Meshes `` | `` TArray<UDynamicMesh*> `` | out, reference | — |
| `` bStableSort `` | `` bool `` | — | `` false `` |
| `` SortOrder `` | `` EArraySortOrder `` | — | `` Ascending `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshDecompositionFunctions:SortMeshesByArea ``

## `` GeometryScriptLibrary_MeshDecompositionFunctions:SortMeshesByBoundsVolume ``

Сортировать сетки по объёму ограничительной области, выровненной по осям

@param Meshes Сортируемые сетки
@param bStableSort Указывает, сохранять или нет упорядочивание для сеток с одинаковым объёмом ограничительной области
@param SortOrder Указывает, сортировать по возрастанию или убыванию объёма ограничительной области

Результат — `` void ``.

Категория — GeometryScript|Decomposition.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Meshes `` | `` TArray<UDynamicMesh*> `` | out, reference | — |
| `` bStableSort `` | `` bool `` | — | `` false `` |
| `` SortOrder `` | `` EArraySortOrder `` | — | `` Ascending `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshDecompositionFunctions:SortMeshesByBoundsVolume ``

## `` GeometryScriptLibrary_MeshDecompositionFunctions:SortMeshesByCustomValues ``

Сортировать сетки с учётом значений во втором массиве, который должен иметь ту же длину, что и массив сеток
Например, для массива [3, 2, 1] с сортировкой по возрастанию массив сеток будет инвертирован

@param Meshes Сортируемые сетки
@param ValuesToSortBy Эталонные значения для порядка сортировки, которые должны относиться как один к одному для сеток
@param bStableSort Указывает, сохранять или нет упорядочивание для сеток с одинаковым соответствующим значением
@param SortOrder Указывает, сортировать по возрастанию или убыванию значения

Результат — `` void ``.

Категория — GeometryScript|Decomposition.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Meshes `` | `` TArray<UDynamicMesh*> `` | out, reference | — |
| `` ValuesToSortBy `` | `` TArray<float> `` | out, reference, const | — |
| `` bStableSort `` | `` bool `` | — | `` false `` |
| `` SortOrder `` | `` EArraySortOrder `` | — | `` Ascending `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshDecompositionFunctions:SortMeshesByCustomValues ``

## `` GeometryScriptLibrary_MeshDecompositionFunctions:SortMeshesByVolume ``

Сортировать сетки по их объёму

Примечание: для сеток с открытой границей объём рассчитывается с учетом средних положений вершин.

@param Meshes Сортируемые сетки
@param bStableSort Указывает, сохранять или нет упорядочивание для сеток с одинаковым объёмом
@param SortOrder Указывает, сортировать по возрастанию или убыванию объёма

Результат — `` void ``.

Категория — GeometryScript|Decomposition.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Meshes `` | `` TArray<UDynamicMesh*> `` | out, reference | — |
| `` bStableSort `` | `` bool `` | — | `` false `` |
| `` SortOrder `` | `` EArraySortOrder `` | — | `` Ascending `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshDecompositionFunctions:SortMeshesByVolume ``

## `` GeometryScriptLibrary_MeshDecompositionFunctions:SplitMeshByComponents ``

Создать новую сетку для каждого связного острова (компонента) TargetMesh.
Новые сетки берутся из MeshPool, если он предоставлен, в противном случае создаются новые экземпляры UDynamicMesh
@param ComponentMeshes Здесь возвращается новый список сеток
@param MeshPool Новые сетки в выходном списке ComponentMeshes берутся из этого пула, если он предоставлен (настоятельно рекомендуется!!!)

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Decomposition.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` ComponentMeshes `` | `` TArray<UDynamicMesh*> `` | out | — |
| `` MeshPool `` | `` UDynamicMeshPool* `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshDecompositionFunctions:SplitMeshByComponents ``

## `` GeometryScriptLibrary_MeshDecompositionFunctions:SplitMeshByMaterialIDs ``

Создавать новую сетку для каждого MaterialID в TargetMesh.
Новые сетки берутся из MeshPool, если он предоставлен, в противном случае создаются новые экземпляры UDynamicMesh
@param ComponentMeshes Здесь возвращается новый список сеток
@param ComponentMaterialIDs Здесь возвращается MaterialID для каждой сетки в ComponentMeshes
@param MeshPool Новые сетки в выходном списке ComponentMeshes берутся из этого пула, если он предоставлен (это настоятельно рекомендуется!!!)

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Decomposition.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` ComponentMeshes `` | `` TArray<UDynamicMesh*> `` | out | — |
| `` ComponentMaterialIDs `` | `` TArray<int32> `` | out | — |
| `` MeshPool `` | `` UDynamicMeshPool* `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshDecompositionFunctions:SplitMeshByMaterialIDs ``

## `` GeometryScriptLibrary_MeshDecompositionFunctions:SplitMeshByPolygroups ``

Создавать новую сетку для каждой группы полигонов в TargetMesh. Учтите, что количество сеток может быть *большим*!
Новые сетки берутся из MeshPool, если он предоставлен, в противном случае создаются новые экземпляры UDynamicMesh
@param ComponentMeshes Здесь возвращается новый список сеток
@param ComponentPolygroups Здесь возвращается исходная группа полигонов для каждой сетки в ComponentMeshes
@param MeshPool Новые сетки в выходном списке ComponentMeshes берутся из этого пула, если он предоставлен (это настоятельно рекомендуется!!!)

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Decomposition.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` GroupLayer `` | `` FGeometryScriptGroupLayer `` | — | — |
| `` ComponentMeshes `` | `` TArray<UDynamicMesh*> `` | out | — |
| `` ComponentPolygroups `` | `` TArray<int32> `` | out | — |
| `` MeshPool `` | `` UDynamicMeshPool* `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshDecompositionFunctions:SplitMeshByPolygroups ``

## `` GeometryScriptLibrary_MeshDecompositionFunctions:SplitMeshByVertexOverlap ``

Создавать новую сетку для каждой части TargetMesh с соединением или наложением вершин.
Новые сетки берутся из MeshPool, если он предоставлен, в противном случае создаются новые экземпляры UDynamicMesh
@param ComponentMeshes Здесь возвращается новый список сеток
@param MeshPool Новые сетки в выходном списке ComponentMeshes берутся из этого пула, если он предоставлен (это настоятельно рекомендуется!!!)
@param ConnectVerticesThreshold Вершины, расположенные ближе этого расстояния, будут рассматриваться как часть того же компонента, даже если они не соединены при триангуляции сетки

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Decomposition.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` ComponentMeshes `` | `` TArray<UDynamicMesh*> `` | out | — |
| `` MeshPool `` | `` UDynamicMeshPool* `` | — | — |
| `` ConnectVerticesThreshold `` | `` double `` | — | `` 0.001000 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshDecompositionFunctions:SplitMeshByVertexOverlap ``

## `` GeometryScriptLibrary_MeshDeformFunctions:ApplyBendWarpToMesh ``

Использует огибающее искривление вокруг оси, определённое преобразованием огибающего направления.
Границы затронутой области могут быть изменены с помощью настроек.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Deformations.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptBendWarpOptions `` | — | — |
| `` BendOrientation `` | `` FTransform `` | — | — |
| `` BendAngle `` | `` float `` | — | `` 45.000000 `` |
| `` BendExtent `` | `` float `` | — | `` 50.000000 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshDeformFunctions:ApplyBendWarpToMesh ``

## `` GeometryScriptLibrary_MeshDeformFunctions:ApplyDisplaceFromPerVertexVectors ``

Добавить векторы в VectorList, масштабируемый по величине, к положениям вершин в целевой сетке.
Длина VectorList должна быть >= MaxVertexID целевой сетки.
@param Selection если значение не пусто, то смещаются только выделенные вершины. VectorList должен иметь тот же размер, что и вся сетка, это просто фильтр, на котором происходит обновление вершин.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Deformations.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` VectorList `` | `` FGeometryScriptVectorList `` | out, reference, const | — |
| `` Magnitude `` | `` float `` | — | `` 5.000000 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshDeformFunctions:ApplyDisplaceFromPerVertexVectors ``

## `` GeometryScriptLibrary_MeshDeformFunctions:ApplyDisplaceFromTextureMap ``

Применяет смещение к динамической сетке на основе Texture2D и UV-канала.
@param Selection Если значение не пусто, то смещению подлежат только выделенные вершины, в противном случае
применяется EmptyBehavior из настроек.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Deformations.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Texture `` | `` UTexture2D* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Options `` | `` FGeometryScriptDisplaceFromTextureOptions `` | — | — |
| `` TessellationOptions `` | `` FGeometryScriptAdaptiveTessellationOptions `` | — | — |
| `` UVLayer `` | `` int32 `` | — | `` 0 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshDeformFunctions:ApplyDisplaceFromTextureMap ``

## `` GeometryScriptLibrary_MeshDeformFunctions:ApplyFlareWarpToMesh ``

Использует сверкающее (выпуклое) искривление вокруг оси, определённое преобразованием сверкающего направления.
Количество бликов в перпендикулярных направлениях можно регулировать с помощью FlarePercentX
и FlarePercentY, а протяжённостью затронутой области можно управлять с помощью настроек.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Deformations.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptFlareWarpOptions `` | — | — |
| `` FlareOrientation `` | `` FTransform `` | — | — |
| `` FlarePercentX `` | `` float `` | — | `` 0.000000 `` |
| `` FlarePercentY `` | `` float `` | — | `` 0.000000 `` |
| `` FlareExtent `` | `` float `` | — | `` 50.000000 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshDeformFunctions:ApplyFlareWarpToMesh ``

## `` GeometryScriptLibrary_MeshDeformFunctions:ApplyIterativeSmoothingToMesh ``

Применяет несколько итераций сглаживания для динамической сетки.
@param Selection Если значение не является пустым, то сглаживанию подлежат только вершины, заданные выбором; в противном случае
применяется EmptyBehavior из настроек.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Deformations.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Options `` | `` FGeometryScriptIterativeMeshSmoothingOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshDeformFunctions:ApplyIterativeSmoothingToMesh ``

## `` GeometryScriptLibrary_MeshDeformFunctions:ApplyMathWarpToMesh ``

Применяет различные простые коррекции, основанные на математических функциях, вокруг оси, определяемой преобразованием ориентации при коррекции,
в настоящее время с помощью WarpType может быть выбрана синусоидальная волна 1D или 2D с произвольной ориентацией.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Deformations.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` WarpOrientation `` | `` FTransform `` | — | — |
| `` WarpType `` | `` EGeometryScriptMathWarpType `` | — | — |
| `` Options `` | `` FGeometryScriptMathWarpOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshDeformFunctions:ApplyMathWarpToMesh ``

## `` GeometryScriptLibrary_MeshDeformFunctions:ApplyPerlinNoiseToMesh ``

В метаданных движка назначение этой функции не описано.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Compatibility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Options `` | `` FGeometryScriptPerlinNoiseOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshDeformFunctions:ApplyPerlinNoiseToMesh ``

## `` GeometryScriptLibrary_MeshDeformFunctions:ApplyPerlinNoiseToMesh2 ``

Применяет к целевой сетке трёхмерное смещение на основе шума Перлина.
@param Selection Если значение не пусто, то смещаются только выбранные вершины; в противном случае
применяется EmptyBehavior из настроек.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Deformations.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Options `` | `` FGeometryScriptPerlinNoiseOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshDeformFunctions:ApplyPerlinNoiseToMesh2 ``

## `` GeometryScriptLibrary_MeshDeformFunctions:ApplyTwistWarpToMesh ``

Использует кручёное искривление вокруг оси, определённое преобразованием кручёного направления.
Границы затронутой области могут быть изменены с помощью настроек.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Deformations.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptTwistWarpOptions `` | — | — |
| `` TwistOrientation `` | `` FTransform `` | — | — |
| `` TwistAngle `` | `` float `` | — | `` 45.000000 `` |
| `` TwistExtent `` | `` float `` | — | `` 50.000000 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshDeformFunctions:ApplyTwistWarpToMesh ``

## `` GeometryScriptLibrary_MeshDeformFunctions:ComputePerlinNoise ``

Рассчитать шум Перлина на требуемых позициях

Результат — `` FGeometryScriptScalarList ``.

Категория — GeometryScript|Deformations.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Positions `` | `` FGeometryScriptVectorList `` | — | — |
| `` Options `` | `` FGeometryScriptPerlinNoiseOptions `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshDeformFunctions:ComputePerlinNoise ``

## `` GeometryScriptLibrary_MeshGeodesicFunctions:CreateSurfacePath ``

Вычисляет PolyPath, который представляет собой путь "прямой" поверхности в заданной точке на сетке и продолжается
в указанном направлении, пока не будет достигнута запрашиваемая длина пути или не произойдёт столкновение с границей сетки, в зависимости от того, что произойдёт первым.
@param TargetMesh определяет поверхность вычисления пути.
@param Direction представляет собой трёхмерный вектор, который проецируется на поверхность сетки с целью определения направления пути.
@param StartTriangleID идентификатор треугольника сетки, который содержит начальную точку пути.
@param StartBaryCoords указывает местоположение начальной точки в начальном треугольнике в барицентрических координатах.
@param MaxPathLength задаёт максимальную длину пути, но фактический путь может быть короче, так как автоматически заканчивается при столкновении с краем границы сетки.
@param SurfacePath при возврате удерживает PolyPath, который формирует "прямой" путь по поверхности сетки из начального положения.
@param bFoundErrors, будет иметь значение false при успехе.
Обратите внимание, что барицентрические координаты имеют вид (a,b,c), где каждая запись имеет положительный знак и a + b + c = 1.
      Если предоставленная координата будет недопустимой, будет использоваться значение (1/3, 1/3, 1/3).
      Кроме того, если вектор направления будет почти равен нулю, будет использоваться вектор вверх.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshGeodesic.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Direction `` | `` FVector `` | — | — |
| `` StartTriangleID `` | `` int32 `` | — | — |
| `` StartBaryCoords `` | `` FVector `` | — | — |
| `` MaxPathLength `` | `` float `` | — | — |
| `` SurfacePath `` | `` FGeometryScriptPolyPath `` | out | — |
| `` bFoundErrors `` | `` bool `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshGeodesicFunctions:CreateSurfacePath ``

## `` GeometryScriptLibrary_MeshGeodesicFunctions:GetShortestSurfacePath ``

Вычисляет PolyPath, который представляет самый короткий путь поверхности сетки между двумя заданными точками на предоставленной сетке.
Может привести к ошибке, если начальная и конечная точки находятся в отдельных соединённых компонентах сетки.
@param TargetMesh определяет поверхность вычисления пути.
@param StartTriangleID идентификатор треугольника сетки, который содержит начальную точку пути.
@param StartBaryCoords указывает местоположение начальной точки в начальном треугольнике в барицентрических координатах.
@param EndTriangleID идентификатор треугольника сетки, который содержит конечную точку пути.
@param EndBaryCoords указывает местоположение конечной точки в конечном треугольнике в барицентрических координатах.
@param ShortestPath, в случае обнаружения, будет при возврате удерживать PolyPath, который определяет самый короткий путь по поверхности сетки, соединяющий начальную и конечную точки.
@param bFoundErrors, будет иметь значение false при успехе.
Обратите внимание, что барицентрические координаты имеют вид (a,b,c), где каждая запись имеет положительный знак и a + b + c = 1.
      Если предоставленные координаты являются недействительными, будет использоваться значение (1/3, 1/3, 1/3).

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshGeodesic.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` StartTriangleID `` | `` int32 `` | — | — |
| `` StartBaryCoords `` | `` FVector `` | — | — |
| `` EndTriangleID `` | `` int32 `` | — | — |
| `` EndBaryCoords `` | `` FVector `` | — | — |
| `` ShortestPath `` | `` FGeometryScriptPolyPath `` | out | — |
| `` bFoundErrors `` | `` bool `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshGeodesicFunctions:GetShortestSurfacePath ``

## `` GeometryScriptLibrary_MeshGeodesicFunctions:GetShortestVertexPath ``

Рассчитывает список вершин, составляющих кратчайший путь перемещения по рёбрам треугольников сетки между заданными начальной и конечной вершинами.
Может не выдать результат, если начальная и конечная точки находятся в отдельных соединённых компонентах сетки.
@param TargetMesh определяет поверхность, которой должен принадлежать рассчитываемый путь.
@param StartVertexID указывает идентификатор вершины сетки, определяющей начальную точку пути.
@param EndVertexID указывает идентификатор вершины сетки, определяющей конечную точку пути.
@param VertexIDList, если путь найден, будет сохранять при возврате список идентификаторов вершин сетки, определяющих путь от StartVertexID до EndVertexID.
@param bFoundErrors принимает значение false при успехе.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshGeodesic.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` StartVertexID `` | `` int32 `` | — | — |
| `` EndVertexID `` | `` int32 `` | — | — |
| `` VertexIDList `` | `` FGeometryScriptIndexList `` | out | — |
| `` bFoundErrors `` | `` bool `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshGeodesicFunctions:GetShortestVertexPath ``

## `` GeometryScriptLibrary_MeshMaterialFunctions:ClearMaterialIDs ``

Сбрасывает все идентификаторы материалов в сетке на заданное значение ClearValue или на 0, если значение ClearValue не указано.
Если идентификаторы материалов ещё не включены в целевой сетке, эта функция сначала включит их, а затем установит значение.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Materials.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` ClearValue `` | `` int32 `` | — | `` 0 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshMaterialFunctions:ClearMaterialIDs ``

## `` GeometryScriptLibrary_MeshMaterialFunctions:CompactMaterialIDs ``

Сжать идентификаторы MaterialID в TargetMesh, т. е. удалить любые неиспользуемые MaterialID и повторно назначить оставшиеся
N используемых MaterialID диапазону [0,N-1]. При необходимости произвести вычисление для сжатого списка материалов.
@param SourceMaterialList Список вводных материалов, допущение заключается в том, что SourceMaterialList.Num() == количество MaterialID на сетке на вводе
@param CompactedMaterialList новый список сжатых материалов, один к одному с новыми сжатыми MaterialID
@param bRemoveDuplicateMaterials Необходимо также удалить дублированные материалы из сжатого списка или нет

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Materials.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` SourceMaterialList `` | `` TArray<UMaterialInterface*> `` | — | — |
| `` CompactedMaterialList `` | `` TArray<UMaterialInterface*> `` | out | — |
| `` bRemoveDuplicateMaterials `` | `` bool `` | — | `` false `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshMaterialFunctions:CompactMaterialIDs ``

## `` GeometryScriptLibrary_MeshMaterialFunctions:DeleteTrianglesByMaterialID ``

Удалить все треугольники в TargetMesh с заданным MaterialID
@param NumDeleted Число удалённых треугольников

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Materials.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` MaterialID `` | `` int32 `` | — | — |
| `` NumDeleted `` | `` int32 `` | out | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshMaterialFunctions:DeleteTrianglesByMaterialID ``

## `` GeometryScriptLibrary_MeshMaterialFunctions:EnableMaterialIDs ``

Включает идентификаторы материалов для каждого треугольника на сетке и инициализирует их параметры значением 0.
Если целевая сетка уже имеет идентификаторы материалов, эта функция ничего не изменит.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Materials.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshMaterialFunctions:EnableMaterialIDs ``

## `` GeometryScriptLibrary_MeshMaterialFunctions:GetAllTriangleMaterialIDs ``

Возвращает список индексов всех идентификаторов материалов треугольников, составленный по принципу одной записи для каждого последующего идентификатора треугольника.
Если идентификаторы материалов не включены на сетке, bHasMaterialsIDs будут установлены как false при возврате, и в список идентификаторов материалов ничего добавляться не будет.
@warning если сетка не является компактной в виде треугольников (например, GetHasTriangleIDGaps == false), то возвращаемый список также будет иметь те же пробелы, при этом число –1 будет вноситься для любого отсутствующего идентификатора треугольника.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Materials.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` MaterialIDList `` | `` FGeometryScriptIndexList `` | out | — |
| `` bHasMaterialIDs `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshMaterialFunctions:GetAllTriangleMaterialIDs ``

## `` GeometryScriptLibrary_MeshMaterialFunctions:GetMaterialIDsOfTriangles ``

В результате MaterialIDList заполняется идентификаторами материалов для каждого треугольника в TriangleIDList.
Если треугольник отсутствует в целевой сетке, число –1 будет использоваться для соответствующего идентификатора материала.
Если идентификаторы материалов не включены на TargetMesh, идентификаторы материалов к итоговому списку добавляться не будут.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Materials.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleIDList `` | `` FGeometryScriptIndexList `` | — | — |
| `` MaterialIDList `` | `` FGeometryScriptIndexList `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshMaterialFunctions:GetMaterialIDsOfTriangles ``

## `` GeometryScriptLibrary_MeshMaterialFunctions:GetMaxMaterialID ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` bHasMaterialIDs `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshMaterialFunctions:GetMaxMaterialID ``

## `` GeometryScriptLibrary_MeshMaterialFunctions:GetTriangleMaterialID ``

Возвращает текущий идентификатор материала для треугольника.
Если для сетки не включены идентификаторы материалов или если идентификатор треугольника не является элементом сетки, возвращается значение 0, а для bIsValidTriangle устанавливается значение false.

Результат — `` int32 ``.

Категория — GeometryScript|Materials.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleID `` | `` int32 `` | — | — |
| `` bIsValidTriangle `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshMaterialFunctions:GetTriangleMaterialID ``

## `` GeometryScriptLibrary_MeshMaterialFunctions:GetTrianglesByMaterialID ``

Заполняет список идентификаторов треугольников идентификаторами треугольников, которые имеют указанный идентификатор материала в целевой сетке.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Selection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` MaterialID `` | `` int32 `` | — | — |
| `` TriangleIDList `` | `` FGeometryScriptIndexList `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshMaterialFunctions:GetTrianglesByMaterialID ``

## `` GeometryScriptLibrary_MeshMaterialFunctions:RemapAndCombineMaterials ``

Переназначить идентификаторы материалов в соответствии со списком требуемых материалов.
Идентификаторы материалов целевой сетки будут переназначены для ссылки на список комбинированных материалов,
который всегда будет начинаться с обязательных материалов.

Если материал не удаётся найти в CurrentMeshMaterials, будет выведено предупреждение, и MaterialID останется без изменения,
если для RemapInvalidMaterialID не задано значение, большее или равное 0, если же такое значение задано, назначается RemapInvalidMaterialID

@param TargetMesh Обновляемая сетка
@param TargetMeshMaterials Начальные материалы, используемые TargetMesh
@param RequiredMaterials Материалы, которые должны использоваться в выводе без изменения
@param CombinedMaterials Окончательные материалы, используемые TargetMesh после переназначения. Всегда начинается с RequiredMaterials.
@param RemapInvalidMaterialID Если значение больше или равно 0, автоматически назначить это значение для недопустимых идентификаторов исходных материалов
@param bCompactDuplicateMaterials Если true, материалы из TargetMeshMaterials будут добавляться, только если их ещё нет в RequiredMaterials. Если false, добавляться будут все материалы из TargetMeshMaterials.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Materials.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TargetMeshMaterials `` | `` TArray<UMaterialInterface*> `` | out, reference, const | — |
| `` RequiredMaterials `` | `` TArray<UMaterialInterface*> `` | out, reference, const | — |
| `` CombinedMaterials `` | `` TArray<UMaterialInterface*> `` | out | — |
| `` RemapInvalidMaterialID `` | `` int32 `` | — | `` -1 `` |
| `` bCompactDuplicateMaterials `` | `` bool `` | — | `` true `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshMaterialFunctions:RemapAndCombineMaterials ``

## `` GeometryScriptLibrary_MeshMaterialFunctions:RemapMaterialIDs ``

Для всех треугольников с идентификатором материала, соответствующим заданному значению (от идентификатора материала), обновляет идентификатор материала до нового значения (до идентификатора материала).

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Materials.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` FromMaterialID `` | `` int32 `` | — | — |
| `` ToMaterialID `` | `` int32 `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshMaterialFunctions:RemapMaterialIDs ``

## `` GeometryScriptLibrary_MeshMaterialFunctions:RemapToNewMaterialIDsByMaterial ``

Переназначить идентификаторы материалов TargetMesh на новый набор идентификаторов материалов на основе списка From / списка текущего материала и нового списка материала.
Для каждого треугольника текущий материал определяется как FromMaterialList[MaterialID], а затем находится первый индекс этого материала
в ToMaterialList, и этот индекс используется в качестве нового MaterialID.
Если материал не может быть найден в ToMaterialList, будет выведено предупреждение, а MaterialID останется неизменённым,
если для MissingMaterialID не установлено значение
>= 0 (в этом случае будет присвоен MissingMaterialID).

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Materials.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` FromMaterialList `` | `` TArray<UMaterialInterface*> `` | out, reference, const | — |
| `` ToMaterialList `` | `` TArray<UMaterialInterface*> `` | out, reference, const | — |
| `` MissingMaterialID `` | `` int32 `` | — | `` -1 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshMaterialFunctions:RemapToNewMaterialIDsByMaterial ``

## `` GeometryScriptLibrary_MeshMaterialFunctions:SetAllTriangleMaterialIDs ``

Устанавливает идентификатор материала всех треугольников в сетке на значения вводного списка индексов.
@param TriangleMateralIDList Список идентификаторов материала, длина этого списка должна быть идентична максимальному идентификатору треугольников для этой сетки.
@param bDeferChangeNotifications если true, UDynamicMesh не генерирует событие/сигнал изменения для этой модификации.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Materials.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleMaterialIDList `` | `` FGeometryScriptIndexList `` | — | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshMaterialFunctions:SetAllTriangleMaterialIDs ``

## `` GeometryScriptLibrary_MeshMaterialFunctions:SetMaterialIDForMeshSelection ``

Установить новый MaterialID для всех треугольников заданного выбора.
@param MaterialID Новый устанавливаемый идентификатор материала
@param bDeferChangeNotifications если true, UDynamicMesh не генерирует событие/сигнал изменения для этой модификации

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Materials.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` MaterialID `` | `` int32 `` | — | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshMaterialFunctions:SetMaterialIDForMeshSelection ``

## `` GeometryScriptLibrary_MeshMaterialFunctions:SetMaterialIDOnTriangles ``

Назначает идентификатор материала всем треугольникам, указанным в списке идентификаторов треугольников.
@param TriangleIDList Треугольники в целевой сетке, которые будут обновлены с новым идентификатором материала
@param MaterialID Идентификатор, который будет присвоен каждому треугольнику во входном списке.
@param bDeferChangeNotifications если true, UDynamicMesh не генерирует событие/сигнал изменения для этой модификации.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Materials.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleIDList `` | `` FGeometryScriptIndexList `` | — | — |
| `` MaterialID `` | `` int32 `` | — | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshMaterialFunctions:SetMaterialIDOnTriangles ``

## `` GeometryScriptLibrary_MeshMaterialFunctions:SetPolygroupMaterialID ``

Установить новый MaterialID для всех треугольников TargetMesh заданной группы полигонов.
@param GroupLayer Слой группы полигонов, который будет использоваться как основа для групп полигонов
@param PolyGroupID Идентификатор группы полигонов, который указывает треугольники для установки нового MaterialID
@param MaterialID Новый явный MaterialID для установки
@param bDeferChangeNotifications Если true, UDynamicMesh не генерирует событие/сигнал изменения для этой модификации

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Materials.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` GroupLayer `` | `` FGeometryScriptGroupLayer `` | — | — |
| `` PolygroupID `` | `` int32 `` | — | — |
| `` MaterialID `` | `` int32 `` | — | — |
| `` bIsValidPolygroupID `` | `` bool `` | out | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshMaterialFunctions:SetPolygroupMaterialID ``

## `` GeometryScriptLibrary_MeshMaterialFunctions:SetTriangleMaterialID ``

Присваивает указанному треугольнику заданный идентификатор материала.
Если для целевой сетки не включены идентификаторы материала или если идентификатор треугольника не является элементом целевой сетки, то для bIsValidTriangle будет установлено значение false.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Materials.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleID `` | `` int32 `` | — | — |
| `` MaterialID `` | `` int32 `` | — | — |
| `` bIsValidTriangle `` | `` bool `` | out | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshMaterialFunctions:SetTriangleMaterialID ``

## `` GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshBevelEdgeSelection ``

Применить операцию создания фаски сетки к частям TargetMesh, используя настройки BevelOptions.
@param Selection Определяет, какие рёбра сетки выделить для фаски
@param BevelOptions Настройки операции создания фаски

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Modeling.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` BevelOptions `` | `` FGeometryScriptMeshBevelSelectionOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshBevelEdgeSelection ``

## `` GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshBevelSelection ``

Применить операцию создания фаски сетки к частям TargetMesh, используя настройки BevelOptions, с дополнительными настройками для обработки выбора областей
@param Selection Определяет, какие рёбра сетки выделять для фаски
@param BevelMode Определяет, нужно или нет дополнительно преобразовывать выделенную область в треугольную область или набор рёбер группы полигонов
@param BevelOptions Настройки операции создания фаски

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Modeling.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` BevelMode `` | `` EGeometryScriptMeshBevelSelectionMode `` | — | — |
| `` BevelOptions `` | `` FGeometryScriptMeshBevelSelectionOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshBevelSelection ``

## `` GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshDisconnectFaces ``

Разъединить треугольники TargetMesh, находящиеся в выбранной области.
Входные данные выбранной области по-прежнему будут определять те же геометрические элементы после разъединения.
@param bAllowBowtiesInOutput Если false, все вершины в форме бабочки, созданные операцией, будут автоматически разделены

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Modeling.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` bAllowBowtiesInOutput `` | `` bool `` | — | `` true `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshDisconnectFaces ``

## `` GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshDisconnectFacesAlongEdges ``

Отсоединить треугольники TargetMesh вдоль рёбер выбранной области.
Входные данные выбранной области по-прежнему будут определять те же геометрические элементы после разъединения.

@param TargetMesh Рабочая сетка
@param Selection С какими рёбрами производить необходимые действия. Выбор в обход рёбер будет истолковываться как выбор самих рёбер, т. е. как всех рёбер выбранных треугольников либо всех рёбер треугольников, для которых эти вершины являются общими.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Modeling.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshDisconnectFacesAlongEdges ``

## `` GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshDuplicateFaces ``

Дублировать треугольники TargetMesh, находящиеся в выделенной области.
@param NewTriangles Здесь возвращается значение выбранной области сетки с дублирующимися треугольниками (с типом Triangles)
@param bAllowBowtiesInOutput Если false, все вершины в форме бабочки, созданные по итогу в дублирующейся области, будут разделены на отдельные вершины

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Modeling.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` NewTriangles `` | `` FGeometryScriptMeshSelection `` | out | — |
| `` GroupOptions `` | `` FGeometryScriptMeshEditPolygroupOptions `` | — | `` () `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshDuplicateFaces ``

## `` GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshExtrude_Compatibility_5p0 ``

Реализации обратной совместимости
---------------------------------------------
Это версии (варианты) описанных выше функций, которые были представлены
в предыдущих версиях UE 5.x и которые потом были обновлены.
Во избежание нарушения пользовательских сценариев эти предыдущие версии на данный момент сохраняются и
вызываются с помощью указателей перенаправления, зарегистрированных в GeometryScriptingCoreModule.cpp.

Эти функции могут не поддерживаться будущими версиями UE.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Compatibility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptMeshExtrudeOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshExtrude_Compatibility_5p0 ``

## `` GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshInsetOutsetFaces ``

Применить сужение или расширение границ к граням TargetMesh, определённым в Selection, или ко всем граням, если в Selection ничего нет.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Modeling.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptMeshInsetOutsetFacesOptions `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshInsetOutsetFaces ``

## `` GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshLinearExtrudeFaces ``

Применить линейную экструзию (то есть экструзию в одном направлении) к треугольникам TargetMesh, определённым в Selection.
Selection на входе по-прежнему будет определять те же геометрические элементы после экструзии

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Modeling.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptMeshLinearExtrudeOptions `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshLinearExtrudeFaces ``

## `` GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshOffset ``

Сместить вершины TargetMesh от их начальных положений с учётом усреднённых нормалей вершин.
Эта функция предназначена для сеток с высоким разрешением; ApplyMeshOffsetFaces даст лучшие результаты коррекции в стиле моделирования полигонов.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Modeling.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptMeshOffsetOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshOffset ``

## `` GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshOffsetFaces ``

Применить смещение к граням TargetMesh, определённым выделением, или ко всем граням, если выделение отсутствует.
Направление смещения в каждой вершине можно получить по усреднённым нормалям вершин или нормалям в каждом треугольнике.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Modeling.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptMeshOffsetFacesOptions `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshOffsetFaces ``

## `` GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshPolygroupBevel ``

Применить операцию создания фаски к рёбрам группы полигонов.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Modeling.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptMeshBevelOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshPolygroupBevel ``

## `` GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshShell ``

Создать утолщённую оболочку из TargetMesh путём смещения положения вершин вдоль усреднённых нормалей вершин внутрь или наружу фигуры.
Аналогично ApplyMeshOffset, которая также включает исходную сетку (с возможным переворотом, если смещение положительное)

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Modeling.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptMeshOffsetOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshModelingFunctions:ApplyMeshShell ``

## `` GeometryScriptLibrary_MeshNormalsFunctions:AutoRepairNormals ``

Попытаться исправить несоответствующие нормали в TargetMesh. В настоящее время реализовано в два прохода. В первый проход треугольники с
обратной ориентацией относительно соседних переворачиваются, пока все связанные компоненты не будут иметь однородную ориентацию,
если это возможно (это не всегда возможно в глобальном масштабе, например при топологии ленты Мёбиуса, в которой невозможна однородная направленность).
Во второй проход "глобальная" ориентация определяется путём трассировки лучей за пределы сетки. Это может привести к получению некорректных результатов для
незамкнутых сеток.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Normals.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshNormalsFunctions:AutoRepairNormals ``

## `` GeometryScriptLibrary_MeshNormalsFunctions:ComputeSplitNormals ``

Пересчитать жёсткие рёбра / разделение нормалей для TargetMesh на основе предоставленных SplitOptions, а затем
пересчитать новые общие нормали треугольников-вершин с использованием заданных CalculateOptions.
Пересчёт нормали идентичен вызову RecomputeNormals.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Normals.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` SplitOptions `` | `` FGeometryScriptSplitNormalsOptions `` | — | — |
| `` CalculateOptions `` | `` FGeometryScriptCalculateNormalsOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshNormalsFunctions:ComputeSplitNormals ``

## `` GeometryScriptLibrary_MeshNormalsFunctions:ComputeTangents ``

Пересчитать касательные для TargetMesh, используя метод и настройки, указанные в FGeometryScriptTangentsOptions
@note При перерасчёте касательных для использования с DynamicMeshComponent также необходимо установить для параметра "Тип касательных" компонента значение "Предоставляется извне"

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Normals.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptTangentsOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshNormalsFunctions:ComputeTangents ``

## `` GeometryScriptLibrary_MeshNormalsFunctions:DiscardTangents ``

Удалить любой существующий слой атрибутов касательных из TargetMesh

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Normals.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshNormalsFunctions:DiscardTangents ``

## `` GeometryScriptLibrary_MeshNormalsFunctions:FlipNormals ``

Перевернуть/инвертировать нормальные векторы TargetMesh, умножив их на –1, а также путём обращения ориентации треугольников сетки, т. е. треугольник (a,b,c) становится (b,a,c)

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Normals.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshNormalsFunctions:FlipNormals ``

## `` GeometryScriptLibrary_MeshNormalsFunctions:FlipTriangleSelectionNormals ``

Развернуть векторы нормалей треугольников в заданном выделении TargetMesh. В выделенных рёбрах или вершинах нормали треугольников выделенных рёбер, касающиеся выделенных рёбер или вершин, будут развёрнуты.

@param bFlipTriangleOrientation Если true, ориентация треугольников сетки меняется на противоположную, т. е. треугольник (a,b,c) становится (b,a,c)
@param bFlipNormalDirection Если true, нормали вершин выделенных треугольников разворачиваются путём умножения на –1

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Normals.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` bFlipTriangleOrientation `` | `` bool `` | — | `` true `` |
| `` bFlipNormalDirection `` | `` bool `` | — | `` true `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshNormalsFunctions:FlipTriangleSelectionNormals ``

## `` GeometryScriptLibrary_MeshNormalsFunctions:GetMeshHasTangents ``

Проверить, включён ли в TargetMesh слой атрибутов касательных

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Normals.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` bHasTangents `` | `` bool `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshNormalsFunctions:GetMeshHasTangents ``

## `` GeometryScriptLibrary_MeshNormalsFunctions:GetMeshPerVertexNormals ``

Получить список одиночных векторов нормалей для каждой вершины сетки в TargetMesh из значения наложения нормалей.
Значение наложения нормалей может хранить несколько нормалей для одной вершины (т. е. разделённые нормали)
В таких случаях нормали могут быть либо усреднены, либо будет использоваться последняя отображённая нормаль, в зависимости от параметра bAverageSplitVertexValues.
@param NormalList Здесь будет храниться выходной список нормалей. Размер будет равен MaxVertexID сетки TargetMesh (не VertexCount!)
@param bIsValidNormalSet Будет установлено значение true, если значение наложения нормалей окажется допустимым
@param bHasVertexIDGaps Будет установлено значение true, если некоторые индексы вершин в TargetMesh окажутся недопустимыми, т. е. MaxVertexID > VertexCount
@param bAverageSplitVertexValues Отвечают за интерпретацию нескольких нормалей на одной и той же вершине

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Normals.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` NormalList `` | `` FGeometryScriptVectorList `` | out | — |
| `` bIsValidNormalSet `` | `` bool `` | out | — |
| `` bHasVertexIDGaps `` | `` bool `` | out | — |
| `` bAverageSplitVertexValues `` | `` bool `` | — | `` true `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshNormalsFunctions:GetMeshPerVertexNormals ``

## `` GeometryScriptLibrary_MeshNormalsFunctions:GetMeshPerVertexTangents ``

Получить список отдельных векторов касательных для каждой вершины сетки в TargetMesh из значений наложения касательных.
Значение наложения касательных может хранить несколько касательных для одной вершины (т. е. разделённые касательные)
В таких случаях касательные могут быть либо усреднены, либо будет использоваться последняя отображённая касательная, в зависимости от параметра bAverageSplitVertexValues.
@param TangentXList Здесь будет храниться выходной список векторов касательных к оси X. Размер будет равен MaxVertexID сетки TargetMesh (не VertexCount!)
@param TangentYList Здесь будет храниться выходной список векторов касательной к оси Y (бинормаль / касательная к двум точкам). Размер будет равен TangentXList
@param bIsValidTangentSet Будет установлено значение true, если значение наложения касательных окажется допустимым
@param bHasVertexIDGaps Будет установлено значение true, если некоторые индексы вершин в TargetMesh окажутся недопустимыми, т. е. MaxVertexID > VertexCount
@param bAverageSplitVertexValues Отвечают за интерпретацию нескольких касательных на одной и той же вершине

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Normals.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TangentXList `` | `` FGeometryScriptVectorList `` | out | — |
| `` TangentYList `` | `` FGeometryScriptVectorList `` | out | — |
| `` bIsValidTangentSet `` | `` bool `` | out | — |
| `` bHasVertexIDGaps `` | `` bool `` | out | — |
| `` bAverageSplitVertexValues `` | `` bool `` | — | `` true `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshNormalsFunctions:GetMeshPerVertexTangents ``

## `` GeometryScriptLibrary_MeshNormalsFunctions:RecomputeNormals ``

Пересчитывает нормали TargetMesh, используя заданные параметры CalculateOptions. Этот метод сохранит любые существующие жёсткие
рёбра, т. е. каждая общая нормаль вершины треугольника будет пересчитана путём усреднения нормалей граней треугольников, которые ссылаются на
эту общую нормаль вершины треугольника

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Normals.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` CalculateOptions `` | `` FGeometryScriptCalculateNormalsOptions `` | — | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshNormalsFunctions:RecomputeNormals ``

## `` GeometryScriptLibrary_MeshNormalsFunctions:RecomputeNormalsForMeshSelection ``

Пересчитывает нормали TargetMesh на всех треугольниках/вершинах заданного выделения с использованием заданных параметров CalculateOptions.
Этот метод сохранит любые существующие жёсткие рёбра, т. е. каждая общая нормаль вершины треугольника будет пересчитана путём усреднения
нормалей граней треугольников, которые ссылаются на эту общую нормаль вершины треугольника

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Normals.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` CalculateOptions `` | `` FGeometryScriptCalculateNormalsOptions `` | — | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshNormalsFunctions:RecomputeNormalsForMeshSelection ``

## `` GeometryScriptLibrary_MeshNormalsFunctions:SetMeshPerVertexNormals ``

Устанавливает для всех нормалей в наложенном слое VertexColor для TargetMesh указанные цвета для каждой вершины
@param VertexNormalList Нормали для каждой вершины. Размер должен быть равен MaxVertexID в TargetMesh (т. е. поддерживается некомпактная TargetMesh)

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Normals.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` VertexNormalList `` | `` FGeometryScriptVectorList `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshNormalsFunctions:SetMeshPerVertexNormals ``

## `` GeometryScriptLibrary_MeshNormalsFunctions:SetMeshPerVertexTangents ``

Установить все касательные в наложенных слоях касательных TargetMesh в соответствии с заданными касательными для каждой вершины
@param TangentXList Векторы касательных для каждой вершины. Размер должен быть равен MaxVertexID сетки TargetMesh (т. е. поддерживается некомпактная сетка TargetMesh)
@param TangentYList Векторы касательных в двух точках / бинормалей для каждой вершины. Размер должен быть равен TangentXList
@note При установке касательных для использования с компонентом DynamicMeshComponent также необходимо установить для компонента тип касательных Externally Provided ("предоставляются извне")

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Normals.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TangentXList `` | `` FGeometryScriptVectorList `` | — | — |
| `` TangentYList `` | `` FGeometryScriptVectorList `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshNormalsFunctions:SetMeshPerVertexTangents ``

## `` GeometryScriptLibrary_MeshNormalsFunctions:SetMeshTriangleNormals ``

Задать нормали вершин треугольника для заданного TriangleID на TargetMesh. Это
создаст уникальные нормали вершин треугольника, то есть образует жёсткие рёбра или разделённые нормали в
наложении нормалей для каждого ребра треугольника.
@param bIsValidTriangle Вернёт значение false, если TriangleID не соответствует действительному треугольнику
@param bDeferChangeNotifications Если true, уведомления об изменении сетки не будут отправляться. Задайте значение true при изменении большого количества нормалей в петле.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Normals.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleID `` | `` int32 `` | — | — |
| `` Normals `` | `` FGeometryScriptTriangle `` | — | — |
| `` bIsValidTriangle `` | `` bool `` | out | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshNormalsFunctions:SetMeshTriangleNormals ``

## `` GeometryScriptLibrary_MeshNormalsFunctions:SetPerFaceNormals ``

Пересчитать нормали TargetMesh путём установки нормалей каждой вершины треугольника в соответствии с нормалью треугольника (грани).
У каждой вершины в каждом треугольнике будет уникальная нормаль, т. е. на каждом ребре сетки будут жёсткие рёбра или разделённые нормали

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Normals.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshNormalsFunctions:SetPerFaceNormals ``

## `` GeometryScriptLibrary_MeshNormalsFunctions:SetPerVertexNormals ``

Пересчитать нормали TargetMesh путём усреднения нормалей треугольников (граней) вокруг каждой вершины, учитывая совместный вес площади и угла.
Каждая вершина будет иметь одну нормаль, т. е. жёстких рёбер не будет.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Normals.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshNormalsFunctions:SetPerVertexNormals ``

## `` GeometryScriptLibrary_MeshNormalsFunctions:SetSplitNormalsAlongSelectedEdges ``

Установить или удалить разделённые нормали (острые нормали) для всех рёбер в выделении
@param TargetMesh Сетка, которую нужно обновить
@param Selection Для каких рёбер выполнять операцию
@param bSplit Разделять или нет нормали вдоль выделенных рёбер — если false, они будут объединены
@param bRecalculateNormals Выполнять или нет перерасчёт нормалей вдоль рёбер, на которых они были разделены/объединены
@param CalculateOptions Настройки расчёта нормалей, если bRecalculateNormals имеет значение true
@param bDeferChangeNotifications Если true, уведомления об изменении сетки отправляться не будут. Задайте значение true, если выполняется большое количество изменений в цикле.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Normals.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` bSplit `` | `` bool `` | — | `` true `` |
| `` bRecalculateNormals `` | `` bool `` | — | `` true `` |
| `` CalculateOptions `` | `` FGeometryScriptCalculateNormalsOptions `` | — | `` () `` |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshNormalsFunctions:SetSplitNormalsAlongSelectedEdges ``

## `` GeometryScriptLibrary_MeshNormalsFunctions:UpdateVertexNormal ``

Обновить нормали или касательные в VertexID TargetMesh. Обратите внимание, что указанная вершина может иметь "разделённые нормали"
или "разделённые касательные", как это бывает при жёстких/согнутых нормалях, швах UV-развёртки и т. д. В этих случаях по умолчанию
обновляются все уникальные нормали или касательные вершины, но они не объединяются и остаются разделёнными.
Однако если bMergeSplitValues=true, то вершина будет "объединена", т. е. после вызова функции вершина будет иметь
единственную общую нормаль и касательные, или и то, и другое.

Обратите внимание, что для работы этой функции в TargetMesh уже должны присутствовать нормали или касательные. В противном случае
следует сначала инициализировать их с помощью таких функций, как SetPerVertexNormals и ComputeTangents.

@param bUpdateNormal Если true (по умолчанию), то обновляется наложение нормалей
@param NewNormal Новый вектор нормали. Этот вектор не будет нормализован, его нужно нормализовать вызывающим кодом.
@param bUpdateTangents Если true, то обновляется наложение касательных. Если наложение касательных не существует, эта функция возвращает ошибку.
@param NewTangentX Новый вектор касательной. Этот вектор не будет нормализован, его нужно нормализовать вызывающим кодом.
@param NewTangentY Новый вектор бикасательной/бинормали. Этот вектор не будет нормализован, его нужно нормализовать вызывающим кодом.
@param bIsValidVertex Примет значение true при возврате, если VertexID был действительным, т. е. имел допустимые нормали и касательные
@param bMergeSplitValues Если true, то все разделённые нормали или касательные вершины будут очищены, и в связанных треугольниках будет установлен уникальный элемент нормали (касательной).
@param bDeferChangeNotifications Если true, уведомления об изменении сетки не будут отправляться. Задайте значение true при изменении большого количества нормалей в петле.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshEdits.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` VertexID `` | `` int32 `` | — | — |
| `` bUpdateNormal `` | `` bool `` | — | — |
| `` NewNormal `` | `` FVector `` | — | — |
| `` bUpdateTangents `` | `` bool `` | — | — |
| `` NewTangentX `` | `` FVector `` | — | — |
| `` NewTangentY `` | `` FVector `` | — | — |
| `` bIsValidVertex `` | `` bool `` | out | — |
| `` bMergeSplitValues `` | `` bool `` | — | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshNormalsFunctions:UpdateVertexNormal ``

## `` GeometryScriptLibrary_MeshPolygroupFunctions:AddNamedPolygroupLayer ``

Добавляет слой расширенной группы полигонов с заданным именем. Если слой с таким именем уже есть на сетке, то будет возвращён существующий слой, а новый слой добавлен не будет.

@param TargetMesh Сетка для обновления
@param LayerName Имя слоя группы полигонов
@param GroupLayer Слой группы полигонов с запрошенным именем
@param bAlreadyExisted Если true, слой уже существует и его не нужно добавлять (и выходной параметр GroupLayer будет ссылаться на этот существующий слой).

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|PolyGroups.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` LayerName `` | `` FName `` | — | — |
| `` GroupLayer `` | `` FGeometryScriptGroupLayer `` | out | — |
| `` bAlreadyExisted `` | `` bool `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPolygroupFunctions:AddNamedPolygroupLayer ``

## `` GeometryScriptLibrary_MeshPolygroupFunctions:ClearPolygroups ``

Сбрасывает назначения групп треугольных полигонов в слое групп полигонов на заданное значение сброса (или на 0, если значение сброса не указано).
Обратите внимание, что ничего не произойдёт, если группы полигонов не были включены на сетке или если требуемый слой группы не существует.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|PolyGroups.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` GroupLayer `` | `` FGeometryScriptGroupLayer `` | — | — |
| `` ClearValue `` | `` int32 `` | — | `` 0 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPolygroupFunctions:ClearPolygroups ``

## `` GeometryScriptLibrary_MeshPolygroupFunctions:ComputePolygroupsFromAngleThreshold ``

Задаёт группы полигонов посредством разделения сетки на основе угла складки ребра/раскрытия.
Если слой группы не существует, ничего не произойдёт.
@param GroupLayer указывает слой группы полигонов, который будет заполнен.
@param CreaseAngle измеряется в градусах и используется при сравнении соседних граней.
@param MinGroupSize минимальное количество треугольников в каждой группе полигонов.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|PolyGroups.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` GroupLayer `` | `` FGeometryScriptGroupLayer `` | — | — |
| `` CreaseAngle `` | `` float `` | — | `` 15.000000 `` |
| `` MinGroupSize `` | `` int32 `` | — | `` 2 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPolygroupFunctions:ComputePolygroupsFromAngleThreshold ``

## `` GeometryScriptLibrary_MeshPolygroupFunctions:ComputePolygroupsFromPolygonDetection ``

Устанавливает группы полигонов, определяя смежные треугольники, которые образуют допустимые квадраты. Обратите внимание, что все треугольники, которые не образуют согласованные пары для формирования квадратов, получают собственную группу полигонов.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|PolyGroups.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` GroupLayer `` | `` FGeometryScriptGroupLayer `` | — | — |
| `` bRespectUVSeams `` | `` bool `` | — | `` true `` |
| `` bRespectHardNormals `` | `` bool `` | — | `` false `` |
| `` QuadAdjacencyWeight `` | `` double `` | — | `` 1.000000 `` |
| `` QuadMetricClamp `` | `` double `` | — | `` 1.000000 `` |
| `` MaxSearchRounds `` | `` int32 `` | — | `` 1 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPolygroupFunctions:ComputePolygroupsFromPolygonDetection ``

## `` GeometryScriptLibrary_MeshPolygroupFunctions:ConvertComponentsToPolygroups ``

Создаёт и назначает новую группу полигонов для каждого отдельного острова (компонента) сетки. Области сетки считаются отдельными, если они не имеют общего треугольника.
Обратите внимание, что ничего не произойдёт, если слой группы не существует.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|PolyGroups.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` GroupLayer `` | `` FGeometryScriptGroupLayer `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPolygroupFunctions:ConvertComponentsToPolygroups ``

## `` GeometryScriptLibrary_MeshPolygroupFunctions:ConvertUVIslandsToPolygroups ``

Создаёт и назначает новую группу полигонов для каждого разъединённого UV-острова сетки.
Обратите внимание, что ничего не произойдёт, если запрашиваемый слой UV-развёртки или групповой слой не существуют.
@param GroupLayer Указывает слой группы полигонов, который будет заполнен уникальными значениями для каждого UV-острова.
@param UVLayer Определяет слой UV-развёртки, используемый для создания групп полигонов.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|PolyGroups.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` GroupLayer `` | `` FGeometryScriptGroupLayer `` | — | — |
| `` UVLayer `` | `` int32 `` | — | `` 0 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPolygroupFunctions:ConvertUVIslandsToPolygroups ``

## `` GeometryScriptLibrary_MeshPolygroupFunctions:CopyPolygroupsLayer ``

Копирует назначения групп треугольных полигонов из одного слоя целевой сетки в другой.
Обратите внимание, что ничего не произойдёт, если группы полигонов не были включены на сетке или если один из требуемых слоёв группы не существует.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|PolyGroups.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` FromGroupLayer `` | `` FGeometryScriptGroupLayer `` | — | — |
| `` ToGroupLayer `` | `` FGeometryScriptGroupLayer `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPolygroupFunctions:CopyPolygroupsLayer ``

## `` GeometryScriptLibrary_MeshPolygroupFunctions:DeleteTrianglesInPolygroup ``

Удаляет все треугольники в целевой сетке с заданным идентификатором группы полигонов, находящиеся в указанном слое групп.
@param GroupLayer Указывает слой группы полигонов для отправки запроса.
@param PolyGroup ID Определяет удаляемые из целевой сетки треугольники.
@param NumDeleted Возвращает число треугольников удалённых из целевой сетки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|PolyGroups.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` GroupLayer `` | `` FGeometryScriptGroupLayer `` | — | — |
| `` PolygroupID `` | `` int32 `` | — | — |
| `` NumDeleted `` | `` int32 `` | out | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPolygroupFunctions:DeleteTrianglesInPolygroup ``

## `` GeometryScriptLibrary_MeshPolygroupFunctions:EnablePolygroups ``

Включает стандартный слой группы полигонов на целевой сетке.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|PolyGroups.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPolygroupFunctions:EnablePolygroups ``

## `` GeometryScriptLibrary_MeshPolygroupFunctions:FindExtendedPolygroupLayerByName ``

Находит расширенный слой группы полигонов по его имени. При наличии нескольких слоёв с одинаковым именем возвращается первый такой слой.

@param TargetMesh Искомая сетка
@param LayerName Имя искомого слоя группы полигонов
@param GroupLayer Слой группы полигонов с запрошенным именем (если Outcome указывает на успешный результат)
@param Outcome Был ли найден запрошенный слой

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|PolyGroups.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | const | — |
| `` LayerName `` | `` FName `` | — | — |
| `` GroupLayer `` | `` FGeometryScriptGroupLayer `` | out | — |
| `` Outcome `` | `` EGeometryScriptSearchOutcomePins `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPolygroupFunctions:FindExtendedPolygroupLayerByName ``

## `` GeometryScriptLibrary_MeshPolygroupFunctions:GetAllTrianglePolygroupIDs ``

Создать список идентификаторов групп полигонов на каждый треугольник для группы полигонов в сетке
@warning если сетка не является компактной в виде треугольников (например, GetHasTriangleIDGaps == false), то возвращаемый список также будет иметь те же пробелы

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|PolyGroups.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` GroupLayer `` | `` FGeometryScriptGroupLayer `` | — | — |
| `` PolygroupIDsOut `` | `` FGeometryScriptIndexList `` | out, reference | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPolygroupFunctions:GetAllTrianglePolygroupIDs ``

## `` GeometryScriptLibrary_MeshPolygroupFunctions:GetPolyGroupBoundingBox ``

Вычислить границы группы полигонов

@param GroupLayer Слой группы полигонов, по которому выполняется запрос
@param GroupID Группа полигонов, по которой выполняется запрос
@param Bounds Границы треугольников группы полигонов. Может быть недействительным, если группа полигонов не будет найдена.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|PolyGroups.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | const | — |
| `` GroupLayer `` | `` FGeometryScriptGroupLayer `` | — | — |
| `` GroupID `` | `` int32 `` | — | — |
| `` Bounds `` | `` FBox `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPolygroupFunctions:GetPolyGroupBoundingBox ``

## `` GeometryScriptLibrary_MeshPolygroupFunctions:GetPolyGroupUVBoundingBox ``

Вычислить границы UV-развёртки группы полигонов

@param GroupLayer Слой группы полигонов, по которому выполняется запрос
@param GroupID Группа полигонов, по которой выполняется запрос
@param UVChannel UV-канал, по которому выполняется запрос
@param UVBounds Границы треугольников UV-развёртки группы полигонов. Может быть недействительным, если группа полигонов не будет найдена или в запрашиваемом канале не окажется UV-развёртки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|PolyGroups.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | const | — |
| `` GroupLayer `` | `` FGeometryScriptGroupLayer `` | — | — |
| `` GroupID `` | `` int32 `` | — | — |
| `` UVChannel `` | `` int32 `` | — | — |
| `` UVBounds `` | `` FBox2D `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPolygroupFunctions:GetPolyGroupUVBoundingBox ``

## `` GeometryScriptLibrary_MeshPolygroupFunctions:GetPolyGroupUVCentroid ``

Вычислить центр формы UV-развёртки

@param GroupLayer Слой группы полигонов, по которому выполняется запрос
@param GroupID Группа полигонов, по которой выполняется запрос
@param UVChannel UV-канал, по которому выполняется запрос
@param Centroid Центр формы треугольников UV-развёртки группы полигонов
@param bIsValid True, если найден допустимый центр формы; в противном случае — false. Может иметь значение false, если группа полигонов не будет найдена или в запрашиваемом канале не окажется UV-развёрток.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|PolyGroups.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | const | — |
| `` GroupLayer `` | `` FGeometryScriptGroupLayer `` | — | — |
| `` GroupID `` | `` int32 `` | — | — |
| `` UVChannel `` | `` int32 `` | — | — |
| `` Centroid `` | `` FVector2D `` | out | — |
| `` bIsValid `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPolygroupFunctions:GetPolyGroupUVCentroid ``

## `` GeometryScriptLibrary_MeshPolygroupFunctions:GetPolygroupIDsInMesh ``

Создать список всех уникальных идентификаторов групп полигонов, существующих в слое групп полигонов в сетке

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|PolyGroups.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` GroupLayer `` | `` FGeometryScriptGroupLayer `` | — | — |
| `` PolygroupIDsOut `` | `` FGeometryScriptIndexList `` | out, reference | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPolygroupFunctions:GetPolygroupIDsInMesh ``

## `` GeometryScriptLibrary_MeshPolygroupFunctions:GetTrianglePolygroupID ``

Получает идентификатор группы полигонов, связанный с идентификатором указанного треугольника и сохранённый в слое группы.
Если слой группы или треугольник не существуют, будет возвращён 0 и для bIsValidTriangle будет установлено значение false.
@param GroupLayer Указывает слой в целевой сетке для запроса.
@param TriangleID Идентифицирует треугольник в целевой сетке.
@param bIsValidTriangle Будет заполнен при возвращении со значением false, если слой группы или треугольник не существуют.

Результат — `` int32 ``.

Категория — GeometryScript|PolyGroups.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` GroupLayer `` | `` FGeometryScriptGroupLayer `` | — | — |
| `` TriangleID `` | `` int32 `` | — | — |
| `` bIsValidTriangle `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPolygroupFunctions:GetTrianglePolygroupID ``

## `` GeometryScriptLibrary_MeshPolygroupFunctions:GetTrianglesInPolygroup ``

Создать список всех треугольников с заданным идентификатором группы полигонов в заданном GroupLayer (не обязательно один связный компонент или остров)

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|PolyGroups.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` GroupLayer `` | `` FGeometryScriptGroupLayer `` | — | — |
| `` PolygroupID `` | `` int32 `` | — | — |
| `` TriangleIDsOut `` | `` FGeometryScriptIndexList `` | out, reference | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPolygroupFunctions:GetTrianglesInPolygroup ``

## `` GeometryScriptLibrary_MeshPolygroupFunctions:SetNumExtendedPolygroupLayers ``

Устанавливает количество расширенных слоёв группы полигонов на сетке.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|PolyGroups.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` NumLayers `` | `` int32 `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPolygroupFunctions:SetNumExtendedPolygroupLayers ``

## `` GeometryScriptLibrary_MeshPolygroupFunctions:SetPolygroupForMeshSelection ``

Задать новую группу полигонов для всех треугольников заданного выбора для заданного GroupLayer.
@param SetPolygroupID Новый PolyGroupID, задаваемый в явном виде
@param bGenerateNewPolygroup Если true, SetPolyGroupID игнорируется и генерируется новый уникальный PolyGroupID
@param SetPolygroupIDOut Здесь возвращается PolyGroupID, заданный на треугольниках (автоматически или в явном виде)
@param bDeferChangeNotifications Если true, UDynamicMesh не генерирует событие (сигнал) изменения для этой модификации

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|PolyGroups.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` GroupLayer `` | `` FGeometryScriptGroupLayer `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` SetPolygroupIDOut `` | `` int32 `` | out | — |
| `` SetPolygroupID `` | `` int32 `` | — | `` 0 `` |
| `` bGenerateNewPolygroup `` | `` bool `` | — | `` false `` |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPolygroupFunctions:SetPolygroupForMeshSelection ``

## `` GeometryScriptLibrary_MeshPoolFunctions:DiscardGlobalMeshPool ``

Полностью очистить/уничтожить текущий глобальный пул сеток с возможностью включения в собираемый мусор его и всех его сеток

Результат — `` void ``.

Категория — GeometryScript|MeshPool.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPoolFunctions:DiscardGlobalMeshPool ``

## `` GeometryScriptLibrary_MeshPoolFunctions:GetGlobalMeshPool ``

Получить доступ к глобальному пулу вычислительных сеток (создаётся при первом обращении)

Результат — `` UDynamicMeshPool* ``.

Категория — GeometryScript|MeshPool.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPoolFunctions:GetGlobalMeshPool ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendBoundingBox ``

Добавляет трёхмерный кубоид к целевой сетке с указанными размерами и начальной точкой, взятыми из входного кубоида

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` Box `` | `` FBox `` | — | — |
| `` StepsX `` | `` int32 `` | — | `` 0 `` |
| `` StepsY `` | `` int32 `` | — | `` 0 `` |
| `` StepsZ `` | `` int32 `` | — | `` 0 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendBoundingBox ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendBoundingBoxWithCollision ``

Добавляет к целевой сетке с кубоид указанными размерами и точкой начала координат, взятыми из входного кубоида
Кроме того, создаёт простую соответствующую коллизию

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` SimpleCollision `` | `` FGeometryScriptSimpleCollision `` | out | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` Box `` | `` FBox `` | — | — |
| `` StepsX `` | `` int32 `` | — | `` 0 `` |
| `` StepsY `` | `` int32 `` | — | `` 0 `` |
| `` StepsZ `` | `` int32 `` | — | `` 0 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendBoundingBoxWithCollision ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendBox ``

Добавляет трёхмерный кубоид к целевой сетке.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` DimensionX `` | `` float `` | — | `` 100.000000 `` |
| `` DimensionY `` | `` float `` | — | `` 100.000000 `` |
| `` DimensionZ `` | `` float `` | — | `` 100.000000 `` |
| `` StepsX `` | `` int32 `` | — | `` 0 `` |
| `` StepsY `` | `` int32 `` | — | `` 0 `` |
| `` StepsZ `` | `` int32 `` | — | `` 0 `` |
| `` Origin `` | `` EGeometryScriptPrimitiveOriginMode `` | — | `` Base `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendBox ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendBoxWithCollision ``

Добавляет к целевой сетке кубоид
Кроме того, создаёт простую соответствующую коллизию

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` SimpleCollision `` | `` FGeometryScriptSimpleCollision `` | out | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` DimensionX `` | `` float `` | — | `` 100.000000 `` |
| `` DimensionY `` | `` float `` | — | `` 100.000000 `` |
| `` DimensionZ `` | `` float `` | — | `` 100.000000 `` |
| `` StepsX `` | `` int32 `` | — | `` 0 `` |
| `` StepsY `` | `` int32 `` | — | `` 0 `` |
| `` StepsZ `` | `` int32 `` | — | `` 0 `` |
| `` Origin `` | `` EGeometryScriptPrimitiveOriginMode `` | — | `` Base `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendBoxWithCollision ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendCapsule ``

Добавляет трёхмерную капсулу к целевой сетке.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` Radius `` | `` float `` | — | `` 30.000000 `` |
| `` LineLength `` | `` float `` | — | `` 75.000000 `` |
| `` HemisphereSteps `` | `` int32 `` | — | `` 5 `` |
| `` CircleSteps `` | `` int32 `` | — | `` 8 `` |
| `` SegmentSteps `` | `` int32 `` | — | `` 0 `` |
| `` Origin `` | `` EGeometryScriptPrimitiveOriginMode `` | — | `` Base `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendCapsule ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendCapsuleWithCollision ``

Добавляет трёхмерную капсулу к целевой сетке.
При этом создаёт простую сопоставляемую коллизию. Примечание: если преобразование имеет неравномерное масштабирование, форма коллизии станет аппроксимацией равномерного масштабирования,
совпадающей с поведением физической системы, в частности, она масштабирует радиус по большему из масштабов осей X и Y, а длину — по масштабу оси Z

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` SimpleCollision `` | `` FGeometryScriptSimpleCollision `` | out | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` Radius `` | `` float `` | — | `` 30.000000 `` |
| `` LineLength `` | `` float `` | — | `` 75.000000 `` |
| `` HemisphereSteps `` | `` int32 `` | — | `` 5 `` |
| `` CircleSteps `` | `` int32 `` | — | `` 8 `` |
| `` SegmentSteps `` | `` int32 `` | — | `` 0 `` |
| `` Origin `` | `` EGeometryScriptPrimitiveOriginMode `` | — | `` Base `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendCapsuleWithCollision ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendCone ``

Добавляет трёхмерный конус к целевой сетке.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` BaseRadius `` | `` float `` | — | `` 50.000000 `` |
| `` TopRadius `` | `` float `` | — | `` 5.000000 `` |
| `` Height `` | `` float `` | — | `` 100.000000 `` |
| `` RadialSteps `` | `` int32 `` | — | `` 12 `` |
| `` HeightSteps `` | `` int32 `` | — | `` 4 `` |
| `` bCapped `` | `` bool `` | — | `` true `` |
| `` Origin `` | `` EGeometryScriptPrimitiveOriginMode `` | — | `` Base `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendCone ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendCurvedStairs ``

Добавляет восходящую круглую лестницу к целевой сетке.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` StepWidth `` | `` float `` | — | `` 100.000000 `` |
| `` StepHeight `` | `` float `` | — | `` 20.000000 `` |
| `` InnerRadius `` | `` float `` | — | `` 150.000000 `` |
| `` CurveAngle `` | `` float `` | — | `` 90.000000 `` |
| `` NumSteps `` | `` int32 `` | — | `` 8 `` |
| `` bFloating `` | `` bool `` | — | `` false `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendCurvedStairs ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendCylinder ``

Добавляет трёхмерный цилиндр (с возможностью добавления заглушек) к целевой сетке.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` Radius `` | `` float `` | — | `` 50.000000 `` |
| `` Height `` | `` float `` | — | `` 100.000000 `` |
| `` RadialSteps `` | `` int32 `` | — | `` 12 `` |
| `` HeightSteps `` | `` int32 `` | — | `` 0 `` |
| `` bCapped `` | `` bool `` | — | `` true `` |
| `` Origin `` | `` EGeometryScriptPrimitiveOriginMode `` | — | `` Base `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendCylinder ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendDelaunayTriangulation2D ``

Генерирует триангуляцию Делоне из предоставленных вершин и добавляет её к целевой сетке.
Если предоставлены дополнительные ограниченные рёбра, будет сгенерирована ограниченная триангуляция Делоне, которая соединяет указанные вершины с рёбрами.
При успешном выполнении все вершины всегда добавляются к выходной сетке, при этом дублирующиеся вершины не будут использоваться ни в каких треугольниках и при желании могут быть удалены.
Использовать PositionsToVertexIDs для сопоставления индексов во входном массиве VertexPositions с идентификаторами вершин в динамической сетке.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` VertexPositions `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` ConstrainedEdges `` | `` TArray<FIntPoint> `` | out, reference, const | — |
| `` TriangulationOptions `` | `` FGeometryScriptConstrainedDelaunayTriangulationOptions `` | — | — |
| `` PositionsToVertexIDs `` | `` TArray<int32> `` | out | — |
| `` bHasDuplicateVertices `` | `` bool `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendDelaunayTriangulation2D ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendDisc ``

Добавляет плоский диск к целевой сетке.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` Radius `` | `` float `` | — | `` 50.000000 `` |
| `` AngleSteps `` | `` int32 `` | — | `` 16 `` |
| `` SpokeSteps `` | `` int32 `` | — | `` 0 `` |
| `` StartAngle `` | `` float `` | — | `` 0.000000 `` |
| `` EndAngle `` | `` float `` | — | `` 360.000000 `` |
| `` HoleRadius `` | `` float `` | — | `` 0.000000 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendDisc ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendLinearStairs ``

Добавляет линейную лестницу к целевой сетке.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` StepWidth `` | `` float `` | — | `` 100.000000 `` |
| `` StepHeight `` | `` float `` | — | `` 20.000000 `` |
| `` StepDepth `` | `` float `` | — | `` 30.000000 `` |
| `` NumSteps `` | `` int32 `` | — | `` 8 `` |
| `` bFloating `` | `` bool `` | — | `` false `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendLinearStairs ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendOrientedBox ``

Добавляет трёхмерный ориентированный кубоид к целевой сетке

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` Box `` | `` FOrientedBox `` | — | — |
| `` StepsX `` | `` int32 `` | — | `` 0 `` |
| `` StepsY `` | `` int32 `` | — | `` 0 `` |
| `` StepsZ `` | `` int32 `` | — | `` 0 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendOrientedBox ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendOrientedBoxWithCollision ``

Добавляет трёхмерный ориентированный кубоид к целевой сетке
Кроме того, создаёт простую соответствующую коллизию

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` SimpleCollision `` | `` FGeometryScriptSimpleCollision `` | out | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` Box `` | `` FOrientedBox `` | — | — |
| `` StepsX `` | `` int32 `` | — | `` 0 `` |
| `` StepsY `` | `` int32 `` | — | `` 0 `` |
| `` StepsZ `` | `` int32 `` | — | `` 0 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendOrientedBoxWithCollision ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendPolygonListTriangulation ``

Генерирует триангуляцию Делоне из предоставленного списка полигонов и добавляет её к целевой сетке.
@param bTriangulationError Сообщает об ошибках триангуляции (обычно из-за пересекающихся краёв во входных данных). Следует рассмотреть возможность предварительной обработки PolygonsList с помощью PolygonsUnion, чтобы решить пересечения и предотвратить возникновение этой ошибки.
@param bStillAppendOnError Следует ли по-прежнему добавлять триангуляцию с максимальными усилиями в случае ошибок. Зачастую это будет триангуляция, которая не совсем будет соответствовать форме полигона вблизи пересекающихся краёв во входных данных, но в остальном соответствует ожиданиям.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` PolygonList `` | `` FGeometryScriptGeneralPolygonList `` | — | — |
| `` TriangulationOptions `` | `` FGeometryScriptPolygonsTriangulationOptions `` | — | — |
| `` bTriangulationError `` | `` bool `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendPolygonListTriangulation ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendRectangleXY ``

Добавляет плоский прямоугольник к динамической сетке.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` DimensionX `` | `` float `` | — | `` 100.000000 `` |
| `` DimensionY `` | `` float `` | — | `` 100.000000 `` |
| `` StepsWidth `` | `` int32 `` | — | `` 0 `` |
| `` StepsHeight `` | `` int32 `` | — | `` 0 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendRectangleXY ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendRectangle_Compatibility_5_0 ``

5.0 Предпросмотр 1 Версия совместимости AppendRectangleXY. Неправильно интерпретирует входные размеры.
Неправильно делит входные DimensionX и DimensionY на 2.
@warning Настоятельно рекомендуется, чтобы те, кто вызывает эту функцию, обновились до текущей функции AppendRectangleXY!

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Compatibility.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` DimensionX `` | `` float `` | — | `` 100.000000 `` |
| `` DimensionY `` | `` float `` | — | `` 100.000000 `` |
| `` StepsWidth `` | `` int32 `` | — | `` 0 `` |
| `` StepsHeight `` | `` int32 `` | — | `` 0 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendRectangle_Compatibility_5_0 ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendRevolvePath ``

Поворачивает открытый двухмерный путь с возможными верхними и нижними заглушками и добавляет результат к целевой сетке.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` PathVertices `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` RevolveOptions `` | `` FGeometryScriptRevolveOptions `` | — | — |
| `` Steps `` | `` int32 `` | — | `` 8 `` |
| `` bCapped `` | `` bool `` | — | `` true `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendRevolvePath ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendRevolvePolygon ``

В системе координат вращающегося полигона +X указывает "за пределы" вращающегося кольца, а +Y — "вверх" (т.е. +Z в локальном пространстве).
Полигон должен быть направлен против часовой стрелки, чтобы получилась правильно ориентированная фигура, в противном случае он будет вывернут наизнанку
Конечная точка полигона не повторяется.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` PolygonVertices `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` RevolveOptions `` | `` FGeometryScriptRevolveOptions `` | — | — |
| `` Radius `` | `` float `` | — | `` 100.000000 `` |
| `` Steps `` | `` int32 `` | — | `` 8 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendRevolvePolygon ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendRoundRectangleXY ``

Добавляет плоский прямоугольник с закруглёнными углами (RoundRect) к целевой сетке.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` DimensionX `` | `` float `` | — | `` 100.000000 `` |
| `` DimensionY `` | `` float `` | — | `` 100.000000 `` |
| `` CornerRadius `` | `` float `` | — | `` 5.000000 `` |
| `` StepsWidth `` | `` int32 `` | — | `` 0 `` |
| `` StepsHeight `` | `` int32 `` | — | `` 0 `` |
| `` StepsRound `` | `` int32 `` | — | `` 4 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendRoundRectangleXY ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendRoundRectangle_Compatibility_5_0 ``

5.0 Предпросмотр 1 Версия совместимости AppendRoundRectangleXY.
Неправильно делит входные DimensionX и DimensionY на 2.
@warning Настоятельно рекомендуется, чтобы те, кто вызывает эту функцию, обновились до текущей функции AppendRoundRectangleXY!

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Compatibility.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` DimensionX `` | `` float `` | — | `` 100.000000 `` |
| `` DimensionY `` | `` float `` | — | `` 100.000000 `` |
| `` CornerRadius `` | `` float `` | — | `` 5.000000 `` |
| `` StepsWidth `` | `` int32 `` | — | `` 0 `` |
| `` StepsHeight `` | `` int32 `` | — | `` 0 `` |
| `` StepsRound `` | `` int32 `` | — | `` 4 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendRoundRectangle_Compatibility_5_0 ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendSimpleCollisionShapes ``

Добавляет к целевой сетке формы простой коллизии, триангулированные согласно настройкам триангуляции
@param Transform Преобразование, применяемое к формам простой коллизии согласно методу преобразования таких форм — например, сферы не будут масштабироваться неравномерно

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` SimpleCollision `` | `` FGeometryScriptSimpleCollision `` | out, reference, const | — |
| `` TriangulationOptions `` | `` FGeometryScriptSimpleCollisionTriangulationOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendSimpleCollisionShapes ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendSimpleExtrudePolygon ``

Полигон должен быть направлен против часовой стрелки, чтобы получилась правильно ориентированная фигура, в противном случае он будет вывернут наизнанку
Конечная точка полигона не повторяется.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` PolygonVertices `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` Height `` | `` float `` | — | `` 100.000000 `` |
| `` HeightSteps `` | `` int32 `` | — | `` 0 `` |
| `` bCapped `` | `` bool `` | — | `` true `` |
| `` Origin `` | `` EGeometryScriptPrimitiveOriginMode `` | — | `` Base `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendSimpleExtrudePolygon ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendSimpleSweptPolygon ``

Выполняет поиск пересечений двухмерного полигона вдоль произвольного трёхмерного пути, добавляя результат в целевую сетку.
@param PolygonVertices Вершины замкнутого двухмерного полигона, которые будут перемещены вдоль SweepPath
@param SweepPath Определяет трёхмерную кривую линии поиска пересечений
@param bLoop Если true, SweepPath считается циклом и добавляется секция, соединяющая конец и начало пути (значение bCapped игнорируется)
@param bCapped Если true, открытые концы развёрнутого обобщённого цилиндра триангулируются
@param StartScale Равномерное масштабирование применяется к двухмерному полигону в начале пути. Интерполируется по длине дуги к EndScale в конце пути.
@param EndScale однородное масштабирование, применяемое к двухмерному полигону в конце пути
@param RotationAngleDeg Вращение, применяемое к двухмерному полигону. Вращение с положительным значением выполняется по часовой стрелке, например, Вверх/+Z/+V в направлении Вправо/+Y/+U
@param MiterLimit Если > 1, максимальное масштабирование, применяемое при резких поворотах траектории кривой, чтобы не допустить уменьшения видимого профиля, по которому выполнялся поиск пересечений

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` PolygonVertices `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` SweepPath `` | `` TArray<FVector> `` | out, reference, const | — |
| `` bLoop `` | `` bool `` | — | `` false `` |
| `` bCapped `` | `` bool `` | — | `` true `` |
| `` StartScale `` | `` float `` | — | `` 1.000000 `` |
| `` EndScale `` | `` float `` | — | `` 1.000000 `` |
| `` RotationAngleDeg `` | `` float `` | — | `` 0.000000 `` |
| `` MiterLimit `` | `` float `` | — | `` 1.000000 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendSimpleSweptPolygon ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendSphereBox ``

Добавляет трёхмерную сферу, триангулированную с использованием топологии кубоида, к целевой сетке.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` Radius `` | `` float `` | — | `` 50.000000 `` |
| `` StepsX `` | `` int32 `` | — | `` 6 `` |
| `` StepsY `` | `` int32 `` | — | `` 6 `` |
| `` StepsZ `` | `` int32 `` | — | `` 6 `` |
| `` Origin `` | `` EGeometryScriptPrimitiveOriginMode `` | — | `` Center `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendSphereBox ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendSphereBoxWithCollision ``

Добавляет трёхмерную сферу, триангулированную с использованием топологии кубоида, к целевой сетке.
При этом создаёт простую сопоставляемую коллизию. Примечание: если преобразование имеет неравномерное масштабирование, форма коллизии станет аппроксимацией равномерного масштабирования,
совпадающей с поведением физической системы, в частности, она масштабирует радиус сферы по наименьшему масштабу оси.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` SimpleCollision `` | `` FGeometryScriptSimpleCollision `` | out | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` Radius `` | `` float `` | — | `` 50.000000 `` |
| `` StepsX `` | `` int32 `` | — | `` 6 `` |
| `` StepsY `` | `` int32 `` | — | `` 6 `` |
| `` StepsZ `` | `` int32 `` | — | `` 6 `` |
| `` Origin `` | `` EGeometryScriptPrimitiveOriginMode `` | — | `` Center `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendSphereBoxWithCollision ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendSphereCovering ``

Добавляет сферы из покрытия сферы к целевой сетке

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` SphereCovering `` | `` FGeometryScriptSphereCovering `` | out, reference, const | — |
| `` StepsX `` | `` int32 `` | — | `` 6 `` |
| `` StepsY `` | `` int32 `` | — | `` 6 `` |
| `` StepsZ `` | `` int32 `` | — | `` 6 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendSphereCovering ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendSphereLatLong ``

Добавляет трёхмерную сферу, триангулированную с использованием топологии широты/долготы, к целевой сетке.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` Radius `` | `` float `` | — | `` 50.000000 `` |
| `` StepsPhi `` | `` int32 `` | — | `` 10 `` |
| `` StepsTheta `` | `` int32 `` | — | `` 16 `` |
| `` Origin `` | `` EGeometryScriptPrimitiveOriginMode `` | — | `` Center `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendSphereLatLong ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendSphereLatLongWithCollision ``

Добавляет трёхмерную сферу, триангулированную с использованием топологии широты/долготы, к целевой сетке.
При этом создаёт простую сопоставляемую коллизию. Примечание: если преобразование имеет неравномерное масштабирование, форма коллизии станет аппроксимацией равномерного масштабирования,
совпадающей с поведением физической системы, в частности, она масштабирует радиус сферы по наименьшему масштабу оси.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` SimpleCollision `` | `` FGeometryScriptSimpleCollision `` | out | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` Radius `` | `` float `` | — | `` 50.000000 `` |
| `` StepsPhi `` | `` int32 `` | — | `` 10 `` |
| `` StepsTheta `` | `` int32 `` | — | `` 16 `` |
| `` Origin `` | `` EGeometryScriptPrimitiveOriginMode `` | — | `` Center `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendSphereLatLongWithCollision ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendSpiralRevolvePolygon ``

Вращает 2D-полигон по винтовой траектории, например, для создания вертикальной спирали, добавляя результат к целевой сетке.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` PolygonVertices `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` RevolveOptions `` | `` FGeometryScriptRevolveOptions `` | — | — |
| `` Radius `` | `` float `` | — | `` 100.000000 `` |
| `` Steps `` | `` int32 `` | — | `` 18 `` |
| `` RisePerRevolution `` | `` float `` | — | `` 50.000000 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendSpiralRevolvePolygon ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendSweepPolygon ``

Выполнить поиск пересечений с заданными двухмерными PolygonVertices вдоль SweepPath, указанные в виде набора FTransforms
Если двухмерные вершины — (U,V), в пространстве координат FTransform X указывает "вдоль" пути,
Y указывает "направо" (U), а Z — "вверх" (V).
@param PolygonVertices Вершины замкнутого двухмерного полигона, которые будут перемещены вдоль SweepPath
@param SweepPath Определяет трёхмерную кривую линии поиска пересечений как трёхмерную полигональную траекторию с вращением и масштабированием в каждой вершине этой траектории, взятой из преобразования
@param bLoop Если true, SweepPath считается циклом и добавляется секция, соединяющая конец и начало пути (значение bCapped игнорируется)
@param bCapped Если true, открытые концы развёрнутого обобщённого цилиндра триангулируются
@param StartScale Равномерное масштабирование применяется к двухмерному полигону в начале пути. Интерполируется по длине дуги к EndScale в конце пути.
@param EndScale однородное масштабирование, применяемое к двухмерному полигону в конце пути
@param RotationAngleDeg Вращение, применяемое к двухмерному полигону. Вращение с положительным значением выполняется по часовой стрелке, например, Вверх/+Z/+V в направлении Вправо/+Y/+U Такое вращение применяется до какого-либо вращения в преобразованиях SweepPath.
@param MiterLimit Если > 1, максимальное масштабирование, применяемое при резких поворотах траектории кривой, чтобы не допустить уменьшения видимого профиля, по которому выполнялся поиск пересечений, а кадры пути поиска столкновений будут выровнены по направлению пути

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` PolygonVertices `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` SweepPath `` | `` TArray<FTransform> `` | out, reference, const | — |
| `` bLoop `` | `` bool `` | — | `` false `` |
| `` bCapped `` | `` bool `` | — | `` true `` |
| `` StartScale `` | `` float `` | — | `` 1.000000 `` |
| `` EndScale `` | `` float `` | — | `` 1.000000 `` |
| `` RotationAngleDeg `` | `` float `` | — | `` 0.000000 `` |
| `` MiterLimit `` | `` float `` | — | `` 1.000000 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendSweepPolygon ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendSweepPolyline ``

Выполнить поиск пересечений заданных двухмерных PolylineVertices вдоль SweepPath, указанного в виде набора FTransforms
Если двухмерные вершины — это (U,V), в пространстве координат FTransform X указывает в направлении "вдоль" пути,
Y указывает "направо" (U), а Z — "вверх" (V).
@param Вершины PolylineVertices открытого двухмерного пути, которые будут охватываться вдоль SweepPath
@param SweepPath определяет трёхмерную развёрнутую кривую пути как трёхмерный путь поиска пересечений с вращением и масштабированием на каждой вершине полигонального пути из преобразования
@param PolylineTexParamU определяет значение координаты U для каждого элемента в PolylineVertices. Длина должна быть такой же, как у PolylineVertices (игнорируется, если длина=0).
@param SweepPathTexParamV определяет значение координаты V для каждого элемента в SweepPath. Длина должна быть такой же, как у SweepPath, если bLoop=false, длина+1, если bLoop=true, и игнорируется, если длина=0.
@param bLoop если true, SweepPath считается циклом, и добавляется секция, соединяющая конец и начало пути (bCapped игнорируется)
@param StartScale однородное масштабирование, применяемое к двухмерному полигону в начале пути. Интерполируется по длине дуги к EndScale в конце пути.
@param EndScale однородное масштабирование, применяемое к двухмерному полигону в конце пути
@param RotationAngleDeg Вращение, применяемое к двухмерному полигону. Вращение с положительным значением выполняется по часовой стрелке, например, Вверх/+Z/+V в направлении Вправо/+Y/+U Такое вращение применяется до какого-либо вращения в преобразованиях SweepPath.
@param MiterLimit Если > 1, максимальное масштабирование, применяемое при резких поворотах траектории кривой, чтобы не допустить уменьшения видимого профиля, по которому выполнялся поиск пересечений, а кадры пути поиска столкновений будут выровнены по направлению пути

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` PolylineVertices `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` SweepPath `` | `` TArray<FTransform> `` | out, reference, const | — |
| `` PolylineTexParamU `` | `` TArray<float> `` | out, reference, const | — |
| `` SweepPathTexParamV `` | `` TArray<float> `` | out, reference, const | — |
| `` bLoop `` | `` bool `` | — | `` false `` |
| `` StartScale `` | `` float `` | — | `` 1.000000 `` |
| `` EndScale `` | `` float `` | — | `` 1.000000 `` |
| `` RotationAngleDeg `` | `` float `` | — | `` 0.000000 `` |
| `` MiterLimit `` | `` float `` | — | `` 1.000000 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendSweepPolyline ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendTorus ``

Добавляет трёхмерный тор (кольцо) или часть тора к целевой сетке.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` RevolveOptions `` | `` FGeometryScriptRevolveOptions `` | — | — |
| `` MajorRadius `` | `` float `` | — | `` 50.000000 `` |
| `` MinorRadius `` | `` float `` | — | `` 25.000000 `` |
| `` MajorSteps `` | `` int32 `` | — | `` 16 `` |
| `` MinorSteps `` | `` int32 `` | — | `` 8 `` |
| `` Origin `` | `` EGeometryScriptPrimitiveOriginMode `` | — | `` Base `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendTorus ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendTriangulatedPolygon ``

Добавляет триангулированный полигон к целевой сетке.
Полигон должен быть направлен против часовой стрелки, чтобы получилась правильно ориентированная фигура, в противном случае он будет вывернут наизнанку
Конечная точка полигона не повторяется.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` PolygonVertices `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` bAllowSelfIntersections `` | `` bool `` | — | `` true `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendTriangulatedPolygon ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendTriangulatedPolygon3D ``

Добавляет триангулированный полигон (с вершинами, заданными в трёхмерном пространстве) к целевой сетке.
Использует триангуляцию методом обрезки ушей. Вершины на выходе всегда соответствуют вершинам на входе в соотношении 1:1.
Конечная точка полигона не повторяется.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` PolygonVertices3D `` | `` TArray<FVector> `` | out, reference, const | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendTriangulatedPolygon3D ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:AppendVoronoiDiagram2D ``

Генерирует триангулированные ячейки Вороного из предоставленных объектов Вороного, идентифицируя каждую посредством групп полигонов, и добавляется к целевой сетке.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PrimitiveOptions `` | `` FGeometryScriptPrimitiveOptions `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` VoronoiSites `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` VoronoiOptions `` | `` FGeometryScriptVoronoiOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:AppendVoronoiDiagram2D ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:CreateConstrainedEdgesChain ``

Предназначается для использования с AppendDelaunayTriangulation2D:
Создать цепочку рёбер, охватывая расположенные одна за другой вершины
Например, Chain(3,0) создаст рёбра (0,1) и (1,2)

Результат — `` TArray<FIntPoint> ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NumVertices `` | `` int32 `` | — | — |
| `` Start `` | `` int32 `` | — | `` 0 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:CreateConstrainedEdgesChain ``

## `` GeometryScriptLibrary_MeshPrimitiveFunctions:CreateConstrainedEdgesLoop ``

Предназначается для использования с AppendDelaunayTriangulation2D:
Включить в цикл рёбра, охватывая расположенные одна за другой вершины
Например, Loop(3,0) создаст рёбра (2,0), (0,1) и (1,2)

Результат — `` TArray<FIntPoint> ``.

Категория — GeometryScript|Primitives.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NumVertices `` | `` int32 `` | — | — |
| `` Start `` | `` int32 `` | — | `` 0 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshPrimitiveFunctions:CreateConstrainedEdgesLoop ``

## `` GeometryScriptLibrary_MeshQueryFunctions:ComputeTriangleBarycentricCoords ``

Вычислить барицентрические координаты (A,B,C) точки относительно указанного TriangleID в TargetMesh.
Свойства барицентрических координат обеспечивают положительные значения всех A,B,C, а также A+B+C=1,0, и A*Vertex1 + B*Vertex2 + C*Vertex3 = точка.
Поэтому барицентрические координаты можно использовать для плавной интерполяции/смешивания каких-либо иных количеств вершин на треугольник.
Точка должна находиться в плоскости треугольника, в противном случае координаты будут в какой-то мере бессмысленными (но ограничиваясь диапазоном 0–1 во избежание катастрофических ошибок)
Положение вершин треугольников также возвращается для удобства (аналогично GetTrianglePositions)
@param bIsValidTriangle возвращается со значением true, если TriangleID существует в TargetMesh, в противном случае возвращается значение false

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleID `` | `` int32 `` | — | — |
| `` bIsValidTriangle `` | `` bool `` | out | — |
| `` Point `` | `` FVector `` | — | — |
| `` Vertex1 `` | `` FVector `` | out | — |
| `` Vertex2 `` | `` FVector `` | out | — |
| `` Vertex3 `` | `` FVector `` | out | — |
| `` BarycentricCoords `` | `` FVector `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:ComputeTriangleBarycentricCoords ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetAllSplitUVsAtVertex ``

Возвращает уникальные идентификаторы элементов и значения UV-развёртки, связанные с вершиной сетки, в указанном UV-канале.
Если вершина или UV-канал не существуют, массивы будут пустыми, а для bHaveValidUVs будет установлено значение false.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` VertexID `` | `` int32 `` | — | — |
| `` ElementIDs `` | `` TArray<int32> `` | out | — |
| `` ElementUVs `` | `` TArray<FVector2D> `` | out | — |
| `` bHaveValidUVs `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetAllSplitUVsAtVertex ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetAllTriangleIDs ``

Возвращает список индексов всех идентификаторов треугольников в сетке.
@param bHasTriangleIDGaps Возвращает значение true, если в последовательном перечислении идентификаторов треугольников есть пробелы, которые могут возникать при удалении треугольников.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleIDList `` | `` FGeometryScriptIndexList `` | out | — |
| `` bHasTriangleIDGaps `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetAllTriangleIDs ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetAllTriangleIndices ``

Возвращает TriangleList всех триолей идентификаторов вершин треугольника в сетке.
@param bSkipGaps если false, возникает соотношение один к одному между идентификатором треугольника и записями в списке треугольников, а недопустимые триоли (–1,–1,–1) будут соответствовать идентификаторам треугольников, не обнаруженным в целевой сетке.
@param bHasTriangleIDGaps будет false при возврате, если в сетке отсутствовали пробелы в идентификаторах треугольников или значение bSkipGaps было задано как true.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleList `` | `` FGeometryScriptTriangleList `` | out | — |
| `` bSkipGaps `` | `` bool `` | — | — |
| `` bHasTriangleIDGaps `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetAllTriangleIndices ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetAllUVSeamEdges ``

Возвращает все идентификаторы элементов рёбер, которые являются рёбрами швов развёртки для заданного UV-канала.

@param TargetMesh Сетка, к которой выполняется запрос.
@param UVSetIndex UV-канал, к которому выполняется запрос
@param bHaveValidUVs True, если у сетки имеется развёртка по заданному UVSetIndex.
@param ElementIDs Идентификаторы возвращаемых элементов рёбер
@return Целевая сетка, к которой был выполнен запрос.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` bHaveValidUVs `` | `` bool `` | out | — |
| `` ElementIDs `` | `` FGeometryScriptIndexList `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetAllUVSeamEdges ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetAllVertexIDs ``

Возвращает IndexList всех идентификаторов вершин в сетке.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` VertexIDList `` | `` FGeometryScriptIndexList `` | out | — |
| `` bHasVertexIDGaps `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetAllVertexIDs ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetAllVertexPositions ``

Возвращает список векторов для всех трёхмерных положений вершин сетки (может быть большого размера!).
@param bSkipGaps Если false, возникает соотношение "один к одному" между идентификатором вершины и записями в списке положений,
где нулевой вектор (0,0,0) будет соответствовать идентификаторам вершин, не обнаруженным в целевой сетке.
@param bHasVertexIDGaps Получит значение false, если в сетке отсутствовали пробелы в идентификаторах вершин или значение bSkipGaps было задано как true.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PositionList `` | `` FGeometryScriptVectorList `` | out | — |
| `` bSkipGaps `` | `` bool `` | — | — |
| `` bHasVertexIDGaps `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetAllVertexPositions ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetAllVertexPositionsAtEdges ``

Возвращает позиции вершин для каждого ребра в заданном списке индексов.

@param TargetMesh Сетка для запроса
@param EdgeIDs Идентификаторы рёбер для запроса
@param Start Выходной список начальных положений вершин
@param End Выходной список конечных положений вершин
@return Целевая сетка, запрос к которой выполнялся

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` EdgeIDs `` | `` FGeometryScriptIndexList `` | out, reference, const | — |
| `` Start `` | `` FGeometryScriptVectorList `` | out | — |
| `` End `` | `` FGeometryScriptVectorList `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetAllVertexPositionsAtEdges ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetHasMaterialIDs ``

Возвращает true, если сетка имеет доступные/включённые идентификаторы материалов.

Результат — `` bool ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetHasMaterialIDs ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetHasPolygroups ``

Возвращает значение true, если сетка имеет стандартный слой группы полигонов.

Результат — `` bool ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetHasPolygroups ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetHasTriangleIDGaps ``

Возвращает значение true, если в списке идентификаторов треугольников есть пробелы, к примеру, если значение "Получить количество идентификаторов треугольников" больше, чем "Получить количество треугольников".

Результат — `` bool ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetHasTriangleIDGaps ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetHasTriangleNormals ``

@return Возвращает true, если в TargetMesh включён атрибут нормалей (который позволяет хранить разделённые нормали)

Результат — `` bool ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetHasTriangleNormals ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetHasVertexColors ``

@return Возвращает true, если в TargetMesh включён атрибут цветов вершин

Результат — `` bool ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetHasVertexColors ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetHasVertexIDGaps ``

Возвращает значение true, если в списке идентификаторов вершин есть пробелы. Например, если значение "Получить количество идентификаторов вершин" больше, чем "Получить количество вершин".

Результат — `` bool ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetHasVertexIDGaps ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetInterpolatedTriangleNormal ``

Вычислить интерполированную нормаль (A*Normal1 + B*Normal2 + C*Normal3), где (A,B,C)=BarycentricCoords, а нормали взяты
из указанного TriangleID в слое нормали TargetMesh.
@param bTriHasValidNormals возвращается со значением true, если TriangleID существует в TargetMesh и содержит заданные нормали, в противном случае возвращается значение false.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleID `` | `` int32 `` | — | — |
| `` BarycentricCoords `` | `` FVector `` | — | — |
| `` bTriHasValidNormals `` | `` bool `` | out | — |
| `` InterpolatedNormal `` | `` FVector `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetInterpolatedTriangleNormal ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetInterpolatedTriangleNormalTangents ``

Рассчитать интерполированные нормали и касательные указанного TriangleID в атрибутах нормали и касательной TargetMesh.
@param bTriHasValidElements Возвращает значение true, если TriangleID существует в TargetMesh и содержит нормали и касательные; в противном случае возвращает false

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleID `` | `` int32 `` | — | — |
| `` BarycentricCoords `` | `` FVector `` | — | — |
| `` bTriHasValidElements `` | `` bool `` | out | — |
| `` InterpolatedNormal `` | `` FVector `` | out | — |
| `` InterpolatedTangent `` | `` FVector `` | out | — |
| `` InterpolatedBiTangent `` | `` FVector `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetInterpolatedTriangleNormalTangents ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetInterpolatedTrianglePosition ``

Вычислить интерполированное положение (A*Vertex1 + B*Vertex2 + C*Vertex3), где (A,B,C)=BarycentricCoords, а положения вершин взяты
из указанного TriangleID в слое нормали TargetMesh.
@param bIsValidTriangle возвращается со значением true, если TriangleID существует в TargetMesh, в противном случае возвращается значение false

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleID `` | `` int32 `` | — | — |
| `` BarycentricCoords `` | `` FVector `` | — | — |
| `` bIsValidTriangle `` | `` bool `` | out | — |
| `` InterpolatedPosition `` | `` FVector `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetInterpolatedTrianglePosition ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetInterpolatedTriangleUV ``

Вычислить интерполированную UV-развёртку (A*UV1+ B*UV2+ C*UV3), где (A,B,C)=BarycentricCoords, а положения UV-развёртки взяты
из указанного TriangleID в заданном UVSet из TargetMesh.
@param bIsValidTriangle bTriHasValidUVs возвращается со значением true, если TriangleID существует в TargetMesh и настроен на допустимые UV-развёртки в наборе UV-развёрток, в противном случае возвращается значение false

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` TriangleID `` | `` int32 `` | — | — |
| `` BarycentricCoords `` | `` FVector `` | — | — |
| `` bTriHasValidUVs `` | `` bool `` | out | — |
| `` InterpolatedUV `` | `` FVector2D `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetInterpolatedTriangleUV ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetInterpolatedTriangleVertexColor ``

Вычислить интерполированный цвет вершины (A*Color1 + B*Color2 + C*Color3), где (A,B,C)=BarycentricCoords, а цвета взяты
из указанного TriangleID в слое цвета вершины TargetMesh.
@param bTriHasValidVertexColors возвращается со значением true, если TriangleID существует в TargetMesh и содержит заданные цвета, в противном случае возвращается значение false

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleID `` | `` int32 `` | — | — |
| `` BarycentricCoords `` | `` FVector `` | — | — |
| `` DefaultColor `` | `` FLinearColor `` | — | — |
| `` bTriHasValidVertexColors `` | `` bool `` | out | — |
| `` InterpolatedColor `` | `` FLinearColor `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetInterpolatedTriangleVertexColor ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetIsClosedMesh ``

Возвращает значение true, если сетка замкнута, например, когда нет топологических граничных рёбер.

Результат — `` bool ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetIsClosedMesh ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetIsDenseMesh ``

Возвращает значение true, если сетка плотная. Например, никаких пробелов в идентификаторах вершин или треугольников.
Обратите внимание, что если сетка неплотная, для удаления пробелов можно использовать узел Compact Mesh (Компактная сетка).

Результат — `` bool ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetIsDenseMesh ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetMeshBoundingBox ``

Рассчитывает ограничительную область вершин сетки в её локальном пространстве.

Результат — `` FBox ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetMeshBoundingBox ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetMeshHasAttributeSet ``

Возвращает true, если у целевой сетки включены атрибуты.

Результат — `` bool ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetMeshHasAttributeSet ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetMeshInfoString ``

Возвращает информацию о целевой сетке, к примеру, количество вершин и треугольников, а также некоторую информацию об атрибутах.

Результат — `` FString ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetMeshInfoString ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetMeshUVArea ``

Получает зону треугольников в пространстве UV-развёртки для заданного канала UV-развёртки.

@param TargetMesh Сетка, к которой выполняется запрос.
@param UVChannel UV-канал, к которому выполняется запрос
@param bIsValidUVChannel True, если у сетки имеется развёртка по заданному UVSetIndex.
@return Возвращает количество островов UV-развёртки

Результат — `` double ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVChannel `` | `` int32 `` | — | — |
| `` bIsValidUVChannel `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetMeshUVArea ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetMeshVolumeArea ``

Вычисляет объём и площадь сетки.

Результат — `` void ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` SurfaceArea `` | `` float `` | out | — |
| `` Volume `` | `` float `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetMeshVolumeArea ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetMeshVolumeAreaCenter ``

Вычисляет объём, площадь и центр масс сетки.

Результат — `` void ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` SurfaceArea `` | `` float `` | out | — |
| `` Volume `` | `` float `` | out | — |
| `` CenterOfMass `` | `` FVector `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetMeshVolumeAreaCenter ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetNumConnectedComponents ``

Возвращает количество отдельных связных островов (компонентов) в сетке, таких как "треугольные участки", внутренне соединённые общими рёбрами.

Результат — `` int32 ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetNumConnectedComponents ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetNumExtendedPolygroupLayers ``

Возвращает количество слоёв расширенной группы полигонов.

Результат — `` int32 ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetNumExtendedPolygroupLayers ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetNumOpenBorderEdges ``

Возвращает количество топологических граничных рёбер в сетке, т. е. рёбер, имеющих только один смежный треугольник.

Результат — `` int32 ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetNumOpenBorderEdges ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetNumOpenBorderLoops ``

Возвращает количество открытых граничных петель, таких как "дыры" в сетке.

Результат — `` int32 ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` bAmbiguousTopologyFound `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetNumOpenBorderLoops ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetNumTriangleIDs ``

Получает количество идентификаторов треугольников в сетке. Оно может быть больше, чем количество треугольников, если сетка неплотная, даже после удаления треугольников.

Результат — `` int32 ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetNumTriangleIDs ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetNumUVIslands ``

Возвращает количество островов UV-развёртки в указанном канале UV-развёртки.

@param TargetMesh Сетка, к которой выполняется запрос.
@param UVChannel UV-канал, к которому выполняется запрос
@param bIsValidUVChannel True, если у сетки имеется развёртка по заданному UVSetIndex.
@return Возвращает количество островов UV-развёртки

Результат — `` int32 ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVChannel `` | `` int32 `` | — | — |
| `` bIsValidUVChannel `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetNumUVIslands ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetNumUVSets ``

Получает количество UV-каналов на целевой сетке.

Результат — `` int32 ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetNumUVSets ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetNumVertexIDs ``

Получает количество идентификаторов вершин в сетке, которое может превышать количество вершин, если сетка неплотная (например, после удаления вершин).

Результат — `` int32 ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetNumVertexIDs ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetTriangleFaceNormal ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleID `` | `` int32 `` | — | — |
| `` bIsValidTriangle `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetTriangleFaceNormal ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetTriangleIndices ``

Возвращает триоль идентификаторов вершин указанного треугольника.
@param TriangleID указывает треугольник, по которому производится запрос в целевой сетке.
@param bIsValidTriangle вернёт значение false, если идентификатор треугольника отсутствует в целевой сетке; в этом случае возвращается триоль вершин со значениями (–1, –1, –1).

Результат — `` FIntVector ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleID `` | `` int32 `` | — | — |
| `` bIsValidTriangle `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetTriangleIndices ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetTriangleNormalTangents ``

Получить векторы нормалей и касательных в каждой вершине треугольника для указанного идентификатора треугольника TargetMesh.
Эти нормали/касательные будут взяты из наложенных слоёв нормали и касательных, то есть потенциально они могут быть разделёнными нормалями.
@param bTriHasValidElements возвращается со значением true, если TriangleID существует в TargetMesh и содержит заданные нормали и касательные.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleID `` | `` int32 `` | — | — |
| `` bTriHasValidElements `` | `` bool `` | out | — |
| `` Normals `` | `` FGeometryScriptTriangle `` | out | — |
| `` Tangents `` | `` FGeometryScriptTriangle `` | out | — |
| `` BiTangents `` | `` FGeometryScriptTriangle `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetTriangleNormalTangents ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetTriangleNormals ``

Получить векторы нормалей в каждой вершине треугольника для указанного TriangleID целевой сетки.
Эти нормали будут взяты из наложенного слоя нормали, то есть потенциально они могут быть разделёнными нормалями.
@param bTriHasValidNormals возвращается со значением true, если TriangleID существует в TargetMesh и содержит заданные нормали.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleID `` | `` int32 `` | — | — |
| `` Normal1 `` | `` FVector `` | out | — |
| `` Normal2 `` | `` FVector `` | out | — |
| `` Normal3 `` | `` FVector `` | out | — |
| `` bTriHasValidNormals `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetTriangleNormals ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetTrianglePositions ``

Возвращает положения в 3D-пространстве (в локальном пространстве сетки) для трёх вершин запрошенного треугольника.
Если идентификатор треугольника не является элементом целевой сетки, все три вершины будут возвращаться как (0, 0, 0), а для bIsValidTriangle будет установлено значение false.

Результат — `` void ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleID `` | `` int32 `` | — | — |
| `` bIsValidTriangle `` | `` bool `` | out | — |
| `` Vertex1 `` | `` FVector `` | out | — |
| `` Vertex2 `` | `` FVector `` | out | — |
| `` Vertex3 `` | `` FVector `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetTrianglePositions ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetTriangleUVs ``

Возвращает значения UV-развёртки, связанные с тремя вершинами треугольника в указанном UV-канале.
Если треугольник не существует в сетке или если для треугольника не установлены UV в указанном UV-канале, будут получены значения (0,0), а bHaveValidUVs будет иметь значение false.

Результат — `` void ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` TriangleID `` | `` int32 `` | — | — |
| `` UV1 `` | `` FVector2D `` | out | — |
| `` UV2 `` | `` FVector2D `` | out | — |
| `` UV3 `` | `` FVector2D `` | out | — |
| `` bHaveValidUVs `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetTriangleUVs ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetTriangleVertexColors ``

Получить цвета вершин в каждой вершине треугольника для указанного TriangleID TargetMesh.
Эти цвета будут взяты из атрибута цвета вершины, то есть потенциально они могут быть разделёнными цветами.
@param bTriHasValidVertexColors возвращается со значением true, если TriangleID существует в TargetMesh и содержит заданные цвета вершин

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleID `` | `` int32 `` | — | — |
| `` Color1 `` | `` FLinearColor `` | out | — |
| `` Color2 `` | `` FLinearColor `` | out | — |
| `` Color3 `` | `` FLinearColor `` | out | — |
| `` bTriHasValidVertexColors `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetTriangleVertexColors ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetUVSetBoundingBox ``

Получает двухмерную ограничительную область всех UV-развёрток в UV-канале.  Если UV-канал не существует или он пуст, то полученная область будет недействительной.

Результат — `` FBox2D ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` bIsValidUVSet `` | `` bool `` | out | — |
| `` bUVSetIsEmpty `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetUVSetBoundingBox ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetVertexConnectedTriangles ``

Вернуть массив идентификаторов треугольников, соединённых с заданным VertexID, т. е. одиночных колец треугольников

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` VertexID `` | `` int32 `` | — | — |
| `` Triangles `` | `` TArray<int32> `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetVertexConnectedTriangles ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetVertexConnectedVertices ``

Вернуть массив идентификаторов вершин, соединённых рёбрами сетки с заданным VertexID, т. е. одиночных колец вершин

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` VertexID `` | `` int32 `` | — | — |
| `` Vertices `` | `` TArray<int32> `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetVertexConnectedVertices ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetVertexCount ``

Получает количество вершин в сетке. Обратите внимание, что это значение может быть меньше количества используемых идентификаторов вершин, поскольку некоторые вершины могли быть удалены.

Результат — `` int32 ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetVertexCount ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetVertexPosition ``

Получает 3D-положение вершины сетки в локальном пространстве сетки по идентификатору вершины.

Результат — `` FVector ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` VertexID `` | `` int32 `` | — | — |
| `` bIsValidVertex `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetVertexPosition ``

## `` GeometryScriptLibrary_MeshQueryFunctions:GetWeightMapHandle ``

Запросы слоя атрибутов карты веса

Результат — `` FGeometryScriptWeightMapHandle ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Name `` | `` FName `` | — | — |
| `` FoundWeights `` | `` EGeometryScriptSearchOutcomePins `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:GetWeightMapHandle ``

## `` GeometryScriptLibrary_MeshQueryFunctions:IsValidTriangleID ``

Возвращает значение true, если идентификатор треугольника ссылается на действительный треугольник в целевой сетке.

Результат — `` bool ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleID `` | `` int32 `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:IsValidTriangleID ``

## `` GeometryScriptLibrary_MeshQueryFunctions:IsValidVertexID ``

Возвращает значение true, если идентификатор вершины ссылается на действительную вершину в целевой сетке.

Результат — `` bool ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` VertexID `` | `` int32 `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshQueryFunctions:IsValidVertexID ``

## `` GeometryScriptLibrary_MeshRepairFunctions:CompactMesh ``

Уменьшает вершины и треугольники сетки, чтобы убрать какие-либо "дыры" в списках идентификаторов вершин или треугольников.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Repair.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshRepairFunctions:CompactMesh ``

## `` GeometryScriptLibrary_MeshRepairFunctions:FillAllMeshHoles ``

Пытается заполнить все открытые граничные контуры (например, отверстия в геометрической поверхности) сетки.
@param FillOptions Определяет метод заполнения отверстий.
@param NumFilledHoles Сообщает количество отверстий, заполненных функцией.
@param NumFailedHolesFills Сообщает об обнаруженных отверстиях, которые не удалось заполнить.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Repair.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` FillOptions `` | `` FGeometryScriptFillHolesOptions `` | — | — |
| `` NumFilledHoles `` | `` int32 `` | out | — |
| `` NumFailedHoleFills `` | `` int32 `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshRepairFunctions:FillAllMeshHoles ``

## `` GeometryScriptLibrary_MeshRepairFunctions:RemoveHiddenTriangles ``

Удаляет все треугольники в сетке, не видимые на внешней стороне, с учётом определений слов "видимый" и "снаружи"
, как указано в настройках.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Repair.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptRemoveHiddenTrianglesOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshRepairFunctions:RemoveHiddenTriangles ``

## `` GeometryScriptLibrary_MeshRepairFunctions:RemoveSmallComponents ``

Удаляет связные острова (компоненты) сетки, у которых объём, площадь или количество треугольников меньше порогового значения, заданного в параметрах.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Repair.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptRemoveSmallComponentOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshRepairFunctions:RemoveSmallComponents ``

## `` GeometryScriptLibrary_MeshRepairFunctions:RemoveUnusedVertices ``

Удалить вершины, которые не используются какими-либо треугольниками. Примечание: не обновляет идентификаторы оставшихся вершин; используйте для этого CompactMesh.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Repair.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshRepairFunctions:RemoveUnusedVertices ``

## `` GeometryScriptLibrary_MeshRepairFunctions:RepairMeshDegenerateGeometry ``

Удаляет треугольники, площадь или длина ребра которых ниже заданных значений, в зависимости от запрошенных параметров.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Repair.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptDegenerateTriangleOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshRepairFunctions:RepairMeshDegenerateGeometry ``

## `` GeometryScriptLibrary_MeshRepairFunctions:ResolveMeshTJunctions ``

Пытается устранить Т-образные соединения в сетке путём добавления вершин и их склейки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Repair.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` ResolveOptions `` | `` FGeometryScriptResolveTJunctionOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshRepairFunctions:ResolveMeshTJunctions ``

## `` GeometryScriptLibrary_MeshRepairFunctions:SelectHiddenTrianglesFromOutside ``

Выбрать скрытые от обзора треугольники сетки с дополнительной фильтрацией по направлениям обзора

@param IgnoreSelection Может также указывать части сетки, которые не должны быть включены в выборку ResultSelection, поэтому не нужно проверять, являются ли они скрытыми
@param TransparentSelection Можно также указывать части сетки, которые не должны считаться скрытыми, например прозрачные треугольники
@param ResultSelection Полностью скрытые треугольники целевой сетки (с учётом настроек/значений прозрачности и без учёта треугольников из выборки IgnoreSelection)

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Repair.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptSelectHiddenTrianglesFromOutsideOptions `` | — | — |
| `` IgnoreSelection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` TransparentSelection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` ResultSelection `` | `` FGeometryScriptMeshSelection `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshRepairFunctions:SelectHiddenTrianglesFromOutside ``

## `` GeometryScriptLibrary_MeshRepairFunctions:SnapMeshOpenBoundaries ``

Привязать вершины на открытых рёбрах к ближайшей совместимой открытой границе, если таковая найдена в пределах расстояния погрешности
В отличие от ResolveMeshTJunctions, не создаёт в сетке новые вершины

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Repair.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` SnapOptions `` | `` FGeometryScriptSnapBoundariesOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshRepairFunctions:SnapMeshOpenBoundaries ``

## `` GeometryScriptLibrary_MeshRepairFunctions:SplitMeshBowties ``

Разделяет элементы в форме бабочки в сетке или атрибутах.  Элементы в форме бабочки образуется, когда одна вершина соединяется с более чем двумя граничащими рёбрами,
а разделение дублирует общую вершину, так что каждый треугольник получает уникальную копию.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Repair.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` bMeshBowties `` | `` bool `` | — | `` true `` |
| `` bAttributeBowties `` | `` bool `` | — | `` true `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshRepairFunctions:SplitMeshBowties ``

## `` GeometryScriptLibrary_MeshRepairFunctions:WeldMeshEdges ``

По возможности склеивает все открытые граничные рёбра сетки, чтобы устранить "трещины".

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Repair.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` WeldOptions `` | `` FGeometryScriptWeldEdgesOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshRepairFunctions:WeldMeshEdges ``

## `` GeometryScriptLibrary_MeshSamplingFunctions:ComputeNonUniformPointSampling ``

Вычислить набор точек выборки на поверхности TargetMesh с учётом предоставленных параметров выборки и NonUniformOptions.
Точки выборки имеют радиусы в диапазоне [Options.SamplingRadius, NonUniformOptions.MaxSamplingRadius] и
не пересекаются, т. е. расстояние между двумя точками всегда больше суммы их соответствующих радиусов.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSampling.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptMeshPointSamplingOptions `` | — | — |
| `` NonUniformOptions `` | `` FGeometryScriptNonUniformPointSamplingOptions `` | — | — |
| `` Samples `` | `` TArray<FTransform> `` | out | — |
| `` SampleRadii `` | `` TArray<double> `` | out | — |
| `` TriangleIDs `` | `` FGeometryScriptIndexList `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSamplingFunctions:ComputeNonUniformPointSampling ``

## `` GeometryScriptLibrary_MeshSamplingFunctions:ComputePointSampling ``

Вычислить набор точек выборки на поверхности TargetMesh с учётом предоставленных параметров выборки.
Выборки распределены приблизительно равномерно и не пересекаются относительно предоставленного Options.SamplingRadius,
т. е. расстояния между любой парой выборок, если >= 2*SamplingRadius.
@param Samples Выходной список точек выборки. Расположение преобразования — это расположение выборки; вращение задаёт ориентацию для оси Z по нормали треугольника
@param TriangleIDs TriangleID, который содержит каждую точку выборки. Длина такая же, как у массива выборок.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSampling.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptMeshPointSamplingOptions `` | — | — |
| `` Samples `` | `` TArray<FTransform> `` | out | — |
| `` TriangleIDs `` | `` FGeometryScriptIndexList `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSamplingFunctions:ComputePointSampling ``

## `` GeometryScriptLibrary_MeshSamplingFunctions:ComputeRenderCaptureCamerasForBox ``

Вычислить набор камер для захвата отрисовки, чтобы захватить сцену в пределах заданного кубоида
@param Cameras Output Камеры с пирамидами видимости, которые содержат кубоид, сохраняя при этом требуемую область видимости
@param Box     Ограничительная область, которая содержит захватываемую сцену
@param Options Определяет направления обзора камеры внутри кубоида и прочие параметры камеры

Результат — `` void ``.

Категория — GeometryScript|MeshSampling.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Cameras `` | `` TArray<FGeometryScriptRenderCaptureCamera> `` | out | — |
| `` Box `` | `` FBox `` | — | — |
| `` Options `` | `` FGeometryScriptRenderCaptureCamerasForBoxOptions `` | out, reference, const | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSamplingFunctions:ComputeRenderCaptureCamerasForBox ``

## `` GeometryScriptLibrary_MeshSamplingFunctions:ComputeRenderCapturePointSampling ``

Рассчитать ориентированные точки выборки на видимых поверхностях данных акторов
Образцы рассчитываются с помощью захвата отрисовки из данных виртуальных камер

Результат — `` void ``.

Категория — GeometryScript|MeshSampling.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Samples `` | `` TArray<FTransform> `` | out | — |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` Cameras `` | `` TArray<FGeometryScriptRenderCaptureCamera> `` | out, reference, const | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSamplingFunctions:ComputeRenderCapturePointSampling ``

## `` GeometryScriptLibrary_MeshSamplingFunctions:ComputeUniformRandomPointSampling ``

Вычислить \'равномерную случайную\' (а не \'с равномерным интервалом\') выборку в точке по поверхности сетки

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSampling.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | const | — |
| `` NumSamples `` | `` int32 `` | — | — |
| `` Samples `` | `` TArray<FTransform> `` | out | — |
| `` TriangleIDs `` | `` FGeometryScriptIndexList `` | out | — |
| `` RandomSeed `` | `` int32 `` | — | `` 0 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSamplingFunctions:ComputeUniformRandomPointSampling ``

## `` GeometryScriptLibrary_MeshSamplingFunctions:ComputeVertexWeightedPointSampling ``

Вычислить набор образцов точек на поверхности TargetMesh с учётом предоставленных опций выборки и NonUniformOptions.
Образцы точек имеют радиусы в диапазоне [Options.SamplingRadius, NonUniformOptions.MaxSamplingRadius] и
не пересекаются, т. е. расстояние между двумя точками всегда больше суммы их соответствующих радиусов.
@param VertexWeights определяет вес на каждую вершину в диапазоне [0,1], эти значения интерполируются для создания скалярного поля над треугольниками сетки, которое используется для взвешивания радиусов выборки

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSampling.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptMeshPointSamplingOptions `` | — | — |
| `` NonUniformOptions `` | `` FGeometryScriptNonUniformPointSamplingOptions `` | — | — |
| `` VertexWeights `` | `` FGeometryScriptScalarList `` | — | — |
| `` Samples `` | `` TArray<FTransform> `` | out | — |
| `` SampleRadii `` | `` TArray<double> `` | out | — |
| `` TriangleIDs `` | `` FGeometryScriptIndexList `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSamplingFunctions:ComputeVertexWeightedPointSampling ``

## `` GeometryScriptLibrary_MeshSculptLayersFunctions:DiscardSculptLayers ``

Удаляет все данные слоя формирования, оставляя текущие положения вершин без изменений.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|SculptLayers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSculptLayersFunctions:DiscardSculptLayers ``

## `` GeometryScriptLibrary_MeshSculptLayersFunctions:EnableSculptLayers ``

Включает слои формирования в целевой сетке, если они ещё не включены, в количестве не меньше требуемого. Примечание: при этом количество включённых слоёв не уменьшается.
@param NumLayers Количество слоёв, которые должны быть включены в сетке. Примечание: если столько слоёв (или больше) уже включено, сетка не изменится.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|SculptLayers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` NumLayers `` | `` int32 `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSculptLayersFunctions:EnableSculptLayers ``

## `` GeometryScriptLibrary_MeshSculptLayersFunctions:GetActiveSculptLayer ``

Получить текущие слои формирования, активные на сетке, или -1, если сетка не имеет слоёв формирования

Результат — `` int32 ``.

Категория — GeometryScript|SculptLayers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | const | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSculptLayersFunctions:GetActiveSculptLayer ``

## `` GeometryScriptLibrary_MeshSculptLayersFunctions:GetNumSculptLayers ``

Получить количество активных слоёв формирования на сетке.

Результат — `` int32 ``.

Категория — GeometryScript|SculptLayers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | const | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSculptLayersFunctions:GetNumSculptLayers ``

## `` GeometryScriptLibrary_MeshSculptLayersFunctions:GetSculptLayerWeightsArray ``

Получить веса всех слоёв формирования на сетке

Результат — `` TArray<double> ``.

Категория — GeometryScript|SculptLayers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSculptLayersFunctions:GetSculptLayerWeightsArray ``

## `` GeometryScriptLibrary_MeshSculptLayersFunctions:MergeSculptLayers ``

Объединить несколько слоёв формирования. Может изменить активный слой формирования.
@param OutActiveLayer Активный слой после объединения слоёв.
@param MergeLayerStart Первый объединяемый слой
@param MergeLayerNum Количество объединяемых слоёв. Примечание: если после MergeLayerStart количество существующих слоёв превысит максимально допустимое, то их количество будет ограничено по мере необходимости.
@param bUseWeights Если true, то слои будут объединены с учётом их текущих значений веса, при этом форма сетки останется неизменной. В противном случае слои будут объединены со значением веса 1, что может привести к изменению формы сетки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|SculptLayers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` OutActiveLayer `` | `` int32 `` | out | — |
| `` MergeLayerStart `` | `` int32 `` | — | — |
| `` MergeLayerNum `` | `` int32 `` | — | — |
| `` bUseWeights `` | `` bool `` | — | `` true `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSculptLayersFunctions:MergeSculptLayers ``

## `` GeometryScriptLibrary_MeshSculptLayersFunctions:SetActiveSculptLayer ``

Если возможно, устанавливает запрошенный LayerIndex в качестве текущего активного слоя формирования.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|SculptLayers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` LayerIndex `` | `` int32 `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSculptLayersFunctions:SetActiveSculptLayer ``

## `` GeometryScriptLibrary_MeshSculptLayersFunctions:SetSculptLayerWeight ``

Задать вес слоя по LayerIndex на запрошенный вес

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|SculptLayers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` LayerIndex `` | `` int32 `` | — | — |
| `` Weight `` | `` double `` | — | — |
| `` Options `` | `` FGeometryScriptSculptLayerUpdateOptions `` | — | `` () `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSculptLayersFunctions:SetSculptLayerWeight ``

## `` GeometryScriptLibrary_MeshSculptLayersFunctions:SetSculptLayerWeightsArray ``

Задать веса нескольких слоёв в соответствии с заданным массивом весов.
Примечание. Если длина массива весов больше, чем количество слоёв, то будут просто установлены веса существующих слоёв. Слои не будут удаляться или добавляться.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|SculptLayers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Weights `` | `` TArray<double> `` | — | — |
| `` Options `` | `` FGeometryScriptSculptLayerUpdateOptions `` | — | `` () `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSculptLayersFunctions:SetSculptLayerWeightsArray ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:CombineMeshSelections ``

Совместить два выбора сетки в один новый выбор сетки.
Два ввода (SelectionA и SelectionB) должны иметь один тип.
@param CombineMode Указывает параметры интерполяции/совмещения SelectionA и SelectionB.

Результат — `` void ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SelectionA `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` SelectionB `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` ResultSelection `` | `` FGeometryScriptMeshSelection `` | out | — |
| `` CombineMode `` | `` EGeometryScriptCombineSelectionMode `` | — | `` Add `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:CombineMeshSelections ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:ConvertIndexArrayToMeshSelection ``

Создать выделение сетки из IndexArray.
@param SelectionType Тип индексов, указанный для этого выделения

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` IndexArray `` | `` TArray<int32> `` | out, reference, const | — |
| `` SelectionType `` | `` EGeometryScriptMeshSelectionType `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:ConvertIndexArrayToMeshSelection ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:ConvertIndexListToMeshSelection ``

Создать выделение сетки из списка индексов. Для случаев, когда тип IndexList не совпадает с
SelectionType, ConvertMeshSelection с bAllowPartialInclusion=true используется для конвертации.
@param SelectionType тип индексов, предпочтительный при выделении выходных данных

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` IndexList `` | `` FGeometryScriptIndexList `` | — | — |
| `` SelectionType `` | `` EGeometryScriptMeshSelectionType `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:ConvertIndexListToMeshSelection ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:ConvertIndexSetToMeshSelection ``

Создать выделение сетки из IndexSet.
@param SelectionType Тип индексов, указанный для этого выделения

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` IndexSet `` | `` TSet<int32> `` | out, reference, const | — |
| `` SelectionType `` | `` EGeometryScriptMeshSelectionType `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:ConvertIndexSetToMeshSelection ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:ConvertMeshSelection ``

Преобразует выбранную сетку в другой тип (например, из вершин в треугольники и т. д.)
По умолчанию вершины соотносятся с треугольниками, для которых они являются общими, а треугольники — со всеми содержащимися в них вершинами.
Если свойство bAllowPartialInclusion отключено, то выполняются следующие более строгие преобразования:
  При преобразовании в вершины включаются только те вершины, все треугольники или рёбра, для которых они являются общими, включённые в FromSelection.
  При преобразовании в рёбра включаются только те рёбра, где все примыкающие треугольники или вершины включены в FromSelection
  При преобразовании в треугольники включаются только те треугольники, все вершины или рёбра которых включены в FromSelection.
  При преобразовании в группы полигонов включаются только те группы, в которых все треугольники групп затрагивает FromSelection
(Примечание: правило преобразования в группы полигонов допускает выбор вершин и рёбер с некоторыми отсутствующими вершинами или рёбрами, если они затрагивают все треугольники групп полигонов.)
@param bAllowPartialInclusion Если false, выполняется более строгое преобразование выбранных элементов, как описано выше

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` FromSelection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` ToSelection `` | `` FGeometryScriptMeshSelection `` | out | — |
| `` NewType `` | `` EGeometryScriptMeshSelectionType `` | — | `` Triangles `` |
| `` bAllowPartialInclusion `` | `` bool `` | — | `` true `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:ConvertMeshSelection ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:ConvertMeshSelectionToIndexArray ``

Конвертировать выделение сетки в массив индексов
@param ConvertToType Необязательный параметр, указывающий тип списка индексов для конвертации. Если задано значение "Any" (любое), преобразование не выполняется.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` IndexArray `` | `` TArray<int32> `` | out | — |
| `` SelectionType `` | `` EGeometryScriptMeshSelectionType `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:ConvertMeshSelectionToIndexArray ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:ConvertMeshSelectionToIndexList ``

Конвертировать выбор сетки в список индексов
@param ConvertToType Необязательный параметр, указывающий тип списка индексов для конвертации. Если задано значение "Any" (любое), преобразование не выполняется.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` IndexList `` | `` FGeometryScriptIndexList `` | out | — |
| `` ResultListType `` | `` EGeometryScriptIndexType `` | out | — |
| `` ConvertToType `` | `` EGeometryScriptIndexType `` | — | `` Any `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:ConvertMeshSelectionToIndexList ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:CreateSelectAllMeshSelection ``

Создать выбор заданного SelectionType, который содержит все элементы сетки TargetMesh

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | out | — |
| `` SelectionType `` | `` EGeometryScriptMeshSelectionType `` | — | `` Triangles `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:CreateSelectAllMeshSelection ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:DebugPrintMeshSelection ``

Сохраняет информацию о выборе сетки в журнале выходных данных
@param bDisable Если true, сохранение данных отключено (удобно при отладке)

Результат — `` void ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` bDisable `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:DebugPrintMeshSelection ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:ExpandContractMeshSelection ``

Увеличить или уменьшить выделение на TargetMesh с соединяемыми соседями.
При выборе вершин параметр "Развернуть" включает вершины в одном кольце выбранных вершин, а "Свернуть" удаляет любые вершины с соседним элементом в одном кольце, который не был выбран
Для выбора треугольника добавляйте/удаляйте треугольники, соединённые с выбранными треугольниками
Для выбора группы полигонов добавляйте/удаляйте группы полигонов, соединённые с выбранными группами полигонов
@param Количество итераций для разворачивания/сворачивания выделения. Допустимый диапазон: [0, 100], где 0 — операции не выполняются.
@param bContract если true, выделение сворачивается, а не увеличивается
@param bOnlyExpandToFaceNeighbours если true, добавляются только соседние треугольники/группы полигонов, напрямую связанные по краю, а не с любой выбранной вершиной

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` NewSelection `` | `` FGeometryScriptMeshSelection `` | out | — |
| `` Iterations `` | `` int32 `` | — | `` 1 `` |
| `` bContract `` | `` bool `` | — | `` false `` |
| `` bOnlyExpandToFaceNeighbours `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:ExpandContractMeshSelection ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:ExpandMeshSelectionToConnected ``

Расширить выбор для TargetMesh до связанных областей и вернуть NewSelection
@param ConnectionType Определяет значение понятия "связанные", т. е. это подразумевает чисто геометрическую связь или наличие определённых ограничений, в частности, по MaterialID и другим показателям

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` NewSelection `` | `` FGeometryScriptMeshSelection `` | out | — |
| `` ConnectionType `` | `` EGeometryScriptTopologyConnectionType `` | — | `` Geometric `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:ExpandMeshSelectionToConnected ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:GetMeshSelectionInfo ``

Запросить информацию о выборе сетки
NumSelected может дважды считать некоторые группы полигонов и грани (не крайние) в связи с особенностями их внутреннего представления
Используйте GetMeshUniqueSelectionInfo для точного подсчёта уникальных элементов сетки

Результат — `` void ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` SelectionType `` | `` EGeometryScriptMeshSelectionType `` | out | — |
| `` NumSelected `` | `` int32 `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:GetMeshSelectionInfo ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:GetMeshUniqueSelectionInfo ``

Запросить информацию о выборе сетки и получить количество выделенных уникальных элементов

Результат — `` void ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | const | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` SelectionType `` | `` EGeometryScriptMeshSelectionType `` | out | — |
| `` NumSelected `` | `` int32 `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:GetMeshUniqueSelectionInfo ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:InvertMeshSelection ``

Инвертировать выделение для TargetMesh, т. е. выбрать то, что в данный момент не выбрано.
@param bOnlyToConnected Если true, инверсия ограничена областями сетки, геометрически связанными с выбором (т. е. выполняется не для всей сетки)

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` NewSelection `` | `` FGeometryScriptMeshSelection `` | out | — |
| `` bOnlyToConnected `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:InvertMeshSelection ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshBoundaryEdges ``

Создать новое выделение всех граничных рёбер сетки для TargetMesh.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshBoundaryEdges ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshElementsByMaterialID ``

Создать выбор SelectionType, который содержит все элементы сетки, ссылающиеся на треугольники с заданным идентификатором материала

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` MaterialID `` | `` int32 `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | out | — |
| `` SelectionType `` | `` EGeometryScriptMeshSelectionType `` | — | `` Triangles `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshElementsByMaterialID ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshElementsByNormalAngle ``

Создать новый выбор сетки типа SelectionType для TargetMesh, найдя все элементы с вектором
нормалей, находящимся в пределах допустимого углового отклонения от заданной нормали.
Для выбора треугольников и групп полигонов используется нормаль грани треугольника, для выбора вершин — усреднённая нормаль каждой вершины.
@param Normal вектор нормали/направления, относительно которого производятся измерения
@param MaxAngleDeg максимальное угловое отклонение от нормали, в градусах
@param bInvert вернуть выбор всех элементов, не соответствующих заданному отклонению
@param MinElementVertices количество вершин треугольника или грани, которые должны находиться в пределах углового отклонения для выбора (1–3 для треугольника; 1–2 для грани)

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | out | — |
| `` Normal `` | `` FVector `` | — | `` 0.000000,0.000000,1.000000 `` |
| `` MaxAngleDeg `` | `` double `` | — | `` 1.000000 `` |
| `` SelectionType `` | `` EGeometryScriptMeshSelectionType `` | — | `` Triangles `` |
| `` bInvert `` | `` bool `` | — | `` false `` |
| `` MinNumTrianglePoints `` | `` int32 `` | — | `` 3 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshElementsByNormalAngle ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshElementsByPolygroup ``

Создать выбор SelectionType, который содержит все элементы сетки, ссылающиеся на треугольники с заданным идентификатором группы полигонов в заданном слое GroupLayer

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` GroupLayer `` | `` FGeometryScriptGroupLayer `` | — | — |
| `` PolygroupID `` | `` int32 `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | out | — |
| `` SelectionType `` | `` EGeometryScriptMeshSelectionType `` | — | `` Triangles `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshElementsByPolygroup ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshElementsInBox ``

Создать новый выбор сетки типа SelectionType для TargetMesh, найдя все элементы внутри кубоида.
@param bInvert возвращает выбор всех элементов, не находящихся в кубоиде
@param MinElementVertices количество вершин треугольника или грани, которые должны находиться в кубоиде для выбора (1–3 для треугольника; 1–2 для грани)

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | out | — |
| `` Box `` | `` FBox `` | — | — |
| `` SelectionType `` | `` EGeometryScriptMeshSelectionType `` | — | `` Triangles `` |
| `` bInvert `` | `` bool `` | — | `` false `` |
| `` MinNumTrianglePoints `` | `` int32 `` | — | `` 3 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshElementsInBox ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshElementsInSphere ``

Создать новый выбор сетки типа SelectionType для TargetMesh, найдя все элементы внутри сферы.
@param SphereOrigin центральная точка сферы
@param SphereRadius радиус сферы
@param bInvert вернуть выбор всех элементов, не находящихся в сфере
@param MinElementVertices количество вершин треугольника или грани, которые должны находиться в сфере для выбора (1–3 для треугольника; 1–2 для грани)

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | out | — |
| `` SphereOrigin `` | `` FVector `` | — | — |
| `` SphereRadius `` | `` double `` | — | `` 100.000000 `` |
| `` SelectionType `` | `` EGeometryScriptMeshSelectionType `` | — | `` Triangles `` |
| `` bInvert `` | `` bool `` | — | `` false `` |
| `` MinNumTrianglePoints `` | `` int32 `` | — | `` 3 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshElementsInSphere ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshElementsInsideMesh ``

Создать новый выбор сетки типа SelectionType для TargetMesh, найдя все элементы внутри второй SelectionMesh
Для выбора треугольников и групп полигонов используется нормаль грани треугольника, для выбора вершин — усреднённая нормаль каждой вершины.
@param SelectionMeshTransform Преобразование, применяемое к SelectionMesh для определения положения элементов внутри или снаружи
@param bInvert вернуть выбор всех элементов, не соответствующих заданному отклонению
@param ShellDistance Если значение больше 0, точки в пределах этого расстояния от SelectionMesh также будут считаться "внутренними"
@param WindingThreshold Порог для определения положения элементов сетки внутри или снаружи по методу числа быстрого обхода сетки (диапазон [0,1], где 1 означает "внутри").
@param MinElementVertices количество вершин треугольника или грани, которые должны находиться в пределах углового отклонения для выбора (1–3 для треугольника; 1–2 для грани)

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` SelectionMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | out | — |
| `` SelectionMeshTransform `` | `` FTransform `` | — | — |
| `` SelectionType `` | `` EGeometryScriptMeshSelectionType `` | — | `` Triangles `` |
| `` bInvert `` | `` bool `` | — | `` false `` |
| `` ShellDistance `` | `` double `` | — | `` 0.000000 `` |
| `` WindingThreshold `` | `` double `` | — | `` 0.500000 `` |
| `` MinNumTrianglePoints `` | `` int32 `` | — | `` 3 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshElementsInsideMesh ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshElementsWithPlane ``

Создать новый выбор сетки типа SelectionType для TargetMesh, найдя все элементы на "положительной" стороне плоскости
@param PlaneOrigin центральная точка плоскости
@param PlaneNormal вектор нормали плоскости
@param bInvert вернуть выбор всех элементов на противоположной (отрицательной) стороне плоскости
@param MinElementVertices количество вершин треугольника или ребра, которые должны находиться на положительной стороне выбираемой плоскости (1–3 для треугольника; 1–2 для грани)

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | out | — |
| `` PlaneOrigin `` | `` FVector `` | — | — |
| `` PlaneNormal `` | `` FVector `` | — | `` 0.000000,0.000000,1.000000 `` |
| `` SelectionType `` | `` EGeometryScriptMeshSelectionType `` | — | `` Triangles `` |
| `` bInvert `` | `` bool `` | — | `` false `` |
| `` MinNumTrianglePoints `` | `` int32 `` | — | `` 3 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshElementsWithPlane ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshPolyGroupBoundaryEdges ``

Создаёт новое выделение граничных рёбер PolyGroup сетки для TargetMesh
@param GroupLayer Слой PolyGroup, на который приводится ссылка
@param bExcludeMeshBoundaryEdges Если true, граничные рёбра сетки не включаются в выделение; если false — включаются.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | out | — |
| `` GroupLayer `` | `` FGeometryScriptGroupLayer `` | — | — |
| `` bExcludeMeshBoundaryEdges `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshPolyGroupBoundaryEdges ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshSharpEdges ``

Создать новое выделение всех "острых" рёбер сетки для TargetMesh, у которых нормали смежных треугольников отличаются как минимум на MinAngleDeg

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | out | — |
| `` MinAngleDeg `` | `` double `` | — | `` 20.000000 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshSharpEdges ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshSplitNormalEdges ``

Создать для TargetMesh выделение всех швов рёбер в топологии нормалей сетки — то есть, на ребре там, где нормали могут отличаться

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshSplitNormalEdges ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshUVSeamEdges ``

Создаёт новое выделение рёбер швов UV-развёртки сетки для TargetMesh
@param UVChannel Швы будут найдены по этому UV-каналу
@param bHaveValidUVs Если false, запрошенный UV-канал отсутствует в TargetMesh
@param bExcludeMeshBoundaryEdges Если true, граничные рёбра сетки не включаются в выделение; если false — включаются.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | out | — |
| `` UVChannel `` | `` int32 `` | — | — |
| `` bHaveValidUVs `` | `` bool `` | out | — |
| `` bExcludeMeshBoundaryEdges `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:SelectMeshUVSeamEdges ``

## `` GeometryScriptLibrary_MeshSelectionFunctions:SelectSelectionBoundaryEdges ``

Создаёт новое выделение BoundarySelection всех граничных рёбер сетки для TargetMesh в другом выделении
@param bExcludeMeshBoundaryEdges Если true, не включать граничные рёбра выделения, если они также являются граничными рёбрами сетки

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshSelection.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | out, reference, const | — |
| `` BoundarySelection `` | `` FGeometryScriptMeshSelection `` | out | — |
| `` bExcludeMeshBoundaryEdges `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionFunctions:SelectSelectionBoundaryEdges ``

## `` GeometryScriptLibrary_MeshSelectionQueryFunctions:GetMeshSelectionBoundaryLoops ``

Рассчитать множество контуров вершин, граничащих с выбранной сеткой. Для каждого контура возвращаются как трёхмерные ломаные линии, так и списки индексов вершин.
Обратите внимание, что для выбранных вершин эта функция возвращает граничные контуры вокруг множества одиночных колец треугольников вершин.

@param IndexLoops Для каждого обнаруженного контура здесь возвращается IndexList вершин сетки вокруг контура
@param PathLoops Для каждого обнаруженного контура здесь возвращается PolyPath положений вершин сетки вокруг контура. Порядок контуров такой же, как в IndexLoops.
@param NumLoops Здесь возвращается количество обнаруженных контуров
@param bFoundErrors Здесь возвращается значение true при обнаружении топологических ошибок в расчёте контуров. В этом случае множество контуров может быть неполным.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|SelectionQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` IndexLoops `` | `` TArray<FGeometryScriptIndexList> `` | out | — |
| `` PathLoops `` | `` TArray<FGeometryScriptPolyPath> `` | out | — |
| `` NumLoops `` | `` int32 `` | out | — |
| `` bFoundErrors `` | `` bool `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionQueryFunctions:GetMeshSelectionBoundaryLoops ``

## `` GeometryScriptLibrary_MeshSelectionQueryFunctions:GetMeshSelectionBoundingBox ``

Получить трёхмерную ограничительную область выбранной зоны сетки, т. е. ограничительную область из вершин, содержащихся в выбранной зоне
@param bIsEmpty Вернёт значение true, если выбранная зона окажется пустой (в этом случае поле будет инициализировано значением 0)

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|SelectionQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` SelectionBounds `` | `` FBox `` | out | — |
| `` bIsEmpty `` | `` bool `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSelectionQueryFunctions:GetMeshSelectionBoundingBox ``

## `` GeometryScriptLibrary_MeshSimplifyFunctions:ApplyClusterSimplifyToEdgeLength ``

Упрощает сетку до целевой длины ребра, используя быстрый кластерный метод (не основанный на ошибках).
Примечание: длина приблизительно рассчитывается через графовое расстояние на исходной сетке; она не будет в точности соответствовать целевому значению.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Simplification.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` EdgeLength `` | `` double `` | — | — |
| `` Options `` | `` FGeometryScriptClusterSimplifyMeshOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSimplifyFunctions:ApplyClusterSimplifyToEdgeLength ``

## `` GeometryScriptLibrary_MeshSimplifyFunctions:ApplyEditorSimplifyToTriangleCount ``

Упрощает сетку до тех пор, пока не будет достигнуто заданное количество треугольников, используя стандартный инструмент упрощения сетки редактора UE. Только для редактора.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Simplification.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleCount `` | `` int32 `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSimplifyFunctions:ApplyEditorSimplifyToTriangleCount ``

## `` GeometryScriptLibrary_MeshSimplifyFunctions:ApplyEditorSimplifyToVertexCount ``

Упрощает сетку до тех пор, пока не будет достигнуто заданное количество вершин, используя стандартный инструмент упрощения сетки редактора UE. Только для редактора.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Simplification.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` VertexCount `` | `` int32 `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSimplifyFunctions:ApplyEditorSimplifyToVertexCount ``

## `` GeometryScriptLibrary_MeshSimplifyFunctions:ApplySimplifyToEdgeLength ``

Упрощает сетку до целевой длины ребра, используя упрощение слиянием рёбер на основе ошибок.
Примечание: функция не предназначена для создания одинаковой длины рёбер. Результат может иметь длину рёбер, значительно превышающую целевое значение.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Simplification.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` EdgeLength `` | `` double `` | — | — |
| `` Options `` | `` FGeometryScriptSimplifyMeshOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSimplifyFunctions:ApplySimplifyToEdgeLength ``

## `` GeometryScriptLibrary_MeshSimplifyFunctions:ApplySimplifyToPlanar ``

Упрощает плоскостные участки сетки, где количество треугольников превышает необходимое. В этом случае трёхмерная форма сетки не меняется.
Плоскостные области идентифицируются за счёт сравнения нормалей граней с помощью порога угла в параметрах.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Simplification.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptPlanarSimplifyOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSimplifyFunctions:ApplySimplifyToPlanar ``

## `` GeometryScriptLibrary_MeshSimplifyFunctions:ApplySimplifyToPolygroupTopology ``

Упрощает сетку до топологии группы полигонов. Например, высокоуровневые грани сетки групп полигонов.
Другой пример — на сетке типа Box-Sphere, где упрощение до топологии группы полигонов приводит к формированию кубоида.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Simplification.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptPolygroupSimplifyOptions `` | — | — |
| `` GroupLayer `` | `` FGeometryScriptGroupLayer `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSimplifyFunctions:ApplySimplifyToPolygroupTopology ``

## `` GeometryScriptLibrary_MeshSimplifyFunctions:ApplySimplifyToTolerance ``

Упрощает сетку до целевой геометрической погрешности. Останавливается, когда дальнейшее упрощение приведёт к превышению допустимого отклонения от входной сетки.
Поведение также можно изменять с помощью настроек.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Simplification.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Tolerance `` | `` float `` | — | — |
| `` Options `` | `` FGeometryScriptSimplifyMeshOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSimplifyFunctions:ApplySimplifyToTolerance ``

## `` GeometryScriptLibrary_MeshSimplifyFunctions:ApplySimplifyToTriangleCount ``

Упрощает сетку до тех пор, пока не будет достигнуто заданное количество треугольников. Поведение также можно изменять с помощью настроек.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Simplification.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TriangleCount `` | `` int32 `` | — | — |
| `` Options `` | `` FGeometryScriptSimplifyMeshOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSimplifyFunctions:ApplySimplifyToTriangleCount ``

## `` GeometryScriptLibrary_MeshSimplifyFunctions:ApplySimplifyToVertexCount ``

Упрощает сетку до тех пор, пока не будет достигнуто заданное количество вершин. Поведение также можно изменять с помощью настроек.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Simplification.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` VertexCount `` | `` int32 `` | — | — |
| `` Options `` | `` FGeometryScriptSimplifyMeshOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSimplifyFunctions:ApplySimplifyToVertexCount ``

## `` GeometryScriptLibrary_MeshSpatial:BuildBVHForMesh ``

Создаёт объект иерархии огранивающих областей (BVH) для сетки, который можно использовать для нескольких пространственных запросов.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Spatial.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` OutputBVH `` | `` FGeometryScriptDynamicMeshBVH `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSpatial:BuildBVHForMesh ``

## `` GeometryScriptLibrary_MeshSpatial:FindNearestPointOnMesh ``

Находит ближайшую к заданной трёхмерной точке (точке запроса) точку (ближайший результат) на целевой сетке с помощью BVH запросов.
@param QueryBVH Иерархия BVH, связанная с целевой сеткой
@param QueryPoint Трёхмерное расположение относительно локального пространства сетки
@param NearestResult При возврате удерживает возле QueryPoint ближайшую точку на сетке
@param Outcome Обнаруживается или нет, в зависимости от успешности выполнения запроса.
NearestResult.bValid будет иметь значение false, если запрос не выполнен.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Spatial.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` QueryBVH `` | `` FGeometryScriptDynamicMeshBVH `` | out, reference, const | — |
| `` QueryPoint `` | `` FVector `` | — | — |
| `` Options `` | `` FGeometryScriptSpatialQueryOptions `` | — | — |
| `` NearestResult `` | `` FGeometryScriptTrianglePoint `` | out | — |
| `` Outcome `` | `` EGeometryScriptSearchOutcomePins `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSpatial:FindNearestPointOnMesh ``

## `` GeometryScriptLibrary_MeshSpatial:FindNearestRayIntersectionWithMesh ``

Находит ближайшее пересечение трёхмерного луча с сеткой с помощью BVH запросов.
В зависимости от источника и направления луча существует вероятность того, что луч может не пересекаться с целевой сеткой.
Если луч будет отсутствовать, у HitResult.bHit будет значение false и выходные данные не будут найдены.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Spatial.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` QueryBVH `` | `` FGeometryScriptDynamicMeshBVH `` | out, reference, const | — |
| `` RayOrigin `` | `` FVector `` | — | — |
| `` RayDirection `` | `` FVector `` | — | — |
| `` Options `` | `` FGeometryScriptSpatialQueryOptions `` | — | — |
| `` HitResult `` | `` FGeometryScriptRayHitResult `` | out | — |
| `` Outcome `` | `` EGeometryScriptSearchOutcomePins `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSpatial:FindNearestRayIntersectionWithMesh ``

## `` GeometryScriptLibrary_MeshSpatial:IsBVHValidForMesh ``

Проверяет, можно ли использовать предоставленную иерархию ограничивающих областей (BVH) с сеткой. Обычно возвращает значение false при изменении сетки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Spatial.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TestBVH `` | `` FGeometryScriptDynamicMeshBVH `` | out, reference, const | — |
| `` bIsValid `` | `` bool `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSpatial:IsBVHValidForMesh ``

## `` GeometryScriptLibrary_MeshSpatial:IsPointInsideMesh ``

Проверяет, находится ли точка в пределах сетки, используя запрос метода числа быстрого обхода сетки и данные, сохранённые в BVH.
@param QueryBVH Представляет собой структуру ускорения, ранее построенную с этой сеткой.
@param QueryPoint Точка в трёхмерном локальном пространстве сетки.
@param Параметры, контролирующие порог числа быстрого обхода сетки

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Spatial.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` QueryBVH `` | `` FGeometryScriptDynamicMeshBVH `` | out, reference, const | — |
| `` QueryPoint `` | `` FVector `` | — | — |
| `` Options `` | `` FGeometryScriptSpatialQueryOptions `` | — | — |
| `` bIsInside `` | `` bool `` | out | — |
| `` Outcome `` | `` EGeometryScriptContainmentOutcomePins `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSpatial:IsPointInsideMesh ``

## `` GeometryScriptLibrary_MeshSpatial:RebuildBVHForMesh ``

Перестраивает иерархию ограничивающих областей (BVH) для сетки на месте, что уменьшает затраты памяти по сравнению с созданием новой области BVH.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Spatial.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UpdateBVH `` | `` FGeometryScriptDynamicMeshBVH `` | out, reference | — |
| `` bOnlyIfInvalid `` | `` bool `` | — | `` true `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSpatial:RebuildBVHForMesh ``

## `` GeometryScriptLibrary_MeshSpatial:ResetBVH ``

Сбросить иерархию ограничивающих областей (BVH) путём очистки всех внутренних данных.

Результат — `` void ``.

Категория — GeometryScript|Spatial.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ResetBVH `` | `` FGeometryScriptDynamicMeshBVH `` | out, reference | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSpatial:ResetBVH ``

## `` GeometryScriptLibrary_MeshSpatial:SelectMeshElementsInBoxWithBVH ``

Создать выбор сетки для элементов сетки в TargetMesh, ограниченной QueryBox, используя QueryBVH для ускорения расчёта.
Треугольники и грани выбираются, если в кубоиде содержится минимальное кол-во вершин элемента (1–3 для треугольника; 1–2 для грани) или более.
PolyGroups выбираются, если треугольники находятся внутри кубоида

Данный метод не может выбирать элементы сетки, проходящие через запрашиваемый кубоид, но не имеют в нём вершин.

@param QueryBVH Представляет собой структуру ускорения, ранее построенную с TargetMesh.
@param QueryPoint Точка в трёхмерном локальном пространстве сетки.
@param Параметры, контролирующие порог числа быстрого обхода сетки

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Spatial.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` QueryBVH `` | `` FGeometryScriptDynamicMeshBVH `` | out, reference, const | — |
| `` QueryBox `` | `` FBox `` | — | — |
| `` Options `` | `` FGeometryScriptSpatialQueryOptions `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | out | — |
| `` SelectionType `` | `` EGeometryScriptMeshSelectionType `` | — | `` Vertices `` |
| `` MinNumTrianglePoints `` | `` int32 `` | — | `` 3 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSpatial:SelectMeshElementsInBoxWithBVH ``

## `` GeometryScriptLibrary_MeshSubdivideFunctions:ApplyPNTessellation ``

Применить PN-тесселяцию к целевой сетке в соответствии с уровнем тесселяции и параметрами.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Subdivide.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptPNTessellateOptions `` | — | — |
| `` TessellationLevel `` | `` int32 `` | — | `` 3 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSubdivideFunctions:ApplyPNTessellation ``

## `` GeometryScriptLibrary_MeshSubdivideFunctions:ApplySelectiveTessellation ``

Применить выборочную тесселяцию к выбранной области целевой сетки или по-возможности ко всей сетке целиком (можно определить в
настройках
).@param Selection Выбирает треугольники сетки, которые будут тесселированы.
@param Options Управляет поведением тесселяции, если выбранная область пустая.
@param TessellationLevel Определяет масштаб тесселяции

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Subdivide.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Options `` | `` FGeometryScriptSelectiveTessellateOptions `` | — | — |
| `` TessellationLevel `` | `` int32 `` | — | `` 1 `` |
| `` PatternType `` | `` ESelectiveTessellatePatternType `` | — | `` ConcentricRings `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSubdivideFunctions:ApplySelectiveTessellation ``

## `` GeometryScriptLibrary_MeshSubdivideFunctions:ApplyUniformTessellation ``

Применить стандартную тесселяцию к целевой сетке в соответствии с уровнем тесселяции и параметрами.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Subdivide.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TessellationLevel `` | `` int32 `` | — | `` 3 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshSubdivideFunctions:ApplyUniformTessellation ``

## `` GeometryScriptLibrary_MeshTransformFunctions:InverseTransformMesh ``

Применяет обратное преобразование к TargetMesh

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Transforms.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` bFixOrientationForNegativeScale `` | `` bool `` | — | `` true `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshTransformFunctions:InverseTransformMesh ``

## `` GeometryScriptLibrary_MeshTransformFunctions:InverseTransformMeshSelection ``

Применяет обратное преобразование к вершинам, определяемым по выбору TargetMesh.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Transforms.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshTransformFunctions:InverseTransformMeshSelection ``

## `` GeometryScriptLibrary_MeshTransformFunctions:RotateMesh ``

Вращает сетку относительно указанного начала координат вращения.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Transforms.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Rotation `` | `` FRotator `` | — | — |
| `` RotationOrigin `` | `` FVector `` | — | `` 0.000000,0.000000,0.000000 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshTransformFunctions:RotateMesh ``

## `` GeometryScriptLibrary_MeshTransformFunctions:RotateMeshSelection ``

Вращает выбранную часть сетки относительно указанного начала координат вращения.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Transforms.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Rotation `` | `` FRotator `` | — | — |
| `` RotationOrigin `` | `` FVector `` | — | `` 0.000000,0.000000,0.000000 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshTransformFunctions:RotateMeshSelection ``

## `` GeometryScriptLibrary_MeshTransformFunctions:ScaleMesh ``

Применяет к вершинам сетки предоставленное преобразование шкалы относительно начала координат шкалы.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Transforms.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Scale `` | `` FVector `` | — | `` 1.000000,1.000000,1.000000 `` |
| `` ScaleOrigin `` | `` FVector `` | — | `` 0.000000,0.000000,0.000000 `` |
| `` bFixOrientationForNegativeScale `` | `` bool `` | — | `` true `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshTransformFunctions:ScaleMesh ``

## `` GeometryScriptLibrary_MeshTransformFunctions:ScaleMeshSelection ``

Применяет к выбранной части сетки заданное преобразование шкалы относительно начала координат шкалы.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Transforms.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Scale `` | `` FVector `` | — | `` 1.000000,1.000000,1.000000 `` |
| `` ScaleOrigin `` | `` FVector `` | — | `` 0.000000,0.000000,0.000000 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshTransformFunctions:ScaleMeshSelection ``

## `` GeometryScriptLibrary_MeshTransformFunctions:TransformMesh ``

Применяет предоставленное преобразование к вершинам сетки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Transforms.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` bFixOrientationForNegativeScale `` | `` bool `` | — | `` true `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshTransformFunctions:TransformMesh ``

## `` GeometryScriptLibrary_MeshTransformFunctions:TransformMeshSelection ``

Применяет заданное преобразование к вершинам, определяемым по выбору сетки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Transforms.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshTransformFunctions:TransformMeshSelection ``

## `` GeometryScriptLibrary_MeshTransformFunctions:TranslateMesh ``

Применяет предоставленный перенос к вершинам сетки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Transforms.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Translation `` | `` FVector `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshTransformFunctions:TranslateMesh ``

## `` GeometryScriptLibrary_MeshTransformFunctions:TranslateMeshSelection ``

Применяет заданный перенос к вершинам, определяемым по выбору сетки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Transforms.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Translation `` | `` FVector `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshTransformFunctions:TranslateMeshSelection ``

## `` GeometryScriptLibrary_MeshTransformFunctions:TranslatePivotToLocation ``

Задать местоположение опорной точки сетки. Поскольку опорная точка объекта сетки всегда находится в точке (0,0,0),
эта функция просто переносит сетку на -PivotLocation.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Transforms.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` PivotLocation `` | `` FVector `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshTransformFunctions:TranslatePivotToLocation ``

## `` GeometryScriptLibrary_MeshUVFunctions:AddUVElementToMesh ``

Добавляет новый элемент UV-развёртки в указанный UV-канал сетки и возвращает идентификатор нового элемента UV-развёртки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshEdits.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` NewUVPosition `` | `` FVector2D `` | — | — |
| `` NewUVElementID `` | `` int32 `` | out | — |
| `` bIsValidUVSet `` | `` bool `` | out | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:AddUVElementToMesh ``

## `` GeometryScriptLibrary_MeshUVFunctions:ApplyTexelDensityUVScaling ``

Перемасштабирует развёртки в UV-канал для сетки, чтобы совпадала указанная плотность текселей, которая описана переданными параметрами. Поддерживает
обработку на подмножестве развёрток, используя непустую область выделения.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` Options `` | `` FGeometryScriptUVTexelDensityOptions `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:ApplyTexelDensityUVScaling ``

## `` GeometryScriptLibrary_MeshUVFunctions:AutoGeneratePatchBuilderMeshUVs ``

Вычисляет новые UV-развёртки для указанного UV-канала с использованием метода PatchBuilder в параметрах, а также пакетов (необязательно).

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` Options `` | `` FGeometryScriptPatchBuilderOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:AutoGeneratePatchBuilderMeshUVs ``

## `` GeometryScriptLibrary_MeshUVFunctions:AutoGenerateXAtlasMeshUVs ``

Вычисляет новые UV-развёртки для указанного UV-канала с использованием XAtlas, а также пакетов (необязательно).

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` Options `` | `` FGeometryScriptXAtlasOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:AutoGenerateXAtlasMeshUVs ``

## `` GeometryScriptLibrary_MeshUVFunctions:ClearUVChannel ``

В метаданных движка назначение этой функции не описано.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVChannel `` | `` int32 `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:ClearUVChannel ``

## `` GeometryScriptLibrary_MeshUVFunctions:ComputeMeshLocalUVParam ``

Вычислить локальную параметризацию UV-развёрток на вершинах TargetMesh вокруг заданного параметра CenterPoint или треугольника. В этом методе
используется параметризация дискретной экспоненциальной карты, которая локально разворачивает сетку на основе геодезических расстояний и углов.
Параметр CenterPoint параметризации будет иметь значение UV-развёртки (0,0), а вычисленные вершины UV-развёрток будут такими, что Length(UV) == геодезическое расстояние.

@param CenterPoint Центральная точка параметризации. Эта точка должна лежать на треугольнике, указанном в CenterPointTriangleID
@param CenterPointTriangleID Идентификатор треугольника, содержащего CenterPoint
@param Radius Параметризация будет рассчитана для этого геодезического радиуса
@param bUseInterpolatedNormal Если true (по умолчанию — false), нормальный кадр, используемый для параметризации, будет взят из наложения нормалей, в противном случае будет использоваться нормальный кадр CenterPointTriangleID
@param VertexIDs Список выходных данных по элементам VertexID, для которых вычислены UV-развёртки, например, находятся в радиусе геодезического расстояния от параметра CenterPoint
@param VertexUVs Список выходных данных по UV-развёрткам вершин, соответствующий элементам VertexID

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` CenterPoint `` | `` FVector `` | — | — |
| `` CenterPointTriangleID `` | `` int32 `` | — | — |
| `` VertexIDs `` | `` TArray<int32> `` | out | — |
| `` VertexUVs `` | `` TArray<FVector2D> `` | out | — |
| `` Radius `` | `` double `` | — | `` 1.000000 `` |
| `` bUseInterpolatedNormal `` | `` bool `` | — | `` false `` |
| `` TangentYDirection `` | `` FVector `` | — | `` 0.000000,0.000000,0.000000 `` |
| `` UVRotationDeg `` | `` double `` | — | `` 0.000000 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:ComputeMeshLocalUVParam ``

## `` GeometryScriptLibrary_MeshUVFunctions:CopyMeshToMeshUVLayer ``

Переносит трёхмерные положения вершин и треугольники из CopyFromUVMesh в указанный UV-канал, определённый ToUVChannel в CopyToMesh.
Трёхмерные положения (X,Y,Z) копируются как положения в UV-развёртке (X,Y), т. е. координата Z игнорируется.

bOnlyUVPositions определяет, будут ли обновляться только положения в UV-развёртке, или же топология UV-развёртки будет заменена полностью.
Если false, сетка CopyFromUVMesh должна иметь MaxVertexID <= MaxElementID UV-канала
Если true, сетка CopyFromUVMesh должна иметь MaxTriangleID <= значений в CopyToMesh

@param bInvalidTopology Для этого параметра возвращается true, если обнаружены какие-либо топологические несоответствия (но в целом операция продолжается)
@param bIsValidUVSet Для этого параметра возвращается false, если UV-канал, в который осуществляется преобразование, недоступен
@param bOnlyUVPositions Если true, обновляются только (действительные, совпадающие) положения в UV-развёртке и создаётся полностью новая топология UV-развёртки

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CopyFromUVMesh `` | `` UDynamicMesh* `` | — | — |
| `` ToUVSetIndex `` | `` int32 `` | — | — |
| `` CopyToMesh `` | `` UDynamicMesh* `` | out, reference | — |
| `` CopyToMeshOut `` | `` UDynamicMesh* `` | out | — |
| `` bFoundTopologyErrors `` | `` bool `` | out | — |
| `` bIsValidUVSet `` | `` bool `` | out | — |
| `` bOnlyUVPositions `` | `` bool `` | — | `` true `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:CopyMeshToMeshUVLayer ``

## `` GeometryScriptLibrary_MeshUVFunctions:CopyMeshUVLayerToMesh ``

Копирует двухмерные UV-координаты из указанного UV-канала в сетке CopyFromMesh в трёхмерные положения вершин на сетке CopyToUVMesh
с топологией сетки из треугольников, определённой UV-каналом. Как правило, топология "сетки UV-развёртки"
не совпадает с трёхмерной топологией сетки. Идентификаторы групп полигонов и идентификаторы материалов сохраняются в UVMesh.

Двухмерные положения в UV-развёртке копируются в трёхмерные как (X, Y, 0)

CopyMeshToMeshUVChannel копирует трёхмерную сетку UV-развёртки обратно в UV-канал. Эту пару функций можно
использовать для генерирования/редактирования UV-развёрток с помощью других функций сетки.

@param bInvalidTopology Возвращается значение true, если были обнаружены какие-либо топологические проблемы
@param bIsValidUVSet Возвращается значение false, если UVSetIndex недоступен

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CopyFromMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` CopyToUVMesh `` | `` UDynamicMesh* `` | out, reference | — |
| `` CopyToUVMeshOut `` | `` UDynamicMesh* `` | out | — |
| `` bInvalidTopology `` | `` bool `` | out | — |
| `` bIsValidUVSet `` | `` bool `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:CopyMeshUVLayerToMesh ``

## `` GeometryScriptLibrary_MeshUVFunctions:CopyUVSet ``

Копировать данные из одного UV-канала в другой UV-канал той же целевой сетки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` FromUVSet `` | `` int32 `` | — | — |
| `` ToUVSet `` | `` int32 `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:CopyUVSet ``

## `` GeometryScriptLibrary_MeshUVFunctions:GetMeshPerVertexUVs ``

Получить список отдельных UV-развёрток для каждой вершины сетки в TargetMesh из указанного UV-канала.
В UV-канале может храниться несколько UV-развёрток для одной вершины (помимо UV-швов)
В таких случаях для этой вершины будет сохранена произвольная UV-развёртка и для bHasSplitUVs будет возвращено значение true
@param UVSetIndex Считываемый индекс UV-канала
@param UVList Здесь будет храниться выходной список UV-развёрток. Размер будет равен MaxVertexID сетки TargetMesh (не VertexCount!)
@param bIsValidUVSet Будет установлено значение true, если значение UV-канала окажется допустимым
@param bHasVertexIDGaps будет установлено значение true, если некоторые индексы вершин в TargetMesh окажутся недопустимыми, т. е. MaxVertexID > VertexCount
@param bHasSplitUVs Будет установлено значение true, если в UV-канале появятся разделённые UV-развёртки

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` UVList `` | `` FGeometryScriptUVList `` | out | — |
| `` bIsValidUVSet `` | `` bool `` | out | — |
| `` bHasVertexIDGaps `` | `` bool `` | out | — |
| `` bHasSplitUVs `` | `` bool `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:GetMeshPerVertexUVs ``

## `` GeometryScriptLibrary_MeshUVFunctions:GetMeshTriangleUVElementIDs ``

Возвращает идентификаторы элементов UV-развёртки, связанные с тремя вершинами треугольника в указанном UV-канале.
Если треугольник не существует в сетке, или если для треугольника не установлены UV-развёртки в указанном UV-канале, bHaveValidUVs будут возвращены со значением false.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` TriangleID `` | `` int32 `` | — | — |
| `` TriangleUVElements `` | `` FIntVector `` | out | — |
| `` bHaveValidUVs `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:GetMeshTriangleUVElementIDs ``

## `` GeometryScriptLibrary_MeshUVFunctions:GetMeshUVElementPosition ``

Возвращает положение UV-развёртки для заданного идентификатора элемента UV-развёртки в указанном UV-канале.
Если набор UV-развёрток или идентификатор элемента не существует, bIsValidElementID будет возвращён со значением false.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` ElementID `` | `` int32 `` | — | — |
| `` UVPosition `` | `` FVector2D `` | out | — |
| `` bIsValidElementID `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:GetMeshUVElementPosition ``

## `` GeometryScriptLibrary_MeshUVFunctions:GetMeshUVSizeInfo ``

Вычислить информацию о размерах и площадях для набора UV-развёрток сетки с необязательной выбранной областью сетки
@param UVSetIndex Запрашиваемый индекс UV-канала
@param Selection Подмножество обрабатываемые треугольников; используется вся сетка, если выбранная область отсутствует
@param MeshArea Выходная трёхмерная область запрашиваемых треугольников
@param UVArea Выходная двухмерная UV-зона области запрашиваемых треугольников
@param MeshBounds Выходная трёхмерная ограничительная область запрашиваемых треугольников
@param UVBounds Выходная двухмерная UV-зона ограничительной области запрашиваемых треугольников
@param bIsValidUVSet Для выходного флага задано значение false, если на целевой сетке нет UV-канала. В этом случае области и границы не инициализируются.
@param bFoundUnsetUVs Для выходного флага задано значение true, если у любого из запрошенных треугольников нет допустимых UV-развёрток
@param bOnlyIncludeValidUVTris Если true, в область/границы трёхмерной сетки включаются только треугольники с допустимыми UV-развёртками

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` MeshArea `` | `` double `` | out | — |
| `` UVArea `` | `` double `` | out | — |
| `` MeshBounds `` | `` FBox `` | out | — |
| `` UVBounds `` | `` FBox2D `` | out | — |
| `` bIsValidUVSet `` | `` bool `` | out | — |
| `` bFoundUnsetUVs `` | `` bool `` | out | — |
| `` bOnlyIncludeValidUVTris `` | `` bool `` | — | `` true `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:GetMeshUVSizeInfo ``

## `` GeometryScriptLibrary_MeshUVFunctions:IntersectsUVBox2D ``

Проверка двух границ Box2D на пересечение с дополнительной поддержкой работы в обёрнутом пространстве

@param A Первый кубоид
@param B Второй кубоид
@param bWrappedCoordinates Проверять кубоиды на пересечение в пространстве, обёрнутом в единичный диапазон [0, 1]
@return Пересекаются ли кубоиды

Результат — `` bool ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` A `` | `` FBox2D `` | — | — |
| `` B `` | `` FBox2D `` | — | — |
| `` bWrappedToUnitRange `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:IntersectsUVBox2D ``

## `` GeometryScriptLibrary_MeshUVFunctions:LayoutMeshUVs ``

Упаковывает существующие острова UV-развёртки в указанном UV-канале в стандартное пространство UV-развёртки на основе параметров перепаковки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` LayoutOptions `` | `` FGeometryScriptLayoutUVsOptions `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:LayoutMeshUVs ``

## `` GeometryScriptLibrary_MeshUVFunctions:RecomputeMeshUVs ``

Пересчитывает UV для UV-канала на сетке на основе различных типов чётко определённых UV-островов, таких как текущие UV-острова, группы полигонов
или подмножество сетки на основе непустой выборки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` Options `` | `` FGeometryScriptRecomputeUVsOptions `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:RecomputeMeshUVs ``

## `` GeometryScriptLibrary_MeshUVFunctions:RepackMeshUVs ``

Упаковывает существующие острова UV-развёртки в указанном UV-канале в стандартное пространство UV-развёртки на основе параметров перепаковки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` RepackOptions `` | `` FGeometryScriptRepackUVsOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:RepackMeshUVs ``

## `` GeometryScriptLibrary_MeshUVFunctions:RotateMeshUVs ``

Обновляет все выбранные значения UV в указанном UV-канале путём вращения на угол вращения (в градусах) относительно начала координат вращения.
Если предоставленная выборка пуста, обновление применяется ко всему UV-каналу.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` RotationAngle `` | `` float `` | — | — |
| `` RotationOrigin `` | `` FVector2D `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:RotateMeshUVs ``

## `` GeometryScriptLibrary_MeshUVFunctions:ScaleMeshUVs ``

Обновить все выбранные значения UV в указанном UV-канале по масштабу, математически новое значение задаётся формулой (UV - ScaleOrigin) * Масштаб + ScaleOrigin
Если предоставленная выборка пуста, обновление применяется ко всему UV-каналу.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` Scale `` | `` FVector2D `` | — | — |
| `` ScaleOrigin `` | `` FVector2D `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:ScaleMeshUVs ``

## `` GeometryScriptLibrary_MeshUVFunctions:SetMeshTriangleUVElementIDs ``

Задаёт идентификаторы элементов UV-развёртки для заданного треугольника в указанном UV-канале, т.е. индексы "треугольника UV-развёртки".
Эта функция не создаёт новую UV-развёртку, поскольку это задача элементов UV-развёртки.
Треугольник UV-развёртки может быть задан только в том случае, если результирующая топология будет допустимой: элементы не могут располагаться
на разных базовых вершинах сетки, поэтому они должны либо не использоваться никакими другими треугольниками, либо должны быть связаны
с одной и той же вершиной сетки в других треугольниках UV-развёртки.
Если не выполнено какое-либо из условий, для bIsValidTriangle вернётся значение false.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` TriangleID `` | `` int32 `` | — | — |
| `` TriangleUVElements `` | `` FIntVector `` | — | — |
| `` bIsValidTriangle `` | `` bool `` | out | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:SetMeshTriangleUVElementIDs ``

## `` GeometryScriptLibrary_MeshUVFunctions:SetMeshTriangleUVs ``

Задаёт UV-развёртки треугольника сетки в заданном UV-канале.
Эта функция создаст новые элементы UV-развёртки для каждой вершины треугольника,
т.е. треугольник превратится в изолированный UV-остров.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` TriangleID `` | `` int32 `` | — | — |
| `` UVs `` | `` FGeometryScriptUVTriangle `` | — | — |
| `` bIsValidTriangle `` | `` bool `` | out | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:SetMeshTriangleUVs ``

## `` GeometryScriptLibrary_MeshUVFunctions:SetMeshUVElementPosition ``

Устанавливает положение UV-развёртки определённого ElementID в заданном наборе UV-развёрток/канала
Если набор UV-развёрток или идентификатор элемента не существует, bIsValidElementID будет возвращён со значением false.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` ElementID `` | `` int32 `` | — | — |
| `` NewUVPosition `` | `` FVector2D `` | — | — |
| `` bIsValidElementID `` | `` bool `` | out | — |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:SetMeshUVElementPosition ``

## `` GeometryScriptLibrary_MeshUVFunctions:SetMeshUVsFromBoxProjection ``

Используя проецирование кубоида, обновить UV в UV-канале для всей сетки или подмножества, определённого непустым выбором.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` BoxTransform `` | `` FTransform `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` MinIslandTriCount `` | `` int32 `` | — | `` 2 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:SetMeshUVsFromBoxProjection ``

## `` GeometryScriptLibrary_MeshUVFunctions:SetMeshUVsFromCylinderProjection ``

Используя проецирование цилиндра, обновить UV в UV-канале для всей сетки или подмножества, определённого непустым выбором.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` CylinderTransform `` | `` FTransform `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` SplitAngle `` | `` float `` | — | `` 45.000000 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:SetMeshUVsFromCylinderProjection ``

## `` GeometryScriptLibrary_MeshUVFunctions:SetMeshUVsFromPlanarProjection ``

Масштаб PlaneTransform определяет размер в пространстве мира, который соответствует 1 измерению UV-развёртки

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` PlaneTransform `` | `` FTransform `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:SetMeshUVsFromPlanarProjection ``

## `` GeometryScriptLibrary_MeshUVFunctions:SetNumUVSets ``

Задать количество UV-каналов на целевой сетке. Это позволит включить атрибуты сетки, если они ещё не включены.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` NumUVSets `` | `` int32 `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:SetNumUVSets ``

## `` GeometryScriptLibrary_MeshUVFunctions:SetUVSeamsAlongSelectedEdges ``

Преобразует "Выделение" в "Выделение рёбер" и задаёт или удаляет швы UV-развёртки вдоль всех выбранных рёбер
@param TargetMesh Обновляемая сетка
@param UVChannel Обновляемый UV-канал
@param Selection Для каких рёбер выполнять операцию
@param bInsertSeams Вставлять или нет новые швы. Если false, удаляет существующие швы.
@param bDeferChangeNotifications Если true, уведомления об изменении сетки не будут отправляться. Задайте значение true, если выполняется большое количество изменений в цикле.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVChannel `` | `` int32 `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` bInsertSeams `` | `` bool `` | — | `` true `` |
| `` bDeferChangeNotifications `` | `` bool `` | — | `` false `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:SetUVSeamsAlongSelectedEdges ``

## `` GeometryScriptLibrary_MeshUVFunctions:TransferMeshUVsByProjection ``

Копировать UV-развёртки из одной сетки в другую путём проецирования в указанном направлении.
Примечание: при этом не происходит перенос швов UV-развёртки. Назначается одиночная координата UV на каждую вершину в выборе целевой сетки.
По умолчанию также выполняется поиск в направлении -ProjectionDirection и выбирается ближайшее местоположение исходной сетки, из которого выполняется копирование --
установите для ProjectionRangeMin в настройках значение >= 0, чтобы поиск выполнялся только в направлении +ProjectionDirection.

@param TargetMesh Сетка для назначения новых UV-развёрток
@param TargetUVChannel UV-канал для обновления в целевой сетке
@param TargetSelection Треугольники для обновления в целевой сетке
@param TargetTransform Преобразование целевой сетки
@param SourceMesh Сетка, из которой выполняется перенос UV-развёрток
@param SourceMeshOptionalBVH Опциональная иерархия ограничивающих областей для исходной сетки
@param SourceUVChannel UV-канал, из которого выполняется чтение в целевой сетке
@param SourceSelection Треугольники, из которых выполняется чтение в целевой сетке
@param SourceTransform Преобразование целевой сетки
@param Settings Дополнительные настройки
@param ProjectionDirection Направление проекции (в пространстве, где TargetMesh преобразовывается TargetTransform, и SourceMesh преобразовывается SourceTransform)
@param ProjectionOffset Проекция будет начинаться с указанным смещением от вершин TargetMesh

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` TargetUVChannel `` | `` int32 `` | — | — |
| `` TargetSelection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` TargetTransform `` | `` FTransform `` | — | — |
| `` SourceMesh `` | `` UDynamicMesh* `` | const | — |
| `` SourceMeshOptionalBVH `` | `` FGeometryScriptDynamicMeshBVH `` | — | — |
| `` SourceUVChannel `` | `` int32 `` | — | — |
| `` SourceSelection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` SourceTransform `` | `` FTransform `` | — | — |
| `` Settings `` | `` FGeometryScriptMeshProjectionSettings `` | — | — |
| `` ProjectionDirection `` | `` FVector `` | — | `` 0.000000,0.000000,-1.000000 `` |
| `` ProjectionOffset `` | `` double `` | — | `` 0.000000 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:TransferMeshUVsByProjection ``

## `` GeometryScriptLibrary_MeshUVFunctions:TranslateMeshUVs ``

Обновляет все выбранные значения UV в указанном UV-канале, добавляя к каждому значение переноса.
Если предоставленная выборка пуста, перенос применяется ко всему UV-каналу.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|UVs.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` UVSetIndex `` | `` int32 `` | — | — |
| `` Translation `` | `` FVector2D `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshUVFunctions:TranslateMeshUVs ``

## `` GeometryScriptLibrary_MeshVertexColorFunctions:BlurMeshVertexColors ``

Размыть цветовой атрибут сетки. Если сетка не имеет атрибута цвета, функция возвращает сетку без изменений.

@param TargetMesh Сетка, содержащая атрибут цвета.
@param Selection Только выбранные вершины будут иметь размытие атрибута цвета.
@param NumIterations Количество итераций размытия.
@param Strength Для каждой итерации: будет размываться вершина цвета с предыдущей итерации и среднее значение соседних вершин по величине Strength (должно быть в диапазоне от нуля до единицы).
@param BlurMode Определяет, как выбирается вес соседних элементов при вычислении их среднего значения.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|VertexColor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` NumIterations `` | `` int32 `` | — | `` 1 `` |
| `` Strength `` | `` double `` | — | `` 0.500000 `` |
| `` BlurMode `` | `` EGeometryScriptBlurColorMode `` | — | `` Uniform `` |
| `` Options `` | `` FGeometryScriptBlurMeshVertexColorsOptions `` | — | `` () `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshVertexColorFunctions:BlurMeshVertexColors ``

## `` GeometryScriptLibrary_MeshVertexColorFunctions:ConvertMeshVertexColorsLinearToSRGB ``

Применить цветовое преобразование линейных значений в SRGB ко всем цветам вершин
сетки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|VertexColor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshVertexColorFunctions:ConvertMeshVertexColorsLinearToSRGB ``

## `` GeometryScriptLibrary_MeshVertexColorFunctions:ConvertMeshVertexColorsSRGBToLinear ``

Применить цветовое преобразование SRGB в линейные значения ко всем цветам вершин
сетки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|VertexColor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshVertexColorFunctions:ConvertMeshVertexColorsSRGBToLinear ``

## `` GeometryScriptLibrary_MeshVertexColorFunctions:GetMeshPerVertexColors ``

Получить список отдельных цветов вершин для каждой вершины сетки в TargetMesh из наложенного слоя VertexColor.
Наложенный слой VertexColor может хранить несколько цветов для одной вершины (т. е. разные цвета этой вершины в разных треугольниках)
В таких случаях цвета могут быть либо усреднены, либо будет использоваться последний отображавшийся цвет, в зависимости от параметра bBlendSplitVertexValues.
@param ColorList Здесь будет храниться список выходных цветов. Размер будет равен MaxVertexID сетки TargetMesh (не VertexCount!)
@param bIsValidColorSet Для этого параметра будет установлено значение true, если наложенный слой VertexColor был допустимым
@param bHasVertexIDGaps Для этого параметра будет установлено значение true, если некоторые индексы вершин в TargetMesh были недопустимыми, т. е. если MaxVertexID больше VertexCount
@param bBlendSplitVertexValues Этот параметр определяет, как следует интерпретировать несколько цветов в одной вершине

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|VertexColor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` ColorList `` | `` FGeometryScriptColorList `` | out | — |
| `` bIsValidColorSet `` | `` bool `` | out | — |
| `` bHasVertexIDGaps `` | `` bool `` | out | — |
| `` bBlendSplitVertexValues `` | `` bool `` | — | `` true `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshVertexColorFunctions:GetMeshPerVertexColors ``

## `` GeometryScriptLibrary_MeshVertexColorFunctions:SetMeshConstantVertexColor ``

Установить все цвета вершин (при необходимости определённые каналы) в наложении VertexColor TargetMesh на постоянное значение.
@param Color Постоянный цвет для установки
@param Flags Указать, какие каналы RGBA установить (по умолчанию все каналы)

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|VertexColor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Color `` | `` FLinearColor `` | — | — |
| `` Flags `` | `` FGeometryScriptColorFlags `` | — | — |
| `` bClearExisting `` | `` bool `` | — | `` false `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshVertexColorFunctions:SetMeshConstantVertexColor ``

## `` GeometryScriptLibrary_MeshVertexColorFunctions:SetMeshPerVertexColors ``

Установить для всех цветов вершин в наложенном слое VertexColor для TargetMesh указанные цвета для каждой вершины
@param VertexColorList Цвета для каждой вершины. Размер должен быть меньше или равен MaxVertexID в TargetMesh (т. е. зазоры возможны)

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|VertexColor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` VertexColorList `` | `` FGeometryScriptColorList `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshVertexColorFunctions:SetMeshPerVertexColors ``

## `` GeometryScriptLibrary_MeshVertexColorFunctions:SetMeshSelectionVertexColor ``

Задать постоянное значение для цветов в наложении VertexColor сетки TargetMesh, определённом выбранной областью.
Для области выбора вершин: обновлён каждый существующий элемент наложения VertexColor для вершины.
Для области выбора треугольников или группы полигонов: обновлены все элементы наложения в определённых треугольниках.
@param Color Постоянный цвет для установки
@param Flags Указать, какие каналы RGBA установить (по умолчанию все каналы)
@param bCreateColorSeam если true, создаётся "жёсткое ребро" в цветах вершины путём формирования новых элементов для всех треугольников в области выбора. Если параметр включён, области выбора вершины преобразуются в области выбора треугольника, а флаги игнорируются.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|VertexColor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Color `` | `` FLinearColor `` | — | — |
| `` Flags `` | `` FGeometryScriptColorFlags `` | — | — |
| `` bCreateColorSeam `` | `` bool `` | — | `` false `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshVertexColorFunctions:SetMeshSelectionVertexColor ``

## `` GeometryScriptLibrary_MeshVertexColorFunctions:TransferVertexColorsFromMesh ``

Переносит цвета вершин из SourceMesh в TargetMesh. Предполагается, что сетки совпадают. В противном случае
они совмещаются с помощью функции сценария геометрии TransformMesh.

@param SourceMesh Сетка, из которой переносятся цвета.
@param TargetMesh Сетка, в которую переносятся цвета.
@param Options Параметры, задающие алгоритм переноса цветов.
@param Selection Необязательный вложенный набор вершин целевой сетки, в которые переносятся цвета.
Если остаётся пустым, цвета будет переноситься во все вершины целевой сетки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|VertexColor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceMesh `` | `` UDynamicMesh* `` | — | — |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptTransferMeshVertexColorsOptions `` | — | `` () `` |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | `` () `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshVertexColorFunctions:TransferVertexColorsFromMesh ``

## `` GeometryScriptLibrary_MeshVoxelFunctions:ApplyMeshMorphology ``

Заменяет сетку приближением сетки смещения на основе SDF (операция VoxOffset).

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Voxel.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptMorphologyOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshVoxelFunctions:ApplyMeshMorphology ``

## `` GeometryScriptLibrary_MeshVoxelFunctions:ApplyMeshSolidify ``

Заменяет сетку воксельной и сетчатой аппроксимацией (операция VoxWrap).

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Voxel.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptSolidifyOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshVoxelFunctions:ApplyMeshSolidify ``

## `` GeometryScriptLibrary_MeshWeightMapFunctions:FindOrAddMeshWeightMap ``

Найти или добавить слой веса с запрошенным названием.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` Name `` | `` FName `` | — | — |
| `` WeightMapHandle `` | `` FGeometryScriptWeightMapHandle `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshWeightMapFunctions:FindOrAddMeshWeightMap ``

## `` GeometryScriptLibrary_MeshWeightMapFunctions:GetMeshWeightMapValues ``

Получить значения заданной карты веса сетки в виде списка скаляров

@param WeightValues Значения веса каждой вершины в целевой сетке
@param bSkipGaps Нужно пропускать недопустимые идентификаторы вершин в некомпактной сетке или нет.
@param bHasVertexIDGaps Соответствуют какие-либо значения в списке «пропущенным» вершинам или нет. Имеет значение true, только если SkipGaps имеет значение false, и если целевая сетка не является компактной.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` WeightValues `` | `` FGeometryScriptScalarList `` | out | — |
| `` WeightMapHandle `` | `` FGeometryScriptWeightMapHandle `` | — | — |
| `` bSkipGaps `` | `` bool `` | — | — |
| `` bHasVertexIDGaps `` | `` bool `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshWeightMapFunctions:GetMeshWeightMapValues ``

## `` GeometryScriptLibrary_MeshWeightMapFunctions:RemoveMeshWeightMap ``

Убрать запрашиваемый слой веса, если он есть.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` WeightMapHandle `` | `` FGeometryScriptWeightMapHandle `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshWeightMapFunctions:RemoveMeshWeightMap ``

## `` GeometryScriptLibrary_MeshWeightMapFunctions:SetMeshConstantWeightMapValue ``

Установить все значения веса в указанном слое как постоянное значение
@param Weight Устанавливаемое постоянное значение

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|VertexColor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` WeightMapHandle `` | `` FGeometryScriptWeightMapHandle `` | — | — |
| `` Weight `` | `` float `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshWeightMapFunctions:SetMeshConstantWeightMapValue ``

## `` GeometryScriptLibrary_MeshWeightMapFunctions:SetMeshSelectionWeightMapValue ``

Установить значения веса для выбранных вершин как постоянное значение.
@param Weight Устанавливаемый постоянный вес

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|VertexColor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` WeightMapHandle `` | `` FGeometryScriptWeightMapHandle `` | — | — |
| `` Selection `` | `` FGeometryScriptMeshSelection `` | — | — |
| `` Weight `` | `` float `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshWeightMapFunctions:SetMeshSelectionWeightMapValue ``

## `` GeometryScriptLibrary_MeshWeightMapFunctions:SetMeshWeightMapValues ``

Задать значения карты значений веса указанной сетки из списка скалярных значений.

@param WeightValues Значения веса, задаваемые для каждой вершины в целевой сетке. Длина должна быть той же, что и в идентификаторе макс. вершины целевой сетки, либо в количестве вершин, если для параметра "Пропустить пробелы" установлено значение true.
@param bSkipGaps Нужно пропускать недопустимые идентификаторы вершин в некомпактной сетке или нет

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|MeshQueries.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` WeightValues `` | `` FGeometryScriptScalarList `` | — | — |
| `` WeightMapHandle `` | `` FGeometryScriptWeightMapHandle `` | — | — |
| `` bSkipGaps `` | `` bool `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_MeshWeightMapFunctions:SetMeshWeightMapValues ``

## `` GeometryScriptLibrary_OrientedBoxFunctions:ConvertOrientedBoxToAxisAlignedBox ``

Найти ограничительный кубоид, охватывающий входной ориентированный кубоид.

Результат — `` FBox ``.

Категория — GeometryScript|Shapes|OrientedBox.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Box `` | `` FOrientedBox `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_OrientedBoxFunctions:ConvertOrientedBoxToAxisAlignedBox ``

## `` GeometryScriptLibrary_OrientedBoxFunctions:FindClosestPointOnOrientedBox ``

Найти точку на поверхностях кубоида, наиболее близкую к входной точке.
Если точка находится внутри кубоида, выполняется её возврат, то есть расположенные внутри кубоида точки не проецируются на его грани
@param bIsInsideOrOn Если точка находится внутри кубоида или на его поверхности, возвращается true, в противном случае — false

Результат — `` FVector ``.

Категория — GeometryScript|Shapes|OrientedBox.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Box `` | `` FOrientedBox `` | — | — |
| `` Point `` | `` FVector `` | — | — |
| `` bIsInsideOrOn `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_OrientedBoxFunctions:FindClosestPointOnOrientedBox ``

## `` GeometryScriptLibrary_OrientedBoxFunctions:GetExpandedOrientedBox ``

Получить ориентированный кубоид с размерами, увеличенными на вектор ExpandBy
Также может уменьшить размеры кубоида, если указаны отрицательные значения ExpandBy, но будет ограничен значением Max(0, MinExtent)

Результат — `` FOrientedBox ``.

Категория — GeometryScript|Shapes|OrientedBox.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OrientedBox `` | `` FOrientedBox `` | — | — |
| `` ExpandBy `` | `` FVector `` | — | — |
| `` MinExtent `` | `` double `` | — | `` 0.000000 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_OrientedBoxFunctions:GetExpandedOrientedBox ``

## `` GeometryScriptLibrary_OrientedBoxFunctions:GetOrientedBoxCorner ``

Получить положение угла ориентированного кубоида. Углы индексируются от 0 до 7:
Угол 0 располагается в отрицательном направлении по каждой из осей, углы 1/2/3 располагаются в направлениях +Z/+Y/+X от угла 0,
угол 7 располагается во всех положительных направлениях, а углы 4/5/6 располагаются в направлениях -Z/-Y/-X от угла 7.

Результат — `` FVector ``.

Категория — GeometryScript|Shapes|OrientedBox.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Box `` | `` FOrientedBox `` | — | — |
| `` CornerIndex `` | `` int32 `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_OrientedBoxFunctions:GetOrientedBoxCorner ``

## `` GeometryScriptLibrary_OrientedBoxFunctions:GetOrientedBoxFaceCenter ``

Получить положение центра грани ориентированного кубоида. Грани индексируются от 0 до 5,
где 0/1 — грани по отрицательной и положительной оси Z, 2/3 — грани по оси Y, а 4/5 — грани по оси X
@param FaceNormal Возвращаемый вектор нормали для указанной грани

Результат — `` FVector ``.

Категория — GeometryScript|Shapes|OrientedBox.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Box `` | `` FOrientedBox `` | — | — |
| `` FaceIndex `` | `` int32 `` | — | — |
| `` FaceNormal `` | `` FVector `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_OrientedBoxFunctions:GetOrientedBoxFaceCenter ``

## `` GeometryScriptLibrary_OrientedBoxFunctions:GetOrientedBoxOrientation ``

Получить ориентацию ориентированного кубоида

Результат — `` FRotator ``.

Категория — GeometryScript|Shapes|OrientedBox.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Box `` | `` FOrientedBox `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_OrientedBoxFunctions:GetOrientedBoxOrientation ``

## `` GeometryScriptLibrary_OrientedBoxFunctions:GetOrientedBoxVolumeArea ``

Получить объём и площадь поверхности ориентированного кубоида

Результат — `` void ``.

Категория — GeometryScript|Shapes|OrientedBox.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Box `` | `` FOrientedBox `` | — | — |
| `` Volume `` | `` double `` | out | — |
| `` SurfaceArea `` | `` double `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_OrientedBoxFunctions:GetOrientedBoxVolumeArea ``

## `` GeometryScriptLibrary_OrientedBoxFunctions:GetTransformedOrientedBox ``

Применить преобразование к ориентированному кубоиду

Результат — `` FOrientedBox ``.

Категория — GeometryScript|Shapes|OrientedBox.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OrientedBox `` | `` FOrientedBox `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_OrientedBoxFunctions:GetTransformedOrientedBox ``

## `` GeometryScriptLibrary_OrientedBoxFunctions:MakeOrientedBoxFromBox ``

Создать ориентированный кубоид, взяв за основу кубоид и преобразование

Результат — `` FOrientedBox ``.

Категория — GeometryScript|Shapes|OrientedBox.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Box `` | `` FBox `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_OrientedBoxFunctions:MakeOrientedBoxFromBox ``

## `` GeometryScriptLibrary_OrientedBoxFunctions:TestBoxOrientedBoxIntersection ``

Проверка пересечения кубоида, выровненного по оси, и ориентированного кубоида

Результат — `` bool ``.

Категория — GeometryScript|Shapes|OrientedBox.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Box `` | `` FBox `` | — | — |
| `` OrientedBox `` | `` FOrientedBox `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_OrientedBoxFunctions:TestBoxOrientedBoxIntersection ``

## `` GeometryScriptLibrary_OrientedBoxFunctions:TestOrientedBoxOrientedBoxIntersection ``

Проверка пересечения двух ориентированных кубоидов

Результат — `` bool ``.

Категория — GeometryScript|Shapes|OrientedBox.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Box1 `` | `` FOrientedBox `` | — | — |
| `` Box2 `` | `` FOrientedBox `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_OrientedBoxFunctions:TestOrientedBoxOrientedBoxIntersection ``

## `` GeometryScriptLibrary_OrientedBoxFunctions:TestPointInsideOrOnOrientedBox ``

Проверка того, находится ли точка внутри кубоида или на нём (возвращает true, если да, иначе — false)

Результат — `` bool ``.

Категория — GeometryScript|Shapes|OrientedBox.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Box `` | `` FOrientedBox `` | — | — |
| `` Point `` | `` FVector `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_OrientedBoxFunctions:TestPointInsideOrOnOrientedBox ``

## `` GeometryScriptLibrary_PointSetSamplingFunctions:DownsamplePoints ``

Найти подмножество заданных точек указанного размера.
Можно на своё усмотрение указать приоритетное взвешивание и/или запросить равномерное распределение точек с пониженной дискретизацией.
Примечание: упорядочение результата приведёт к созданию баланса:
(1) если предоставлены значения веса, точки с более высоким весом будут поступать раньше, и
(2) если запрашивается равномерное распределение, точки будут упорядочиваться для обеспечения покрытия в стиле октадерева --
    т. е. первые 8 точек будут покрывать 8 октантов (при наличии образцов), а последующие точки будут постепенно заполнять пространство

Результат — `` void ``.

Категория — GeometryScript|PointSet.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Points `` | `` TArray<FVector> `` | out, reference, const | — |
| `` Options `` | `` FGeometryScriptPointPriorityOptions `` | out, reference, const | — |
| `` DownsampledIndices `` | `` FGeometryScriptIndexList `` | out | — |
| `` KeepNumPoints `` | `` int32 `` | — | `` 100 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PointSetSamplingFunctions:DownsamplePoints ``

## `` GeometryScriptLibrary_PointSetSamplingFunctions:FlattenPoints ``

Конвертировать массив точек из 3D в 2D за счёт преобразования их в заданные ReferenceFrame и извлечения координат X и Y
Примечание: для преобразования в ReferenceFrame мы применяем обратное преобразование ReferenceFrame.

Результат — `` void ``.

Категория — GeometryScript|PointSet.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PointsIn3D `` | `` TArray<FVector> `` | out, reference, const | — |
| `` PointsIn2D `` | `` TArray<FVector2D> `` | out | — |
| `` Options `` | `` FGeometryScriptPointFlatteningOptions `` | out, reference, const | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PointSetSamplingFunctions:FlattenPoints ``

## `` GeometryScriptLibrary_PointSetSamplingFunctions:GetPointsFromIndexList ``

Создать массив подмножества AllPoints, заданного с помощью списка индексов

Результат — `` void ``.

Категория — GeometryScript|PointSet.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AllPoints `` | `` TArray<FVector> `` | out, reference, const | — |
| `` Indices `` | `` FGeometryScriptIndexList `` | out, reference, const | — |
| `` SelectedPoints `` | `` TArray<FVector> `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PointSetSamplingFunctions:GetPointsFromIndexList ``

## `` GeometryScriptLibrary_PointSetSamplingFunctions:KMeansClusterToArrays ``

Использовать метод кластеризации K-средних для группировки заданных точек в заданное число кластеров
и вернуть кластеры в виде массива списков индексов точек.

Результат — `` void ``.

Категория — GeometryScript|PointSet.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Points `` | `` TArray<FVector> `` | out, reference, const | — |
| `` Options `` | `` FGeometryScriptPointClusteringOptions `` | out, reference, const | — |
| `` ClusterIDToLists `` | `` TArray<FGeometryScriptIndexList> `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PointSetSamplingFunctions:KMeansClusterToArrays ``

## `` GeometryScriptLibrary_PointSetSamplingFunctions:KMeansClusterToIDs ``

Использовать метод кластеризации K-средних для группировки заданных точек в заданное число кластеров
и вернуть массив с индексами отдельных точек в кластерах.

Результат — `` void ``.

Категория — GeometryScript|PointSet.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Points `` | `` TArray<FVector> `` | out, reference, const | — |
| `` Options `` | `` FGeometryScriptPointClusteringOptions `` | out, reference, const | — |
| `` PointClusterIndices `` | `` TArray<int32> `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PointSetSamplingFunctions:KMeansClusterToIDs ``

## `` GeometryScriptLibrary_PointSetSamplingFunctions:MakeBoundingBoxFromPoints ``

Создать ограничительную область, выровненную по осям, которая ограничивает заданные точки и опционально немного расширена с каждой стороны

Результат — `` FBox ``.

Категория — GeometryScript|PointSet.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Points `` | `` TArray<FVector> `` | out, reference, const | — |
| `` ExpandBy `` | `` double `` | — | `` 0.000000 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PointSetSamplingFunctions:MakeBoundingBoxFromPoints ``

## `` GeometryScriptLibrary_PointSetSamplingFunctions:OffsetTransforms ``

Смещение местоположений всех преобразований по смещению для заданного направления, либо локально в пространстве преобразования, либо в пространстве мира.
К примеру, может выполняться смещение образцов поверхности сетки вдоль нормали к поверхности.

Результат — `` void ``.

Категория — GeometryScript|PointSet.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Transforms `` | `` TArray<FTransform> `` | out, reference | — |
| `` Offset `` | `` double `` | — | — |
| `` Direction `` | `` FVector `` | — | `` 0.000000,0.000000,1.000000 `` |
| `` Space `` | `` EGeometryScriptCoordinateSpace `` | — | `` Local `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PointSetSamplingFunctions:OffsetTransforms ``

## `` GeometryScriptLibrary_PointSetSamplingFunctions:TransformsToPoints ``

Создать массив положений входных преобразований

Результат — `` void ``.

Категория — GeometryScript|PointSet.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Transforms `` | `` TArray<FTransform> `` | out, reference, const | — |
| `` Points `` | `` TArray<FVector> `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PointSetSamplingFunctions:TransformsToPoints ``

## `` GeometryScriptLibrary_PointSetSamplingFunctions:UnflattenPoints ``

Конвертировать массив точек из 2D в 3D за счёт преобразования из заданных ReferenceFrame с заданной высотой для осей, не лежащих в плоскости (по умолчанию — оси Z).

Результат — `` void ``.

Категория — GeometryScript|PointSet.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PointsIn2D `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` PointsIn3D `` | `` TArray<FVector> `` | out | — |
| `` Options `` | `` FGeometryScriptPointFlatteningOptions `` | out, reference, const | — |
| `` Height `` | `` double `` | — | `` 0.000000 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PointSetSamplingFunctions:UnflattenPoints ``

## `` GeometryScriptLibrary_PolyPathFunctions:Conv_ArrayOfVector2DToGeometryScriptPolyPath ``

Возвращает PolyPath, созданный из массива векторов положения (2D). Координата Z соответствующих вершин PolyPath будет равна нулю.

Результат — `` FGeometryScriptPolyPath ``.

Категория — GeometryScript|PolyPath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PathVertices `` | `` TArray<FVector2D> `` | out, reference, const | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolyPathFunctions:Conv_ArrayOfVector2DToGeometryScriptPolyPath ``

## `` GeometryScriptLibrary_PolyPathFunctions:Conv_ArrayToGeometryScriptPolyPath ``

Возвращает PolyPath, созданный из массива векторов положения (3D).

Результат — `` FGeometryScriptPolyPath ``.

Категория — GeometryScript|PolyPath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PathVertices `` | `` TArray<FVector> `` | out, reference, const | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolyPathFunctions:Conv_ArrayToGeometryScriptPolyPath ``

## `` GeometryScriptLibrary_PolyPathFunctions:Conv_GeometryScriptPolyPathToArray ``

Возвращает массив 3D-векторов с местоположениями вершин PolyPath.

Результат — `` TArray<FVector> ``.

Категория — GeometryScript|PolyPath.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolyPath `` | `` FGeometryScriptPolyPath `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolyPathFunctions:Conv_GeometryScriptPolyPathToArray ``

## `` GeometryScriptLibrary_PolyPathFunctions:Conv_GeometryScriptPolyPathToArrayOfVector2D ``

Возвращает массив 2D-векторов с местоположениями вершин PolyPath, спроецированным на плоскость XY.

Результат — `` TArray<FVector2D> ``.

Категория — GeometryScript|PolyPath.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolyPath `` | `` FGeometryScriptPolyPath `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolyPathFunctions:Conv_GeometryScriptPolyPathToArrayOfVector2D ``

## `` GeometryScriptLibrary_PolyPathFunctions:ConvertArrayOfVector2DToPolyPath ``

Создаёт PolyPath из массива векторов положения в 2D. Координата Z соответствующих вершин PolyPath будет равна нулю.

Результат — `` void ``.

Категория — GeometryScript|PolyPath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexArray `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` PolyPath `` | `` FGeometryScriptPolyPath `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolyPathFunctions:ConvertArrayOfVector2DToPolyPath ``

## `` GeometryScriptLibrary_PolyPathFunctions:ConvertArrayToPolyPath ``

Создаёт PolyPath из массива векторов положения в 3D.

Результат — `` void ``.

Категория — GeometryScript|PolyPath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexArray `` | `` TArray<FVector> `` | out, reference, const | — |
| `` PolyPath `` | `` FGeometryScriptPolyPath `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolyPathFunctions:ConvertArrayToPolyPath ``

## `` GeometryScriptLibrary_PolyPathFunctions:ConvertPolyPathToArray ``

Заполняет массив 3D-векторов местоположениями вершин PolyPath.

Результат — `` void ``.

Категория — GeometryScript|PolyPath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolyPath `` | `` FGeometryScriptPolyPath `` | — | — |
| `` VertexArray `` | `` TArray<FVector> `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolyPathFunctions:ConvertPolyPathToArray ``

## `` GeometryScriptLibrary_PolyPathFunctions:ConvertPolyPathToArrayOfVector2D ``

Создаёт массив 2D-векторов с местоположениями вершин PolyPath, спроецированных на ось XY.

Результат — `` void ``.

Категория — GeometryScript|PolyPath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolyPath `` | `` FGeometryScriptPolyPath `` | — | — |
| `` VertexArray `` | `` TArray<FVector2D> `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolyPathFunctions:ConvertPolyPathToArrayOfVector2D ``

## `` GeometryScriptLibrary_PolyPathFunctions:ConvertSplineToPolyPath ``

Выборка положений из USplineComponent в PolyPath на основе заданных элементов SamplingOptions

Результат — `` void ``.

Категория — GeometryScript|PolyPath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Spline `` | `` USplineComponent* `` | const | — |
| `` PolyPath `` | `` FGeometryScriptPolyPath `` | out | — |
| `` SamplingOptions `` | `` FGeometryScriptSplineSamplingOptions `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolyPathFunctions:ConvertSplineToPolyPath ``

## `` GeometryScriptLibrary_PolyPathFunctions:CreateArcPath2D ``

Создать открытую дугу на плоскости XY вокруг заданного центра.
Поскольку это открытая траектория, конечная вершина точно попадает в элемент EndAngle (поэтому она будет расположена в начальной вершине, если конец совпадает с началом)

Результат — `` FGeometryScriptPolyPath ``.

Категория — GeometryScript|PolyPath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Center `` | `` FVector2D `` | — | `` (X=0.000,Y=0.000) `` |
| `` Radius `` | `` float `` | — | `` 10.000000 `` |
| `` NumPoints `` | `` int32 `` | — | `` 10 `` |
| `` StartAngle `` | `` float `` | — | `` 0.000000 `` |
| `` EndAngle `` | `` float `` | — | `` 90.000000 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolyPathFunctions:CreateArcPath2D ``

## `` GeometryScriptLibrary_PolyPathFunctions:CreateArcPath3D ``

Создать открытую дугу вокруг начала координат на плоскости XY, затем преобразовать её с помощью функции преобразования.
Поскольку это открытая траектория, конечная вершина точно попадает в элемент EndAngle (поэтому она будет расположена в начальной вершине, если конец совпадает с началом)

Результат — `` FGeometryScriptPolyPath ``.

Категория — GeometryScript|PolyPath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Transform `` | `` FTransform `` | — | — |
| `` Radius `` | `` float `` | — | `` 10.000000 `` |
| `` NumPoints `` | `` int32 `` | — | `` 10 `` |
| `` StartAngle `` | `` float `` | — | `` 0.000000 `` |
| `` EndAngle `` | `` float `` | — | `` 90.000000 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolyPathFunctions:CreateArcPath3D ``

## `` GeometryScriptLibrary_PolyPathFunctions:CreateCirclePath2D ``

Создать замкнутый круг на плоскости XY вокруг заданного центра.
Согласно соглашению о замкнутых контурах, конечная вершина *не* является дубликатом начальной вершины.

Результат — `` FGeometryScriptPolyPath ``.

Категория — GeometryScript|PolyPath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Center `` | `` FVector2D `` | — | `` (X=0.000,Y=0.000) `` |
| `` Radius `` | `` float `` | — | `` 10.000000 `` |
| `` NumPoints `` | `` int32 `` | — | `` 10 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolyPathFunctions:CreateCirclePath2D ``

## `` GeometryScriptLibrary_PolyPathFunctions:CreateCirclePath3D ``

Создать замкнутый круг вокруг начала координат на плоскости XY, затем преобразовать его с помощью функции преобразования.
Согласно соглашению о замкнутых контурах, конечная вершина *не* является дубликатом начальной вершины.

Результат — `` FGeometryScriptPolyPath ``.

Категория — GeometryScript|PolyPath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Transform `` | `` FTransform `` | — | — |
| `` Radius `` | `` float `` | — | `` 10.000000 `` |
| `` NumPoints `` | `` int32 `` | — | `` 10 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolyPathFunctions:CreateCirclePath3D ``

## `` GeometryScriptLibrary_PolyPathFunctions:FlattenTo2DOnAxis ``

Создать плоскую 2D-копию траектории, отбросив заданную ось и используя две другие координаты в качестве новых координат X, Y.

Результат — `` FGeometryScriptPolyPath ``.

Категория — GeometryScript|PolyPath.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolyPath `` | `` FGeometryScriptPolyPath `` | — | — |
| `` DropAxis `` | `` EGeometryScriptAxis `` | — | `` Z `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolyPathFunctions:FlattenTo2DOnAxis ``

## `` GeometryScriptLibrary_PolyPathFunctions:GetNearestVertexIndex ``

Найти индекс вершины рядом с заданной точкой.  Возвращает значение –1, если у PolyPath отсутствуют вершины.

Результат — `` int32 ``.

Категория — GeometryScript|PolyPath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolyPath `` | `` FGeometryScriptPolyPath `` | — | — |
| `` Point `` | `` FVector `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolyPathFunctions:GetNearestVertexIndex ``

## `` GeometryScriptLibrary_PolyPathFunctions:GetPolyPathArcLength ``

Возвращает длину PolyPath.

Результат — `` double ``.

Категория — GeometryScript|PolyPath.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolyPath `` | `` FGeometryScriptPolyPath `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolyPathFunctions:GetPolyPathArcLength ``

## `` GeometryScriptLibrary_PolyPathFunctions:GetPolyPathLastIndex ``

Возвращает индекс последней вершины в PolyPath.

Результат — `` int32 ``.

Категория — GeometryScript|PolyPath.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolyPath `` | `` FGeometryScriptPolyPath `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolyPathFunctions:GetPolyPathLastIndex ``

## `` GeometryScriptLibrary_PolyPathFunctions:GetPolyPathNumVertices ``

Возвращает количество вершин в PolyPath.

Результат — `` int32 ``.

Категория — GeometryScript|PolyPath.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolyPath `` | `` FGeometryScriptPolyPath `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolyPathFunctions:GetPolyPathNumVertices ``

## `` GeometryScriptLibrary_PolyPathFunctions:GetPolyPathTangent ``

Возвращает локальный вектор касательной PolyPath для указанного индекса вершины.
Если индекс не соответствует вершине в PolyPath, то возвращается нулевой (0,0,0) вектор.
@param Индекс определяет вершину PolyPath
@param bIsValidIndex Возвращает значение false, если индекс не входит в PolyPath

Результат — `` FVector ``.

Категория — GeometryScript|PolyPath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolyPath `` | `` FGeometryScriptPolyPath `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` bIsValidIndex `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolyPathFunctions:GetPolyPathTangent ``

## `` GeometryScriptLibrary_PolyPathFunctions:GetPolyPathVertex ``

Возвращает положение в трёхмерном пространстве запрошенной вершины в PolyPath.
Если индекс не соответствует вершине в PolyPath, то возвращается нулевой (0,0,0) вектор.
@param Индекс определяет вершину PolyPath.
@param bIsValidIndex Возвращает значение false, если индекс не входит в PolyPath.

Результат — `` FVector ``.

Категория — GeometryScript|PolyPath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolyPath `` | `` FGeometryScriptPolyPath `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` bIsValidIndex `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolyPathFunctions:GetPolyPathVertex ``

## `` GeometryScriptLibrary_PolyPathFunctions:SampleSplineToTransforms ``

Производить выборку из USplineComponent в список FTransforms на основе заданных SamplingOptions.
@param Frames Здесь возвращаются преобразования, причём ось X ориентирована по касательной к сплайну, а Z представляет собой вектор, направленный вверх.
@param FrameTimes Значение времени сплайна, используемое для каждого кадра. Обратите внимание, что вывод времени использования постоянной скорости указывает, относятся ли эти значения времени к параметризации сплайна с постоянной скоростью.
@param RelativeTransform Постоянное преобразование, применяемое к каждой выборке в её локальном опорном кадре. Так, например, поворот на оси X вызывает поворот каждого кадра вокруг локального вектора касательной к сплайну
@param bIncludeScale Если true, масштаб каждого FTransform берётся из сплайна, в противном случае преобразования имеют единичный масштаб
@return Является ли FrameTimes временем обхода сплайна с "постоянной скоростью"

Результат — `` bool ``.

Категория — GeometryScript|PolyPath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Spline `` | `` USplineComponent* `` | const | — |
| `` Frames `` | `` TArray<FTransform> `` | out | — |
| `` FrameTimes `` | `` TArray<double> `` | out | — |
| `` SamplingOptions `` | `` FGeometryScriptSplineSamplingOptions `` | — | — |
| `` RelativeTransform `` | `` FTransform `` | — | — |
| `` bIncludeScale `` | `` bool `` | — | `` true `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolyPathFunctions:SampleSplineToTransforms ``

## `` GeometryScriptLibrary_PolygonListFunctions:AddPolygonToList ``

Добавляет полигон в список полигонов с возможными отверстиями. Возвращает индекс добавленного полигона.

Результат — `` int32 ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonList `` | `` FGeometryScriptGeneralPolygonList `` | out, reference | — |
| `` OuterPolygon `` | `` FGeometryScriptSimplePolygon `` | — | — |
| `` HolePolygons `` | `` TArray<FGeometryScriptSimplePolygon> `` | out, reference, const | — |
| `` bFixHoleOrientations `` | `` bool `` | — | `` true `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:AddPolygonToList ``

## `` GeometryScriptLibrary_PolygonListFunctions:AppendPolygonList ``

Добавляет полигоны из "Добавляемых полигонов" к списку полигонов

Результат — `` void ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonList `` | `` FGeometryScriptGeneralPolygonList `` | out, reference | — |
| `` PolygonsToAppend `` | `` FGeometryScriptGeneralPolygonList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:AppendPolygonList ``

## `` GeometryScriptLibrary_PolygonListFunctions:CreatePolygonListFromSimplePolygons ``

Создать список полигонов из массива простых полигонов

Результат — `` FGeometryScriptGeneralPolygonList ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OuterPolygons `` | `` TArray<FGeometryScriptSimplePolygon> `` | out, reference, const | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:CreatePolygonListFromSimplePolygons ``

## `` GeometryScriptLibrary_PolygonListFunctions:CreatePolygonListFromSinglePolygon ``

Создать список полигонов одиночного полигона с возможными отверстиями

Результат — `` FGeometryScriptGeneralPolygonList ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OuterPolygon `` | `` FGeometryScriptSimplePolygon `` | — | — |
| `` HolePolygons `` | `` TArray<FGeometryScriptSimplePolygon> `` | out, reference, const | — |
| `` bFixHoleOrientations `` | `` bool `` | — | `` true `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:CreatePolygonListFromSinglePolygon ``

## `` GeometryScriptLibrary_PolygonListFunctions:CreatePolygonsFromOpenPolyPathsOffset ``

Применить смещение к набору открытых PolyPath в 2D, в результате генерируя закрытые полигоны

Результат — `` FGeometryScriptGeneralPolygonList ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolyPaths `` | `` TArray<FGeometryScriptPolyPath> `` | — | — |
| `` OffsetOptions `` | `` FGeometryScriptOpenPathOffsetOptions `` | — | — |
| `` Offset `` | `` double `` | — | — |
| `` bOperationSuccess `` | `` bool `` | out | — |
| `` bCopyInputOnFailure `` | `` bool `` | — | `` true `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:CreatePolygonsFromOpenPolyPathsOffset ``

## `` GeometryScriptLibrary_PolygonListFunctions:CreatePolygonsFromPathOffset ``

Применить смещение к одиночному открытому пути в 2D, в результате генерируя закрытые полигоны

Результат — `` FGeometryScriptGeneralPolygonList ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Path `` | `` TArray<FVector2D> `` | — | — |
| `` OffsetOptions `` | `` FGeometryScriptOpenPathOffsetOptions `` | — | — |
| `` Offset `` | `` double `` | — | — |
| `` bOperationSuccess `` | `` bool `` | out | — |
| `` bCopyInputOnFailure `` | `` bool `` | — | `` true `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:CreatePolygonsFromPathOffset ``

## `` GeometryScriptLibrary_PolygonListFunctions:GetPolygonArea ``

Возвращает область, заключённую в указанный полигон в списке полигонов. Возвращает ноль для недопустимого элемента PolygonIndex.

Результат — `` double ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonList `` | `` FGeometryScriptGeneralPolygonList `` | — | — |
| `` bValidIndex `` | `` bool `` | out | — |
| `` PolygonIndex `` | `` int32 `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:GetPolygonArea ``

## `` GeometryScriptLibrary_PolygonListFunctions:GetPolygonBounds ``

Возвращает ограничительную область полигона. Возвращает пустую недопустимую область недопустимого PolygonIndex.

Результат — `` FBox2D ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonList `` | `` FGeometryScriptGeneralPolygonList `` | — | — |
| `` bValidIndex `` | `` bool `` | out | — |
| `` PolygonIndex `` | `` int32 `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:GetPolygonBounds ``

## `` GeometryScriptLibrary_PolygonListFunctions:GetPolygonCount ``

Возвращает количество полигонов в списке полигонов

Результат — `` int32 ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonList `` | `` FGeometryScriptGeneralPolygonList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:GetPolygonCount ``

## `` GeometryScriptLibrary_PolygonListFunctions:GetPolygonHoleCount ``

Возвращает количество отверстий в полигоне. Возвращает ноль для недопустимого элемента PolygonIndex.

Результат — `` int32 ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonList `` | `` FGeometryScriptGeneralPolygonList `` | — | — |
| `` bValidIndex `` | `` bool `` | out | — |
| `` PolygonIndex `` | `` int32 `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:GetPolygonHoleCount ``

## `` GeometryScriptLibrary_PolygonListFunctions:GetPolygonListArea ``

Возвращает площадь, заключённую в список полигонов.

Результат — `` double ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonList `` | `` FGeometryScriptGeneralPolygonList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:GetPolygonListArea ``

## `` GeometryScriptLibrary_PolygonListFunctions:GetPolygonListBounds ``

Возвращает ограничительную область списка полигона

Результат — `` FBox2D ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonList `` | `` FGeometryScriptGeneralPolygonList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:GetPolygonListBounds ``

## `` GeometryScriptLibrary_PolygonListFunctions:GetPolygonVertex ``

Возвращает указанную вершину полигона — любую из внешнего полигона, если HoleIndex имеет значение –1, или указанное внутреннее отверстие.
Вершина будет представлять собой нулевой вектор для недействительных индексов полигона или отверстия, или в том случае, когда полигон пуст. VertexIndex будет зацикливаться.

Результат — `` FVector2D ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonList `` | `` FGeometryScriptGeneralPolygonList `` | — | — |
| `` bIsValidVertex `` | `` bool `` | out | — |
| `` VertexIndex `` | `` int32 `` | — | — |
| `` PolygonIndex `` | `` int32 `` | — | — |
| `` HoleIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:GetPolygonVertex ``

## `` GeometryScriptLibrary_PolygonListFunctions:GetPolygonVertexCount ``

Возвращает количество вершин во внешней форме полигона, если HoleIndex имеет значение –1, или в указанном внутреннем отверстии.
Возвращает 0 для недействительных индексов полигона или отверстия.

Результат — `` int32 ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonList `` | `` FGeometryScriptGeneralPolygonList `` | — | — |
| `` bValidIndices `` | `` bool `` | out | — |
| `` PolygonIndex `` | `` int32 `` | — | — |
| `` HoleIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:GetPolygonVertexCount ``

## `` GeometryScriptLibrary_PolygonListFunctions:GetPolygonVertices ``

Возвращает вершины полигона — любую из внешнего полигона, если HoleIndex имеет значение –1, или указанное внутреннее отверстие.
OutVertices будет пустым для недействительных индексов полигона или отверстия.

Результат — `` void ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonList `` | `` FGeometryScriptGeneralPolygonList `` | — | — |
| `` OutVertices `` | `` TArray<FVector2D> `` | out | — |
| `` bValidIndices `` | `` bool `` | out | — |
| `` PolygonIndex `` | `` int32 `` | — | — |
| `` HoleIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:GetPolygonVertices ``

## `` GeometryScriptLibrary_PolygonListFunctions:GetSimplePolygon ``

Возвращает указанный простой полигон из списка полигонов — либо внешний полигон, если HoleIndex имеет значение –1, либо указанное внутреннее отверстие.
Полигон будет пустым для недействительных индексов полигона или отверстия.

Результат — `` FGeometryScriptSimplePolygon ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonList `` | `` FGeometryScriptGeneralPolygonList `` | — | — |
| `` bValidIndices `` | `` bool `` | out | — |
| `` PolygonIndex `` | `` int32 `` | — | — |
| `` HoleIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:GetSimplePolygon ``

## `` GeometryScriptLibrary_PolygonListFunctions:PolygonsDifference ``

Вычислить отличия списка полигонов и полигонов для вычитания

Результат — `` FGeometryScriptGeneralPolygonList ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonList `` | `` FGeometryScriptGeneralPolygonList `` | — | — |
| `` PolygonsToSubtract `` | `` FGeometryScriptGeneralPolygonList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:PolygonsDifference ``

## `` GeometryScriptLibrary_PolygonListFunctions:PolygonsExclusiveOr ``

Вычислить "Исключительно или" для списка полигонов и полигонов для "Исключительно или"

Результат — `` FGeometryScriptGeneralPolygonList ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonList `` | `` FGeometryScriptGeneralPolygonList `` | — | — |
| `` PolygonsToExclusiveOr `` | `` FGeometryScriptGeneralPolygonList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:PolygonsExclusiveOr ``

## `` GeometryScriptLibrary_PolygonListFunctions:PolygonsIntersection ``

Вычислить пересечение списка полигонов и полигоны, которые будут пересекаться

Результат — `` FGeometryScriptGeneralPolygonList ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonList `` | `` FGeometryScriptGeneralPolygonList `` | — | — |
| `` PolygonsToIntersect `` | `` FGeometryScriptGeneralPolygonList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:PolygonsIntersection ``

## `` GeometryScriptLibrary_PolygonListFunctions:PolygonsMorphologyClose ``

Применить морфологический оператор "закрытия" к списку замкнутых полигонов — сначала со смещением на +Offset, затем на –Offset. Если смещение отрицательное, то будет работать как операция "Открыть"

Результат — `` FGeometryScriptGeneralPolygonList ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonList `` | `` FGeometryScriptGeneralPolygonList `` | — | — |
| `` OffsetOptions `` | `` FGeometryScriptPolygonOffsetOptions `` | — | — |
| `` Offset `` | `` double `` | — | — |
| `` bOperationSuccess `` | `` bool `` | out | — |
| `` bCopyInputOnFailure `` | `` bool `` | — | `` true `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:PolygonsMorphologyClose ``

## `` GeometryScriptLibrary_PolygonListFunctions:PolygonsMorphologyOpen ``

Применить морфологический оператор "открытия" к списку замкнутых полигонов — сначала со смещением на –Offset, затем на +Offset. Если смещение отрицательное, то будет работать как операция "Закрыть"

Результат — `` FGeometryScriptGeneralPolygonList ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonList `` | `` FGeometryScriptGeneralPolygonList `` | — | — |
| `` OffsetOptions `` | `` FGeometryScriptPolygonOffsetOptions `` | — | — |
| `` Offset `` | `` double `` | — | — |
| `` bOperationSuccess `` | `` bool `` | out | — |
| `` bCopyInputOnFailure `` | `` bool `` | — | `` true `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:PolygonsMorphologyOpen ``

## `` GeometryScriptLibrary_PolygonListFunctions:PolygonsOffset ``

Применить одиночное смещение к списку закрытых полигонов

Результат — `` FGeometryScriptGeneralPolygonList ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonList `` | `` FGeometryScriptGeneralPolygonList `` | — | — |
| `` OffsetOptions `` | `` FGeometryScriptPolygonOffsetOptions `` | — | — |
| `` Offset `` | `` double `` | — | — |
| `` bOperationSuccess `` | `` bool `` | out | — |
| `` bCopyInputOnFailure `` | `` bool `` | — | `` true `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:PolygonsOffset ``

## `` GeometryScriptLibrary_PolygonListFunctions:PolygonsOffsets ``

Применить два смещения последовательно к списку закрытых полигонов

Результат — `` FGeometryScriptGeneralPolygonList ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonList `` | `` FGeometryScriptGeneralPolygonList `` | — | — |
| `` OffsetOptions `` | `` FGeometryScriptPolygonOffsetOptions `` | — | — |
| `` FirstOffset `` | `` double `` | — | — |
| `` SecondOffset `` | `` double `` | — | — |
| `` bOperationSuccess `` | `` bool `` | out | — |
| `` bCopyInputOnFailure `` | `` bool `` | — | `` true `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:PolygonsOffsets ``

## `` GeometryScriptLibrary_PolygonListFunctions:PolygonsUnion ``

Вычислить объединение всех полигонов в списке полигонов. Также решает проблемы самопересечения внутри каждого полигона.

Результат — `` FGeometryScriptGeneralPolygonList ``.

Категория — GeometryScript|PolygonList.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PolygonList `` | `` FGeometryScriptGeneralPolygonList `` | — | — |
| `` bCopyInputOnFailure `` | `` bool `` | — | `` true `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_PolygonListFunctions:PolygonsUnion ``

## `` GeometryScriptLibrary_RayFunctions:GetRayBoxIntersection ``

Найти пересечение луча и кубоида
@param HitDistance Расстояние вдоль луча (параметр луча) до первой точки пересечения с кубоидом
@return Возвращает true, если луч пересекает кубоид, иначе false

Результат — `` bool ``.

Категория — GeometryScript|Shapes|Ray.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Ray `` | `` FRay `` | — | — |
| `` Box `` | `` FBox `` | — | — |
| `` HitDistance `` | `` double `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_RayFunctions:GetRayBoxIntersection ``

## `` GeometryScriptLibrary_RayFunctions:GetRayClosestPoint ``

Получить ближайшую точку на луче для указанной точки.

Результат — `` FVector ``.

Категория — GeometryScript|Shapes|Ray.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Ray `` | `` FRay `` | — | — |
| `` Point `` | `` FVector `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_RayFunctions:GetRayClosestPoint ``

## `` GeometryScriptLibrary_RayFunctions:GetRayLineClosestPoint ``

Вычислить пару ближайших точек на трёхмерном луче и линии.
Линия определяется началом координат и направлением (т. е. так же, как луч), но продолжается бесконечно в обоих направлениях.
@param RayParameter Параметр луча для ближайшей точки луча (диапазон от 0 до inf)
@param RayPoint Точка на луче, соответствующая RayParameter
@param LineParameter Параметр линии для ближайшей точки на линии (диапазон от -inf до inf).
@param LinePoint Точка на линии, соответствующая LineParameter
@return Минимальное расстояние между лучом и линией, т. е. между RayPoint и LinePoint

Результат — `` double ``.

Категория — GeometryScript|Shapes|Ray.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Ray `` | `` FRay `` | — | — |
| `` LineOrigin `` | `` FVector `` | — | — |
| `` LineDirection `` | `` FVector `` | — | — |
| `` RayParameter `` | `` double `` | out | — |
| `` RayPoint `` | `` FVector `` | out | — |
| `` LineParameter `` | `` double `` | out | — |
| `` LinePoint `` | `` FVector `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_RayFunctions:GetRayLineClosestPoint ``

## `` GeometryScriptLibrary_RayFunctions:GetRayParameter ``

Проецировать заданную точку на ближайшую точку на луче и вернуть параметр луча/расстояние для этой точки

Результат — `` double ``.

Категория — GeometryScript|Shapes|Ray.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Ray `` | `` FRay `` | — | — |
| `` Point `` | `` FVector `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_RayFunctions:GetRayParameter ``

## `` GeometryScriptLibrary_RayFunctions:GetRayPlaneIntersection ``

Найти пересечение луча с плоскостью
@param HitDistance Возвращённое расстояние вдоль луча (параметр луча) до точки пересечения с плоскостью
@return Принимает значение true, если луч пересекает плоскость (принимает значение false только в случае, если луч параллелен плоскости)

Результат — `` bool ``.

Категория — GeometryScript|Shapes|Ray.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Ray `` | `` FRay `` | — | — |
| `` Plane `` | `` FPlane `` | — | — |
| `` HitDistance `` | `` double `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_RayFunctions:GetRayPlaneIntersection ``

## `` GeometryScriptLibrary_RayFunctions:GetRayPoint ``

Получить точку на указанном расстоянии на луче (начало координат + расстояние*направление)

Результат — `` FVector ``.

Категория — GeometryScript|Shapes|Ray.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Ray `` | `` FRay `` | — | — |
| `` Distance `` | `` double `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_RayFunctions:GetRayPoint ``

## `` GeometryScriptLibrary_RayFunctions:GetRayPointDistance ``

Получить расстояние от точки до ближайшей точки на луче

Результат — `` double ``.

Категория — GeometryScript|Shapes|Ray.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Ray `` | `` FRay `` | — | — |
| `` Point `` | `` FVector `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_RayFunctions:GetRayPointDistance ``

## `` GeometryScriptLibrary_RayFunctions:GetRaySegmentClosestPoint ``

Вычислить пару ближайших точек на трёхмерном луче и сегменте линии
Сегмент линии определяется двумя его конечными точками
@param RayParameter Параметр луча для ближайшей точки луча (диапазон от 0 до inf)
@param RayPoint Точка на луче, соответствующая RayParameter
@param SegPoint Точка на сегменте
@return Минимальное расстояние между лучом и сегментом, т. е. между RayPoint и SegPoint

Результат — `` double ``.

Категория — GeometryScript|Shapes|Ray.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Ray `` | `` FRay `` | — | — |
| `` SegStartPoint `` | `` FVector `` | — | — |
| `` SegEndPoint `` | `` FVector `` | — | — |
| `` RayParameter `` | `` double `` | out | — |
| `` RayPoint `` | `` FVector `` | out | — |
| `` SegPoint `` | `` FVector `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_RayFunctions:GetRaySegmentClosestPoint ``

## `` GeometryScriptLibrary_RayFunctions:GetRaySphereIntersection ``

Проверить, пересекает ли луч сферу, определяемую с помощью SphereCenter и SphereRadius.
Эта функция возвращает два расстояния пересечения (параметры луча). Если луч задевает сферу, оба
расстояния будут одинаковыми, а если он на неё не попадает, они будут иметь значение MAX_FLOAT.
Использовать функцию GetRayPoint для преобразования расстояний в точки на луче/сфере.

@param Distance1 Расстояние по лучу (параметр луча) до первой или ближайшей точки пересечения со сферой
@param Distance2 Расстояние по лучу (параметр луча) до второй/следующей точки пересечения со сферой
@return получает значение true, если луч пересекается со сферой

Результат — `` bool ``.

Категория — GeometryScript|Shapes|Ray.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Ray `` | `` FRay `` | — | — |
| `` SphereCenter `` | `` FVector `` | — | — |
| `` SphereRadius `` | `` double `` | — | — |
| `` Distance1 `` | `` double `` | out | — |
| `` Distance2 `` | `` double `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_RayFunctions:GetRaySphereIntersection ``

## `` GeometryScriptLibrary_RayFunctions:GetRayStartEnd ``

Получить две точки вдоль луча.
@param StartPoint Возвращается как Origin + StartDistance*Direction
@param EndPoint Возвращается как Origin + EndDistance*Direction; если EndDistance = 0, то в качестве расстояния используется MaxFloat

Результат — `` void ``.

Категория — GeometryScript|Shapes|Ray.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Ray `` | `` FRay `` | — | — |
| `` StartDistance `` | `` double `` | — | — |
| `` EndDistance `` | `` double `` | — | — |
| `` StartPoint `` | `` FVector `` | out | — |
| `` EndPoint `` | `` FVector `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_RayFunctions:GetRayStartEnd ``

## `` GeometryScriptLibrary_RayFunctions:GetTransformedRay ``

Применить указанное преобразование к заданному лучу либо (опционально) инвертировать преобразование, и вернуть новый преобразованный луч

Результат — `` FRay ``.

Категория — GeometryScript|Shapes|Ray.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Ray `` | `` FRay `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` bInvert `` | `` bool `` | — | `` false `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_RayFunctions:GetTransformedRay ``

## `` GeometryScriptLibrary_RayFunctions:MakeRayFromPointDirection ``

Создать луч, используя начало координат и направление, с опциональным ненормализованным направлением

Результат — `` FRay ``.

Категория — GeometryScript|Shapes|Ray.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Origin `` | `` FVector `` | — | — |
| `` Direction `` | `` FVector `` | — | — |
| `` bDirectionIsNormalized `` | `` bool `` | — | `` true `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_RayFunctions:MakeRayFromPointDirection ``

## `` GeometryScriptLibrary_RayFunctions:MakeRayFromPoints ``

Создать луч по двум точкам с началом координат в точке А и направлением как результат нормализации (В–А)

Результат — `` FRay ``.

Категория — GeometryScript|Shapes|Ray.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` A `` | `` FVector `` | — | — |
| `` B `` | `` FVector `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_RayFunctions:MakeRayFromPoints ``

## `` GeometryScriptLibrary_RemeshingFunctions:ApplyAdaptiveRemesh ``

В метаданных движка назначение этой функции не описано.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Simplification.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` RemeshOptions `` | `` FGeometryScriptRemeshOptions `` | — | — |
| `` AdaptiveOptions `` | `` FGeometryScriptAdaptiveRemeshOptions `` | — | — |
| `` WeightMapHandle `` | `` FGeometryScriptWeightMapHandle `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_RemeshingFunctions:ApplyAdaptiveRemesh ``

## `` GeometryScriptLibrary_RemeshingFunctions:ApplyUniformRemesh ``

Применить стандартную перестройку сети к TargetMesh.
@warning Эта функция может быть очень ресурсозатратной. Результаты могут быть неоднозначными, в будущих версиях это будет изменено.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Simplification.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | — | — |
| `` RemeshOptions `` | `` FGeometryScriptRemeshOptions `` | — | — |
| `` UniformOptions `` | `` FGeometryScriptUniformRemeshOptions `` | — | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_RemeshingFunctions:ApplyUniformRemesh ``

## `` GeometryScriptLibrary_SceneUtilityFunctions:CopyCollisionMeshesFromObject ``

Извлечь геометрию столкновения из FromObject и копировать/аппроксимировать её с помощью сеток, хранящихся в ToDynamicMesh.
Для простого столкновения элемент FromObject может быть ресурсом StaticMesh или PrimitiveComponent
Для сложного столкновения элемент FromObject может быть ресурсом или компонентом статичной или скелетной сетки, компонентом динамической сетки или иным компонентом с поддержкой сложных столкновений
@param bTransformToWorld Если установлено значение true, выходная сетка находится в пространстве мира
@param LocalToWorld Возвращается преобразование из локального пространства в мир (независимо от того, находится ли сетка в локальном или мировом пространстве)
@param bUseComplexCollision Если установлено значение true, извлекается сложное столкновение, в противном случае создаются сетки для форм простых столкновений
@param SphereResolution Определяет плотность тесселяции форм сферы и цилиндра

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Scene.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromObject `` | `` UObject* `` | — | — |
| `` ToDynamicMesh `` | `` UDynamicMesh* `` | — | — |
| `` bTransformToWorld `` | `` bool `` | — | — |
| `` LocalToWorld `` | `` FTransform `` | out | — |
| `` Outcome `` | `` EGeometryScriptOutcomePins `` | out | — |
| `` bUseComplexCollision `` | `` bool `` | — | `` false `` |
| `` SphereResolution `` | `` int32 `` | — | `` 16 `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_SceneUtilityFunctions:CopyCollisionMeshesFromObject ``

## `` GeometryScriptLibrary_SceneUtilityFunctions:CopyMeshFromComponent ``

Копировать сетку из заданного компонента в динамическую сетку.
Поддерживаемые типы компонентов:
StaticMeshComponent, SkinnedMeshComponent, SplineMeshComponent, DynamicMeshComponent,
GeometryCacheComponent, GeometryCollectionComponent и BrushComponent
Эта функция обеспечивает минимальный контроль над копированием. Если для статичных сеток требуется больший контроль, используйте CopyMeshFromStaticMesh.
@param bTransformToWorld Если true, выходная сетка находится в пространстве мира
@param LocalToWorld Возвращается преобразование из локального пространства в мир (независимо от того, находится сетка в локальном или мировом пространстве)

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|Scene.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` USceneComponent* `` | — | — |
| `` ToDynamicMesh `` | `` UDynamicMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptCopyMeshFromComponentOptions `` | — | — |
| `` bTransformToWorld `` | `` bool `` | — | — |
| `` LocalToWorld `` | `` FTransform `` | out | — |
| `` Outcome `` | `` EGeometryScriptOutcomePins `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_SceneUtilityFunctions:CopyMeshFromComponent ``

## `` GeometryScriptLibrary_SceneUtilityFunctions:CreateDynamicMeshPool ``

Создать новый объект UDynamicMeshPool.
Вызывающему необходимо создать ссылку на объект UProperty, возвращаемый функцией, иначе он будет очищен.

Результат — `` UDynamicMeshPool* ``.

Категория — GeometryScript|Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_SceneUtilityFunctions:CreateDynamicMeshPool ``

## `` GeometryScriptLibrary_SceneUtilityFunctions:DetermineMeshOcclusion ``

Определить, какие сетки полностью скрыты другими сетками в наборе при взгляде с внешней стороны.

@param SourceMeshes                  Сетки для проверки на затенение. Примечание: одна и та же сетка может встречаться в этом массиве несколько раз, если её экземпляры создаются с разными преобразованиями.
@param SourceMeshTransforms  Преобразование для каждой исходной сетки. Длина массива должна быть равной SourceMeshes.
@param OutMeshIsHidden               Каждая исходная сетка в массиве получит логическое значение, указывающее, является сетка скрытой (true) или видимой (false)
@param TransparentMeshes             Прозрачные исходные сетки для проверки на затенение (не затеняются сами).
@param TransparentMeshTransforms             Массив преобразований для каждой прозрачной сетки
@param OutTransparentMeshIsHidden    Массив будет заполнен логическими значениями для каждой прозрачной сетки, указывающим, является ли эта сетка скрытой (true) или видимой (false).
@param OccludeMeshes                 Массив дополнительных сеток, которые могут затенять SourceMeshes, но для которых проверка на затенение не выполняется.
@param OccludeMeshTransforms Массив преобразований для каждой затеняющей сетки. Длина массива должна быть равной OccludeMeshes.
@param Options                               Настройки, определяющие способы проверки на затенение

Результат — `` void ``.

Категория — GeometryScript|Scene.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceMeshes `` | `` TArray<UDynamicMesh*> `` | out, reference, const | — |
| `` SourceMeshTransforms `` | `` TArray<FTransform> `` | out, reference, const | — |
| `` OutMeshIsHidden `` | `` TArray<bool> `` | out | — |
| `` TransparentMeshes `` | `` TArray<UDynamicMesh*> `` | out, reference, const | — |
| `` TransparentMeshTransforms `` | `` TArray<FTransform> `` | out, reference, const | — |
| `` OutTransparentMeshIsHidden `` | `` TArray<bool> `` | out | — |
| `` OccludeMeshes `` | `` TArray<UDynamicMesh*> `` | out, reference, const | — |
| `` OccludeMeshTransforms `` | `` TArray<FTransform> `` | out, reference, const | — |
| `` OcclusionOptions `` | `` FGeometryScriptDetermineMeshOcclusionOptions `` | out, reference, const | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_SceneUtilityFunctions:DetermineMeshOcclusion ``

## `` GeometryScriptLibrary_SceneUtilityFunctions:SetComponentMaterialList ``

Настроить набор материалов для PrimitiveComponent путём многократного вызова SetMaterial.
Это простая вспомогательная функция, её поведение зависит от особенностей компонента.

Результат — `` void ``.

Категория — GeometryScript|Scene.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` UPrimitiveComponent* `` | — | — |
| `` MaterialList `` | `` TArray<UMaterialInterface*> `` | out, reference, const | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_SceneUtilityFunctions:SetComponentMaterialList ``

## `` GeometryScriptLibrary_SimplePolygonFunctions:AddPolygonVertex ``

Устанавливает указанную вершину простого полигона. Возвращает индекс добавленной вершины.

Результат — `` int32 ``.

Категория — GeometryScript|SimplePolygon.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Polygon `` | `` FGeometryScriptSimplePolygon `` | out, reference | — |
| `` Position `` | `` FVector2D `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_SimplePolygonFunctions:AddPolygonVertex ``

## `` GeometryScriptLibrary_SimplePolygonFunctions:Conv_ArrayOfVector2DToGeometryScriptSimplePolygon ``

Возвращает полигон, созданный из массива векторов положения (2D).

Результат — `` FGeometryScriptSimplePolygon ``.

Категория — GeometryScript|SimplePolygon.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PathVertices `` | `` TArray<FVector2D> `` | out, reference, const | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_SimplePolygonFunctions:Conv_ArrayOfVector2DToGeometryScriptSimplePolygon ``

## `` GeometryScriptLibrary_SimplePolygonFunctions:Conv_ArrayToGeometryScriptSimplePolygon ``

Возвращает полигон, созданный из массива векторов 3D-положения, при этом координата Z игнорируется.

Результат — `` FGeometryScriptSimplePolygon ``.

Категория — GeometryScript|SimplePolygon.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PathVertices `` | `` TArray<FVector> `` | out, reference, const | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_SimplePolygonFunctions:Conv_ArrayToGeometryScriptSimplePolygon ``

## `` GeometryScriptLibrary_SimplePolygonFunctions:Conv_GeometryScriptSimplePolygonToArray ``

Возвращает массив 3D-векторов с местоположениями вершин полигона, координата Z устанавливается равной нулю.

Результат — `` TArray<FVector> ``.

Категория — GeometryScript|SimplePolygon.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Polygon `` | `` FGeometryScriptSimplePolygon `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_SimplePolygonFunctions:Conv_GeometryScriptSimplePolygonToArray ``

## `` GeometryScriptLibrary_SimplePolygonFunctions:Conv_GeometryScriptSimplePolygonToArrayOfVector2D ``

Возвращает массив 2D-векторов с местоположениями вершин полигона.

Результат — `` TArray<FVector2D> ``.

Категория — GeometryScript|SimplePolygon.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Polygon `` | `` FGeometryScriptSimplePolygon `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_SimplePolygonFunctions:Conv_GeometryScriptSimplePolygonToArrayOfVector2D ``

## `` GeometryScriptLibrary_SimplePolygonFunctions:ConvertSplineToPolygon ``

Выборка положений из USplineComponent в простой полигон на основе заданных элементов SamplingOptions

Результат — `` void ``.

Категория — GeometryScript|SimplePolygon.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Spline `` | `` USplineComponent* `` | const | — |
| `` Polygon `` | `` FGeometryScriptSimplePolygon `` | out | — |
| `` SamplingOptions `` | `` FGeometryScriptSplineSamplingOptions `` | — | — |
| `` DropAxis `` | `` EGeometryScriptAxis `` | — | `` Z `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_SimplePolygonFunctions:ConvertSplineToPolygon ``

## `` GeometryScriptLibrary_SimplePolygonFunctions:GetPolygonArcLength ``

Возвращает длину дуги простого полигона

Результат — `` double ``.

Категория — GeometryScript|SimplePolygon.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Polygon `` | `` FGeometryScriptSimplePolygon `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_SimplePolygonFunctions:GetPolygonArcLength ``

## `` GeometryScriptLibrary_SimplePolygonFunctions:GetPolygonArea ``

Возвращает площадь, заключённую в простой полигон

Результат — `` double ``.

Категория — GeometryScript|SimplePolygon.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Polygon `` | `` FGeometryScriptSimplePolygon `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_SimplePolygonFunctions:GetPolygonArea ``

## `` GeometryScriptLibrary_SimplePolygonFunctions:GetPolygonBounds ``

Возвращает ограничительную область простого полигона

Результат — `` FBox2D ``.

Категория — GeometryScript|SimplePolygon.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Polygon `` | `` FGeometryScriptSimplePolygon `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_SimplePolygonFunctions:GetPolygonBounds ``

## `` GeometryScriptLibrary_SimplePolygonFunctions:GetPolygonTangent ``

Возвращает касательную вершины простого полигона. VertexIndex зациклен, поэтому, например, значение –1 соответствует касательной последней вершины полигона.
Если у полигона вершины отсутствуют, возвращает нулевой вектор.

Результат — `` FVector2D ``.

Категория — GeometryScript|SimplePolygon.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Polygon `` | `` FGeometryScriptSimplePolygon `` | — | — |
| `` VertexIndex `` | `` int32 `` | — | — |
| `` bPolygonIsEmpty `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_SimplePolygonFunctions:GetPolygonTangent ``

## `` GeometryScriptLibrary_SimplePolygonFunctions:GetPolygonVertex ``

Возвращает указанную вершину простого полигона. VertexIndex зациклен, поэтому, например, значение –1 соответствует последней вершине полигона.
Если у полигона вершины отсутствуют, возвращает нулевой вектор.

Результат — `` FVector2D ``.

Категория — GeometryScript|SimplePolygon.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Polygon `` | `` FGeometryScriptSimplePolygon `` | — | — |
| `` VertexIndex `` | `` int32 `` | — | — |
| `` bPolygonIsEmpty `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_SimplePolygonFunctions:GetPolygonVertex ``

## `` GeometryScriptLibrary_SimplePolygonFunctions:GetPolygonVertexCount ``

Возвращает количество вершин в простом полигоне

Результат — `` int32 ``.

Категория — GeometryScript|SimplePolygon.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Polygon `` | `` FGeometryScriptSimplePolygon `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_SimplePolygonFunctions:GetPolygonVertexCount ``

## `` GeometryScriptLibrary_SimplePolygonFunctions:SetPolygonVertex ``

Установить указанную вершину простого полигона. VertexIndex зациклен, поэтому, например, значение –1 соответствует последней вершине полигона.
Ничего не делает, если у полигона нет вершин.

Результат — `` void ``.

Категория — GeometryScript|SimplePolygon.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Polygon `` | `` FGeometryScriptSimplePolygon `` | out, reference | — |
| `` VertexIndex `` | `` int32 `` | — | — |
| `` Position `` | `` FVector2D `` | — | — |
| `` bPolygonIsEmpty `` | `` bool `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_SimplePolygonFunctions:SetPolygonVertex ``

## `` GeometryScriptLibrary_StaticMeshFunctions:CheckStaticMeshHasAvailableLOD ``

Проверить наличие в ресурсе статичной сетки доступного RequestedLOD, т. е. возможность выполнить CopyMeshFromStaticMesh
для данных LODType и LODIndex.

Результат — `` bool ``.

Категория — GeometryScript|StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMeshAsset `` | `` UStaticMesh* `` | — | — |
| `` RequestedLOD `` | `` FGeometryScriptMeshReadLOD `` | — | — |
| `` Outcome `` | `` EGeometryScriptSearchOutcomePins `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_StaticMeshFunctions:CheckStaticMeshHasAvailableLOD ``

## `` GeometryScriptLibrary_StaticMeshFunctions:ConvertMaterialListToMaterialMap ``

Преобразует список материалов и список названий ячеек в карту материалов — формат, который ожидает CreateNewSkeletalMeshAssetFromMesh.
Список материалов и названия ячеек материалов должны иметь одинаковую длину. Однако если названий ячеек меньше самих материалов,
то названия ячеек будут автоматически сгенерированы (в формате \'[Название материала]_[Индекс]\' или \'Материал_[Индекс]\' для пустых материалов)

Результат — `` TMap<FName,UMaterialInterface*> ``.

Категория — GeometryScript|Materials.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialList `` | `` TArray<UMaterialInterface*> `` | out, reference, const | — |
| `` MaterialSlotNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_StaticMeshFunctions:ConvertMaterialListToMaterialMap ``

## `` GeometryScriptLibrary_StaticMeshFunctions:ConvertMaterialMapToMaterialList ``

Преобразует карту материалов в список материалов и список названий ячеек. Пустые материалы будут сохраняться в списке, который будет иметь то же количество элементов, что и карта.

Результат — `` void ``.

Категория — GeometryScript|Materials.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialMap `` | `` TMap<FName,UMaterialInterface*> `` | out, reference, const | — |
| `` MaterialList `` | `` TArray<UMaterialInterface*> `` | out | — |
| `` MaterialSlotNames `` | `` TArray<FName> `` | out | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_StaticMeshFunctions:ConvertMaterialMapToMaterialList ``

## `` GeometryScriptLibrary_StaticMeshFunctions:CopyMeshFromSkeletalMesh ``

Извлекает динамическую сетку из ресурса скелетной сетки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromSkeletalMeshAsset `` | `` USkeletalMesh* `` | — | — |
| `` ToDynamicMesh `` | `` UDynamicMesh* `` | — | — |
| `` AssetOptions `` | `` FGeometryScriptCopyMeshFromAssetOptions `` | — | — |
| `` RequestedLOD `` | `` FGeometryScriptMeshReadLOD `` | — | — |
| `` Outcome `` | `` EGeometryScriptOutcomePins `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_StaticMeshFunctions:CopyMeshFromSkeletalMesh ``

## `` GeometryScriptLibrary_StaticMeshFunctions:CopyMeshFromStaticMesh ``

Извлекает динамическую сетку из ресурса статичной сетки, используя индексы секции для идентификаторов материалов. Используйте GetSectionMaterialListFromStaticMesh для получения соответствующих материалов.

Индекс уровня детализации в RequestedLOD будет автоматически ограничен доступным количеством уровней детализации (SourceModel или RenderData)

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|StaticMesh.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromStaticMeshAsset `` | `` UStaticMesh* `` | — | — |
| `` ToDynamicMesh `` | `` UDynamicMesh* `` | — | — |
| `` AssetOptions `` | `` FGeometryScriptCopyMeshFromAssetOptions `` | — | — |
| `` RequestedLOD `` | `` FGeometryScriptMeshReadLOD `` | — | — |
| `` Outcome `` | `` EGeometryScriptOutcomePins `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_StaticMeshFunctions:CopyMeshFromStaticMesh ``

## `` GeometryScriptLibrary_StaticMeshFunctions:CopyMeshFromStaticMeshV2 ``

Извлекает динамическую сетку из ресурса статичной сетки.

Индекс уровня детализации в RequestedLOD будет автоматически ограничен доступным количеством уровней детализации (SourceModel или RenderData)

@param bUseSectionMaterials Использовать индексы секции сетки как идентификаторы материалов или нет. Если true, использовать GetSectionMaterialListFromStaticMesh для получения соответствующих материалов. Если false, использовать GetMaterialListFromStaticMesh для получения других материалов.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromStaticMeshAsset `` | `` UStaticMesh* `` | — | — |
| `` ToDynamicMesh `` | `` UDynamicMesh* `` | — | — |
| `` AssetOptions `` | `` FGeometryScriptCopyMeshFromAssetOptions `` | — | — |
| `` RequestedLOD `` | `` FGeometryScriptMeshReadLOD `` | — | — |
| `` Outcome `` | `` EGeometryScriptOutcomePins `` | out | — |
| `` bUseSectionMaterials `` | `` bool `` | — | `` true `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_StaticMeshFunctions:CopyMeshFromStaticMeshV2 ``

## `` GeometryScriptLibrary_StaticMeshFunctions:CopyMeshToSkeletalMesh ``

Обновляет ресурс скелетной сетки новыми данными геометрии и веса костей из динамической сетки.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromDynamicMesh `` | `` UDynamicMesh* `` | — | — |
| `` ToSkeletalMeshAsset `` | `` USkeletalMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptCopyMeshToAssetOptions `` | — | — |
| `` TargetLOD `` | `` FGeometryScriptMeshWriteLOD `` | — | — |
| `` Outcome `` | `` EGeometryScriptOutcomePins `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_StaticMeshFunctions:CopyMeshToSkeletalMesh ``

## `` GeometryScriptLibrary_StaticMeshFunctions:CopyMeshToStaticMesh ``

Обновляет ресурс статичной сетки новой геометрией, преобразованной из динамической сетки.

@param bUseSectionMaterials Считать идентификаторы материалов динамической сетки индексами секций в целевой статической сетке или нет. Должно совпадать со значением, переданным в CopyMeshFromStaticMesh. Никак не влияет при замене материалов ресурсов.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromDynamicMesh `` | `` UDynamicMesh* `` | — | — |
| `` ToStaticMeshAsset `` | `` UStaticMesh* `` | — | — |
| `` Options `` | `` FGeometryScriptCopyMeshToAssetOptions `` | — | — |
| `` TargetLOD `` | `` FGeometryScriptMeshWriteLOD `` | — | — |
| `` Outcome `` | `` EGeometryScriptOutcomePins `` | out | — |
| `` bUseSectionMaterials `` | `` bool `` | — | `` true `` |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_StaticMeshFunctions:CopyMeshToStaticMesh ``

## `` GeometryScriptLibrary_StaticMeshFunctions:CopyMorphTargetToSkeletalMesh ``

Добавить динамический целевой объект морфинга в ресурс скелетной сетки.

@param FromMorphTarget Динамическая сетка, представляющая геометрию целевого объекта морфинга
@param ToSkeletalMeshAsset Ресурс, в который мы записываем целевой объект морфинга
@param MorphTargetName Название целевого объекта морфинга в том виде, как оно появится в интерфейсе

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromMorphTarget `` | `` UDynamicMesh* `` | — | — |
| `` ToSkeletalMeshAsset `` | `` USkeletalMesh* `` | — | — |
| `` MorphTargetName `` | `` FName `` | — | — |
| `` Options `` | `` FGeometryScriptCopyMorphTargetToAssetOptions `` | — | — |
| `` TargetLOD `` | `` FGeometryScriptMeshWriteLOD `` | — | — |
| `` Outcome `` | `` EGeometryScriptOutcomePins `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_StaticMeshFunctions:CopyMorphTargetToSkeletalMesh ``

## `` GeometryScriptLibrary_StaticMeshFunctions:CopySkinWeightProfileToSkeletalMesh ``

Добавить профиль веса оболочки динамической сетки в ресурс скелетной сетки.

@param FromDynamicMesh Динамическая сетка, представляющая геометрию целевого объекта морфинга
@param ToSkeletalMeshAsset Ресурс, в который мы записываем целевой объект морфинга
@param TargetProfileName Название профиля веса оболочки в том виде, как оно появится в интерфейсе. Оставить пустым для профиля по умолчанию.
@param SourceProfileName Название профиля веса оболочки, из которого выполняется копирование. Оставить пустым для профиля по умолчанию.

Результат — `` UDynamicMesh* ``.

Категория — GeometryScript|SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromDynamicMesh `` | `` UDynamicMesh* `` | — | — |
| `` ToSkeletalMeshAsset `` | `` USkeletalMesh* `` | — | — |
| `` TargetProfileName `` | `` FName `` | — | — |
| `` SourceProfileName `` | `` FName `` | — | — |
| `` Options `` | `` FGeometryScriptCopySkinWeightProfileToAssetOptions `` | — | — |
| `` TargetLOD `` | `` FGeometryScriptMeshWriteLOD `` | — | — |
| `` Outcome `` | `` EGeometryScriptOutcomePins `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_StaticMeshFunctions:CopySkinWeightProfileToSkeletalMesh ``

## `` GeometryScriptLibrary_StaticMeshFunctions:GetLODMaterialListFromSkeletalMesh ``

Извлекает список материалов и соответствующие индексы материала из указанного уровня детализации ресурса скелетной сетки.
Если для создания динамической сетки использовалась операция копирования сетки в скелетную сетку, возвращённый список материалов можно передать напрямую в компонент динамической сетки.

@param MaterialIndex Этот возвращённый массив имеет тот же размер, что и MaterialList, и каждое значение представляет собой индекс этого материала в списке материалов StaticMesh
@param MaterialSlotNames Этот возвращённый массив имеет тот же размер, что и MaterialList, и каждое значение представляет собой название ячейки этого материала в списке материалов скелетной сетки

Обратите внимание, что индекс уровня детализации в RequestedLOD будет неявно ограничен доступным количеством уровней детализации

Результат — `` void ``.

Категория — GeometryScript|SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromSkeletalMeshAsset `` | `` USkeletalMesh* `` | — | — |
| `` RequestedLOD `` | `` FGeometryScriptMeshReadLOD `` | — | — |
| `` MaterialList `` | `` TArray<UMaterialInterface*> `` | out | — |
| `` MaterialIndex `` | `` TArray<int32> `` | out | — |
| `` MaterialSlotNames `` | `` TArray<FName> `` | out | — |
| `` Outcome `` | `` EGeometryScriptOutcomePins `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_StaticMeshFunctions:GetLODMaterialListFromSkeletalMesh ``

## `` GeometryScriptLibrary_StaticMeshFunctions:GetMaterialListFromSkeletalMesh ``

Получить материалы ресурса из ресурса скелетной сетки.
Примечание. Вместо этого для материалов с определённым уровней детализации следует использовать GetLODMaterialListFromSkeletalMesh.

Результат — `` void ``.

Категория — GeometryScript|SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromSkeletalMeshAsset `` | `` USkeletalMesh* `` | const | — |
| `` MaterialList `` | `` TArray<UMaterialInterface*> `` | out | — |
| `` MaterialSlotNames `` | `` TArray<FName> `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_StaticMeshFunctions:GetMaterialListFromSkeletalMesh ``

## `` GeometryScriptLibrary_StaticMeshFunctions:GetMaterialListFromStaticMesh ``

Получить материалы ресурса из ресурса статичной сетки. Они будут соответствовать материалу DynamicMesh, если CopyMeshFromStaticMesh
был использован для создания DynamicMesh с bUseSectionMaterials=false

Результат — `` void ``.

Категория — GeometryScript|StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromStaticMeshAsset `` | `` UStaticMesh* `` | const | — |
| `` MaterialList `` | `` TArray<UMaterialInterface*> `` | out | — |
| `` MaterialSlotNames `` | `` TArray<FName> `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_StaticMeshFunctions:GetMaterialListFromStaticMesh ``

## `` GeometryScriptLibrary_StaticMeshFunctions:GetNumStaticMeshLODsOfType ``

Определить количество доступных уровней детализации запрошенного LODType в ресурсе статичной сетки

Результат — `` int32 ``.

Категория — GeometryScript|StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMeshAsset `` | `` UStaticMesh* `` | — | — |
| `` LODType `` | `` EGeometryScriptLODType `` | — | `` SourceModel `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_StaticMeshFunctions:GetNumStaticMeshLODsOfType ``

## `` GeometryScriptLibrary_StaticMeshFunctions:GetSectionMaterialListFromStaticMesh ``

Извлекает список материалов и соответствующие индексы материала из указанного уровня детализации ресурса статичной сетки.
Список материалов сортируется по секциям, поэтому если CopyMeshToStaticMesh был использован для создания DynamicMesh с bUseSectionMaterials=true, то
возвращаемый список материалов будет соответствовать идентификаторам MaterialID в этом DynamicMesh (поскольку каждая секция статичной сетки становится идентификатором материала в заданном порядке).
Поэтому возвращённый MaterialList можно передать непосредственно в (например) DynamicMeshComponent.

@param MaterialIndex Этот возвращённый массив имеет тот же размер, что и MaterialList, и каждое значение представляет собой индекс этого материала в списке материалов StaticMesh
@param MaterialSlotNames Этот возвращённый массив имеет тот же размер, что и MaterialList, и каждое значение представляет собой название ячейки этого материала в списке материалов StaticMesh

Обратите внимание, что индекс уровня детализации в RequestedLOD будет неявно ограничен доступным количеством уровней детализации (SourceModel или RenderData)

Результат — `` void ``.

Категория — GeometryScript|StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromStaticMeshAsset `` | `` UStaticMesh* `` | — | — |
| `` RequestedLOD `` | `` FGeometryScriptMeshReadLOD `` | — | — |
| `` MaterialList `` | `` TArray<UMaterialInterface*> `` | out | — |
| `` MaterialIndex `` | `` TArray<int32> `` | out | — |
| `` MaterialSlotNames `` | `` TArray<FName> `` | out | — |
| `` Outcome `` | `` EGeometryScriptOutcomePins `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_StaticMeshFunctions:GetSectionMaterialListFromStaticMesh ``

## `` GeometryScriptLibrary_TextureMapFunctions:SampleTexture2DAtUVPositions ``

Берёт образец данной TextureMap из списка положений UV-развёртки и возвращает цвет в каждом положении в выводе ColorList.

Результат — `` void ``.

Категория — GeometryScript|TextureUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UVList `` | `` FGeometryScriptUVList `` | — | — |
| `` Texture `` | `` UTexture2D* `` | — | — |
| `` SampleOptions `` | `` FGeometryScriptSampleTextureOptions `` | — | — |
| `` ColorList `` | `` FGeometryScriptColorList `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_TextureMapFunctions:SampleTexture2DAtUVPositions ``

## `` GeometryScriptLibrary_TextureMapFunctions:SampleTextureRenderTarget2DAtUVPositions ``

Взять образец данной TextureMap из списка положений UV-развёртки и вернуть цвет в каждом положении в выводе ColorList.
Эта функция извлекает данные графического процессора перед выборкой, поэтому в зависимости от приложения она может быть неэффективной и медленной!

Результат — `` void ``.

Категория — GeometryScript|TextureUtils.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UVList `` | `` FGeometryScriptUVList `` | — | — |
| `` Texture `` | `` UTextureRenderTarget2D* `` | — | — |
| `` SampleOptions `` | `` FGeometryScriptSampleTextureOptions `` | — | — |
| `` ColorList `` | `` FGeometryScriptColorList `` | out | — |
| `` Debug `` | `` UGeometryScriptDebug* `` | — | `` None `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_TextureMapFunctions:SampleTextureRenderTarget2DAtUVPositions ``

## `` GeometryScriptLibrary_TransformFunctions:GetTransformAxisPlane ``

Получить плоскость в месте преобразования с нормалью плоскости, выровненной по направлению оси X/Y/Z в преобразовании,
т. е. вектору направления по итогам преобразования одиночных векторов направления (1,0,0) / и т. д.

Результат — `` FPlane ``.

Категория — GeometryScript|Shapes|Transform.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Transform `` | `` FTransform `` | — | — |
| `` Axis `` | `` EGeometryScriptAxis `` | — | `` X `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_TransformFunctions:GetTransformAxisPlane ``

## `` GeometryScriptLibrary_TransformFunctions:GetTransformAxisRay ``

Получить луч в месте преобразования, выровненный по направлению оси X/Y/Z в преобразовании,
т. е. вектору направления по итогам преобразования одиночных векторов направления (1,0,0) / и т. д.

Результат — `` FRay ``.

Категория — GeometryScript|Shapes|Transform.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Transform `` | `` FTransform `` | — | — |
| `` Axis `` | `` EGeometryScriptAxis `` | — | `` X `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_TransformFunctions:GetTransformAxisRay ``

## `` GeometryScriptLibrary_TransformFunctions:GetTransformAxisVector ``

Получить вектор для направления оси X/Y/Z в преобразовании, т. е.
вектор, полученный в результате преобразования одиночных векторов направления (1,0,0) / и т. д.

Результат — `` FVector ``.

Категория — GeometryScript|Shapes|Transform.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Transform `` | `` FTransform `` | — | — |
| `` Axis `` | `` EGeometryScriptAxis `` | — | `` X `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_TransformFunctions:GetTransformAxisVector ``

## `` GeometryScriptLibrary_TransformFunctions:MakeTransformFromAxes ``

Создать преобразование в заданном местоположении, для которого вектор ZAxis будет соответствовать оси Z
преобразования, а оси X или Y будут ориентированы по вектору касательной с учётом
параметра bTangentIsX.

Результат — `` FTransform ``.

Категория — GeometryScript|Shapes|Transform.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Location `` | `` FVector `` | — | — |
| `` ZAxis `` | `` FVector `` | — | — |
| `` TangentAxis `` | `` FVector `` | — | — |
| `` bTangentIsX `` | `` bool `` | — | `` true `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_TransformFunctions:MakeTransformFromAxes ``

## `` GeometryScriptLibrary_TransformFunctions:MakeTransformFromZAxis ``

Создать преобразование в заданном местоположении, для которого вектор ZAxis будет соответствовать оси Z преобразования.

Результат — `` FTransform ``.

Категория — GeometryScript|Shapes|Transform.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Location `` | `` FVector `` | — | — |
| `` ZAxis `` | `` FVector `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_TransformFunctions:MakeTransformFromZAxis ``

## `` GeometryScriptLibrary_VectorMathFunctions:ConstantScalarMultiply ``

Возвращает список скаляров той же длины, что и входной список скаляров, с элементами, вычисленными как (Constant * A), где A — соответствующий элемент входного списка.

Результат — `` FGeometryScriptScalarList ``.

Категория — GeometryScript|Math|VectorMath.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Constant `` | `` double `` | — | — |
| `` ScalarList `` | `` FGeometryScriptScalarList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_VectorMathFunctions:ConstantScalarMultiply ``

## `` GeometryScriptLibrary_VectorMathFunctions:ConstantScalarMultiplyInPlace ``

Вычислить (константа * A) для каждого элемента в списке скаляров и сохранить результат в исходном списке скаляров.

Результат — `` void ``.

Категория — GeometryScript|Math|VectorMath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Constant `` | `` double `` | — | — |
| `` ScalarList `` | `` FGeometryScriptScalarList `` | out, reference | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_VectorMathFunctions:ConstantScalarMultiplyInPlace ``

## `` GeometryScriptLibrary_VectorMathFunctions:ConstantVectorMultiply ``

Вычислить значение (константа * вектор) для каждого элемента в VectorList и вернуть в новый список

Результат — `` FGeometryScriptVectorList ``.

Категория — GeometryScript|Math|VectorMath.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Constant `` | `` double `` | — | — |
| `` VectorList `` | `` FGeometryScriptVectorList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_VectorMathFunctions:ConstantVectorMultiply ``

## `` GeometryScriptLibrary_VectorMathFunctions:ConstantVectorMultiplyInPlace ``

Вычислить значение (константа * вектор) для каждого элемента в VectorList и сохранить в VectorList

Результат — `` void ``.

Категория — GeometryScript|Math|VectorMath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Constant `` | `` double `` | — | — |
| `` VectorList `` | `` FGeometryScriptVectorList `` | out, reference | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_VectorMathFunctions:ConstantVectorMultiplyInPlace ``

## `` GeometryScriptLibrary_VectorMathFunctions:ScalarBlend ``

Вычислить (ConstantA * A) + (ConstantB * B) для каждой пары значений в ScalarListA и ScalarListB и вернуть в новом ScalarList.
По умолчанию (константы = 1) происходит простое сложение двух значений. Установить ConstantB = –1, чтобы вычесть B из A.
Также можно использовать для линейной интерполяции, установив ConstantB = (1-ConstantA)

Результат — `` FGeometryScriptScalarList ``.

Категория — GeometryScript|VectorMath.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ScalarListA `` | `` FGeometryScriptScalarList `` | — | — |
| `` ScalarListB `` | `` FGeometryScriptScalarList `` | — | — |
| `` ConstantA `` | `` double `` | — | `` 1.000000 `` |
| `` ConstantB `` | `` double `` | — | `` 1.000000 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_VectorMathFunctions:ScalarBlend ``

## `` GeometryScriptLibrary_VectorMathFunctions:ScalarBlendInPlace ``

Вычислить (ConstantA * A) + (ConstantB * B) для каждой пары значений в ScalarListA и ScalarListB и вернуть в ScalarListB.
По умолчанию (константы = 1) происходит простое сложение двух значений. Установить ConstantB = –1, чтобы вычесть B из A.
Также можно использовать для линейной интерполяции, установив ConstantB = (1-ConstantA)

Результат — `` void ``.

Категория — GeometryScript|Math|VectorMath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ScalarListA `` | `` FGeometryScriptScalarList `` | — | — |
| `` ScalarListB `` | `` FGeometryScriptScalarList `` | out, reference | — |
| `` ConstantA `` | `` double `` | — | `` 1.000000 `` |
| `` ConstantB `` | `` double `` | — | `` 1.000000 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_VectorMathFunctions:ScalarBlendInPlace ``

## `` GeometryScriptLibrary_VectorMathFunctions:ScalarInvert ``

Вычислить (числитель / скаляр) для каждого элемента ScalarList и вернуть в новом ScalarList.
Если Abs(Scalar) < Epsilon, установить значение SetOnFailure.

Результат — `` FGeometryScriptScalarList ``.

Категория — GeometryScript|Math|VectorMath.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ScalarList `` | `` FGeometryScriptScalarList `` | — | — |
| `` Numerator `` | `` double `` | — | `` 1.000000 `` |
| `` SetOnFailure `` | `` double `` | — | `` 0.000000 `` |
| `` Epsilon `` | `` double `` | — | `` 0.000000 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_VectorMathFunctions:ScalarInvert ``

## `` GeometryScriptLibrary_VectorMathFunctions:ScalarInvertInPlace ``

Вычислить (числитель / скаляр) для каждого элемента ScalarList и вернуть во входном ScalarList
Если Abs(Scalar) < Epsilon, установить значение SetOnFailure.

Результат — `` void ``.

Категория — GeometryScript|Math|VectorMath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ScalarList `` | `` FGeometryScriptScalarList `` | out, reference | — |
| `` Numerator `` | `` double `` | — | `` 1.000000 `` |
| `` SetOnFailure `` | `` double `` | — | `` 0.000000 `` |
| `` Epsilon `` | `` double `` | — | `` 0.000000 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_VectorMathFunctions:ScalarInvertInPlace ``

## `` GeometryScriptLibrary_VectorMathFunctions:ScalarMultiply ``

Возвращает список скаляров, сконструированный так, что каждый элемент — это произведение (ConstantMultiplier * A * B),
где A и B — соответствующие элементы из списка ScalarListA и ScalarListB соответственно.
Если ScalarListA и ScalarListB имеют разную длину, операция не будет выполнена, и будет возвращён пустой ScalarList.

Результат — `` FGeometryScriptScalarList ``.

Категория — GeometryScript|Math|VectorMath.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ScalarListA `` | `` FGeometryScriptScalarList `` | — | — |
| `` ScalarListB `` | `` FGeometryScriptScalarList `` | — | — |
| `` ConstantMultiplier `` | `` double `` | — | `` 1.000000 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_VectorMathFunctions:ScalarMultiply ``

## `` GeometryScriptLibrary_VectorMathFunctions:ScalarMultiplyInPlace ``

Вычислить значение (ConstantMultiplier * A * B), где A и B — соответствующие элементы из списка ScalarListA и ScalarListB соответственно, и сохранить результат
в ScalarListA.
Если ScalarListA и ScalarListB имеют разную длину, вычисление будет пропущено.

Результат — `` void ``.

Категория — GeometryScript|Math|VectorMath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ScalarListA `` | `` FGeometryScriptScalarList `` | — | — |
| `` ScalarListB `` | `` FGeometryScriptScalarList `` | out, reference | — |
| `` ConstantMultiplier `` | `` double `` | — | `` 1.000000 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_VectorMathFunctions:ScalarMultiplyInPlace ``

## `` GeometryScriptLibrary_VectorMathFunctions:ScalarVectorMultiply ``

Вычислить (ScalarMultiplier * Scalar * Vector) для каждой пары скаляр/вектор в двух входных списках и вернуть в новом VectorList.

Результат — `` FGeometryScriptVectorList ``.

Категория — GeometryScript|Math|VectorMath.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ScalarList `` | `` FGeometryScriptScalarList `` | — | — |
| `` VectorList `` | `` FGeometryScriptVectorList `` | — | — |
| `` ScalarMultiplier `` | `` double `` | — | `` 1.000000 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_VectorMathFunctions:ScalarVectorMultiply ``

## `` GeometryScriptLibrary_VectorMathFunctions:ScalarVectorMultiplyInPlace ``

Вычислить (ScalarMultiplier * Scalar * Vector) для каждой пары скаляр/вектор в двух входных списках и сохранить во входном VectorList

Результат — `` void ``.

Категория — GeometryScript|Math|VectorMath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ScalarList `` | `` FGeometryScriptScalarList `` | — | — |
| `` VectorList `` | `` FGeometryScriptVectorList `` | out, reference | — |
| `` ScalarMultiplier `` | `` double `` | — | `` 1.000000 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_VectorMathFunctions:ScalarVectorMultiplyInPlace ``

## `` GeometryScriptLibrary_VectorMathFunctions:VectorBlend ``

Вычислить (ConstantA * A) + (ConstantB * B) для каждой пары векторов в VectorListA и VectorListB и вернуть в новом VectorList.
По умолчанию (константы = 1) происходит простое сложение двух векторов. Установить ConstantB = –1, чтобы вычесть B из A.
Также можно использовать для линейной интерполяции, установив ConstantB = (1-ConstantA)

Результат — `` FGeometryScriptVectorList ``.

Категория — GeometryScript|Math|VectorMath.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorListA `` | `` FGeometryScriptVectorList `` | — | — |
| `` VectorListB `` | `` FGeometryScriptVectorList `` | — | — |
| `` ConstantA `` | `` double `` | — | `` 1.000000 `` |
| `` ConstantB `` | `` double `` | — | `` 1.000000 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_VectorMathFunctions:VectorBlend ``

## `` GeometryScriptLibrary_VectorMathFunctions:VectorBlendInPlace ``

Вычислить (ConstantA * A) + (ConstantB * B) для каждой пары векторов в VectorListA и VectorListB и сохранить в VectorListB
По умолчанию (константы = 1) происходит простое сложение двух векторов. Установить ConstantB = –1, чтобы вычесть B из A.
Также можно использовать для линейной интерполяции, установив ConstantB = (1-ConstantA)

Результат — `` void ``.

Категория — GeometryScript|Math|VectorMath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorListA `` | `` FGeometryScriptVectorList `` | — | — |
| `` VectorListB `` | `` FGeometryScriptVectorList `` | out, reference | — |
| `` ConstantA `` | `` double `` | — | `` 1.000000 `` |
| `` ConstantB `` | `` double `` | — | `` 1.000000 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_VectorMathFunctions:VectorBlendInPlace ``

## `` GeometryScriptLibrary_VectorMathFunctions:VectorCross ``

Вычислить векторное произведение для каждой пары векторов в VectorListA и VectorListB и вернуть в новом VectorList

Результат — `` FGeometryScriptVectorList ``.

Категория — GeometryScript|Math|VectorMath.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorListA `` | `` FGeometryScriptVectorList `` | — | — |
| `` VectorListB `` | `` FGeometryScriptVectorList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_VectorMathFunctions:VectorCross ``

## `` GeometryScriptLibrary_VectorMathFunctions:VectorDot ``

Вычислить скалярное произведение для каждой пары векторов в VectorListA и VectorListB и вернуть в новом ScalarList

Результат — `` FGeometryScriptScalarList ``.

Категория — GeometryScript|Math|VectorMath.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorListA `` | `` FGeometryScriptVectorList `` | — | — |
| `` VectorListB `` | `` FGeometryScriptVectorList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_VectorMathFunctions:VectorDot ``

## `` GeometryScriptLibrary_VectorMathFunctions:VectorInverseTransformInPlace ``

Выполнить обратное преобразование каждого вектора в VectorList и сохранить в VectorList.
@param bAsPosition Обрабатывать входные данные как позиции или как векторы (если как векторы, то составляющая "Перенос" в "Преобразовании" будет игнорироваться)

Результат — `` void ``.

Категория — GeometryScript|Math|VectorMath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorList `` | `` FGeometryScriptVectorList `` | out, reference | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` bAsPosition `` | `` bool `` | — | `` true `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_VectorMathFunctions:VectorInverseTransformInPlace ``

## `` GeometryScriptLibrary_VectorMathFunctions:VectorLength ``

Вычислить длину/величину каждого вектора в VectorListA и вернуть в новом ScalarList.
SquaredLength можно вычислить с помощью VectorDot(A, A).

Результат — `` FGeometryScriptScalarList ``.

Категория — GeometryScript|Math|VectorMath.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorList `` | `` FGeometryScriptVectorList `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_VectorMathFunctions:VectorLength ``

## `` GeometryScriptLibrary_VectorMathFunctions:VectorNormalizeInPlace ``

Нормализовать каждый вектор в VectorList и сохранить в VectorList.
Если вектор вырожден, установить нормаль в вектор SetOnFailure.

Результат — `` void ``.

Категория — GeometryScript|Math|VectorMath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorList `` | `` FGeometryScriptVectorList `` | out, reference | — |
| `` SetOnFailure `` | `` FVector `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_VectorMathFunctions:VectorNormalizeInPlace ``

## `` GeometryScriptLibrary_VectorMathFunctions:VectorPlaneProjectInPlace ``

Проецировать каждый вектор из VectorList на заданную плоскость и сохранить в VectorList.

Результат — `` void ``.

Категория — GeometryScript|Math|VectorMath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorList `` | `` FGeometryScriptVectorList `` | out, reference | — |
| `` Plane `` | `` FPlane `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_VectorMathFunctions:VectorPlaneProjectInPlace ``

## `` GeometryScriptLibrary_VectorMathFunctions:VectorToScalar ``

Преобразовывать в скаляр каждый вектор, содержащийся в VectorList, по формуле (ConstantX*Vector.X + ConstantY*Vector.Y + ConstantZ*Vector.Z) и вернуть результат в новом списке ScalarList.
Эту функцию можно использовать для извлечения значений X/Y/Z из вектора или других покомпонентных математических вычислений

Результат — `` FGeometryScriptScalarList ``.

Категория — GeometryScript|Math|VectorMath.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorList `` | `` FGeometryScriptVectorList `` | — | — |
| `` ConstantX `` | `` double `` | — | `` 1.000000 `` |
| `` ConstantY `` | `` double `` | — | `` 0.000000 `` |
| `` ConstantZ `` | `` double `` | — | `` 0.000000 `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_VectorMathFunctions:VectorToScalar ``

## `` GeometryScriptLibrary_VectorMathFunctions:VectorTransformInPlace ``

Преобразовать каждый вектор в VectorList и сохранить в VectorList.
@param bAsPosition Обрабатывать входные данные как позиции или как векторы (если как векторы, то составляющая "Перенос" в "Преобразовании" будет игнорироваться)

Результат — `` void ``.

Категория — GeometryScript|Math|VectorMath.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorList `` | `` FGeometryScriptVectorList `` | out, reference | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` bAsPosition `` | `` bool `` | — | `` true `` |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_VectorMathFunctions:VectorTransformInPlace ``

## `` GeometryScriptLibrary_VolumeTextureBakeFunctions:BakeSignedDistanceToVolumeTexture ``

Записать поле расстояний в заданную текстуру существующей области.

Результат — `` bool ``.

Категория — GeometryScript|VolumeBake.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` UDynamicMesh* `` | const | — |
| `` VolumeTexture `` | `` UVolumeTexture* `` | — | — |
| `` DistanceSettings `` | `` FComputeDistanceFieldSettings `` | — | — |
| `` TextureSettings `` | `` FDistanceFieldToTextureSettings `` | — | — |

`` /Script/GeometryScriptingCore.GeometryScriptLibrary_VolumeTextureBakeFunctions:BakeSignedDistanceToVolumeTexture ``

