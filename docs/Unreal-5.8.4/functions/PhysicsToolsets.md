# PhysicsToolsets

[Все модули](README.md)

## `` PhysicsAssetToolset:AddBody ``

Добавляет новое пустое тело для заданной кости.
@param PhysicsAsset Физический ресурс для изменения.
@param BoneName Название кости, для которой нужно добавить тело.

`` /Script/PhysicsToolsets.PhysicsAssetToolset:AddBody ``

## `` PhysicsAssetToolset:AddConstraint ``

Добавляет новое ограничение между двумя телами. Оба тела должны уже существовать.
@param PhysicsAsset Физический ресурс для изменения.
@param Bone1Name Название дочерней кости.
@param Bone2Name Название родительской кости.

`` /Script/PhysicsToolsets.PhysicsAssetToolset:AddConstraint ``

## `` PhysicsAssetToolset:CreateFromMesh ``

Создаёт физический ресурс из скелетной сетки, автоматически генерируя тела столкновений для
каждой кости. Ресурс размещается в той же папке, что и сетка, с суффиксом
"_PhysicsAsset".
@param MeshPath Путь к скелетной сетке в Каталоге ресурсов, например \'/Game/Characters/SKM_Hero\'.
@param bAssignToMesh Если true, назначает новый физический ресурс сетке.
@return Вновь созданный физический ресурс.

`` /Script/PhysicsToolsets.PhysicsAssetToolset:CreateFromMesh ``

## `` PhysicsAssetToolset:GetBodyMassScale ``

Возвращает множитель масштаба массы для заданного тела.
@param PhysicsAsset Физический ресурс для запроса.
@param BoneName Имя кости, тело которой требуется запросить.

`` /Script/PhysicsToolsets.PhysicsAssetToolset:GetBodyMassScale ``

## `` PhysicsAssetToolset:GetBodyNames ``

Возвращает имя кости для каждого твёрдого тела в физическом ресурсе.
@param PhysicsAsset Физический ресурс для запроса.
@return Список имён костей, по одному на каждое тело.

`` /Script/PhysicsToolsets.PhysicsAssetToolset:GetBodyNames ``

## `` PhysicsAssetToolset:GetBodyPhysicsMode ``

Возвращает режим симуляции физики для указанного тела.
@param PhysicsAsset Физический ресурс для запроса.
@param BoneName Имя кости, тело которой требуется запросить.

`` /Script/PhysicsToolsets.PhysicsAssetToolset:GetBodyPhysicsMode ``

## `` PhysicsAssetToolset:GetBodyShapes ``

Возвращает все формы столкновения, назначенные телу.
@param PhysicsAsset Физический ресурс для запроса.
@param BoneName Имя кости, формы тела которой требуется получить.
@return Список дескрипторов форм. Вызывает ошибку сценария, если для кости нет тела.

`` /Script/PhysicsToolsets.PhysicsAssetToolset:GetBodyShapes ``

## `` PhysicsAssetToolset:GetConstraints ``

Возвращает все ограничения в физическом ресурсе с их текущими угловыми пределами.
@param PhysicsAsset Физический ресурс для запроса.
@return Список дескрипторов ограничений.

`` /Script/PhysicsToolsets.PhysicsAssetToolset:GetConstraints ``

## `` PhysicsAssetToolset:RemoveBody ``

Удаляет тело для указанной кости вместе со всеми ограничениями, которые ссылаются на него.
Вызывает ошибку сценария, если значение ресурса физики пусто или для названия тела не существует тела.
@param PhysicsAsset Физический ресурс для изменения.
@param BoneName Название кости, тело которой нужно удалить.

`` /Script/PhysicsToolsets.PhysicsAssetToolset:RemoveBody ``

## `` PhysicsAssetToolset:RemoveConstraint ``

Удаляет ограничение между двумя телами.
@param PhysicsAsset Физический ресурс для изменения.
@param Bone1Name Название дочерней кости.
@param Bone2Name Название родительской кости.

`` /Script/PhysicsToolsets.PhysicsAssetToolset:RemoveConstraint ``

## `` PhysicsAssetToolset:RemoveShape ``

Удаляет примитив коллизии из тела по названию.
@param PhysicsAsset Физический ресурс для изменения.
@param BoneName Название кости, тело которой нужно изменить.
@param ShapeName Название удаляемой формы.

`` /Script/PhysicsToolsets.PhysicsAssetToolset:RemoveShape ``

## `` PhysicsAssetToolset:SetBodyMassScale ``

Задаёт множитель масштаба массы для заданного тела.
@param PhysicsAsset Физический ресурс для изменения.
@param BoneName Название кости, тело которой нужно изменить.
@param MassScale Множитель, применяемый к вычисленной массе. Должно быть больше нуля.

`` /Script/PhysicsToolsets.PhysicsAssetToolset:SetBodyMassScale ``

## `` PhysicsAssetToolset:SetBodyPhysicsMode ``

Задаёт режим симуляции физики для заданного тела.
@param PhysicsAsset Физический ресурс для изменения.
@param BoneName Название кости, тело которой нужно изменить.
@param Mode Желаемый режим симуляции.

`` /Script/PhysicsToolsets.PhysicsAssetToolset:SetBodyPhysicsMode ``

## `` PhysicsAssetToolset:SetBox ``

Добавляет или заменяет примитив коллизии кубоида на теле.
Если какая-либо форма с указанным названием уже существует на теле, она удаляется первой.
@param PhysicsAsset Физический ресурс для изменения.
@param BoneName Название кости, тело которой нужно изменить.
@param ShapeName Название, которое однозначно идентифицирует эту форму на теле.
@param Center Центр кубоида в локальном пространстве кости (см).
@param Rotation Ориентация кубоида в локальном пространстве кости.
@param ExtentX Полная протяжённость вдоль локальной оси X (см). Должно быть больше нуля.
@param ExtentY Полная протяжённость вдоль локальной оси Y (см). Должно быть больше нуля.
@param ExtentZ Полная протяжённость вдоль локальной оси Z (см). Должно быть больше нуля.

`` /Script/PhysicsToolsets.PhysicsAssetToolset:SetBox ``

## `` PhysicsAssetToolset:SetCapsule ``

Добавляет или заменяет примитив коллизии капсулы на теле.
Если какая-либо форма с указанным названием уже существует на теле, она удаляется первой.
Длинная ось капсулы — это её локальная ось Z после применения вращения.
@param PhysicsAsset Физический ресурс для изменения.
@param BoneName Название кости, тело которой нужно изменить.
@param ShapeName Название, которое однозначно идентифицирует эту форму на теле.
@param Center Центр капсулы в локальном пространстве кости (см).
@param Rotation Ориентация капсулы в локальном пространстве кости.
@param Radius Радиус оконечных полусфер капсулы (см). Должно быть больше нуля.
@param Length Длина цилиндрической секции (см). Должно быть неотрицательным.
  Общая высота капсулы = длина + 2 * радиус.

`` /Script/PhysicsToolsets.PhysicsAssetToolset:SetCapsule ``

## `` PhysicsAssetToolset:SetConstraintLimits ``

Обновляет угловые ограничения для существующего ограничения.
@param PhysicsAsset Физический ресурс для изменения.
@param Info Дескриптор ограничения. Bone1Name и Bone2Name идентифицируют ограничение.

`` /Script/PhysicsToolsets.PhysicsAssetToolset:SetConstraintLimits ``

## `` PhysicsAssetToolset:SetSphere ``

Добавляет или заменяет примитив коллизии сферы на теле.
Если какая-либо форма с указанным названием уже существует на теле, она удаляется первой.
@param PhysicsAsset Физический ресурс для изменения.
@param BoneName Название кости, тело которой нужно изменить.
@param ShapeName Название, которое однозначно идентифицирует эту форму на теле.
@param Center Центр сферы в локальном пространстве кости (см).
@param Radius Радиус сферы (см). Должно быть больше нуля.

`` /Script/PhysicsToolsets.PhysicsAssetToolset:SetSphere ``

