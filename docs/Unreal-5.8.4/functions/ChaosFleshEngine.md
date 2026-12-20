# ChaosFleshEngine

[Все модули](README.md)

## `` DeformableSolverComponent:ResetSimulationProperties ``

Остановить симуляцию и оставить ткань в её последней позе.

`` /Script/ChaosFleshEngine.DeformableSolverComponent:ResetSimulationProperties ``

## `` DeformableTetrahedralComponent:GetSimSpaceBoneNameOptions ``

Возвращает список названий костей в выбранной в данный момент скелетной сетке.

`` /Script/ChaosFleshEngine.DeformableTetrahedralComponent:GetSimSpaceBoneNameOptions ``

## `` DeformableTetrahedralComponent:GetSkeletalMeshBindingPositions ``

@deprecated Использовать GetSkeletalMeshEmbeddedPositions() вместо этого параметра.

`` /Script/ChaosFleshEngine.DeformableTetrahedralComponent:GetSkeletalMeshBindingPositions ``

## `` DeformableTetrahedralComponent:GetSkeletalMeshEmbeddedPositions ``

Получить текущие положения в иерархии преобразований из \c TargetDeformationSkeleton,
деформированного тетраэдрической сеткой.  Результаты могут быть представлены в виде положений/дельт
в пространстве мира, положений/дельт в пространстве компонента или положений/дельт в пространстве кости.  Если требуется пространство кости, то параметр \p TargetBone
должен указывать используемую кость. TargetDeformationSkeletonOffset — это преобразование смещения,
которое перемещает \c TargetDeformationSkeleton для совмещения с сеткой плоти.

`` /Script/ChaosFleshEngine.DeformableTetrahedralComponent:GetSkeletalMeshEmbeddedPositions ``

## `` DeformableTetrahedralComponent:SetRestCollection ``

RestCollection

`` /Script/ChaosFleshEngine.DeformableTetrahedralComponent:SetRestCollection ``

