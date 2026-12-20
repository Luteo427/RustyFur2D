# InstancedActors

[Все модули](README.md)

## `` InstancedActorsComponent:HasMassEntity ``

Возвращает значение true, если этот актор был создан системой экземпляра актора для массовой сущности.
На серверах MassEntityHandle задаётся в UInstancedActorsComponent::InitializeComponent (до BeginPlay компонента)
На клиентах MassEntityHandle задаётся после BeginPlay компонента, поскольку связь между сущностью и актором не устанавливается
до их копирования актора на клиент (с получением BeginPlay в процессе копирования) *И* попытки симуляции массы на клиенте
для создания самого актора, после чего дубликат актора возвращается для запроса создания на клиенте.

`` /Script/InstancedActors.InstancedActorsComponent:HasMassEntity ``

## `` InstancedActorsData:SetInstanceTransform ``

Установка/обновление преобразования экземпляра.

`` /Script/InstancedActors.InstancedActorsData:SetInstanceTransform ``

## `` InstancedActorsSubsystem:InstanceActor ``

Добавляет экземпляр ActorClass в расположение InstanceTransform посредством создания или повторного использования AInstancedActorsManager в расположении ячейки решётки InstanceTransform.
* @param AdditionalInstanceTags Игровые теги, которые будут добавляться к FInstancedActorsSettings::GameplayTags на основе классов
@see UInstancedActorsProjectSettings::GridSize

`` /Script/InstancedActors.InstancedActorsSubsystem:InstanceActor ``

## `` InstancedActorsSubsystem:RemoveActorInstance ``

Удаляет все данные экземпляра для InstanceHandle.

Просто добавляет этот экземпляр во FreeList, в результате чего увеличивается расход ресурсов процессом в среде выполнения до создания экземпляра.

@param InstanceHandle         Удаляемый экземпляр
@param bDestroyManagerIfEmpty Если true, и если InstanceHandle — последний экземпляр в своём диспетчере, уничтожить
                              непустой диспетчер. Неявно очищает FreeList, сохраняемый для каждого диспетчера.
                              При любом последующем добавлении экземпляра будет создан новый диспетчер.
@see Команда консоли IA.CompactInstances

`` /Script/InstancedActors.InstancedActorsSubsystem:RemoveActorInstance ``

