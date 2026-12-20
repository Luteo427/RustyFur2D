# StaticMeshEditor

[Все модули](README.md)

## `` StaticMeshEditorSubsystem:AddSimpleCollisions ``

То же самое, что и AddSimpleCollisionsWithNotification, но изменения применяются автоматически.

Результат — `` int32 ``.

Категория — Static Mesh Utilities.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` ShapeType `` | `` EScriptCollisionShapeType `` | const | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:AddSimpleCollisions ``

## `` StaticMeshEditorSubsystem:AddSimpleCollisionsWithNotification ``

Добавить простую коллизию к статичной сетке.
Этот метод повторяет то, что происходит при вызове пункта меню "Коллизия > Добавить […] Упрощённую коллизию" в редакторе сеток.
@param       StaticMesh                      Сетка для генерации простой коллизии.
@param       ShapeType                       Настройки для добавления простой коллизии к сетке.
@param       bApplyChanges           Указывает необходимость применять изменения.
@return Возвращает целое число, указывающее индекс новой созданной коллизии.
Отрицательное значение указывает на то, что добавление не удалось.

Результат — `` int32 ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` ShapeType `` | `` EScriptCollisionShapeType `` | const | — |
| `` bApplyChanges `` | `` bool `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:AddSimpleCollisionsWithNotification ``

## `` StaticMeshEditorSubsystem:AddUVChannel ``

Добавляет пустой UV-канал в конец существующих каналов на заданном уровне детализации StaticMesh.
@param       StaticMesh                      Статичная сетка, на которую добавляется UV-канал.
@param       LODIndex                        Индекс уровня детализации StaticMesh.
@return "true", если добавлен UV-канал.

Результат — `` bool ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:AddUVChannel ``

## `` StaticMeshEditorSubsystem:BulkSetConvexDecompositionCollisions ``

Аналогично SetConvexDecompositionCollisionsWithNotification, но изменения применяются автоматически.

Результат — `` bool ``.

Категория — Static Mesh Utilities.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMeshes `` | `` TArray<UStaticMesh*> `` | out, reference, const | — |
| `` HullCount `` | `` int32 `` | — | — |
| `` MaxHullVerts `` | `` int32 `` | — | — |
| `` HullPrecision `` | `` int32 `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:BulkSetConvexDecompositionCollisions ``

## `` StaticMeshEditorSubsystem:BulkSetConvexDecompositionCollisionsWithNotification ``

Вычислить коллизии сложных фигур для набора статичных сеток.
Любые существующие коллизии будут удалены из статичных сеток.
Этот метод повторяет то, что происходит при вызове пункта меню "Коллизия" > "Автоматическая коллизия сложных фигур" в редакторе сеток.
@param       StaticMeshes                    Набор статичных сеток, на которые добавляется коллизия сложных фигур.
@param       HullCount                               Максимальное количество частей сложной формы, которые будут созданы. Должно быть положительным.
@param       MaxHullVerts                    Максимальное количество вершин, разрешённое для любой созданной оболочки сложной формы.
@param       HullPrecision                   Количество вокселей, используемых при создании коллизия. Должно быть положительным.
@param       bApplyChanges                   Указывает, должны ли применяться изменения.
@return Логическое значение, указывающее, успешно ли выполнено добавление.

Результат — `` bool ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMeshes `` | `` TArray<UStaticMesh*> `` | out, reference, const | — |
| `` HullCount `` | `` int32 `` | — | — |
| `` MaxHullVerts `` | `` int32 `` | — | — |
| `` HullPrecision `` | `` int32 `` | — | — |
| `` bApplyChanges `` | `` bool `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:BulkSetConvexDecompositionCollisionsWithNotification ``

## `` StaticMeshEditorSubsystem:CreateProxyMeshActor ``

Создать актор упрощённой сетки, который может заменить набор акторов сетки.
@param   ActorsToMerge  Список акторов, для которых нужно построить прокси.
@param   MergeOptions
@param   OutMergedActor созданный актор, если запрошен
@return  Успешный результат создания прокси

Результат — `` bool ``.

Категория — Editor Scripting | Dataprep.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorsToMerge `` | `` TArray<AStaticMeshActor*> `` | out, reference, const | — |
| `` MergeOptions `` | `` FCreateProxyMeshActorOptions `` | out, reference, const | — |
| `` OutMergedActor `` | `` AStaticMeshActor* `` | out | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:CreateProxyMeshActor ``

## `` StaticMeshEditorSubsystem:EnableSectionAffectDistanceFieldLighting ``

Включает и выключает влияние секции сетки на освещение поля расстояний для конкретного уровня детализации.
@param       StaticMesh                                              Статичная сетка для включения и выключения секции, влияющей на освещение поля расстояний.
@param       bAffectDistanceFieldLighting    Влияет секция на освещение поля расстояния или нет.
@param       LODIndex                                                Индекс уровня детализации статичной сетки.
@param       SectionIndex                                    Индекс секции статичной сетки.

Результат — `` void ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` bAffectDistanceFieldLighting `` | `` bool `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:EnableSectionAffectDistanceFieldLighting ``

## `` StaticMeshEditorSubsystem:EnableSectionCastShadow ``

Включает/отключает отбрасывание тени фрагментом сетки для определённого уровня детализации.
@param       StaticMesh                      Статичная сетка для включения и выключения отбрасывания теней.
@param       bCastShadow                     Должна секция отбрасывать тень или нет.
@param       LODIndex                        Индекс уровня детализации статичной сетки.
@param       SectionIndex            Индекс секции статичной сетки.

Результат — `` void ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` bCastShadow `` | `` bool `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:EnableSectionCastShadow ``

## `` StaticMeshEditorSubsystem:EnableSectionCollision ``

Включает/отключает коллизию секций сетки для определённого уровня детализации.
@param       StaticMesh                      Статичная сетка для включения/отключения коллизий.
@param       bCollisionEnabled       Включена ли коллизия.
@param       LODIndex                        Индекс уровня детализации StaticMesh.
@param       SectionIndex            Индекс секции StaticMesh.

Результат — `` void ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` bCollisionEnabled `` | `` bool `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:EnableSectionCollision ``

## `` StaticMeshEditorSubsystem:EnableSectionForceOpaque ``

Задать или отменить непрозрачность секции сетки для определённого уровня детализации.
@param       StaticMesh                      Статичная сетка на которой задаётся непрозрачность секции.
@param       bForceOpaque            Применена для секции непрозрачность или нет.
@param       LODIndex                        Индекс уровня детализации статичной сетки.
@param       SectionIndex            Индекс секции статичной сетки.

Результат — `` void ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` bForceOpaque `` | `` bool `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:EnableSectionForceOpaque ``

## `` StaticMeshEditorSubsystem:EnableSectionVisibleInRayTracing ``

Включает/отключает видимость секции сетки в трассировке лучей для определённого уровня детализации.
@param       StaticMesh                      Статичная сетка для включения и выключения видимости секции в трассировке лучей.
@param       bVisibleInRayTracing    Видима секция в трассировке лучей или нет.
@param       LODIndex                                                Индекс уровня детализации StaticMesh.
@param       SectionIndex                    Индекс секции статичной сетки.

Результат — `` void ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` bVisibleInRayTracing `` | `` bool `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:EnableSectionVisibleInRayTracing ``

## `` StaticMeshEditorSubsystem:GenerateBoxUVChannel ``

Создаёт рамочное UV-преобразование в указанном UV-канале на заданном уровне детализации StaticMesh.
@param       StaticMesh                      Статичная сетка, на которой создаётся UV-преобразование.
@param       LODIndex                        Индекс уровня детализации StaticMesh.
@param       UVChannelIndex          Канал, в котором сохраняется UV-преобразование.
@param       Position                        Положение центра графического ориентира проекции.
@param       Orientation                     Вращение, применяемое к графическому ориентиру проекции.
@param       Size                            Размер области графического ориентира проекции.
@return "true", если UV-преобразование было создано.

Результат — `` bool ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` UVChannelIndex `` | `` int32 `` | — | — |
| `` Position `` | `` FVector `` | out, reference, const | — |
| `` Orientation `` | `` FRotator `` | out, reference, const | — |
| `` Size `` | `` FVector `` | out, reference, const | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:GenerateBoxUVChannel ``

## `` StaticMeshEditorSubsystem:GenerateCylindricalUVChannel ``

Создаёт цилиндрическое UV-преобразование в указанном UV-канале развёртки на заданном уровне детализации StaticMesh.
@param       StaticMesh                      Статичная сетка, на которой создаётся UV-преобразование.
@param       LODIndex                        Индекс уровня детализации StaticMesh.
@param       UVChannelIndex          Канал, в котором сохраняется UV-преобразование.
@param       Position                        Положение центра графического ориентира проекции.
@param       Orientation                     Вращение, применяемое к графическому ориентиру проекции.
@param       Tiling                          Размещение текстур на UV-развёртках, используемое для создания UV-преобразования.
@return "true", если UV-преобразование было создано.

Результат — `` bool ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` UVChannelIndex `` | `` int32 `` | — | — |
| `` Position `` | `` FVector `` | out, reference, const | — |
| `` Orientation `` | `` FRotator `` | out, reference, const | — |
| `` Tiling `` | `` FVector2D `` | out, reference, const | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:GenerateCylindricalUVChannel ``

## `` StaticMeshEditorSubsystem:GeneratePlanarUVChannel ``

Создаёт планарное UV-преобразование в указанном UV-канале на заданном уровне детализации StaticMesh.
@param       StaticMesh                      Статичная сетка, на которой создаётся UV-преобразование.
@param       LODIndex                        Индекс уровня детализации StaticMesh.
@param       UVChannelIndex          Канал, в котором сохраняется UV-преобразование.
@param       Position                        Положение центра графического ориентира проекции.
@param       Orientation                     Вращение, применяемое к графическому ориентиру проекции.
@param       Tiling                          Размещение текстур на UV-развёртках, используемое для создания UV-преобразования.
@return "true", если UV-преобразование было создано.

Результат — `` bool ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` UVChannelIndex `` | `` int32 `` | — | — |
| `` Position `` | `` FVector `` | out, reference, const | — |
| `` Orientation `` | `` FRotator `` | out, reference, const | — |
| `` Tiling `` | `` FVector2D `` | out, reference, const | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:GeneratePlanarUVChannel ``

## `` StaticMeshEditorSubsystem:GetCollisionComplexity ``

Получить поведение трассировки столкновения статичной сетки
@param       StaticMesh                              Сетка для отправки запроса.
@return Возвращает поведение трассировки столкновения.

Результат — `` TEnumAsByte<ECollisionTraceFlag> ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:GetCollisionComplexity ``

## `` StaticMeshEditorSubsystem:GetConvexCollisionCount ``

Получить количество сложных форм коллизии, имеющихся на статичной сетке.
@param       StaticMesh                              Сетка для отправки запроса.
@return Возвращает целое значение, представляющее количество сложных форм коллизии на входной статичной сетке.
Отрицательное значение означает, что команду выполнить невозможно. Дополнительные сведения приведены в журнале.

Результат — `` int32 ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:GetConvexCollisionCount ``

## `` StaticMeshEditorSubsystem:GetLODGroup ``

Получить LODGroup для указанной статичной сетки
@param StaticMesh
@return LODGroup

Результат — `` FName ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:GetLODGroup ``

## `` StaticMeshEditorSubsystem:GetLODMaterialSlot ``

Получает ячейку материала, используемую для секции конкретного уровня детализации.
@param       SkeletalMesh            Статичная сетка для получения индекса материала.
@param       LODIndex                        Индекс уровня детализации StaticMesh.
@param       SectionIndex            Индекс секции StaticMesh.
@return  MaterialSlotIndex   Индекс ячейки материала; используется в секции, или INDEX_NONE в случае ошибки.

Результат — `` int32 ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:GetLODMaterialSlot ``

## `` StaticMeshEditorSubsystem:GetLodBuildSettings ``

Скопировать варианты сборки с настройками сборки при указанном уровне детализации.
@param StaticMesh — Обрабатываемая сетка.
@param LodIndex — Уровень детализации получаемых настроек уменьшения.
@param OutBuildOptions — Настройки сборки, в которые копируются опции сборки.

Результат — `` void ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |
| `` LodIndex `` | `` int32 `` | const | — |
| `` OutBuildOptions `` | `` FMeshBuildSettings `` | out | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:GetLodBuildSettings ``

## `` StaticMeshEditorSubsystem:GetLodCount ``

Получить количество уровней детализации, имеющихся на статичной сетке.
@param       StaticMesh                      Обрабатываемая сетка.
@return Возвращает количество уровней детализации, имеющихся на входной сетке.
Отрицательное значение означает, что команду выполнить невозможно. Дополнительные сведения приведены в журнале.

Результат — `` int32 ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:GetLodCount ``

## `` StaticMeshEditorSubsystem:GetLodReductionSettings ``

Скопировать варианты уменьшения с настройками уменьшения указанного уровня детализации.
@param StaticMesh — Обрабатываемая сетка.
@param LodIndex — Уровень детализации получаемых настроек уменьшения.
@param OutReductionOptions — Настройки уменьшения, куда копируются опции уменьшения.

Результат — `` void ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |
| `` LodIndex `` | `` int32 `` | const | — |
| `` OutReductionOptions `` | `` FMeshReductionSettings `` | out | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:GetLodReductionSettings ``

## `` StaticMeshEditorSubsystem:GetLodScreenSizes ``

Получить массив размеров экрана по уровню детализации для расчёта.
@param       StaticMesh                      Обрабатываемая сетка.
@return Возвращает массив размеров экрана по уровню детализации.

Результат — `` TArray<float> ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:GetLodScreenSizes ``

## `` StaticMeshEditorSubsystem:GetNaniteSettings ``

Получить настройки Nanite для сетки
@param StaticMesh        Сетка для доступа
@return Возвращает структуру FMeshNaniteSettings для указанной статичной сетки

Результат — `` FMeshNaniteSettings ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:GetNaniteSettings ``

## `` StaticMeshEditorSubsystem:GetNaniteSourceFilename ``

Получить имя исходного файла Nanite высокого разрешения
@param StaticMesh        Сетка, к которой требуется получить доступ
@return Возвращает имя исходного файла, использованного для статичной сетки Nanite высокого разрешения.

Результат — `` FString ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:GetNaniteSourceFilename ``

## `` StaticMeshEditorSubsystem:GetNumUVChannels ``

Возвращает количество UV-каналов для указанного уровня детализации StaticMesh.
@param       StaticMesh                      Статичная сетка для отправки запроса.
@param       LODIndex                        Индекс уровня детализации StaticMesh.
@return Возвращает количество каналов UV-развёртки.

Результат — `` int32 ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |
| `` LODIndex `` | `` int32 `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:GetNumUVChannels ``

## `` StaticMeshEditorSubsystem:GetNumberMaterials ``

Получить количество материалов для StaticMesh

Результат — `` int32 ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:GetNumberMaterials ``

## `` StaticMeshEditorSubsystem:GetNumberVerts ``

Получить количество вершин StaticMesh для уровня детализации

Результат — `` int32 ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |
| `` LODIndex `` | `` int32 `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:GetNumberVerts ``

## `` StaticMeshEditorSubsystem:GetSimpleCollisionCount ``

Получить количество простых коллизий, имеющихся на статичной сетке.
@param       StaticMesh                              Сетка для отправки запроса.
@return Возвращает целое значение, представляющее количество простых коллизий на входной статичной сетке.
Отрицательное значение означает, что команду выполнить невозможно. Дополнительные сведения приведены в журнале.

Результат — `` int32 ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:GetSimpleCollisionCount ``

## `` StaticMeshEditorSubsystem:HasInstanceVertexColors ``

Проверить, заданы ли в компоненте статичной сетки цвета вершин

Результат — `` bool ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMeshComponent `` | `` UStaticMeshComponent* `` | const | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:HasInstanceVertexColors ``

## `` StaticMeshEditorSubsystem:HasVertexColors ``

Проверить, заданы ли в статичной сетке цвета вершин

Результат — `` bool ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:HasVertexColors ``

## `` StaticMeshEditorSubsystem:ImportLOD ``

Выполнить первичный или повторный импорт уровня детализации в указанную базовую сетку. Если уровень детализации не существует, он будет импортирован и добавлен в базовую статичную сетку. Если уровень детализации уже существует, указанный уровень детализации повторно импортируется.

@param BaseStaticMesh: статичная сетка, в которую выполняется первичный или повторный импорт уровня детализации.
@param LODIndex: индекс уровня детализации для первичного или повторного импорта. Допустимое значение должно быть между 0 и номером уровня детализации базовой статичной сетки. При недопустимом значении возвращается INDEX_NONE
@param SourceFilename: название исходного файла fbx. При повторном импорте существующего уровня детализации он может быть пустым: в этом случае будет использоваться последний файл импорта. В противном случае это должен быть существующий файл fbx.

@return Индекс уровня детализации, который был первично или повторно импортирован. Возвращает INDEX_NONE, если что-то пойдёт не так.

Результат — `` int32 ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BaseStaticMesh `` | `` UStaticMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | const | — |
| `` SourceFilename `` | `` FString `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:ImportLOD ``

## `` StaticMeshEditorSubsystem:ImportNaniteHiResMesh ``

Выполнить первичный или повторный импорт сетки Nanite высокого разрешения в указанную базовую сетку.

@param StaticMesh:   Статичная сетка, в которую выполняется первичный или повторный импорт сетки Nanite высокого разрешения.
@param SourceFilename:       Название исходного файла с данными сетки высокого разрешения. При повторном импорте существующей сетки Nanite высокого разрешения
                                                     может быть пустым: в этом случае будет использоваться последний файл импорта. В противном случае это должен быть существующий файл.
@param bShowDialogWhenFileMissing: При значении true появится окно выбора файлов, если предоставленное имя файла и существующее имя исходного файла пусты или не найдены.

@return Возвращает true, если первичный или повторный импорт сетки Nanite высокого разрешения прошел успешно; в противном случае — false.

Результат — `` bool ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` SourceFilename `` | `` FString `` | — | — |
| `` bShowDialogWhenFileMissing `` | `` bool `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:ImportNaniteHiResMesh ``

## `` StaticMeshEditorSubsystem:InsertUVChannel ``

Вставляет пустой UV-канал в указанный индекс канала на заданном уровне детализации StaticMesh.
@param       StaticMesh                      Статичная сетка, на которую вставляется UV-канал.
@param       LODIndex                        Индекс уровня детализации StaticMesh.
@param       UVChannelIndex          Индекс, куда вставляется UV-канал.
@return "true", если добавлен UV-канал.

Результат — `` bool ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` UVChannelIndex `` | `` int32 `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:InsertUVChannel ``

## `` StaticMeshEditorSubsystem:IsSectionAffectDistanceFieldLightingEnabled ``

Проверяет влияние определённой секции сетки уровня детализации на освещение поля расстояний.
@param       StaticMesh                      Статичная сетка для проверки влияния её секции на освещение поля расстояний.
@param       LODIndex                        Индекс уровня детализации статичной сетки.
@param       SectionIndex            Индекс секции статичной сетки.

Результат — `` bool ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:IsSectionAffectDistanceFieldLightingEnabled ``

## `` StaticMeshEditorSubsystem:IsSectionCastShadowEnabled ``

Проверяет возможность определённой секции сетки уровня детализации отбрасывать тени.
@param       StaticMesh                      Статичная сетка, секция которой будет проверяться на то, отбрасывает она тени или нет.
@param       LODIndex                        Индекс уровня детализации статичной сетки.
@param       SectionIndex            Индекс секции статичной сетки.

Результат — `` bool ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:IsSectionCastShadowEnabled ``

## `` StaticMeshEditorSubsystem:IsSectionCollisionEnabled ``

Проверяет наличие коллизии для секции сетки указанного уровня детализации.
@param       StaticMesh                      Статичная сетка для проверки коллизии секций.
@param       LODIndex                        Индекс уровня детализации статичной сетки.
@param       SectionIndex            Индекс секции статичной сетки.
@return Возвращает true, если коллизия для указанного уровня детализации секции статичной сетки включена.

Результат — `` bool ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:IsSectionCollisionEnabled ``

## `` StaticMeshEditorSubsystem:IsSectionForceOpaqueEnabled ``

Проверяет, является ли определённая секция сетки уровня детализации непрозрачной.
@param       StaticMesh                      Статичная сетка, которая должна быть непрозрачной.
@param       LODIndex                        Индекс уровня детализации статичной сетки.
@param       SectionIndex            Индекс секции статичной сетки.

Результат — `` bool ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:IsSectionForceOpaqueEnabled ``

## `` StaticMeshEditorSubsystem:IsSectionVisibleInRayTracingEnabled ``

Проверяет, видна ли определённая секция сетки уровня детализации при трассировке лучей.
@param       StaticMesh                      Статичная сетка, для которой выполняется проверка видимости её секции при трассировке лучей.
@param       LODIndex                        Индекс уровня детализации статичной сетки.
@param       SectionIndex            Индекс секции статичной сетки.

Результат — `` bool ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:IsSectionVisibleInRayTracingEnabled ``

## `` StaticMeshEditorSubsystem:JoinStaticMeshActors ``

Создать новый актор на уровне, который содержит копию всех компонентов статичных сеток акторов.
ActorsToJoin должны находиться на одном уровне!
Это оказывает незначительное влияние на производительность, но может облегчить редактирование, группируя сетки в одном акторе.
@param       ActorsToJoin                    Список подлежащих объединению акторов.
@param       JoinOptions                             Настройки способов объединения акторов.
@return Новый созданный актор.

Результат — `` AActor* ``.

Категория — Editor Scripting | Dataprep.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorsToJoin `` | `` TArray<AStaticMeshActor*> `` | out, reference, const | — |
| `` JoinOptions `` | `` FJoinStaticMeshActorsOptions `` | out, reference, const | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:JoinStaticMeshActors ``

## `` StaticMeshEditorSubsystem:MergeStaticMeshActors ``

Слить сетки в одну уникальную сетку с предоставленными StaticMeshActors. Существует несколько способов слияния сеток с их материалами.
ActorsToMerge должны находиться на одном уровне!
В зависимости от настроек MeshMergingSettings может сильно повлиять на производительность.
@param       ActorsToMerge                   Список подлежащих слиянию акторов.
@param       MergeOptions                    Настройки способов слияния акторов.
@param       OutMergedActor                  При запросе возвращает новый созданный актор.
@return      если операция выполнена успешно.

Результат — `` bool ``.

Категория — Editor Scripting | Dataprep.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorsToMerge `` | `` TArray<AStaticMeshActor*> `` | out, reference, const | — |
| `` MergeOptions `` | `` FMergeStaticMeshActorsOptions `` | out, reference, const | — |
| `` OutMergedActor `` | `` AStaticMeshActor* `` | out | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:MergeStaticMeshActors ``

## `` StaticMeshEditorSubsystem:ReimportAllCustomLODs ``

Повторно импортировать все пользовательские уровни детализации, имеющиеся в указанной статичной сетке.

@param StaticMesh: статичная сетка, в которую выполняется импорт или реимпорт всех уровней детализации.

@return true, если реимпорт всех уровней детализации срабатывает, в противном случае — false (объяснения приведены в журнале).

Результат — `` bool ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:ReimportAllCustomLODs ``

## `` StaticMeshEditorSubsystem:RemoveCollisions ``

Аналогично RemoveCollisionsWithNotification, но изменения применяются.

Результат — `` bool ``.

Категория — Static Mesh Utilities.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:RemoveCollisions ``

## `` StaticMeshEditorSubsystem:RemoveCollisionsWithNotification ``

Удалить коллизию статичной сетки.
Этот метод повторяет то, что происходит при вызове пункта меню "Коллизия > Удалить коллизию" в редакторе сеток.
@param       StaticMesh                      Статичная сетка для удаления столкновений.
@param       bApplyChanges           Указывает необходимость применять изменения.
@return Возвращает логическое значение, показывающее успешность удаления.

Результат — `` bool ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` bApplyChanges `` | `` bool `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:RemoveCollisionsWithNotification ``

## `` StaticMeshEditorSubsystem:RemoveLods ``

Удалить уровни детализации на статичной сетке, кроме уровня детализации 0.
@param       StaticMesh                      Сетка, с которой удаляются уровни детализации.
@return Логическое значение, указывающее, успешно ли выполнено удаление (true при успешном удалении).

Результат — `` bool ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:RemoveLods ``

## `` StaticMeshEditorSubsystem:RemoveUVChannel ``

Удаляет UV-канал по указанному индексу канала на заданном уровне детализации StaticMesh.
@param       StaticMesh                      Статичная сетка, на которой удаляется UV-канал.
@param       LODIndex                        Индекс уровня детализации StaticMesh.
@param       UVChannelIndex          Индекс, где удаляется UV-канал.
@return "true", если UV-канал был удалён.

Результат — `` bool ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` UVChannelIndex `` | `` int32 `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:RemoveUVChannel ``

## `` StaticMeshEditorSubsystem:ReplaceMeshComponentsMaterials ``

Найти ссылки на материал MaterialToReplaced во всех предоставленных MeshComponents и заменить его на NewMaterial.
@param       MeshComponents                  Список MeshComponent для поиска.
@param       MaterialToBeReplaced    Материал, который необходимо заменить.
@param       NewMaterial                             Материал, на который заменяется MaterialToBeReplaced.

Результат — `` void ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshComponents `` | `` TArray<UMeshComponent*> `` | out, reference, const | — |
| `` MaterialToBeReplaced `` | `` UMaterialInterface* `` | — | — |
| `` NewMaterial `` | `` UMaterialInterface* `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:ReplaceMeshComponentsMaterials ``

## `` StaticMeshEditorSubsystem:ReplaceMeshComponentsMaterialsOnActors ``

Найти ссылки на материал MaterialToReplaced во всех MeshComponents всех предоставленных акторов и заменить его на NewMaterial.
@param       Actors                                  Список акторов для поиска.
@param       MaterialToBeReplaced    Материал, который необходимо заменить.
@param       NewMaterial                             Материал, на который заменяется MaterialToBeReplaced.

Результат — `` void ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` MaterialToBeReplaced `` | `` UMaterialInterface* `` | — | — |
| `` NewMaterial `` | `` UMaterialInterface* `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:ReplaceMeshComponentsMaterialsOnActors ``

## `` StaticMeshEditorSubsystem:ReplaceMeshComponentsMeshes ``

Найти ссылки на сетку MeshToBeReplaced во всех предоставленных MeshComponents и заменить её на NewMesh.
Редактор не должен быть в режиме игры в редакторе.
@param       MeshComponents                  Список MeshComponent для поиска.
@param       MeshToBeReplaced                Сетка, которую необходимо заменить.
@param       NewMesh                                 Сетка, на которую заменяется MeshToBeReplaced.

Результат — `` void ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshComponents `` | `` TArray<UStaticMeshComponent*> `` | out, reference, const | — |
| `` MeshToBeReplaced `` | `` UStaticMesh* `` | — | — |
| `` NewMesh `` | `` UStaticMesh* `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:ReplaceMeshComponentsMeshes ``

## `` StaticMeshEditorSubsystem:ReplaceMeshComponentsMeshesOnActors ``

Найти ссылки на сетку MeshToBeReplaced во всех MeshComponents всех предоставленных акторов и заменить её на NewMesh.
@param       Actors                                  Список акторов для поиска.
@param       MeshToBeReplaced                Сетка, которую необходимо заменить.
@param       NewMesh                                 Сетка, на которую заменяется MeshToBeReplaced.

Результат — `` void ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` MeshToBeReplaced `` | `` UStaticMesh* `` | — | — |
| `` NewMesh `` | `` UStaticMesh* `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:ReplaceMeshComponentsMeshesOnActors ``

## `` StaticMeshEditorSubsystem:SetAllowCPUAccess ``

Задаёт StaticMeshFlag bAllowCPUAccess

Результат — `` void ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` bAllowCPUAccess `` | `` bool `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:SetAllowCPUAccess ``

## `` StaticMeshEditorSubsystem:SetConvexDecompositionCollisions ``

Аналогично SetConvexDecompositionCollisionsWithNotification, но изменения применяются автоматически.

Результат — `` bool ``.

Категория — Static Mesh Utilities.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` HullCount `` | `` int32 `` | — | — |
| `` MaxHullVerts `` | `` int32 `` | — | — |
| `` HullPrecision `` | `` int32 `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:SetConvexDecompositionCollisions ``

## `` StaticMeshEditorSubsystem:SetConvexDecompositionCollisionsWithNotification ``

Добавить коллизию сложной формы к статичной сетке.
Любые существующие коллизии будут удалены из статичной сетки.
Этот метод повторяет то, что происходит при вызове пункта меню "Коллизия" > "Автоматическая коллизия сложных фигур" в редакторе сеток.
@param       StaticMesh                    Статичная сетка, на которую добавляется коллизия с искривлёнными поверхностями.
@param       HullCount                               Максимальное количество частей сложной формы, которые будут созданы. Должно быть положительным.
@param       MaxHullVerts                    Максимальное количество вершин, разрешённое для любой созданной оболочки сложной формы.
@param       HullPrecision                   Количество вокселей, используемых при создании коллизия. Должно быть положительным.
@param       bApplyChanges                   Указывает, должны ли применяться изменения.
@return Логическое значение, указывающее, успешно ли выполнено добавление.

Результат — `` bool ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` HullCount `` | `` int32 `` | — | — |
| `` MaxHullVerts `` | `` int32 `` | — | — |
| `` HullPrecision `` | `` int32 `` | — | — |
| `` bApplyChanges `` | `` bool `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:SetConvexDecompositionCollisionsWithNotification ``

## `` StaticMeshEditorSubsystem:SetGenerateLightmapUVs ``

Установить создание развёрток карт освещения для StaticMesh

Результат — `` bool ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` bGenerateLightmapUVs `` | `` bool `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:SetGenerateLightmapUVs ``

## `` StaticMeshEditorSubsystem:SetLODGroup ``

Установить LODGroup для указанной статичной сетки
@param StaticMesh — сетка для работы.
@param LODGroup — Название LODGroup для применения
@param bRebuildImmediately — Если true, статичную сетку необходимо сразу перестроить
@return Успех

Результат — `` bool ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` LODGroup `` | `` FName `` | — | — |
| `` bRebuildImmediately `` | `` bool `` | — | `` true `` |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:SetLODGroup ``

## `` StaticMeshEditorSubsystem:SetLODMaterialSlot ``

Задаёт ячейку материала для конкретного уровня детализации.
@param        StaticMesh                      Статичная сетка для включения/отключения отбрасывания тени.
@param        MaterialSlotIndex       Индекс используемой ячейки материала.
@param        LODIndex                        Индекс уровня детализации StaticMesh.
@param        SectionIndex            Индекс фрагмента StaticMesh.

Результат — `` void ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` MaterialSlotIndex `` | `` int32 `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:SetLODMaterialSlot ``

## `` StaticMeshEditorSubsystem:SetLodBuildSettings ``

Задать варианты сборки с уровнем детализации для индекса с указанным уровнем детализации.
@param StaticMesh — Обрабатываемая сетка.
@param LodIndex — Уровень детализации, применяемый к настройкам сборки.
@param BuildOptions — Настройки сборки, применяемые к уровню детализации.

Результат — `` void ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | const | — |
| `` BuildOptions `` | `` FMeshBuildSettings `` | out, reference, const | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:SetLodBuildSettings ``

## `` StaticMeshEditorSubsystem:SetLodFromStaticMesh ``

Добавляет или создаёт уровень детализации в DestinationLodIndex с использованием геометрии из SourceStaticMesh SourceLodIndex
@param       DestinationStaticMesh           Статичная сетка для настройки уровня детализации.
@param       DestinationLodIndex                     Индекс для установки уровня детализации.
@param       SourceStaticMesh                        Статичная сетка для получения уровня детализации.
@param       SourceLodIndex                          Индекс получаемого уровня детализации.
@param       bReuseExistingMaterialSlots     Если true, секции из SourceStaticMesh будут назначены повторно для совпадения с ячейками материалов DestinationStaticMesh
                                                                                       при условии назначения им одного и того же материала. Если false, все ячейки материалов SourceStaticMesh будут добавляться к DestinationStaticMesh.
@return      Возвращает индекс установленного уровня детализации. Может отличаться от DestinationLodIndex, если не был допустимым индексом.
                     Отрицательное значение обозначает, что уровень детализации не был установлен. Дополнительные сведения приведены в журнале.

Результат — `` int32 ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DestinationStaticMesh `` | `` UStaticMesh* `` | — | — |
| `` DestinationLodIndex `` | `` int32 `` | — | — |
| `` SourceStaticMesh `` | `` UStaticMesh* `` | — | — |
| `` SourceLodIndex `` | `` int32 `` | — | — |
| `` bReuseExistingMaterialSlots `` | `` bool `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:SetLodFromStaticMesh ``

## `` StaticMeshEditorSubsystem:SetLodReductionSettings ``

Задать уменьшение уровня детализации для индекса с указанным уровнем детализации.
@param StaticMesh — Обрабатываемая сетка.
@param LodIndex — Уровень детализации, применяемый к настройкам уменьшения.
@param ReductionOptions — Настройки уменьшения, применяемые к уровню детализации.

Результат — `` void ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | const | — |
| `` ReductionOptions `` | `` FMeshReductionSettings `` | out, reference, const | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:SetLodReductionSettings ``

## `` StaticMeshEditorSubsystem:SetLodScreenSizes ``

Установить размеры экрана для уровня детализации.
@param       StaticMesh                      Обрабатываемая сетка.
@param       ScreenSizes                     Массив устанавливаемых размеров экрана по уровню детализации.
@return Возвращает логическое значение, указывающее, успешно установлены размеры экранов или нет.

Результат — `` bool ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` ScreenSizes `` | `` TArray<float> `` | out, reference, const | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:SetLodScreenSizes ``

## `` StaticMeshEditorSubsystem:SetLods ``

То же самое, что и SetLodsWithNotification, но изменения уже применены.

Результат — `` int32 ``.

Категория — Static Mesh Utilities.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` ReductionOptions `` | `` FStaticMeshReductionOptions `` | out, reference, const | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:SetLods ``

## `` StaticMeshEditorSubsystem:SetLodsWithNotification ``

Удалить, а затем добавить уровни детализации к статичной сетке.
У статичной сетки должен быть хотя бы УД 0.
УД 0 сохраняется даже после удаления других.
Настройки сборки для УД 0 применяются ко всем последующим уровням детализации.
@param       StaticMesh                              Обрабатываемая сетка.
@param       ReductionOptions                Настройки генерации уровней детализации для сетки.
@param       bApplyChanges                           Определяет необходимость уведомления об изменениях.
@return Возвращает количество уровней детализации, сгенерированных для входной сетки.
Отрицательное значение означает, что уменьшение выполнить невозможно. Дополнительные сведения приведены в журнале.
Если ReductionOptions.ReductionSettings пуст, никакие действия не будут произведены

Результат — `` int32 ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` ReductionOptions `` | `` FStaticMeshReductionOptions `` | out, reference, const | — |
| `` bApplyChanges `` | `` bool `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:SetLodsWithNotification ``

## `` StaticMeshEditorSubsystem:SetNaniteSettings ``

Получить настройки Nanite для сетки
@param StaticMesh        Сетка, для которой обновляются настройки
@param NaniteSettings    Настройки для обновления сетки
@param bApplyChanges     Указывает, следует ли применять изменения.

Результат — `` void ``.

Категория — Static Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` NaniteSettings `` | `` FMeshNaniteSettings `` | — | — |
| `` bApplyChanges `` | `` bool `` | — | `` true `` |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:SetNaniteSettings ``

## `` StaticMeshEditorSubsystem:UpdateNaniteSourceFilename ``

Обновить имя исходного файла высокого разрешения Nanite.
@param StaticMesh                     Сетка для обновления имени исходного файла Nanite
@param NewSourceFilename      Устанавливаемое имя исходного файла. Если пусто, импортированная сетка Nanite будет удалена. Если не пусто, файл должен существовать, в противном случае ничего не произойдёт.
@return Возвращает true, если имя исходного файла было обновлено (очищено или заменено существующим), в противном случае false.

Результат — `` bool ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` NewSourceFilename `` | `` FString `` | — | — |

`` /Script/StaticMeshEditor.StaticMeshEditorSubsystem:UpdateNaniteSourceFilename ``

