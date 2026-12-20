# NaniteAssemblyEditorUtils

[Все модули](README.md)

## `` NaniteAssemblyBuilder:AddMaterialSlot ``

Создаёт ячейку материала в указанной группе ячеек материалов с заданным материалом. Если в качестве названия
ячейки указано "None", то полученной ячейке материала будет присвоено название материала.

`` /Script/NaniteAssemblyEditorUtils.NaniteAssemblyBuilder:AddMaterialSlot ``

## `` NaniteAssemblyBuilder:AddMaterialSlotGroup ``

Создаёт новую группу ячеек материалов в конструкторе, что позволяет выбирать, материалы каких
частей сборки можно объединять. Использовать возвращаемое значение при добавлении части в сборку.

`` /Script/NaniteAssemblyEditorUtils.NaniteAssemblyBuilder:AddMaterialSlotGroup ``

## `` NaniteAssemblyBuilder:GetTargetMeshObject ``

Получает целевой объект текущей сборки

`` /Script/NaniteAssemblyEditorUtils.NaniteAssemblyBuilder:GetTargetMeshObject ``

## `` NaniteAssemblyBuilder:IsBuildingAssembly ``

Возвращает сведения о том, находится ли этот объект в середине сборки

`` /Script/NaniteAssemblyEditorUtils.NaniteAssemblyBuilder:IsBuildingAssembly ``

## `` NaniteAssemblySkeletalMeshBuilder:AddAssemblyPart ``

Добавляет экземпляр указанной сетки в сборку с заданной привязкой

`` /Script/NaniteAssemblyEditorUtils.NaniteAssemblySkeletalMeshBuilder:AddAssemblyPart ``

## `` NaniteAssemblySkeletalMeshBuilder:AddAssemblyParts ``

Добавляет экземпляры указанной сетки в сборку с заданными привязками

`` /Script/NaniteAssemblyEditorUtils.NaniteAssemblySkeletalMeshBuilder:AddAssemblyParts ``

## `` NaniteAssemblySkeletalMeshBuilder:AddBoneInfluenceByName ``

Пытается добавить влияние кости к привязке скелетной сетки на основе названия кости.

`` /Script/NaniteAssemblyEditorUtils.NaniteAssemblySkeletalMeshBuilder:AddBoneInfluenceByName ``

## `` NaniteAssemblySkeletalMeshBuilder:BeginEditSkeletalMeshAssemblyBuild ``

Создаёт конструктор скелетной сетки сборки Nanite для добавления частей сборки к указанной скелетной сетке или для замены её
частей сборки, если это уже существующая сетка сборки Nanite.

`` /Script/NaniteAssemblyEditorUtils.NaniteAssemblySkeletalMeshBuilder:BeginEditSkeletalMeshAssemblyBuild ``

## `` NaniteAssemblySkeletalMeshBuilder:BeginNewSkeletalMeshAssemblyBuild ``

Создаёт конструктор скелетной сетки сборки Nanite для генерации нового ресурса скелетной сетки. Для этого необходимо дублировать базовую сетку с действительным
скелетом.

`` /Script/NaniteAssemblyEditorUtils.NaniteAssemblySkeletalMeshBuilder:BeginNewSkeletalMeshAssemblyBuild ``

## `` NaniteAssemblySkeletalMeshBuilder:CreateBindingByBoneName ``

Пытается создать новую привязку части скелетной сетки к кости с указанным названием. В случае влияния нескольких костей следует использовать
`AddBoneInfluenceByName` для каждой дополнительной кости.

`` /Script/NaniteAssemblyEditorUtils.NaniteAssemblySkeletalMeshBuilder:CreateBindingByBoneName ``

## `` NaniteAssemblySkeletalMeshBuilder:CreateBindingBySocketName ``

Пытается создать новую привязку части скелетной сетки к держателю с указанным названием.
Предупреждение! При создании привязки к держателю не следует добавлять в неё влияние дополнительных костей, т. к. в противном случае прикрепление будет плохо выглядеть.

`` /Script/NaniteAssemblyEditorUtils.NaniteAssemblySkeletalMeshBuilder:CreateBindingBySocketName ``

## `` NaniteAssemblySkeletalMeshBuilder:FinishAssemblyBuild ``

Завершает сборку и возвращает готовую сетку этой сборки.

`` /Script/NaniteAssemblyEditorUtils.NaniteAssemblySkeletalMeshBuilder:FinishAssemblyBuild ``

## `` NaniteAssemblyStaticMeshBuilder:AddAssemblyPart ``

Добавляет экземпляр указанной сетки в сборку с заданным локальным преобразованием

`` /Script/NaniteAssemblyEditorUtils.NaniteAssemblyStaticMeshBuilder:AddAssemblyPart ``

## `` NaniteAssemblyStaticMeshBuilder:AddAssemblyParts ``

Добавляет экземпляры указанной сетки в сборку с заданными локальными преобразованиями

`` /Script/NaniteAssemblyEditorUtils.NaniteAssemblyStaticMeshBuilder:AddAssemblyParts ``

## `` NaniteAssemblyStaticMeshBuilder:AddAssemblyPartsFromComponent ``

Добавляет сетки, материалы и экземпляры указанного компонента в сборку.
Если исходный объект указан, все преобразования экземпляров компонента будут выполняться относительно
мирового преобразования этого объекта, а OriginTransform будет считаться относительным по отношению к мировому преобразованию исходного объекта.

`` /Script/NaniteAssemblyEditorUtils.NaniteAssemblyStaticMeshBuilder:AddAssemblyPartsFromComponent ``

## `` NaniteAssemblyStaticMeshBuilder:BeginEditStaticMeshAssemblyBuild ``

Создаёт конструктор статичной сетки сборки Nanite для добавления частей сборки к указанной статичной сетке или для замены её
частей сборки, если это уже существующая сетка сборки Nanite.

`` /Script/NaniteAssemblyEditorUtils.NaniteAssemblyStaticMeshBuilder:BeginEditStaticMeshAssemblyBuild ``

## `` NaniteAssemblyStaticMeshBuilder:BeginNewStaticMeshAssemblyBuild ``

Создаёт конструктор статичной сетки сборки Nanite для генерации нового ресурса статичной сетки.

`` /Script/NaniteAssemblyEditorUtils.NaniteAssemblyStaticMeshBuilder:BeginNewStaticMeshAssemblyBuild ``

## `` NaniteAssemblyStaticMeshBuilder:FinishAssemblyBuild ``

Завершает сборку и возвращает готовую сетку этой сборки.

`` /Script/NaniteAssemblyEditorUtils.NaniteAssemblyStaticMeshBuilder:FinishAssemblyBuild ``

