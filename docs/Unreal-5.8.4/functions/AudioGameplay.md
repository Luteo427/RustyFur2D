# AudioGameplay

[Все модули](README.md)

## `` AudioAssetUserData:GetAllTags ``

Сбор всех тегов AudioAssetUserData для этого звука и его класса звука.

`` /Script/AudioGameplay.AudioAssetUserData:GetAllTags ``

## `` AudioAssetUserData:GetFilteredTags ``

Сбор всех тегов AudioAssetUserData для этого звука и его класса звука, которые совпадают с предоставленным тегом.

`` /Script/AudioGameplay.AudioAssetUserData:GetFilteredTags ``

## `` AudioAssetUserData:HasTag ``

Содержит звук или его звуковой класс предоставленный (по возможности точный) тег или нет.

`` /Script/AudioGameplay.AudioAssetUserData:HasTag ``

## `` AudioComponentGroup:AddExternalComponent ``

Разрешить внешне созданному элементу AudioComponent предоставлять параметры для SoundGroup

`` /Script/AudioGameplay.AudioComponentGroup:AddExternalComponent ``

## `` AudioComponentGroup:StopSound ``

Останавливать все экземпляры этого звука в любых внутренних или внешних компонентах

`` /Script/AudioGameplay.AudioComponentGroup:StopSound ``

## `` AudioComponentGroup:UnsubscribeObject ``

удалить все подписки на строки, события и логические значения, привязанные к этому объекту

`` /Script/AudioGameplay.AudioComponentGroup:UnsubscribeObject ``

## `` AudioGameplayCondition:ConditionMet ``

Общая проверка условия независимо от того, для чего оценивается переключатель (слушатель звука,
активный звук и т. д.)

@returns Возвращает true, если переключатель должен иметь включённое состояние, в противном случае — false

`` /Script/AudioGameplay.AudioGameplayCondition:ConditionMet ``

## `` AudioGameplayCondition:ConditionMet_Position ``

Разрешает проверку условия в заданном положении.
Это положение может относиться к слушателю звука, активному звуку и т. д.,
для которых оценивается состояние переключателя.

@param Position Учитываемое местоположение

@returns Возвращает true, если переключатель должен быть включён в положении этого объекта, в противном случае — false

`` /Script/AudioGameplay.AudioGameplayCondition:ConditionMet_Position ``

## `` AudioGameplayVolumeInteraction:OnListenerEnter ``

Вызывается при включении переключателя аудио на том же акторе

`` /Script/AudioGameplay.AudioGameplayVolumeInteraction:OnListenerEnter ``

## `` AudioGameplayVolumeInteraction:OnListenerExit ``

Вызывается при выключении переключателя аудио на том же акторе

`` /Script/AudioGameplay.AudioGameplayVolumeInteraction:OnListenerExit ``

