# ProceduralMeshComponent

[Все модули](README.md)

## `` KismetProceduralMeshLibrary:CalculateTangentsForMesh ``

Автоматически генерировать нормали и векторы касательных для сетки
UV-развёртки необходимы для корректного генерирования касательных.

Результат — `` void ``.

Категория — Components|ProceduralMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Vertices `` | `` TArray<FVector> `` | out, reference, const | — |
| `` Triangles `` | `` TArray<int32> `` | out, reference, const | — |
| `` UVs `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` Normals `` | `` TArray<FVector> `` | out | — |
| `` Tangents `` | `` TArray<FProcMeshTangent> `` | out | — |

`` /Script/ProceduralMeshComponent.KismetProceduralMeshLibrary:CalculateTangentsForMesh ``

## `` KismetProceduralMeshLibrary:ConvertQuadToTriangles ``

Добавить квадрат, заданный четырьмя индексами, к буферу индексов треугольника в виде двух треугольников.

Результат — `` void ``.

Категория — Components|ProceduralMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Triangles `` | `` TArray<int32> `` | out, reference | — |
| `` Vert0 `` | `` int32 `` | — | — |
| `` Vert1 `` | `` int32 `` | — | — |
| `` Vert2 `` | `` int32 `` | — | — |
| `` Vert3 `` | `` int32 `` | — | — |

`` /Script/ProceduralMeshComponent.KismetProceduralMeshLibrary:ConvertQuadToTriangles ``

## `` KismetProceduralMeshLibrary:CopyProceduralMeshFromStaticMeshComponent ``

Копировать материалы из StaticMeshComponent в ProceduralMeshComponent.

Результат — `` void ``.

Категория — Components|ProceduralMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMeshComponent `` | `` UStaticMeshComponent* `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` ProcMeshComponent `` | `` UProceduralMeshComponent* `` | — | — |
| `` bCreateCollision `` | `` bool `` | — | — |

`` /Script/ProceduralMeshComponent.KismetProceduralMeshLibrary:CopyProceduralMeshFromStaticMeshComponent ``

## `` KismetProceduralMeshLibrary:CreateGridMeshSplit ``

Сгенерировать буфер вершин, буфер индексов и UV-развёртки для сетки решётки, где каждый квадрат разделён на части. Для UV0 используются стандартные развёртки от 0 до 1, а для UV1 — развёртки с точечной выборкой по центру текселя.
@param  NumX                    Количество вершин в направлении оси X (должно быть >= 2)
@param  NumY                    Количество вершин в направлении оси Y (должно быть >= 2)
@out    Triangles               Выходной буфер индексов
@out    Vertices                Выходной буфер вершин
@out    UVs                             Выходные UV-развёртки
@out    UV1s                    Выходные UV1-развёртки
@param  GridSpacing             Размер каждого квадрата в единицах мира

Результат — `` void ``.

Категория — Components|ProceduralMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NumX `` | `` int32 `` | — | — |
| `` NumY `` | `` int32 `` | — | — |
| `` Triangles `` | `` TArray<int32> `` | out | — |
| `` Vertices `` | `` TArray<FVector> `` | out | — |
| `` UVs `` | `` TArray<FVector2D> `` | out | — |
| `` UV1s `` | `` TArray<FVector2D> `` | out | — |
| `` GridSpacing `` | `` float `` | — | `` 16.000000 `` |

`` /Script/ProceduralMeshComponent.KismetProceduralMeshLibrary:CreateGridMeshSplit ``

## `` KismetProceduralMeshLibrary:CreateGridMeshTriangles ``

Сгенерировать буфер индексов для решётки из квадратов.
@param  NumX                    Количество вершин в направлении оси X (должно быть >= 2)
@param  NumY                    Количество вершин в направлении оси Y (должно быть >= 2)
@param  bWinding                Инвертирует направление индексов для каждого квадрата
@out    Triangles               Выходной буфер индексов

Результат — `` void ``.

Категория — Components|ProceduralMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NumX `` | `` int32 `` | — | — |
| `` NumY `` | `` int32 `` | — | — |
| `` bWinding `` | `` bool `` | — | — |
| `` Triangles `` | `` TArray<int32> `` | out | — |

`` /Script/ProceduralMeshComponent.KismetProceduralMeshLibrary:CreateGridMeshTriangles ``

## `` KismetProceduralMeshLibrary:CreateGridMeshWelded ``

Сгенерировать буфер вершин, буфер индексов и UV-развёртки для мозаичной сетки решётки.
@param  NumX                    Количество вершин в направлении оси X (должно быть >= 2)
@param  NumY                    Количество вершин в направлении оси Y (должно быть >= 2)
@out    Triangles               Выходной буфер индексов
@out    Vertices                Выходной буфер вершин
@out    UVs                             Выходные UV-развёртки
@param  GridSpacing             Размер каждого квадрата в единицах мира

Результат — `` void ``.

Категория — Components|ProceduralMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NumX `` | `` int32 `` | — | — |
| `` NumY `` | `` int32 `` | — | — |
| `` Triangles `` | `` TArray<int32> `` | out | — |
| `` Vertices `` | `` TArray<FVector> `` | out | — |
| `` UVs `` | `` TArray<FVector2D> `` | out | — |
| `` GridSpacing `` | `` float `` | — | `` 16.000000 `` |

`` /Script/ProceduralMeshComponent.KismetProceduralMeshLibrary:CreateGridMeshWelded ``

## `` KismetProceduralMeshLibrary:GenerateBoxMesh ``

Сгенерировать буфер вершин и индексов для простого прямоугольника по заданным размерам. Также для каждой вершины генерируются нормали, развёртки и касательные.

Результат — `` void ``.

Категория — Components|ProceduralMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoxRadius `` | `` FVector `` | — | — |
| `` Vertices `` | `` TArray<FVector> `` | out | — |
| `` Triangles `` | `` TArray<int32> `` | out | — |
| `` Normals `` | `` TArray<FVector> `` | out | — |
| `` UVs `` | `` TArray<FVector2D> `` | out | — |
| `` Tangents `` | `` TArray<FProcMeshTangent> `` | out | — |

`` /Script/ProceduralMeshComponent.KismetProceduralMeshLibrary:GenerateBoxMesh ``

## `` KismetProceduralMeshLibrary:GetSectionFromProceduralMesh ``

Извлекает данные геометрии из ProceduralMeshComponent.

Результат — `` void ``.

Категория — Components|ProceduralMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InProcMesh `` | `` UProceduralMeshComponent* `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |
| `` Vertices `` | `` TArray<FVector> `` | out | — |
| `` Triangles `` | `` TArray<int32> `` | out | — |
| `` Normals `` | `` TArray<FVector> `` | out | — |
| `` UVs `` | `` TArray<FVector2D> `` | out | — |
| `` Tangents `` | `` TArray<FProcMeshTangent> `` | out | — |

`` /Script/ProceduralMeshComponent.KismetProceduralMeshLibrary:GetSectionFromProceduralMesh ``

## `` KismetProceduralMeshLibrary:GetSectionFromStaticMesh ``

Извлекает данные геометрии из ресурса StaticMesh.

Результат — `` void ``.

Категория — Components|ProceduralMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMesh `` | `` UStaticMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |
| `` Vertices `` | `` TArray<FVector> `` | out | — |
| `` Triangles `` | `` TArray<int32> `` | out | — |
| `` Normals `` | `` TArray<FVector> `` | out | — |
| `` UVs `` | `` TArray<FVector2D> `` | out | — |
| `` Tangents `` | `` TArray<FProcMeshTangent> `` | out | — |

`` /Script/ProceduralMeshComponent.KismetProceduralMeshLibrary:GetSectionFromStaticMesh ``

## `` KismetProceduralMeshLibrary:SliceProceduralMesh ``

Разрезать ProceduralMeshComponent (включая простую коллизию искривлённых поверхностей) с использованием плоскости. Опционально создать геометрию \'верхней точки\'.
@param  InProcMesh                              Компонент ProceduralMeshComponent для разрезания.
@param  PlanePosition                   Точка на плоскости, используемой для разрезания (в пространстве мира).
@param  PlaneNormal                             Нормаль к плоскости, используемой для разрезания. Геометрия на положительной стороне плоскости будет сохранена.
@param  bCreateOtherHalf                Если true, будет создан дополнительный компонент ProceduralMeshComponent (OutOtherHalfProcMesh) с использованием другой половины разрезанной геометрии.
@param  OutOtherHalfProcMesh    Если значение bCreateOtherHalf установлено, это вновь созданный компонент. У него будет тот же владелец, что и у предоставленного InProcMesh.
@param  CapOption                               Метод создания геометрии \'верхней точки\' на разрезающей плоскости
@param  CapMaterial                             Если для верхней точки создаётся новая секция, назначить этот материал этой секции

Результат — `` void ``.

Категория — Components|ProceduralMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InProcMesh `` | `` UProceduralMeshComponent* `` | — | — |
| `` PlanePosition `` | `` FVector `` | — | — |
| `` PlaneNormal `` | `` FVector `` | — | — |
| `` bCreateOtherHalf `` | `` bool `` | — | — |
| `` OutOtherHalfProcMesh `` | `` UProceduralMeshComponent* `` | out | — |
| `` CapOption `` | `` EProcMeshSliceCapOption `` | — | — |
| `` CapMaterial `` | `` UMaterialInterface* `` | — | — |

`` /Script/ProceduralMeshComponent.KismetProceduralMeshLibrary:SliceProceduralMesh ``

## `` ProceduralMeshComponent:AddCollisionConvexMesh ``

Добавить этому компоненту сложную форму для простой коллизии

Результат — `` void ``.

Категория — Components|ProceduralMesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ConvexVerts `` | `` TArray<FVector> `` | — | — |

`` /Script/ProceduralMeshComponent.ProceduralMeshComponent:AddCollisionConvexMesh ``

## `` ProceduralMeshComponent:ClearAllMeshSections ``

Очистить все секции сетки и сбросить до пустого состояния

Результат — `` void ``.

Категория — Components|ProceduralMesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ProceduralMeshComponent.ProceduralMeshComponent:ClearAllMeshSections ``

## `` ProceduralMeshComponent:ClearCollisionConvexMeshes ``

Удалить сетки коллизии из этого компонента

Результат — `` void ``.

Категория — Components|ProceduralMesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ProceduralMeshComponent.ProceduralMeshComponent:ClearCollisionConvexMeshes ``

## `` ProceduralMeshComponent:ClearMeshSection ``

Очистить секцию процедурной сетки. Другие секции не меняют индекс.

Результат — `` void ``.

Категория — Components|ProceduralMesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SectionIndex `` | `` int32 `` | — | — |

`` /Script/ProceduralMeshComponent.ProceduralMeshComponent:ClearMeshSection ``

## `` ProceduralMeshComponent:CreateMeshSection ``

Создать или заменить секцию для этого компонента процедурной сетки.
Эта функция более не поддерживается для схем Blueprint, поскольку использует неподдерживаемый тип "Цвет". Использовать новую функцию "Создать секцию сетки", которая вместо этого использует LinearColor.
@param  SectionIndex            Индекс секции, который необходимо создать или заменить.
@param  Vertices                        Буфер вершин всех их позиций, используемых для этой секции сетки.
@param  Triangles                       Буфер индекса, указывающий, какие вершины составляют каждый треугольник. Длина должна быть кратна 3.
@param  Normals                         Необязательный массив векторов нормалей для каждой вершины. Если предоставлено, должно быть той же длины, что и массив вершин.
@param  UV0                                     Необязательный массив координат текстур для каждой вершины. Если предоставлено, должно быть той же длины, что и массив вершин.
@param  VertexColors            Необязательный массив цветов для каждой вершины. Если предоставлено, должно быть той же длины, что и массив вершин.
@param  Tangents                        Необязательный массив векторов касательных для каждой вершины. Если предоставлено, должно быть той же длины, что и массив вершин.
@param  bCreateCollision        Указывает, следует ли создавать коллизию для этой секции. Это значительно увеличивает количество расходуемых ресурсов.

Результат — `` void ``.

Категория — Components|ProceduralMesh.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SectionIndex `` | `` int32 `` | — | — |
| `` Vertices `` | `` TArray<FVector> `` | out, reference, const | — |
| `` Triangles `` | `` TArray<int32> `` | out, reference, const | — |
| `` Normals `` | `` TArray<FVector> `` | out, reference, const | — |
| `` UV0 `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` VertexColors `` | `` TArray<FColor> `` | out, reference, const | — |
| `` Tangents `` | `` TArray<FProcMeshTangent> `` | out, reference, const | — |
| `` bCreateCollision `` | `` bool `` | — | — |

`` /Script/ProceduralMeshComponent.ProceduralMeshComponent:CreateMeshSection ``

## `` ProceduralMeshComponent:CreateMeshSection_LinearColor ``

Создать или заменить секцию для этого компонента процедурной сетки.
@param  SectionIndex            Индекс секции, которую необходимо создать или заменить.
@param  Vertices                        Буфер вершин всех их положений, используемых для этой секции сетки.
@param  Triangles                       Буфер индекса, указывающий, какие вершины составляют каждый треугольник. Длина должна быть кратна 3.
@param  Normals                         Необязательный массив векторов нормалей для каждой вершины. Если предоставлено, должно быть той же длины, что и массив вершин.
@param  UV0                                     Необязательный массив координат текстур для каждой вершины. Если предоставлено, должно быть той же длины, что и массив вершин.
@param  VertexColors            Необязательный массив цветов для каждой вершины. Если предоставлено, должно быть той же длины, что и массив вершин.
@param  Tangents                        Необязательный массив векторов касательных для каждой вершины. Если предоставлено, должно быть той же длины, что и массив вершин.
@param  bCreateCollision        Указывает необходимость создавать коллизию для этой секции. Это значительно увеличивает количество расходуемых ресурсов.
@param  bSRGBConversion         Выполнять преобразование sRGB при преобразовании FLinearColor в FColor

Результат — `` void ``.

Категория — Components|ProceduralMesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SectionIndex `` | `` int32 `` | — | — |
| `` Vertices `` | `` TArray<FVector> `` | out, reference, const | — |
| `` Triangles `` | `` TArray<int32> `` | out, reference, const | — |
| `` Normals `` | `` TArray<FVector> `` | out, reference, const | — |
| `` UV0 `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` UV1 `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` UV2 `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` UV3 `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` VertexColors `` | `` TArray<FLinearColor> `` | out, reference, const | — |
| `` Tangents `` | `` TArray<FProcMeshTangent> `` | out, reference, const | — |
| `` bCreateCollision `` | `` bool `` | — | — |
| `` bSRGBConversion `` | `` bool `` | — | `` false `` |

`` /Script/ProceduralMeshComponent.ProceduralMeshComponent:CreateMeshSection_LinearColor ``

## `` ProceduralMeshComponent:GetNumSections ``

Возвращает количество секций, созданных в данный момент для этого компонента

Результат — `` int32 ``.

Категория — Components|ProceduralMesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ProceduralMeshComponent.ProceduralMeshComponent:GetNumSections ``

## `` ProceduralMeshComponent:IsMeshSectionVisible ``

Возвращает значение, определяющее текущую видимость определённой секции

Результат — `` bool ``.

Категория — Components|ProceduralMesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SectionIndex `` | `` int32 `` | — | — |

`` /Script/ProceduralMeshComponent.ProceduralMeshComponent:IsMeshSectionVisible ``

## `` ProceduralMeshComponent:SetMeshSectionVisible ``

Управлять видимостью определённой секции

Результат — `` void ``.

Категория — Components|ProceduralMesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SectionIndex `` | `` int32 `` | — | — |
| `` bNewVisibility `` | `` bool `` | — | — |

`` /Script/ProceduralMeshComponent.ProceduralMeshComponent:SetMeshSectionVisible ``

## `` ProceduralMeshComponent:UpdateMeshSection ``

Обновляет секцию этого компонента процедурной сетки. Это быстрее, чем CreateMeshSection, но не позволяет менять топологию. Информация о коллизии также обновляется.
Эта функция более не поддерживается для схем Blueprint, поскольку использует неподдерживаемый тип \'Цвет\'. Использовать новую функцию \'Создать секцию сетки\', которая вместо этого использует LinearColor.
@param  Vertices                        Буфер вершин всех их положений, используемых для этой секции сетки.
@param  Normals                         Необязательный массив векторов нормалей для каждой вершины. Если предоставлено, должно быть той же длины, что и массив вершин.
@param  UV0                                     Необязательный массив координат текстур для каждой вершины. Если предоставлено, должно быть той же длины, что и массив вершин.
@param  VertexColors            Необязательный массив цветов для каждой вершины. Если предоставлено, должно быть той же длины, что и массив вершин.
@param  Tangents                        Необязательный массив векторов касательных для каждой вершины. Если предоставлено, должно быть той же длины, что и массив вершин.

Результат — `` void ``.

Категория — Components|ProceduralMesh.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SectionIndex `` | `` int32 `` | — | — |
| `` Vertices `` | `` TArray<FVector> `` | out, reference, const | — |
| `` Normals `` | `` TArray<FVector> `` | out, reference, const | — |
| `` UV0 `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` VertexColors `` | `` TArray<FColor> `` | out, reference, const | — |
| `` Tangents `` | `` TArray<FProcMeshTangent> `` | out, reference, const | — |

`` /Script/ProceduralMeshComponent.ProceduralMeshComponent:UpdateMeshSection ``

## `` ProceduralMeshComponent:UpdateMeshSection_LinearColor ``

Обновляет секцию этого компонента процедурной сетки. Это быстрее, чем CreateMeshSection, но не позволяет менять топологию. Информация о коллизии также обновляется.
@param  Vertices                        Буфер вершин всех их положений, используемых для этой секции сетки.
@param  Normals                         Необязательный массив векторов нормалей для каждой вершины. Если предоставлено, должно быть той же длины, что и массив вершин.
@param  UV0                                     Необязательный массив координат текстур для каждой вершины. Если предоставлено, должно быть той же длины, что и массив вершин.
@param  VertexColors            Необязательный массив цветов для каждой вершины. Если предоставлено, должно быть той же длины, что и массив вершин.
@param  Tangents                        Необязательный массив векторов касательных для каждой вершины. Если предоставлено, должно быть той же длины, что и массив вершин.
@param  bSRGBConversion         Выполнять преобразование sRGB при преобразовании FLinearColor в FColor

Результат — `` void ``.

Категория — Components|ProceduralMesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SectionIndex `` | `` int32 `` | — | — |
| `` Vertices `` | `` TArray<FVector> `` | out, reference, const | — |
| `` Normals `` | `` TArray<FVector> `` | out, reference, const | — |
| `` UV0 `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` UV1 `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` UV2 `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` UV3 `` | `` TArray<FVector2D> `` | out, reference, const | — |
| `` VertexColors `` | `` TArray<FLinearColor> `` | out, reference, const | — |
| `` Tangents `` | `` TArray<FProcMeshTangent> `` | out, reference, const | — |
| `` bSRGBConversion `` | `` bool `` | — | `` true `` |

`` /Script/ProceduralMeshComponent.ProceduralMeshComponent:UpdateMeshSection_LinearColor ``

