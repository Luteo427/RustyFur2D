# RazerChromaDevices

[Все модули](README.md)

## `` RazerChromaFunctionLibrary:Conv_RazerChromaDeviceTypesToString ``

Преобразует перечисление ERazerChromaDeviceTypes в строку.

`` /Script/RazerChromaDevices.RazerChromaFunctionLibrary:Conv_RazerChromaDeviceTypesToString ``

## `` RazerChromaFunctionLibrary:GetTotalDuration ``

Возвращает длительность указанной анимации в секундах.

`` /Script/RazerChromaDevices.RazerChromaFunctionLibrary:GetTotalDuration ``

## `` RazerChromaFunctionLibrary:IsAnimationPlaying ``

Возвращает true, если анимация в данный момент воспроизводится.

`` /Script/RazerChromaDevices.RazerChromaFunctionLibrary:IsAnimationPlaying ``

## `` RazerChromaFunctionLibrary:IsChromaAnimationPaused ``

Возвращает true, если анимация в данный момент приостановлена.

`` /Script/RazerChromaDevices.RazerChromaFunctionLibrary:IsChromaAnimationPaused ``

## `` RazerChromaFunctionLibrary:IsChromaRuntimeAvailable ``

Возвращает true, если в данный момент библиотеки среды выполнения Razer Chroma доступны.

Вернёт false на любых компьютерах, на которых не установлена Razer Chroma,
и поэтому невозможно настроить эффекты Razer Chroma.

`` /Script/RazerChromaDevices.RazerChromaFunctionLibrary:IsChromaRuntimeAvailable ``

## `` RazerChromaFunctionLibrary:PauseChromaAnimation ``

Приостанавливает данную анимацию, если она воспроизводится.

`` /Script/RazerChromaDevices.RazerChromaFunctionLibrary:PauseChromaAnimation ``

## `` RazerChromaFunctionLibrary:PlayChromaAnimation ``

Пытается воспроизвести заданный файл анимации Chroma.

Если среда выполнения Chroma недоступна, ничего не произойдёт.

@param AnimToPlay             Ресурс анимации Razer Chroma.
@param bLooping               Если true, эта анимация будет зациклена (будет запускаться повторно после завершения)

@return       True, если успешно воспроизводится, в противном случае — false.

`` /Script/RazerChromaDevices.RazerChromaFunctionLibrary:PlayChromaAnimation ``

## `` RazerChromaFunctionLibrary:ResumeChromaAnimation ``

Продолжить воспроизведение данной анимации, если она была приостановлена.

@param AnimToResume   Анимация, для которой нужно продолжить воспроизведение.
@param bLoop                  Если true, эта анимация будет зациклена (будет запускаться повторно после завершения)

`` /Script/RazerChromaDevices.RazerChromaFunctionLibrary:ResumeChromaAnimation ``

## `` RazerChromaFunctionLibrary:SetAllDevicesStaticColor ``

Задать этот статичный цвет для каждого подключённого устройства Razer Chroma

@param ColorToSet             Цвет, задаваемый для устройств (альфа-канал не используется)
@param DeviceTypes    Для каких типов устройств Razer вы хотели бы задать цвет, если они доступны

`` /Script/RazerChromaDevices.RazerChromaFunctionLibrary:SetAllDevicesStaticColor ``

## `` RazerChromaFunctionLibrary:SetEventName ``

Имя события Chroma для добавления к событию дополнительных свойств, в том числе тактильных

@param name                   Если строка пустая, воспроизведение тактильных свойств будет остановлено
                                              Имя задаёт идентификатор, добавляющий в игровые события дополнительные свойства, в том числе тактильные

`` /Script/RazerChromaDevices.RazerChromaFunctionLibrary:SetEventName ``

## `` RazerChromaFunctionLibrary:SetIdleAnimation ``

Задаёт анимацию бездействия для этого приложения. Эта анимация будет воспроизводиться, если в данный момент не воспроизводятся
никакие другие анимации.

По умолчанию анимация бездействия задаётся в настройках проекта, но её можно изменить в среде выполнения.

`` /Script/RazerChromaDevices.RazerChromaFunctionLibrary:SetIdleAnimation ``

## `` RazerChromaFunctionLibrary:SetUseIdleAnimation ``

Устанавливает, следует ли нам использовать анимацию при текущем бездействии.

`` /Script/RazerChromaDevices.RazerChromaFunctionLibrary:SetUseIdleAnimation ``

## `` RazerChromaFunctionLibrary:StopAllChromaAnimations ``

Останавливает все активные в данный момент анимации Chroma

`` /Script/RazerChromaDevices.RazerChromaFunctionLibrary:StopAllChromaAnimations ``

## `` RazerChromaFunctionLibrary:StopChromaAnimation ``

Останавливает данную анимацию Chroma, если она воспроизводится.

`` /Script/RazerChromaDevices.RazerChromaFunctionLibrary:StopChromaAnimation ``

## `` RazerChromaFunctionLibrary:UseForwardChromaEvents ``

Включено по умолчанию. `UseForwardChromaEvents` автоматически отправляет имя анимации `SetEventName`
при вызове `PlayAnimationName`.

@param bToggle                Если true, при вызове PlayAnimation передаётся уведомление об анимации SetEventName.
                                              Если false, PlayAnimation не вызывает SetEventName.

`` /Script/RazerChromaDevices.RazerChromaFunctionLibrary:UseForwardChromaEvents ``

