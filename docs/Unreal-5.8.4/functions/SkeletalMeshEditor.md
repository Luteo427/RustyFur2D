# SkeletalMeshEditor

[Все модули](README.md)

## `` SkeletalMeshEditorSubsystem:AssignPhysicsAsset ``

Назначает PhysicsAsset к заданной SkeletalMesh при наличии совместимости. Передача
nullptr / Нет в качестве физического ресурса всегда будет успешным и будет удалять
назначение физического ресурса для целевой SkeletalMesh

@param TargetMesh Сетка, которой пытаются назначить PhysicsAsset
@param PhysicsAsset Физический ресурс для назначения предоставленной сетке (или nullptr/Нет)

@return Был ли физический ресурс успешно назначен сетке

Результат — `` bool ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` USkeletalMesh* `` | — | — |
| `` PhysicsAsset `` | `` UPhysicsAsset* `` | — | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:AssignPhysicsAsset ``

## `` SkeletalMeshEditorSubsystem:CreatePhysicsAsset ``

Эта функция создаёт PhysicsAsset для указанной SkeletalMesh с теми же настройками, как если бы она была создана с использованием импорта FBX.

@Param SkeletalMesh: SkeletalMesh, для которой создаётся PhysicsAsset
@Param bSetToMesh: если true, создаваемый ресурс физики будет использоваться скелетной сеткой.
@Param LodIndex: использовать заданный уровень детализации для создания ресурса физики.

Результат — `` UPhysicsAsset* ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` bSetToMesh `` | `` bool `` | — | `` true `` |
| `` LodIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:CreatePhysicsAsset ``

## `` SkeletalMeshEditorSubsystem:GetBoneChildren ``

Получить непосредственных потомков кости в скелетной сетке.
@param SkeletalMesh  Сетка, к которой выполняется запрос.
@param BoneName      Имя кости, для которой выполняется запрос.
@return Массив имён костей, являющихся непосредственными потомками заданной кости.

Результат — `` TArray<FName> ``.

Категория — Skeletal Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | const | — |
| `` BoneName `` | `` FName `` | — | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:GetBoneChildren ``

## `` SkeletalMeshEditorSubsystem:GetBoneParent ``

Получить имя родительской кости для кости в скелетной сетке.
@param SkeletalMesh  Сетка, к которой выполняется запрос.
@param BoneName      Имя кости, для которой выполняется запрос.
@return Имя родительской кости или NAME_None, если кость является корневой или не существует.

Результат — `` FName ``.

Категория — Skeletal Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | const | — |
| `` BoneName `` | `` FName `` | — | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:GetBoneParent ``

## `` SkeletalMeshEditorSubsystem:GetLODCount ``

Определить количество уровней детализации в указанной скелетной сетке.

@param SkeletalMesh: статичная сетка, в которую выполняется первичный или повторный импорт уровня детализации.

@return Возвращает номер уровня детализации.

Результат — `` int32 ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:GetLODCount ``

## `` SkeletalMeshEditorSubsystem:GetLODMaterialSlot ``

Получает ячейку материала, используемую для секции конкретного уровня детализации.
@param       SkeletalMesh            SkeletalMesh для получения индекса материала.
@param       LODIndex                        Индекс уровня детализации StaticMesh.
@param       SectionIndex            Индекс секции StaticMesh.
@return  MaterialSlotIndex   Индекс ячейки материала; используется в секции, или INDEX_NONE в случае ошибки.

Результат — `` int32 ``.

Категория — Skeletal Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:GetLODMaterialSlot ``

## `` SkeletalMeshEditorSubsystem:GetLodBuildSettings ``

Скопировать варианты сборки с настройками сборки при указанном уровне детализации.
@param SkeletalMesh — Обрабатываемая сетка.
@param LodIndex — Уровень детализации получаемых настроек уменьшения.
@param OutBuildOptions — Настройки сборки, в которые копируются опции сборки.

Результат — `` void ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | const | — |
| `` LodIndex `` | `` int32 `` | const | — |
| `` OutBuildOptions `` | `` FSkeletalMeshBuildSettings `` | out | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:GetLodBuildSettings ``

## `` SkeletalMeshEditorSubsystem:GetMaterialSlotOverlayMaterial ``

Получить материал наложения для ячейки материала в скелетной сетке.

@param SkeletalMesh                  Сетка, у которой запрашивается наложенный материал.
@param SlotIndex                             Индекс ячейки материала в скелетной сетке.
@return возвращает интерфейс материала или пустое значение (null), если материал наложения отсутствует.

Результат — `` UMaterialInterface* ``.

Категория — Skeletal Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | const | — |
| `` SlotIndex `` | `` int32 `` | const | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:GetMaterialSlotOverlayMaterial ``

## `` SkeletalMeshEditorSubsystem:GetMorphTargetsGeneratedByEngine ``

Получить целевые объекты морфинга, помеченные как сгенерированные движком.

@param TargetMesh Сетка для получения целевых объектов морфинга.
@param OutNames - Получить названия целевых объектов морфинга, помеченных как сгенерированные движком

Результат — `` void ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` USkeletalMesh* `` | — | — |
| `` OutNames `` | `` TArray<FName> `` | out | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:GetMorphTargetsGeneratedByEngine ``

## `` SkeletalMeshEditorSubsystem:GetNumSections ``

Получить количество секций для уровня детализации скелетной сетки

@param SkeletalMesh          Сетка, из которой нужно получить количество вершин.
@param LODIndex                      Индекс уровня детализации сетки.
@return Возвращает количество секций. Возвращает INDEX_NONE для недопустимой сетки или индекса уровня детализации.

Результат — `` int32 ``.

Категория — Skeletal Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:GetNumSections ``

## `` SkeletalMeshEditorSubsystem:GetNumVerts ``

Получить количество вершин сетки для уровня детализации скелетной сетки

@param SkeletalMesh          Сетка, от которой получается количество вершин.
@param LODIndex                      Индекс уровня детализации сетки.
@return Возвращает количество вершин. Возвращает 0 для недопустимой сетки или индекса уровня детализации.

Результат — `` int32 ``.

Категория — Skeletal Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:GetNumVerts ``

## `` SkeletalMeshEditorSubsystem:GetSectionCastShadow ``

Получить bCastShadow из секции для уровня детализации скелетной сетки.

@param SkeletalMesh          Сетка, от которой получается количество вершин.
@param LodIndex                      Индекс уровня детализации сетки.
@param SectionIndex                  Индекс секции уровня детализации.
@param bOutCastShadow        Функция установит параметр bCastShadow, используемый в секции
@return "false" в случае недопустимой сетки, индекса уровня детализации или индекса секции.

Результат — `` bool ``.

Категория — Skeletal Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | const | — |
| `` LODIndex `` | `` int32 `` | const | — |
| `` SectionIndex `` | `` int32 `` | const | — |
| `` bOutCastShadow `` | `` bool `` | out | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:GetSectionCastShadow ``

## `` SkeletalMeshEditorSubsystem:GetSectionRecomputeTangent ``

Получить bRecomputeTangent из секции для уровня детализации скелетной сетки.

@param SkeletalMesh          Сетка, от которой получается количество вершин.
@param LodIndex                      Индекс уровня детализации сетки.
@param SectionIndex                  Индекс секции уровня детализации.
@param bOutRecomputeTangent  Функция установит параметр bRecomputeTangent, используемый в секции
@return Возвращает false в случае недопустимой сетки, индекса уровня детализации или индекса секции.

Результат — `` bool ``.

Категория — Skeletal Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | const | — |
| `` LODIndex `` | `` int32 `` | const | — |
| `` SectionIndex `` | `` int32 `` | const | — |
| `` bOutRecomputeTangent `` | `` bool `` | out | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:GetSectionRecomputeTangent ``

## `` SkeletalMeshEditorSubsystem:GetSectionRecomputeTangentsVertexMaskChannel ``

Получить RecomputeTangentsVertexMaskChannel из секции уровня детализации скелетной сетки.

@param SkeletalMesh          Сетка, от которой получается количество вершин.
@param LodIndex                      Индекс уровня детализации сетки.
@param SectionIndex                  Индекс секции уровня детализации.
@param OutRecomputeTangentsVertexMaskChannel Функция установит параметр RecomputeTangentsVertexMaskChannel, используемый в секции
@return Возвращает false в случае недопустимой сетки, индекса уровня детализации или индекса секции.

Результат — `` bool ``.

Категория — Skeletal Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | const | — |
| `` LODIndex `` | `` int32 `` | const | — |
| `` SectionIndex `` | `` int32 `` | const | — |
| `` OutRecomputeTangentsVertexMaskChannel `` | `` uint8 `` | out | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:GetSectionRecomputeTangentsVertexMaskChannel ``

## `` SkeletalMeshEditorSubsystem:GetSectionVisibleInRayTracing ``

Получить bVisibleInRayTracing из секции уровня детализации скелетной сетки.

@param SkeletalMesh          Сетка, от которой получается количество вершин.
@param LodIndex                      Индекс уровня детализации сетки.
@param SectionIndex                  Индекс секции уровня детализации.
@param bOutVisibleInRayTracing       Функция установит параметр bVisibleInRayTracing, используемый в секции
@return Возвращает false в случае недопустимой сетки, индекса уровня детализации или индекса секции.

Результат — `` bool ``.

Категория — Skeletal Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | const | — |
| `` LODIndex `` | `` int32 `` | const | — |
| `` SectionIndex `` | `` int32 `` | const | — |
| `` bOutVisibleInRayTracing `` | `` bool `` | out | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:GetSectionVisibleInRayTracing ``

## `` SkeletalMeshEditorSubsystem:GetSkeletalMeshOverlayMaterial ``

Получить материал наложения для скелетной сетки.

@param SkeletalMesh                  Сетка, у которой запрашивается наложенный материал.
@return возвращает интерфейс материала или пустое значение (null), если материал отсутствует.

Результат — `` UMaterialInterface* ``.

Категория — Skeletal Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | const | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:GetSkeletalMeshOverlayMaterial ``

## `` SkeletalMeshEditorSubsystem:GetSkeletonCurveMetaDataNames ``

Извлечь названия всех кривых с метаданными из скелета.

@param TargetSkeleton Скелет, из которого запрашиваются данные.
@param OutNames — Получает названия всех кривых с метаданными в скелете.

Результат — `` void ``.

Категория — Editor Scripting | Skeleton.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetSkeleton `` | `` USkeleton* `` | const | — |
| `` OutNames `` | `` TArray<FName> `` | out | — |
| `` Filter `` | `` ESkelSubSysQueryCurvesMetatdataNamesFilter `` | — | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:GetSkeletonCurveMetaDataNames ``

## `` SkeletalMeshEditorSubsystem:ImportLOD ``

Выполнить первичный или повторный импорт уровня детализации в указанную базовую сетку. Если уровень детализации не существует, он будет импортирован и добавлен в базовую статичную сетку. Если уровень детализации уже существует, указанный уровень детализации повторно импортируется.

@param BaseSkeletalMesh: статичная сетка, в которую выполняется первичный или повторный импорт уровня детализации.
@param LODIndex: индекс уровня детализации для первичного или повторного импорта. Допустимое значение должно быть между 0 и номером уровня детализации базовой скелетной сетки. При недопустимом значении возвращается INDEX_NONE
@param SourceFilename: название исходного файла fbx. При повторном импорте существующего уровня детализации он может быть пустым: в этом случае будет использоваться последний файл импорта. В противном случае это должен быть существующий файл fbx.

@return Индекс уровня детализации, который был первично или повторно импортирован. Возвращает INDEX_NONE, если что-то пойдёт не так.

Результат — `` int32 ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BaseMesh `` | `` USkeletalMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | const | — |
| `` SourceFilename `` | `` FString `` | — | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:ImportLOD ``

## `` SkeletalMeshEditorSubsystem:IsPhysicsAssetCompatible ``

Проверяет, совместим ли физический ресурс с заданной SkeletalMesh

@param TargetMesh Сетка для проверки на совместимость
@param PhysicsAsset PhysicsAsset для проверки на совместимость

@return Совместим ли физический ресурс с целевой SkeletalMesh

Результат — `` bool ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` USkeletalMesh* `` | — | — |
| `` PhysicsAsset `` | `` UPhysicsAsset* `` | — | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:IsPhysicsAssetCompatible ``

## `` SkeletalMeshEditorSubsystem:RegenerateLOD ``

Переформировать уровни детализации сетки

@param SkeletalMesh  Сетка, уровень детализации которой будет переформирован
@param NewLODCount   Чтобы изменить количество уровней детализации, установите допустимое значение (>0).
                                            В противном случае система использует и переформирует текущий уровень детализации
@param bRegenerateEvenIfImported     Если true, переформируются только ранее импортированные уровни детализации
                                                                    Если false, переформируются только ранее автоматически сгенерированные уровни детализации
@param bGenerateBaseLOD Если это значение установлено в true и имеются данные об уменьшении сетки, базовый уровень детализации понизится в соответствии с настройками
@return      Возвращает true в случае успеха. Если уменьшение сетки невозможно, вернётся значение false.

Результат — `` bool ``.

Категория — Skeletal Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` NewLODCount `` | `` int32 `` | — | `` 0 `` |
| `` bRegenerateEvenIfImported `` | `` bool `` | — | `` false `` |
| `` bGenerateBaseLOD `` | `` bool `` | — | `` false `` |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:RegenerateLOD ``

## `` SkeletalMeshEditorSubsystem:ReimportAllCustomLODs ``

Повторно импортировать указанную сетку скелета и все пользовательские уровни детализации.

@param SkeletalMesh: сетка скелета, в которую выполняется импорт или реимпорт уровня детализации.

@return true, если выполняется реимпорт, false — в ином случае. Объяснения приведены в журнале.

Результат — `` bool ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:ReimportAllCustomLODs ``

## `` SkeletalMeshEditorSubsystem:RemoveLODs ``

Удалить все указанные уровни детализации. Эта функция удаляет все действительные уровни детализации в списке.
Действительный уровень детализации — это любой уровень детализации больше 0, существующий в скелетной сетке. Базовый уровень детализации 0 удалить невозможно.

@param SkeletalMesh  Сетка, в пределах которой переименовывается держатель.
@param ToRemoveLODs  Удаляемые уровни детализации.
@return Возвращает "true", если все необходимые уровни детализации успешно удалены. В противном случае "false", однако даже если возвращается "false",
все действительные уровни детализации будут удалены.

Результат — `` bool ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BaseMesh `` | `` USkeletalMesh* `` | — | — |
| `` ToRemoveLODs `` | `` TArray<int32> `` | const | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:RemoveLODs ``

## `` SkeletalMeshEditorSubsystem:RemoveSocket ``

Удалить держатель из скелетной сетки
@param SkeletalMesh  Сетка, из которой удаляется держатель
@param SocketName    Название удаляемого держателя
@return True, если удаление выполнено успешно.

Результат — `` bool ``.

Категория — Skeletal Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` SocketName `` | `` FName `` | — | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:RemoveSocket ``

## `` SkeletalMeshEditorSubsystem:RenameSocket ``

Переименовать держатель в скелете
@param SkeletalMesh Сетка, в которой переименовывается держатель
@param OldName       Старое название держателя
@param NewName               Новое название держателя
@return True, если переименование прошло успешно.

Результат — `` bool ``.

Категория — Skeletal Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` OldName `` | `` FName `` | — | — |
| `` NewName `` | `` FName `` | — | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:RenameSocket ``

## `` SkeletalMeshEditorSubsystem:SetAllowCPUAccess ``

Задаёт флаг скелетной сетки bAllowCPUAccess для всех уровней детализации.

Результат — `` void ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` USkeletalMesh* `` | — | — |
| `` bAllowCPUAccess `` | `` bool `` | — | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:SetAllowCPUAccess ``

## `` SkeletalMeshEditorSubsystem:SetLodBuildSettings ``

Задать варианты сборки с уровнем детализации для индекса с указанным уровнем детализации.
@param SkeletalMesh — Обрабатываемая сетка.
@param LodIndex — Уровень детализации, применяемый к настройкам сборки.
@param BuildOptions — Настройки сборки, применяемые к уровню детализации.

Результат — `` void ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | const | — |
| `` BuildOptions `` | `` FSkeletalMeshBuildSettings `` | out, reference, const | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:SetLodBuildSettings ``

## `` SkeletalMeshEditorSubsystem:SetMaterialSlotOverlayMaterial ``

Задать материал наложения для ячейки материала в скелетной сетке.

@param SkeletalMesh                  Сетка, для которой задаётся материал наложения.
@param SlotIndex                             Индекс ячейки материала в скелетной сетке.
@param NewSectionOverlayMaterial     Функция задаёт OverlayMaterial, используемый в ячейке
@return Возвращает false в случае недопустимой сетки или недопустимого индекса ячейки материала.

Результат — `` bool ``.

Категория — Skeletal Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` SlotIndex `` | `` int32 `` | const | — |
| `` NewSectionOverlayMaterial `` | `` UMaterialInterface* `` | — | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:SetMaterialSlotOverlayMaterial ``

## `` SkeletalMeshEditorSubsystem:SetMorphTargetsToGeneratedByEngine ``

Задать целевые объекты морфинга, как генерируемые движком.

@param TargetMesh Сетка, в которую преобразуются целевые объекты морфинга, генерируемые движком.
@param OptionalNames Названия целевых объектов морфинга, которые нужно преобразовать. Если массив пуст, будут преобразованы все объекты морфинга.
@return Возвращает true, если целевая сетка изменена, в противном случае — false.

Результат — `` bool ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetMesh `` | `` USkeletalMesh* `` | — | — |
| `` OptionalNames `` | `` TArray<FString> `` | out, reference, const | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:SetMorphTargetsToGeneratedByEngine ``

## `` SkeletalMeshEditorSubsystem:SetMorphTargetsToGeneratedByEngineForAllSkeletalMesh ``

Задать целевые объекты морфинга, как генерируемые движком, для всех скелетных сеток в контенте.

@param OptionalNames Названия целевых объектов морфинга, которые нужно преобразовать. Если массив пуст, будут преобразованы все объекты морфинга.
@param OptionalPaths Список путей, используемых для фильтрации исследования скелетных сеток. Если массив пуст, будет искать все скелетные сетки.

Результат — `` void ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OptionalNames `` | `` TArray<FString> `` | out, reference, const | — |
| `` OptionalPaths `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:SetMorphTargetsToGeneratedByEngineForAllSkeletalMesh ``

## `` SkeletalMeshEditorSubsystem:SetSectionCastShadow ``

Установить bCastShadow для секции уровня детализации скелетной сетки.

@param SkeletalMesh          Сетка, от которой получается количество вершин.
@param LodIndex                      Индекс уровня детализации сетки.
@param SectionIndex                  Индекс секции уровня детализации.
@param bCastShadow   Функция установит параметр bCastShadow, используемый в секции
@return "false" в случае недопустимой сетки, индекса уровня детализации или индекса секции.

Результат — `` bool ``.

Категория — Skeletal Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | const | — |
| `` SectionIndex `` | `` int32 `` | const | — |
| `` bCastShadow `` | `` bool `` | const | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:SetSectionCastShadow ``

## `` SkeletalMeshEditorSubsystem:SetSectionRecomputeTangent ``

Установить bRecomputeTangent для секции уровня детализации скелетной сетки.

@param SkeletalMesh          Сетка, от которой получается количество вершин.
@param LodIndex                      Индекс уровня детализации сетки.
@param SectionIndex                  Индекс секции уровня детализации.
@param bRecomputeTangent     Функция установит параметр bRecomputeTangent, используемый в секции
@return Возвращает false в случае недопустимой сетки, индекса уровня детализации или индекса секции.

Результат — `` bool ``.

Категория — Skeletal Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | const | — |
| `` SectionIndex `` | `` int32 `` | const | — |
| `` bRecomputeTangent `` | `` bool `` | const | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:SetSectionRecomputeTangent ``

## `` SkeletalMeshEditorSubsystem:SetSectionRecomputeTangentsVertexMaskChannel ``

Установить RecomputeTangentsVertexMaskChannel для секции уровня детализации скелетной сетки.

@param SkeletalMesh          Сетка, от которой получается количество вершин.
@param LodIndex                      Индекс уровня детализации сетки.
@param SectionIndex                  Индекс секции уровня детализации.
@param RecomputeTangentsVertexMaskChannel    Функция установит параметр RecomputeTangentsVertexMaskChannel, используемый в секции
@return Возвращает false в случае недопустимой сетки, индекса уровня детализации или индекса секции.

Результат — `` bool ``.

Категория — Skeletal Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | const | — |
| `` SectionIndex `` | `` int32 `` | const | — |
| `` RecomputeTangentsVertexMaskChannel `` | `` uint8 `` | const | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:SetSectionRecomputeTangentsVertexMaskChannel ``

## `` SkeletalMeshEditorSubsystem:SetSectionVisibleInRayTracing ``

Установить bVisibleInRayTracing для секции уровня детализации скелетной сетки.

@param SkeletalMesh          Сетка, от которой получается количество вершин.
@param LodIndex                      Индекс уровня детализации сетки.
@param SectionIndex                  Индекс секции уровня детализации.
@param bVisibleInRayTracing  Функция установит параметр bVisibleInRayTracing, используемый в секции
@return Возвращает false в случае недопустимой сетки, индекса уровня детализации или индекса секции.

Результат — `` bool ``.

Категория — Skeletal Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | const | — |
| `` SectionIndex `` | `` int32 `` | const | — |
| `` bVisibleInRayTracing `` | `` bool `` | const | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:SetSectionVisibleInRayTracing ``

## `` SkeletalMeshEditorSubsystem:SetSkeletalMeshOverlayMaterial ``

Задать материал наложения для скелетной сетки.

@param SkeletalMesh                  Сетка, для которой задаётся материал наложения.
@param NewOverlayMaterial            OverlayMaterial, установленный для скелетной сетки
@return Возвращает false в случае недопустимой сетки.

Результат — `` bool ``.

Категория — Skeletal Mesh Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` NewOverlayMaterial `` | `` UMaterialInterface* `` | — | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:SetSkeletalMeshOverlayMaterial ``

## `` SkeletalMeshEditorSubsystem:StripLODGeometry ``

Эта функция разделяет все треугольники в указанном уровне детализации, не имеющие областей UV-развёртки, указывающих на чёрный пиксель в TextureMask.
Для поиска пикселей в текстуре используется UVChannel 0.

@Param SkeletalMesh: Скелетная сетка, которую требуется оптимизировать.
@Param LODIndex: Уровень детализации, который требуется оптимизировать.
@Param TextureMask: Текстура, содержащая маску разделения. При отсутствии чёрного пикселя треугольник разделяется, при наличии чёрного пикселя — сохраняется.
@Param Threshold: Порог для сравнения значения текстуры с нулём.

Результат — `` bool ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | const | — |
| `` TextureMask `` | `` UTexture2D* `` | — | — |
| `` Threshold `` | `` float `` | const | — |

`` /Script/SkeletalMeshEditor.SkeletalMeshEditorSubsystem:StripLODGeometry ``

