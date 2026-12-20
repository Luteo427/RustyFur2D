# ModularGameplay

[Все модули](README.md)

## `` GameFrameworkComponentManager:AddReceiver ``

Добавляет актор в качестве получателя компонентов. Если фильтр actorclass передаётся по запросам, будут получены компоненты.

`` /Script/ModularGameplay.GameFrameworkComponentManager:AddReceiver ``

## `` GameFrameworkComponentManager:RegisterAndCallForActorInitState ``

Регистрирует делегат схемы для уведомлений о изменении состояния функции на определённом акторе и может вызвать его немедленно

@param Actor                         Актор, который следует прослушивать для изменений состояния, если нет конкретного актора, вызвать вместо него версию класса
@param FeatureName           Если значение не пустое, следует прослушивать только изменения состояния для указанной функции
@param RequiredState         Если указано, активировать только в том случае, если начальное состояние функции равно этому значению или превышает его
@param Delegate                      Исходный делегат для вызова
@param bCallImmediately      Если true и функция актора уже находится в указанном состоянии, вызвать делегат немедленно после регистрации.
@return Возвращает значение true, если делегат был зарегистрирован

`` /Script/ModularGameplay.GameFrameworkComponentManager:RegisterAndCallForActorInitState ``

## `` GameFrameworkComponentManager:RegisterAndCallForClassInitState ``

Регистрирует делегат схемы для уведомлений о изменении состояния функции на классе акторов и может вызвать его немедленно

@param ActorClass            Имя класса актора для прослушивания изменений
@param FeatureName           Если значение не пустое, следует прослушивать только изменения состояния для указанной функции
@param RequiredState         Если указано, активировать только в том случае, если начальное состояние функции равно этому значению или превышает его
@param Delegate                      Исходный делегат для вызова
@param bCallImmediately      Если true и функция актора уже находится в указанном состоянии, вызвать делегат немедленно после регистрации.
@return Возвращает значение true, если делегат был зарегистрирован

`` /Script/ModularGameplay.GameFrameworkComponentManager:RegisterAndCallForClassInitState ``

## `` GameFrameworkComponentManager:RemoveReceiver ``

Удаляет актор в качестве получателя компонентов.

`` /Script/ModularGameplay.GameFrameworkComponentManager:RemoveReceiver ``

## `` GameFrameworkComponentManager:SendExtensionEvent ``

Отправляет событие произвольного расширения, которое могут получать другие системы

`` /Script/ModularGameplay.GameFrameworkComponentManager:SendExtensionEvent ``

## `` GameFrameworkComponentManager:UnregisterActorInitStateDelegate ``

Удаляет зарегистрированный делегат, привязанный к определённому актору

`` /Script/ModularGameplay.GameFrameworkComponentManager:UnregisterActorInitStateDelegate ``

## `` GameFrameworkComponentManager:UnregisterClassInitStateDelegate ``

Удаляет зарегистрированный делегат, привязанный к классу

`` /Script/ModularGameplay.GameFrameworkComponentManager:UnregisterClassInitStateDelegate ``

## `` GameFrameworkInitStateInterface:GetFeatureName ``

Возвращает функцию, которую реализует этот объект. Этот интерфейс предназначен только для простых объектов с одной функцией, например акторов

`` /Script/ModularGameplay.GameFrameworkInitStateInterface:GetFeatureName ``

## `` GameFrameworkInitStateInterface:GetInitState ``

Возвращает текущее состояние функции этого объекта, поведение по умолчанию — запросить диспетчера

`` /Script/ModularGameplay.GameFrameworkInitStateInterface:GetInitState ``

## `` GameFrameworkInitStateInterface:HasReachedInitState ``

Проверяет диспетчер компонентов, чтобы узнать, достигли ли мы уже желаемого состояния или более позднего

`` /Script/ModularGameplay.GameFrameworkInitStateInterface:HasReachedInitState ``

## `` GameFrameworkInitStateInterface:RegisterAndCallForInitStateChange ``

Привязывает делегат схемы для вызова при изменении состояния этой функции

`` /Script/ModularGameplay.GameFrameworkInitStateInterface:RegisterAndCallForInitStateChange ``

## `` GameFrameworkInitStateInterface:UnregisterInitStateDelegate ``

Отвязывает делегат схемы от изменений в этой функции

`` /Script/ModularGameplay.GameFrameworkInitStateInterface:UnregisterInitStateDelegate ``

