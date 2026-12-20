# WaterAdvanced

[Все модули](README.md)

## `` ShallowWaterSubsystem:AddCollisionTrackerForActor ``

@param MaxLifespan    Максимальный срок существования в случае, когда функция RemoveCollisionTrackerForActor() не вызывалась при уничтожении трекера, что может привести к тому, что симуляция будет оставаться активной бесконечно

`` /Script/WaterAdvanced.ShallowWaterSubsystem:AddCollisionTrackerForActor ``

## `` ShallowWaterSubsystem:GetAllOverlappingWaterBodiesAndUpdateCollisionTrackers ``

WaterBody используется для следующего:
    получение текстуры данных воды;
    получение зоны воды;
    получение проекции расположения персонажа на поверхности воды;
    проверка нахождения персонажа или транспортного средства в воде
@return Водоём, к которому прикасается наиболее значимая пешка. Если она недоступна, пытаться найти водоём, с которым соприкасаются ближайшие пешки, отсортированные по значимости.

`` /Script/WaterAdvanced.ShallowWaterSubsystem:GetAllOverlappingWaterBodiesAndUpdateCollisionTrackers ``

## `` ShallowWaterSubsystem:SetWaterBodyMIDParameters ``

Задайте вручную параметры MID для водоёмов, прежде чем с ними столкнутся какие-либо пешки или CollisionTrackers

`` /Script/WaterAdvanced.ShallowWaterSubsystem:SetWaterBodyMIDParameters ``

