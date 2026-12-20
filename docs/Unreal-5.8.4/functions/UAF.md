# UAF

[Все модули](README.md)

## `` AnimNextConfig:GetAllowedAssetClasses ``

Получает все разрешённые классы ресурсов, на которые пользователи могут ссылаться на этой карте с помощью GetGraphFromObject

`` /Script/UAF.AnimNextConfig:GetAllowedAssetClasses ``

## `` AnimNextWorldLibrary:GetDeltaSeconds ``

Возвращает изменение времени кадра в секундах, которое корректируется, например, при замедлении времени.

`` /Script/UAF.AnimNextWorldLibrary:GetDeltaSeconds ``

## `` AnimNextWorldLibrary:GetRealTimeSeconds ``

Возвращает время в секундах с начала воспроизведения мира, НЕ останавливается, когда игра ставится на паузу, НЕ замедляется/НЕ ограничивается

`` /Script/UAF.AnimNextWorldLibrary:GetRealTimeSeconds ``

## `` AnimNextWorldLibrary:GetTimeSeconds ``

Возвращает время в секундах с начала воспроизведения мира, ОСТАНАВЛИВАЕТСЯ, когда игра ставится на паузу, ПОДВЕРГАЕТСЯ замедлению (ограничению)

`` /Script/UAF.AnimNextWorldLibrary:GetTimeSeconds ``

## `` AnimNextWorldLibrary:GetUnpausedTimeSeconds ``

Возвращает время в секундах с начала воспроизведения мира, НЕ ОСТАНАВЛИВАЕТСЯ, когда игра ставится на паузу, ПОДВЕРГАЕТСЯ замедлению (ограничению)

`` /Script/UAF.AnimNextWorldLibrary:GetUnpausedTimeSeconds ``

## `` UAFComponent:AddComponentPrerequisite ``

Добавить предварительную зависимость от основной функции такта компонента к указанному событию
Такт компонента будет выполняться перед событием
@param        Component                       Компонент, добавляемый в качестве предварительного
@param        EventName                       Событие, к которому нужно добавить зависимость

`` /Script/UAF.UAFComponent:AddComponentPrerequisite ``

## `` UAFComponent:AddComponentSubsequent ``

Добавить последующую зависимость от основной функции такта компонента к указанному событию
Компонент, такт которого будет выполняться после события
@param        Component                       Компонент, добавляемый в качестве последующего для события
@param        EventName                       Событие, к которому нужно добавить зависимость

`` /Script/UAF.UAFComponent:AddComponentSubsequent ``

## `` UAFComponent:AddModuleEventPrerequisite ``

Добавить к указанному событию зависимость от следующего события, предшествующего анимации
@param        InEventName                    Название события в этом компоненте
@param        InTickFunction          Другой компонент, по которому следует определять предварительное условие
@param        InEventName                     Название события другого компонента

`` /Script/UAF.UAFComponent:AddModuleEventPrerequisite ``

## `` UAFComponent:AddModuleEventSubsequent ``

Добавить к указанному событию зависимость от следующего события, происходящего после анимации
@param        InEventName                    Название события в этом компоненте
@param        InTickFunction          Другой компонент, для которого требуется добавить предварительное условие
@param        InEventName                     Название события другого компонента

`` /Script/UAF.UAFComponent:AddModuleEventSubsequent ``

## `` UAFComponent:BlueprintGetVariableReference ``

Получает значение системной переменной.
@param Variable Получаемая переменная
@param Value Возвращаемое значение переменной

`` /Script/UAF.UAFComponent:BlueprintGetVariableReference ``

## `` UAFComponent:BlueprintSetInputBinding ``

Устанавливает системную переменную (типа FValueBundle).
@param    Variable Задаваемая переменная
@param    Component    Компонент, используемый в качестве источника ввода

`` /Script/UAF.UAFComponent:BlueprintSetInputBinding ``

## `` UAFComponent:BlueprintSetVariableReference ``

Задаёт значение системной переменной.
@param    Name     Название задаваемой переменной
@param    Value    Значение, задаваемое для переменной

`` /Script/UAF.UAFComponent:BlueprintSetVariableReference ``

## `` UAFComponent:GetSystemReference ``

Получить ссылку на зарегистрированную систему

`` /Script/UAF.UAFComponent:GetSystemReference ``

## `` UAFComponent:RemoveComponentPrerequisite ``

Удалить предварительную зависимость от основной функции такта компонента из указанного события
@param        Component                       Компонент, удаляемый в качестве предварительной зависимости
@param        EventName                       Событие, к которому нужно добавить зависимость

`` /Script/UAF.UAFComponent:RemoveComponentPrerequisite ``

## `` UAFComponent:RemoveComponentSubsequent ``

Удалить последующую зависимость от основной функции такта компонента из указанного события
@param        Component                       Компонент, удаляемый в качестве последующей зависимости
@param        EventName                       Событие, к которому нужно добавить зависимость

`` /Script/UAF.UAFComponent:RemoveComponentSubsequent ``

## `` UAFComponent:RemoveModuleEventPrerequisite ``

Удалить из указанного события зависимость от следующего события, предшествующего анимации
@param        InEventName                    Название события в этом компоненте
@param        InTickFunction          Другой компонент, из которого следует удалить предшествующее событие
@param        InEventName                     Название события другого компонента

`` /Script/UAF.UAFComponent:RemoveModuleEventPrerequisite ``

## `` UAFComponent:RemoveModuleEventSubsequent ``

Удалить из указанного события зависимость от следующего события, происходящего после анимации
@param        InEventName                    Название события в этом компоненте
@param        InTickFunction          Другой компонент, из которого следует удалить предшествующее событие
@param        InEventName                     Название события другого компонента

`` /Script/UAF.UAFComponent:RemoveModuleEventSubsequent ``

## `` UAFComponent:ShowDebugDrawing ``

Включить или отключить отладочное рисование. Примечание: работает только в сборках, в которых включено UE_ENABLE_DEBUG_DRAWING.

`` /Script/UAF.UAFComponent:ShowDebugDrawing ``

