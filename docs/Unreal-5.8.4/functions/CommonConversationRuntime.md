# CommonConversationRuntime

[Все модули](README.md)

## `` ConversationContextHelpers:AbortConversation ``

Создаёт и возвращает FConversationTaskResult с настройкой посредством EConversationTaskResultType::AbortConversation

`` /Script/CommonConversationRuntime.ConversationContextHelpers:AbortConversation ``

## `` ConversationContextHelpers:AdvanceConversation ``

Создаёт и возвращает FConversationTaskResult с настройкой посредством EConversationTaskResultType::AdvanceConversation

`` /Script/CommonConversationRuntime.ConversationContextHelpers:AdvanceConversation ``

## `` ConversationContextHelpers:AdvanceConversationWithChoice ``

Создаёт и возвращает FConversationTaskResult с настройкой посредством EConversationTaskResultType::AdvanceConversationWithChoice

`` /Script/CommonConversationRuntime.ConversationContextHelpers:AdvanceConversationWithChoice ``

## `` ConversationContextHelpers:CanConversationContinue ``

Проверяет предоставленный результат задачи относительно любого, который бы привёл к завершению разговора, например EConversationTaskResultType::Invalid
или EConversationTaskResultType::AbortConversation

`` /Script/CommonConversationRuntime.ConversationContextHelpers:CanConversationContinue ``

## `` ConversationContextHelpers:FindConversationComponent ``

Адаптер для поиска и возврата любого элемента UConversationParticipantComponent, принадлежащего актору предоставленного параметра

`` /Script/CommonConversationRuntime.ConversationContextHelpers:FindConversationComponent ``

## `` ConversationContextHelpers:GetConversationInstance ``

Возвращает объект экземпляра диалога, связанный с предоставленным контекстом диалога, или nullptr, если он недействителен

`` /Script/CommonConversationRuntime.ConversationContextHelpers:GetConversationInstance ``

## `` ConversationContextHelpers:GetConversationParticipant ``

Возвращает компонент участника диалога, принадлежащий участнику, отмеченному тегом "ParticipantTag", или nullptr, если он не найден

`` /Script/CommonConversationRuntime.ConversationContextHelpers:GetConversationParticipant ``

## `` ConversationContextHelpers:GetConversationParticipantActor ``

Возвращает актор участника диалога с меткой "ParticipantTag", либо nullptr, если актор не найден

`` /Script/CommonConversationRuntime.ConversationContextHelpers:GetConversationParticipantActor ``

## `` ConversationContextHelpers:GetCurrentConversationNodeHandle ``

Возвращает FConversationNodeHandle экземпляра диалога, связанного с данным контекстом, или дескриптор с недопустимым FGuid, если это невозможно

`` /Script/CommonConversationRuntime.ConversationContextHelpers:GetCurrentConversationNodeHandle ``

## `` ConversationContextHelpers:MakeConversationParticipant ``

Регистрирует актор в качестве участника диалога, при этом актору не требуется иметь компонент UConversationParticipantComponent,
при этом он не будет добавлен.

`` /Script/CommonConversationRuntime.ConversationContextHelpers:MakeConversationParticipant ``

## `` ConversationContextHelpers:PauseConversationAndSendClientChoices ``

Создаёт и возвращает FConversationTaskResult с настройкой посредством EConversationTaskResultType::PauseConversationAndSendClientChoices

`` /Script/CommonConversationRuntime.ConversationContextHelpers:PauseConversationAndSendClientChoices ``

## `` ConversationContextHelpers:ReturnToConversationStart ``

Создаёт и возвращает FConversationTaskResult, настроенную с EConversationTaskResultType::ReturnToConversationStart

`` /Script/CommonConversationRuntime.ConversationContextHelpers:ReturnToConversationStart ``

## `` ConversationContextHelpers:ReturnToCurrentClientChoice ``

Создаёт и возвращает FConversationTaskResult, настроенный с EConversationTaskResultType::ReturnToCurrentClientChoice

`` /Script/CommonConversationRuntime.ConversationContextHelpers:ReturnToCurrentClientChoice ``

## `` ConversationContextHelpers:ReturnToLastClientChoice ``

Создаёт и возвращает FConversationTaskResult, настроенный с EConversationTaskResultType::ReturnToLastClientChoice

`` /Script/CommonConversationRuntime.ConversationContextHelpers:ReturnToLastClientChoice ``

