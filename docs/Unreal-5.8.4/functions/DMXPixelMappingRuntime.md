# DMXPixelMappingRuntime

[Все модули](README.md)

## `` DMXPixelMapping:GetRootComponent ``

Получить корневой компонент дерева компонента

`` /Script/DMXPixelMappingRuntime.DMXPixelMapping:GetRootComponent ``

## `` DMXPixelMappingActor:IsSendingDMX ``

Возвращает true, если ресурс воспроизводит DMX

`` /Script/DMXPixelMappingRuntime.DMXPixelMappingActor:IsSendingDMX ``

## `` DMXPixelMappingActor:PauseSendingDMX ``

Приостановить отправку DMX

`` /Script/DMXPixelMappingRuntime.DMXPixelMappingActor:PauseSendingDMX ``

## `` DMXPixelMappingActor:SetStopMode ``

Указывает, как ресурс привязки пикселей сбрасывает отправляемые каналы при вызове остановки отправки DMX

`` /Script/DMXPixelMappingRuntime.DMXPixelMappingActor:SetStopMode ``

## `` DMXPixelMappingActor:StartSendingDMX ``

Запускает отправку DMX

`` /Script/DMXPixelMappingRuntime.DMXPixelMappingActor:StartSendingDMX ``

## `` DMXPixelMappingActor:StopSendingDMX ``

Остановить отправку DMX.

`` /Script/DMXPixelMappingRuntime.DMXPixelMappingActor:StopSendingDMX ``

## `` DMXPixelMappingBaseComponent:Render ``

Выполняет отрисовку этого компонента и всех его дочерних элементов.

`` /Script/DMXPixelMappingRuntime.DMXPixelMappingBaseComponent:Render ``

## `` DMXPixelMappingBaseComponent:RenderAndSendDMX ``

Отрисовать текстуру с пониженной дискретизацией и передать DMX для этого компонента и всех его дочерних элементов

`` /Script/DMXPixelMappingRuntime.DMXPixelMappingBaseComponent:RenderAndSendDMX ``

## `` DMXPixelMappingBaseComponent:ResetDMX ``

Сбросить на 0 все каналы, передающие DMX, для этого компонента и всех дочерних элементов

`` /Script/DMXPixelMappingRuntime.DMXPixelMappingBaseComponent:ResetDMX ``

## `` DMXPixelMappingBaseComponent:SendDMX ``

Передать значения DMX этого компонента и всех его дочерних элементов.

`` /Script/DMXPixelMappingRuntime.DMXPixelMappingBaseComponent:SendDMX ``

## `` DMXPixelMappingLayoutScript:Layout ``

Располагает дочерние элементы выборки в соответствии с OutTokens. Токены, которые не возвращаются, остаются неизменными.
Вызывается при загрузке сценария (если в редакторе не установлено иное) и при изменении свойств.

@param InTokens              Дочерние элементы текущей выборки в виде токенов компоновки.
@param OutTokens             Компоновка компонента.

`` /Script/DMXPixelMappingRuntime.DMXPixelMappingLayoutScript:Layout ``

## `` DMXPixelMappingRendererComponent:GetPixelMappingComponentModulators ``

Возвращает модуляторы компонента, соответствующие указанному коммутатору.
Обратите внимание, что эта функция выполняет поиск по всем используемым коммутаторам светильников, поэтому она может работать медленно и её не следует вызывать в такте.

`` /Script/DMXPixelMappingRuntime.DMXPixelMappingRendererComponent:GetPixelMappingComponentModulators ``

## `` DMXPixelMappingSubsystem:GetDMXPixelMapping ``

Загрузить ресурс привязки пикселей

`` /Script/DMXPixelMappingRuntime.DMXPixelMappingSubsystem:GetDMXPixelMapping ``

## `` DMXPixelMappingSubsystem:GetDMXPixelMappingSubsystem_Callable ``

Получить подсистему DMX PixelMapping, вызываемую версию

`` /Script/DMXPixelMappingRuntime.DMXPixelMappingSubsystem:GetDMXPixelMappingSubsystem_Callable ``

## `` DMXPixelMappingSubsystem:GetDMXPixelMappingSubsystem_Pure ``

Получить подсистему DMX PixelMapping, чистую версию

`` /Script/DMXPixelMappingRuntime.DMXPixelMappingSubsystem:GetDMXPixelMappingSubsystem_Pure ``

## `` DMXPixelMappingSubsystem:GetFixtureGroupComponent ``

Получить компонент FixtureGroup Только для узлов схем K2

@param                       InDMXPixelMapping Привязка пикселей ресурса UObject
@param                       InComponentName Название искомого компонента FixtureGroup

@return Указатель на компонент или nullptr

`` /Script/DMXPixelMappingRuntime.DMXPixelMappingSubsystem:GetFixtureGroupComponent ``

## `` DMXPixelMappingSubsystem:GetMatrixComponent ``

Получить матричный компонент. Только для узлов схем K2

@param                       InDMXPixelMapping Привязка пикселей ресурса UObject
@param                       InComponentName Название искомого матричного компонента

@return Указатель на компонент или nullptr

`` /Script/DMXPixelMappingRuntime.DMXPixelMappingSubsystem:GetMatrixComponent ``

## `` DMXPixelMappingSubsystem:GetOutputDMXComponent ``

Получить компонент OutputDMX Только для узлов схем K2

@param                       InDMXPixelMapping Привязка пикселей ресурса UObject
@param                       InComponentName Название искомого компонента OutputDMX

@return Указатель на компонент или nullptr

`` /Script/DMXPixelMappingRuntime.DMXPixelMappingSubsystem:GetOutputDMXComponent ``

## `` DMXPixelMappingSubsystem:GetRendererComponent ``

Получить компонент модуля отрисовки Только для узлов схем K2

@param                       InDMXPixelMapping Привязка пикселей ресурса UObject
@param                       InComponentName Название искомого компонента модуля отрисовки

@return Указатель на компонент или nullptr

`` /Script/DMXPixelMappingRuntime.DMXPixelMappingSubsystem:GetRendererComponent ``

