# InteractableInterface

[Все модули](README.md)

## `` AbilityTask_GrantNearbyInteractionData:GrantAbilitiesForNearbyInteractionData ``

Дождаться возникновения наложения. Необходимо доработать, чтобы можно было указать требования к столкновениям в определённой игре

`` /Script/InteractableInterface.AbilityTask_GrantNearbyInteractionData:GrantAbilitiesForNearbyInteractionData ``

## `` GameplayAbility_Interact:TriggerInteraction ``

Попытки начать взаимодействие с текущими целевыми объектами.

`` /Script/InteractableInterface.GameplayAbility_Interact:TriggerInteraction ``

## `` GameplayAbility_Interact:UpdateInteractions ``

Обновить доступные взаимодействия, которые может активировать эта способность.
Обычно это значение заполняется с помощью асинхронной задачи, выполняемой
в схеме способности для сбора ближайших целей.

`` /Script/InteractableInterface.GameplayAbility_Interact:UpdateInteractions ``

## `` InteractableInterfaceLibrary:AppendTargetConfiguration ``

Определяет конфигурацию этой цели.
Собрать информацию об этой конкретной цели для её отображения
игроку с предоставлением доступа к определённому поведению в ответ
на такое взаимодействие.

@param Target                Цель взаимодействия, для которой получается конфигурация
@param Context               Контекст этого взаимодействия.
@param OutResults       Выходные результаты, которые распространит эта цель

`` /Script/InteractableInterface.InteractableInterfaceLibrary:AppendTargetConfiguration ``

## `` InteractableInterfaceLibrary:BeginInteractionOnTarget ``

Вызывается при взаимодействии в этой целью. Реализовать любые изменения состояния или влияния игрового процесса,
которые нужны для этого взаимодействия

@param Target                Цель взаимодействия, с которой начинается взаимодействие
@param Context               Контекст этого взаимодействия.

`` /Script/InteractableInterface.InteractableInterfaceLibrary:BeginInteractionOnTarget ``

## `` InteractableInterfaceLibrary:GetInteractableTargetsFromActor ``

Заполняет заданный массив OutInteractionTargets всеми объектами интерфейса IInteractionTarget
для заданного актора.

@param Actor                                         Актор, для которого выполняется проверка целей
@param OutInteractionTargets         Массив указателей на все цели взаимодействия с заданным актором

`` /Script/InteractableInterface.InteractableInterfaceLibrary:GetInteractableTargetsFromActor ``

## `` InteractableInterfaceLibrary:ResetQueryResults ``

Сбрасывает значения заданных результатов запроса взаимодействия (оставляет их пустыми).

`` /Script/InteractableInterface.InteractableInterfaceLibrary:ResetQueryResults ``

## `` InteractionAbilityInterface:OnAvailableInteractionsUpdated ``

Вызывается, когда доступные цели взаимодействия этой способности успешно обновлены.

Здесь рекомендуется обновлять интерфейс или отображать сообщение для пользователя о том,
что они теперь могут взаимодействовать с текущими целями.

`` /Script/InteractableInterface.InteractionAbilityInterface:OnAvailableInteractionsUpdated ``

## `` InteractionAbilityInterface:OnTriggerInteraction ``

Запускает взаимодействие с одной или несколькими доступными в данный момент целями.
Переопределите его в схемах или в исходном C++, чтобы указать, с какими из доступных в данный момент целей
(и как) мы будем взаимодействовать.

`` /Script/InteractableInterface.InteractionAbilityInterface:OnTriggerInteraction ``

## `` InteractionInstigatorComponent:AttemptToBeginInteractions ``

Попытки начать взаимодействие с заданным массивом целей

`` /Script/InteractableInterface.InteractionInstigatorComponent:AttemptToBeginInteractions ``

## `` InteractionTargetComponent:BP_AppendTargetConfiguration ``

Определяет конфигурацию этой цели.
Собрать информацию об этой конкретной цели для её отображения
игроку с предоставлением доступа к определённому поведению в ответ
на такое взаимодействие.

@param       Context                 Контекст этого взаимодействия.
@param OutResults       Выходные результаты, которые распространит эта цель

`` /Script/InteractableInterface.InteractionTargetComponent:BP_AppendTargetConfiguration ``

## `` InteractionTargetComponent:BP_BeginInteraction ``

Вызывается при взаимодействии в этой целью. Реализовать любые изменения состояния или влияния игрового процесса,
которые нужны для этого взаимодействия

@param       Context                 Контекст этого взаимодействия. Настраивается для игры индивидуально
                                             путём добавления дополнительных типов контекста.

`` /Script/InteractableInterface.InteractionTargetComponent:BP_BeginInteraction ``

