# SkeletalMerging

[Все модули](README.md)

## `` SkeletalMergingLibrary:MergeMeshes ``

Объединяет заданные сетки в одну.
@return Возвращает объединённую сетку (будет недействительна, если объединение не удалось).

Результат — `` USkeletalMesh* ``.

Категория — Mesh Merge.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Params `` | `` FSkeletalMeshMergeParams `` | out, reference, const | — |

`` /Script/SkeletalMerging.SkeletalMergingLibrary:MergeMeshes ``

## `` SkeletalMergingLibrary:MergeSkeletons ``

Объединяет скелеты предоставленных сеток в один.
@return Возвращает объединённый скелет

Результат — `` USkeleton* ``.

Категория — Skeleton Merge.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Params `` | `` FSkeletonMergeParams `` | out, reference, const | — |

`` /Script/SkeletalMerging.SkeletalMergingLibrary:MergeSkeletons ``

