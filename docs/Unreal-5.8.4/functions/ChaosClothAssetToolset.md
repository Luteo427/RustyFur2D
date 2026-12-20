# ChaosClothAssetToolset

[Все модули](README.md)

## `` ChaosClothAssetToolset:AssignClothingToSection ``

Привязывает ресурс одежды к определённому уровню детализации и секции скелетной сетки.
Повторяет действие редактора SkeletalMesh "Apply Clothing Data".
Вся одежда, уже привязанная к секции, сначала отвязывается.
@param SkeletalMeshPath Путь к объекту целевого ресурса USkeletalMesh.
@param ClothingAssetName Название ресурса одежды на сетке
 (например, из CreateClothingAsset или ListClothingAssets).
@param LodIndex Индекс LOD скелетной сетки для привязки.
@param SectionIndex Индекс секции в пределах LOD для привязки.
@param ClothingLodIndex Индекс LOD внутри ресурса одежды для привязки.
   Для типов, производных от ChaosClothAsset (bRequiresMatchingLodIndex == true в ListClothingAssets),
 передайте то же значение, что и LodIndex. Для UClothingAssetCommon передайте нужный LOD одежды
 (от 0 до NumClothingLods-1, как указано в ListClothingAssets).
@return True, если привязка выполнена успешно.

`` /Script/ChaosClothAssetToolset.ChaosClothAssetToolset:AssignClothingToSection ``

## `` ChaosClothAssetToolset:ConvertClothingAssetCommonToChaosClothAsset ``

Преобразует устаревший UClothingAssetCommon (ресурс ткани, созданный через UChaosClothingSimulationFactory)
в новый UChaosClothAsset, встроенный граф Dataflow которого повторяет значения устаревших UChaosClothConfig и
UChaosClothSharedSimConfig, с одним узлом WeightMap для каждой устаревшей карты весов.
@param SkeletalMeshPath Путь к объекту USkeletalMesh, которому принадлежит устаревший ресурс одежды.
@param ClothingAssetName Название UClothingAssetCommon на сетке (из ListClothingAssets).
@param OutputPackagePath Папка, в которой должен быть создан новый ресурс (например, "/Game/Cloth/").
@param AssetName Название нового ресурса; пустое значение — использовать вариант по умолчанию ("CA_Converted_<source>").
@return Путь к объекту нового UChaosClothAsset; пустое значение в случае ошибки.

`` /Script/ChaosClothAssetToolset.ChaosClothAssetToolset:ConvertClothingAssetCommonToChaosClothAsset ``

## `` ChaosClothAssetToolset:CreateClothingAsset ``

Создаёт UChaosClothAssetSKMClothingAsset из ресурса Chaos Cloth/Outfit Asset и добавляет его
в массив ресурсов одежды скелетной сетки, чтобы его можно было назначать секциям.
@param SkeletalMeshPath Путь к объекту целевого ресурса USkeletalMesh.
@param ChaosClothAssetPath Путь к объекту исходного UChaosClothAssetBase (ресурс ткани или костюма).
@return Список созданных ресурсов одежды или пустой список в случае ошибки.

`` /Script/ChaosClothAssetToolset.ChaosClothAssetToolset:CreateClothingAsset ``

## `` ChaosClothAssetToolset:GetSectionClothing ``

Возвращает название одежды, привязанной к определённой секции LOD, если такая есть.
@param SkeletalMeshPath Путь к объекту целевого ресурса USkeletalMesh.
@param LodIndex Индекс LOD скелетной сетки.
@param SectionIndex Индекс секции внутри LOD.
@return Название ресурса одежды или пустое значение, если ничего не привязано.

`` /Script/ChaosClothAssetToolset.ChaosClothAssetToolset:GetSectionClothing ``

## `` ChaosClothAssetToolset:ListClothingAssets ``

Возвращает сведения обо всех ресурсах одежды на скелетной сетке.
Используйте AssetName с AssignClothingToSection.
Проверьте bRequiresMatchingLodIndex, чтобы определить, как передавать ClothingLodIndex
  - true (ChaosClothAsset): передайте то же значение, что и LodIndex
  - false (UClothingAssetCommon): передайте любое значение в диапазоне [0, NumClothingLods-1]
@param SkeletalMeshPath Путь к объекту целевого ресурса USkeletalMesh.
@return Массив структур со сведениями о ресурсах одежды.

`` /Script/ChaosClothAssetToolset.ChaosClothAssetToolset:ListClothingAssets ``

## `` ChaosClothAssetToolset:RemoveClothingFromSection ``

Удаляет привязку одежды из определённой секции LOD на скелетной сетке.
Повторяет действие редактора SkeletalMesh "Remove Clothing Data".
@param SkeletalMeshPath Путь к объекту целевого ресурса USkeletalMesh.
@param LodIndex Индекс LOD скелетной сетки.
@param SectionIndex Индекс секции внутри LOD.
@return True, если привязка была найдена и удалена.

`` /Script/ChaosClothAssetToolset.ChaosClothAssetToolset:RemoveClothingFromSection ``

