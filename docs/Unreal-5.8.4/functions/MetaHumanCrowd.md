# MetaHumanCrowd

[Все модули](README.md)

## `` MetaHumanCrowdAppearanceProvider:AcquireAppearance ``

Вызывается для каждой новой сущности толпы, чтобы определить, какой внешний вид она должна использовать.

@param Subsystem Владеющая подсистема представления; полезна для регистрации дополнительных
 экземпляров по требованию.
@param SpawnLocation Местоположение в пространстве мира, где создаётся сущность.
@return Дескриптор, ранее полученный из RegisterInstance. Возврат
 недопустимого дескриптора приводит к откату к пулу CharacterInstances типажа, если
 он задан; в противном случае сущность остаётся без внешнего вида.

`` /Script/MetaHumanCrowd.MetaHumanCrowdAppearanceProvider:AcquireAppearance ``

## `` MetaHumanCrowdAppearanceProvider:Initialize ``

Вызывается один раз, когда этот поставщик впервые создаётся для мира.

Массив PreRegisteredInstances содержит экземпляры MetaHuman, которые уже были
зарегистрированы в подсистеме до создания этого поставщика — обычно это содержимое
свойства CharacterInstances типажа. Чтобы получить их дескрипторы, вызовите
Subsystem->TryGetAppearanceHandleForInstance(MHI).

Используйте эту возможность, чтобы собрать дополнительные MHI, которые нужно добавить в пул, и
вызовите Subsystem->RegisterInstance для каждого из них.

`` /Script/MetaHumanCrowd.MetaHumanCrowdAppearanceProvider:Initialize ``

## `` MetaHumanCrowdAppearanceProvider:OnEntityDespawned ``

Вызывается, когда сущность, которой этот поставщик назначил внешний вид, удаляется.

Не срабатывает при временной невидимости, вызванной LOD, а только когда сама сущность
уничтожается.

`` /Script/MetaHumanCrowd.MetaHumanCrowdAppearanceProvider:OnEntityDespawned ``

## `` MetaHumanCrowdAppearanceProvider:Shutdown ``

Вызывается, когда владеющая подсистема этого поставщика завершает работу.

`` /Script/MetaHumanCrowd.MetaHumanCrowdAppearanceProvider:Shutdown ``

## `` MetaHumanCrowdStatsLibrary:GatherMetaHumanCrowdStats ``

Собрать снимок статистики толпы MetaHuman.

Считывает кэшированное состояние по сущностям, которое уже поддерживается конвейером визуализации Mass.

`` /Script/MetaHumanCrowd.MetaHumanCrowdStatsLibrary:GatherMetaHumanCrowdStats ``

## `` MetaHumanMassRepresentationSubsystem:GetInstanceForHandle ``

Возвращает UMetaHumanInstance, связанный с Handle, или nullptr, если Handle недопустим.

`` /Script/MetaHumanCrowd.MetaHumanMassRepresentationSubsystem:GetInstanceForHandle ``

## `` MetaHumanMassRepresentationSubsystem:IsValidAppearanceHandle ``

True, если Handle сейчас ссылается на зарегистрированную, ещё не освобождённую запись внешнего вида.

`` /Script/MetaHumanCrowd.MetaHumanMassRepresentationSubsystem:IsValidAppearanceHandle ``

## `` MetaHumanMassRepresentationSubsystem:RegisterInstance ``

Зарегистрировать UMetaHumanInstance в реестре внешнего вида.

Если MHI ещё не собран, он будет собран синхронно.

Повторные вызовы с тем же MHI возвращают тот же дескриптор.

`` /Script/MetaHumanCrowd.MetaHumanMassRepresentationSubsystem:RegisterInstance ``

## `` MetaHumanMassRepresentationSubsystem:TryGetAppearanceHandleForInstance ``

Найти дескриптор внешнего вида для уже зарегистрированного экземпляра MetaHuman.

Возвращает недопустимый дескриптор, если MHI сейчас не зарегистрирован в подсистеме или
если зарегистрированная запись была помечена для освобождения.

`` /Script/MetaHumanCrowd.MetaHumanMassRepresentationSubsystem:TryGetAppearanceHandleForInstance ``

## `` MetaHumanMassRepresentationSubsystem:UnregisterInstance ``

Пометить дескриптор, полученный из RegisterInstance, как больше не нужный.

Если сейчас ни одна сущность не использует этот внешний вид, базовая регистрация освобождается
немедленно; в противном случае освобождение откладывается до уничтожения последней сущности
с этим внешним видом.

После этого вызова действительность дескриптора больше не гарантируется.

`` /Script/MetaHumanCrowd.MetaHumanMassRepresentationSubsystem:UnregisterInstance ``

## `` MetaHumanMassSpawner:WaitForStreamingAssets ``

Если задан StreamingHandle, синхронно ожидает, когда все ресурсы будут подгружены.

`` /Script/MetaHumanCrowd.MetaHumanMassSpawner:WaitForStreamingAssets ``

