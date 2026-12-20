# LevelSnapshotFilters

[Все модули](README.md)

## `` LevelSnapshotBlueprintFilter:IsActorValid ``

@return Учитывать или нет актор при снимке состояния уровня.

`` /Script/LevelSnapshotFilters.LevelSnapshotBlueprintFilter:IsActorValid ``

## `` LevelSnapshotBlueprintFilter:IsAddedActorValid ``

Эта функция вызывается, если после создания снимка состояния в мир был добавлен актор.
@return Необходимость отслеживания добавленного актора.

`` /Script/LevelSnapshotFilters.LevelSnapshotBlueprintFilter:IsAddedActorValid ``

## `` LevelSnapshotBlueprintFilter:IsAddedComponentValid ``

Эта функция вызывается, если после создания снимка состояния в мир был добавлен какой-либо компонент.
@return Необходимость отслеживания добавленного компонента

`` /Script/LevelSnapshotFilters.LevelSnapshotBlueprintFilter:IsAddedComponentValid ``

## `` LevelSnapshotBlueprintFilter:IsDeletedActorValid ``

Эта функция вызывается, если после создания снимка состояния актор удалён из мира.
@return Необходимость отслеживания удалённого актора

`` /Script/LevelSnapshotFilters.LevelSnapshotBlueprintFilter:IsDeletedActorValid ``

## `` LevelSnapshotBlueprintFilter:IsDeletedComponentValid ``

Эта функция вызывается, если после создания снимка состояния компонент был удалён из актора.
@return Необходимость отслеживания удалённого компонента

`` /Script/LevelSnapshotFilters.LevelSnapshotBlueprintFilter:IsDeletedComponentValid ``

## `` LevelSnapshotBlueprintFilter:IsPropertyValid ``

@return Возвращает сведения о необходимости учитывать это свойство при откате к версии в снимке состояния.

`` /Script/LevelSnapshotFilters.LevelSnapshotBlueprintFilter:IsPropertyValid ``

## `` NegationFilter:CreateChild ``

Создаёт экземпляр дочернего элемента.
Если требуется сохранить этот фильтр, следует использовать эту функцию вместо SetExternalChild;

`` /Script/LevelSnapshotFilters.NegationFilter:CreateChild ``

## `` NegationFilter:SetExternalChild ``

Создаёт экземпляр дочернего элемента.
Если вы планируете сохранить этот фильтр, следует использовать CreateChild;

`` /Script/LevelSnapshotFilters.NegationFilter:SetExternalChild ``

## `` ParentFilter:AddChild ``

Добавляет уже созданный дочерний элемент к этому фильтру

Если вы намереваетесь сохранить свой фильтр, добавьте дочерние элементы, используя CreateChild.

`` /Script/LevelSnapshotFilters.ParentFilter:AddChild ``

## `` ParentFilter:CreateChild ``

Создаёт дочерний элемент и добавляет его в этот фильтр.
Если требуется сохранить фильтр, следует добавить дочерние элементы с помощью этой функции.

`` /Script/LevelSnapshotFilters.ParentFilter:CreateChild ``

## `` ParentFilter:GetChildren ``

Получает дочерние элементы в этом фильтре

`` /Script/LevelSnapshotFilters.ParentFilter:GetChildren ``

## `` ParentFilter:RemovedChild ``

Удаляет дочерний элемент из этого фильтра

`` /Script/LevelSnapshotFilters.ParentFilter:RemovedChild ``

## `` PropertyBlueprintFunctionLibrary:GetActorClassFromDeletedParams ``

Находит класс актора из указанного FIsDeletedActorValidParams. Используйте эту функцию для расширенных запросов фильтра

`` /Script/LevelSnapshotFilters.PropertyBlueprintFunctionLibrary:GetActorClassFromDeletedParams ``

## `` PropertyBlueprintFunctionLibrary:GetPropertyName ``

Получает только название свойства.

`` /Script/LevelSnapshotFilters.PropertyBlueprintFunctionLibrary:GetPropertyName ``

## `` PropertyBlueprintFunctionLibrary:GetPropertyOriginPath ``

Возвращает путь, содержащий информацию о том, какой класс объявляет свойство.

`` /Script/LevelSnapshotFilters.PropertyBlueprintFunctionLibrary:GetPropertyOriginPath ``

## `` PropertyBlueprintFunctionLibrary:LoadSnapshotActor ``

Загружает актор, идентифицированный параметрами. Эту функцию можно использовать для расширенных запросов фильтра.

`` /Script/LevelSnapshotFilters.PropertyBlueprintFunctionLibrary:LoadSnapshotActor ``

