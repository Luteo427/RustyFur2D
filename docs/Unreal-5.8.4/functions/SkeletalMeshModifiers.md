# SkeletalMeshModifiers

[Все модули](README.md)

## `` SkeletonModifier:AddBone ``

Создаёт новую кость в иерархии скелета для требуемого преобразования.
@param InBoneName Название новой кости.
@param InParentName Название родительского элемента новой кости.
@param InTransform Локальное преобразование по умолчанию в пространстве родительского элемента.
@return \c имеет значение true, если операция выполнена успешно, в противном случае — false.

Результат — `` bool ``.

Категория — Skeleton.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBoneName `` | `` FName `` | const | — |
| `` InParentName `` | `` FName `` | const | — |
| `` InTransform `` | `` FTransform `` | out, reference, const | — |

`` /Script/SkeletalMeshModifiers.SkeletonModifier:AddBone ``

## `` SkeletonModifier:AddBones ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Skeleton.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBonesName `` | `` TArray<FName> `` | out, reference, const | — |
| `` InParentsName `` | `` TArray<FName> `` | out, reference, const | — |
| `` InTransforms `` | `` TArray<FTransform> `` | out, reference, const | — |

`` /Script/SkeletalMeshModifiers.SkeletonModifier:AddBones ``

## `` SkeletonModifier:CommitSkeletonToSkeletalMesh ``

Применяет изменения скелета к скелетной сетке.
@return true, если фиксация выполнена успешно.

Результат — `` bool ``.

Категория — Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/SkeletalMeshModifiers.SkeletonModifier:CommitSkeletonToSkeletalMesh ``

## `` SkeletonModifier:GetAllBoneNames ``

Получить все названия костей
@return \c Список всех названий костей

Результат — `` TArray<FName> ``.

Категория — Skeleton.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SkeletalMeshModifiers.SkeletonModifier:GetAllBoneNames ``

## `` SkeletonModifier:GetBoneTransform ``

Получить преобразование кости
@param InBoneName Текущее название кости.
@param bGlobal Должны возвращаться пространство родительского элемента или глобальное преобразование.
@return \c Текущее преобразование кости

Результат — `` FTransform ``.

Категория — Skeleton.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBoneName `` | `` FName `` | const | — |
| `` bGlobal `` | `` bool `` | const | `` false `` |

`` /Script/SkeletalMeshModifiers.SkeletonModifier:GetBoneTransform ``

## `` SkeletonModifier:GetChildrenNames ``

Получить названия дочерних элементов
@param InBoneName Название родительского элемента.
@param bRecursive Если true, также рекурсивно добавляются дочерние элементы на более низких уровнях иерархии.
@return \c Список названий дочерних элементов

Результат — `` TArray<FName> ``.

Категория — Skeleton.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBoneName `` | `` FName `` | const | — |
| `` bRecursive `` | `` bool `` | const | `` false `` |

`` /Script/SkeletalMeshModifiers.SkeletonModifier:GetChildrenNames ``

## `` SkeletonModifier:GetParentName ``

Получить название родительского объекта
@param InBoneName Название текущей кости.
@return \c Название родительского объекта текущей кости

Результат — `` FName ``.

Категория — Skeleton.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBoneName `` | `` FName `` | const | — |

`` /Script/SkeletalMeshModifiers.SkeletonModifier:GetParentName ``

## `` SkeletonModifier:MirrorBone ``

Отразить кости
@param InBoneName Название новой кости.
@param InOptions Параметры отражения
@return \c true, если операция выполнена успешно, в противном случае — false.

Результат — `` bool ``.

Категория — Skeleton.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBoneName `` | `` FName `` | const | — |
| `` InOptions `` | `` FMirrorOptions `` | out, reference, const | `` () `` |

`` /Script/SkeletalMeshModifiers.SkeletonModifier:MirrorBone ``

## `` SkeletonModifier:MirrorBones ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Skeleton.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBonesName `` | `` TArray<FName> `` | out, reference, const | — |
| `` InOptions `` | `` FMirrorOptions `` | out, reference, const | `` () `` |

`` /Script/SkeletalMeshModifiers.SkeletonModifier:MirrorBones ``

## `` SkeletonModifier:OrientBone ``

Выровнять кости
@param InBoneName Текущее название кости.
@param InOptions Параметры ориентации
@return \c true, если операция выполнена успешно, в противном случае — false.

Результат — `` bool ``.

Категория — Skeleton.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBoneName `` | `` FName `` | const | — |
| `` InOptions `` | `` FOrientOptions `` | out, reference, const | `` () `` |

`` /Script/SkeletalMeshModifiers.SkeletonModifier:OrientBone ``

## `` SkeletonModifier:OrientBones ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Skeleton.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBoneNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` InOptions `` | `` FOrientOptions `` | out, reference, const | `` () `` |

`` /Script/SkeletalMeshModifiers.SkeletonModifier:OrientBones ``

## `` SkeletonModifier:ParentBone ``

Родительские кости
@param InBoneName Название текущей кости.
@param InParentName Название нового родительского элемента (Name_NONE, чтобы отменить привязку к родительскому элементу).
@return \c имеет значение true, если операция выполнена успешно, в противном случае — false.

Результат — `` bool ``.

Категория — Skeleton.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBoneName `` | `` FName `` | const | — |
| `` InParentName `` | `` FName `` | const | — |

`` /Script/SkeletalMeshModifiers.SkeletonModifier:ParentBone ``

## `` SkeletonModifier:ParentBones ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Skeleton.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBoneNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` InParentNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/SkeletalMeshModifiers.SkeletonModifier:ParentBones ``

## `` SkeletonModifier:RemoveBone ``

Удалить кость в иерархии скелета
@param InBoneName Название новой кости.
@param bRemoveChildren Удалить дочерние элементы рекурсивно.
@return \c имеет значение true, если операция выполнена успешно, в противном случае — false.

Результат — `` bool ``.

Категория — Skeleton.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBoneName `` | `` FName `` | const | — |
| `` bRemoveChildren `` | `` bool `` | const | — |

`` /Script/SkeletalMeshModifiers.SkeletonModifier:RemoveBone ``

## `` SkeletonModifier:RemoveBones ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Skeleton.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBoneNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` bRemoveChildren `` | `` bool `` | const | — |

`` /Script/SkeletalMeshModifiers.SkeletonModifier:RemoveBones ``

## `` SkeletonModifier:RenameBone ``

Переименовать кости
@param InOldBoneName Текущее название кости.
@param InNewBoneName Название новой кости.
@return \c имеет значение true, если операция выполнена успешно, в противном случае — false.

Результат — `` bool ``.

Категория — Skeleton.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOldBoneName `` | `` FName `` | const | — |
| `` InNewBoneName `` | `` FName `` | const | — |

`` /Script/SkeletalMeshModifiers.SkeletonModifier:RenameBone ``

## `` SkeletonModifier:RenameBones ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Skeleton.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOldBoneNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` InNewBoneNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/SkeletalMeshModifiers.SkeletonModifier:RenameBones ``

## `` SkeletonModifier:SetBoneTransform ``

Устанавливает предпочтительное локальное преобразование кости
@param InBoneName Название новой кости, которую нужно переместить.
@param InNewTransform Новое локальное преобразование в пространстве родительского элемента кости.
@param bMoveChildren Распространить новое преобразование на дочерние элементы
@return \c true, если операция выполнена успешно, в противном случае — false.

Результат — `` bool ``.

Категория — Skeleton.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBoneName `` | `` FName `` | const | — |
| `` InNewTransform `` | `` FTransform `` | out, reference, const | — |
| `` bMoveChildren `` | `` bool `` | const | — |

`` /Script/SkeletalMeshModifiers.SkeletonModifier:SetBoneTransform ``

## `` SkeletonModifier:SetBonesTransforms ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Skeleton.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBoneNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` InNewTransforms `` | `` TArray<FTransform> `` | out, reference, const | — |
| `` bMoveChildren `` | `` bool `` | const | — |

`` /Script/SkeletalMeshModifiers.SkeletonModifier:SetBonesTransforms ``

## `` SkeletonModifier:SetSkeletalMesh ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSkeletalMesh `` | `` USkeletalMesh* `` | — | — |

`` /Script/SkeletalMeshModifiers.SkeletonModifier:SetSkeletalMesh ``

## `` SkinWeightModifier:CommitWeightsToSkeletalMesh ``

Фактически применяет модификации веса к скелетной сетке. Это действие создаёт транзакцию отмены действия.
Ресурс скелетной сетки будет изменён, однако сохранение ресурса остаётся на усмотрение пользователя.
@return получает значение true, если значения веса были применены к скелетной сетке, в противном случае — false

Результат — `` bool ``.

Категория — Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/SkeletalMeshModifiers.SkinWeightModifier:CommitWeightsToSkeletalMesh ``

## `` SkinWeightModifier:EnforceMaxInfluences ``

Удаляет наименьшие влияния, чтобы каждая вершина не имела веса для большего числа влияний, чем MaxInfluences.
Влияния с наименьшим весом исключаются первыми.
@param MaxInfluences Максимальное количество влияний, разрешённое для каждой вершины в сетке. При передаче значения –1 будет использоваться количество MaxInfluences для всего проекта.
@return получает значение true, если влияния были удалены, в противном случае — false

Результат — `` bool ``.

Категория — Weights.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaxInfluences `` | `` int32 `` | const | `` -1 `` |

`` /Script/SkeletalMeshModifiers.SkinWeightModifier:EnforceMaxInfluences ``

## `` SkinWeightModifier:GetAllBoneNames ``

Получить массив всех названий костей в скелетной сетке.
@return массив названий костей

Результат — `` TArray<FName> ``.

Категория — Mesh Query.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/SkeletalMeshModifiers.SkinWeightModifier:GetAllBoneNames ``

## `` SkinWeightModifier:GetNumVertices ``

Получить общее количество вершин в скелетной сетке.
@return целочисленное значение, количество вершин

Результат — `` int32 ``.

Категория — Mesh Query.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/SkeletalMeshModifiers.SkinWeightModifier:GetNumVertices ``

## `` SkinWeightModifier:GetSkeletalMesh ``

Получить ссылку на скелетную сетку, которая была загружена
@return USkeletalMesh* — загруженная или null

Результат — `` USkeletalMesh* ``.

Категория — Mesh.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/SkeletalMeshModifiers.SkinWeightModifier:GetSkeletalMesh ``

## `` SkinWeightModifier:GetVertexWeights ``

Получить все веса костей для одиночной вершины.
@param VertexID индекс вершины
@return ассоциативный массив значений названия кости к весу для всех костей, влияющих на указанную вершину.

Результат — `` TMap<FName,float> ``.

Категория — Weights.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexID `` | `` int32 `` | const | — |

`` /Script/SkeletalMeshModifiers.SkinWeightModifier:GetVertexWeights ``

## `` SkinWeightModifier:NormalizeAllWeights ``

Нормализовать значения веса на всех вершинах в сетке.
@return true, если нормализация выполнялась, в противном случае — false

Результат — `` bool ``.

Категория — Weights.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/SkeletalMeshModifiers.SkinWeightModifier:NormalizeAllWeights ``

## `` SkinWeightModifier:NormalizeVertexWeights ``

Нормализовать значения веса на указанной вершине.
@param VertexID индекс вершины для нормализации значений веса
@return true, если нормализация выполнялась, в противном случае — false

Результат — `` bool ``.

Категория — Weights.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexID `` | `` int32 `` | const | — |

`` /Script/SkeletalMeshModifiers.SkinWeightModifier:NormalizeVertexWeights ``

## `` SkinWeightModifier:PruneAllWeights ``

Удалить все значения веса ниже указанного порогового значения на всех вершинах.
@param WeightThreshold значения веса вершин ниже этого значения будут удалены.
@return получает значение true, если влияния были удалены, в противном случае — false

Результат — `` bool ``.

Категория — Weights.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WeightThreshold `` | `` float `` | const | — |

`` /Script/SkeletalMeshModifiers.SkinWeightModifier:PruneAllWeights ``

## `` SkinWeightModifier:PruneVertexWeights ``

Удалить все значения веса ниже указанного порогового значения на заданной вершине.
Отсекаемые влияния больше не будут получать значение веса при нормализации.
@param VertexID индекс вершины для отсечения значений веса
@param WeightThreshold значения веса вершин ниже этого значения будут удалены.
@return получает значение true, если влияния были удалены, в противном случае — false

Результат — `` bool ``.

Категория — Weights.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexID `` | `` int32 `` | const | — |
| `` WeightThreshold `` | `` float `` | const | — |

`` /Script/SkeletalMeshModifiers.SkinWeightModifier:PruneVertexWeights ``

## `` SkinWeightModifier:SetSkeletalMesh ``

Следует вызывать это в первую очередь, чтобы загрузить значения веса для скелетной сетки для быстрого редактирования.
@param InMesh — Загружаемый ресурс скелетной сетки для редактирования значений веса
@return bool — true, если значения веса сетки были успешно загружены.

Результат — `` bool ``.

Категория — Mesh.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMesh `` | `` USkeletalMesh* `` | — | — |

`` /Script/SkeletalMeshModifiers.SkinWeightModifier:SetSkeletalMesh ``

## `` SkinWeightModifier:SetVertexWeights ``

Установить значения веса костей для одиночной вершины. Значения веса хранятся в том виде, в котором они были предоставлены, и не подвергаются нормализации до тех пор, пока не происходит вызов
"CommitWeightsToSkeletalMesh()" или "NormalizeVertexWeights()".
@param VertexID индекс вершины
@param InWeights сопоставление названий кости к весу для всех костей, которые оказывают влияние на указанную вершину, т. е. {"Head": 0.6, "Neck": 0.4}
@param bReplaceAll если true, то все значения веса на этой вершине будут заменены на вводные значения веса. По умолчанию — false.

Результат — `` bool ``.

Категория — Weights.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VertexID `` | `` int32 `` | const | — |
| `` InWeights `` | `` TMap<FName,float> `` | out, reference, const | — |
| `` bReplaceAll `` | `` bool `` | const | `` false `` |

`` /Script/SkeletalMeshModifiers.SkinWeightModifier:SetVertexWeights ``

