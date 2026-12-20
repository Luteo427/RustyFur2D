# RelativeBodyAnimInfo

[Все модули](README.md)

## `` RelativeBodyBakeAnimNotify:OnRelativeBodyDenseNotify ``

Интерфейс OnRelativeBodyDenseNotify для информации о контактирующей паре

@param MeshComp SkeletalMeshComponent источника
@param Animation Текущая анимация
@param NumSamplesIn Количество выборок в прописанных данных
@param BodyPairsIn Массив пар тел
@param BodyPairsSampleTimeIn Массив моментов времени выборок
@param BodyPairsLocalReferenceIn Массив локальных исходных положений ближайших вершин тел с учётом каждого тела (пары тел) и образцов
@param BodyPairsIsParentDominatesIn Массив, показывающий, разрешено ли родительскому телу двигаться (по одной записи на каждую пару тел)

`` /Script/RelativeBodyAnimInfo.RelativeBodyBakeAnimNotify:OnRelativeBodyDenseNotify ``

## `` RelativeBodyPerFrameAnimNotify:OnRelativeBodyAnimNotify ``

Интерфейс OnRelativeBodyAnimNotify для информации о контактирующей паре

@param SkeletalMesh SkeletalMesh источника содержит информацию PhysicsAsset
@param Body1 Тело области определения этой контактирующей пары
@param Body2 Контактирующее тело этой контактирующей пары
@param Loc1 Локальное исходное положение точки контакта в теле области определения
@param Loc2 Локальное исходное положение точки контакта в контактирующем теле

`` /Script/RelativeBodyAnimInfo.RelativeBodyPerFrameAnimNotify:OnRelativeBodyAnimNotify ``

## `` RelativePropsBakeAnimNotify:OnRelativePropsDenseNotify ``

Интерфейс OnRelativeBodyDenseNotify для информации о контактирующей паре

@param MeshComp SkeletalMeshComponent источника
@param Animation Текущая анимация
@param NumSamplesIn Количество выборок в прописанных данных
@param BodyPairsIn Массив пар тел
@param BodyPairsSampleTimeIn Массив моментов времени выборок
@param BodyPairsLocalReferenceIn Массив локальных исходных положений ближайших вершин тел с учётом каждого тела (пары тел) и образцов
@param BodyPairsIsParentDominatesIn Массив, показывающий, разрешено ли родительскому телу двигаться (по одной записи на каждую пару тел)

`` /Script/RelativeBodyAnimInfo.RelativePropsBakeAnimNotify:OnRelativePropsDenseNotify ``

