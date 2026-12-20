# LearningAgents

[Все модули](README.md)

## `` LearningAgentsActions:GetAngleAction ``

Получить значение углового действия. Возвращаемое значение угла в градусах.

@param OutAngle Выходное значение угла.
@param Object Объект действия
@param Element Элемент объекта действия
@param RelativeAngle Относительный угол, на который меняется данный угол.
@param bActive Должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющий это действие. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с эти действием.
@param VisualLoggerAngleLocation Местоположение отображения угла в мире визуальным регистратором.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetAngleAction ``

## `` LearningAgentsActions:GetAngleActionRadians ``

Получить значение углового действия. Возвращаемое значение угла в радианах.

@param OutAngle Выходное значение угла.
@param Object Объект действия
@param Element Элемент объекта действия
@param RelativeAngle Относительный угол, на который меняется данный угол.
@param bActive Должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющий это действие. Для использования функции регистрации необходимо задать это значение.
@param VisualLoggerAgentId Идентификатор агента, связанный с эти действием.
@param VisualLoggerAngleLocation Местоположение отображения угла в мире визуальным регистратором.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetAngleActionRadians ``

## `` LearningAgentsActions:GetBitmaskAction ``

Получить значение действия битовой маски.

@param OutBitmaskValue Выходное значение битовой маски.
@param Object Объект действия
@param Element Элемент объекта действия
@param Enum Перечисление
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющий это действие. Для использования функции регистрации необходимо задать это значение.
@param VisualLoggerAgentId Идентификатор агента, связанный с эти действием.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetBitmaskAction ``

## `` LearningAgentsActions:GetBoolAction ``

Получить значение логического действия.

@param bOutValue Выходное логическое значение.
@param Object Объект действия
@param Element Элемент объекта действия
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющий это действие. Для использования функции регистрации необходимо задать это значение.
@param VisualLoggerAgentId Идентификатор агента, связанный с эти действием.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetBoolAction ``

## `` LearningAgentsActions:GetContinuousAction ``

Получить значения непрерывного действия.

@param OutValues Выходные значения.
@param Object Объект действия
@param Element Элемент объекта действия
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющий это действие. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с эти действием.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetContinuousAction ``

## `` LearningAgentsActions:GetContinuousActionNum ``

Получить ряд значений непрерывного действия.

@param OutNum Выходной ряд значений.
@param Object Объект действия
@param Element Элемент объекта действия
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetContinuousActionNum ``

## `` LearningAgentsActions:GetDirectionAction ``

Получить значение действия направления.

@param OutDirection Выходное значение направления.
@param Object Объект действия
@param Element Элемент объекта действия
@param RelativeTransform Относительное преобразование, с помощью которого меняется данное направление.
@param bActive Должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющий это действие. Для использования функции регистрации необходимо задать это значение.
@param VisualLoggerAgentId Идентификатор агента, связанный с эти действием.
@param VisualLoggerDirectionLocation Местоположение отображения направления в мире визуальным регистратором.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerArrowLength Длина стрелки, указывающей направление.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetDirectionAction ``

## `` LearningAgentsActions:GetEitherAction ``

Получить поддействие either-действия.

@param OutEither Выходной спецификатор either.
@param OutElement Выходное поддействие.
@param Object Объект действия
@param Element Элемент объекта действия
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetEitherAction ``

## `` LearningAgentsActions:GetEncodingAction ``

Получить поддействие действия кодирования.

@param OutElement Выходное поддействие.
@param Object Объект действия
@param Element Элемент объекта действия
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetEncodingAction ``

## `` LearningAgentsActions:GetEnumAction ``

Получить значение перечисления для действия перечисления.

@param OutEnumValue Выходное значение перечисления.
@param Object Объект действия
@param Element Элемент объекта действия
@param Enum Перечисление
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющий это действие. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с эти действием.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetEnumAction ``

## `` LearningAgentsActions:GetExclusiveDiscreteAction ``

Получить индекс эксклюзивного дискретного действия.

@param OutIndex Выходной индекс.
@param Object Объект действия
@param Element Элемент объекта действия
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющий это действие. Для использования функции регистрации необходимо задать это значение.
@param VisualLoggerAgentId Идентификатор агента, связанный с эти действием.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetExclusiveDiscreteAction ``

## `` LearningAgentsActions:GetExclusiveUnionAction ``

Получить выбранное подчинённое действие для действия исключительного объединения.

@param OutElement Выходное поддействие.
@param Object Объект действия
@param Element Элемент объекта действия
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetExclusiveUnionAction ``

## `` LearningAgentsActions:GetFloatAction ``

Получить значение действия с плавающей запятой.

@param OutValue Выходное значение с плавающей запятой.
@param Object Объект действия
@param Element Элемент объекта действия
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющий это действие. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с эти действием.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetFloatAction ``

## `` LearningAgentsActions:GetInclusiveDiscreteAction ``

Получить индексы инклюзивного дискретного действия.

@param OutIndices Выходные индексы.
@param Object Объект действия
@param Element Элемент объекта действия
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющий это действие. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с эти действием.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetInclusiveDiscreteAction ``

## `` LearningAgentsActions:GetInclusiveDiscreteActionNum ``

Получить количество индексов для инклюзивного дискретного действия.

@param OutNum Выходное количество индексов.
@param Object Объект действия
@param Element Элемент объекта действия
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetInclusiveDiscreteActionNum ``

## `` LearningAgentsActions:GetInclusiveUnionAction ``

Получить выбранные поддействия инклюзивного объединённого действия.

@param OutElements Выходные подчинённые действия.
@param Object Объект действия
@param Element Элемент объекта действия
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetInclusiveUnionAction ``

## `` LearningAgentsActions:GetInclusiveUnionActionNum ``

Получить количество поддействий для инклюзивного объединённого действия.

@param OutNum Выходное количество подчинённых действий.
@param Object Объект действия
@param Element Элемент объекта действия
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetInclusiveUnionActionNum ``

## `` LearningAgentsActions:GetInclusiveUnionActionToArrays ``

Получить выбранные поддействия инклюзивного объединённого действия.

@param OutElementNames Выходные имена поддействий.
@param OutElements Выходные подчинённые действия.
@param Object Объект действия
@param Element Элемент объекта действия
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetInclusiveUnionActionToArrays ``

## `` LearningAgentsActions:GetLocationAction ``

Получить значение действия местоположения.

@param OutLocation Выходное значение местоположения.
@param Object Объект действия
@param Element Элемент объекта действия
@param RelativeTransform Относительное преобразование, с помощью которого меняется данное местоположение.
@param bActive Должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющий это действие. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с эти действием.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetLocationAction ``

## `` LearningAgentsActions:GetNamedExclusiveDiscreteAction ``

Получить название для именованного исключительного дискретного действия.

@param OutName Выходное имя.
@param Object Объект действия
@param Element Элемент объекта действия
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющий это действие. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с эти действием.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetNamedExclusiveDiscreteAction ``

## `` LearningAgentsActions:GetNamedInclusiveDiscreteAction ``

Получить имена для именованного инклюзивного дискретного действия.

@param OutNames Выходные имена.
@param Object Объект действия
@param Element Элемент объекта действия
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющий это действие. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с эти действием.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetNamedInclusiveDiscreteAction ``

## `` LearningAgentsActions:GetNamedInclusiveDiscreteActionNum ``

Получить количество названий для именованного включительного дискретного действия.

@param OutNum Выходное количество названий.
@param Object Объект действия
@param Element Элемент объекта действия
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetNamedInclusiveDiscreteActionNum ``

## `` LearningAgentsActions:GetNullAction ``

Получить пустое действие.

@param Object Объект действия
@param Element Элемент объекта действия
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному на этапе указания.
@return Принимает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetNullAction ``

## `` LearningAgentsActions:GetOptionalAction ``

Получить подчинённое действие для действия выбора варианта.

@param OutOption Выходной альтернативный спецификатор.
@param OutElement Выходное поддействие.
@param Object Объект действия
@param Element Элемент объекта действия
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetOptionalAction ``

## `` LearningAgentsActions:GetPairAction ``

Получить подчинённые действия для действия создания пары.

@param OutKey Выходной подчинённый элемент опорного кадра.
@param OutValues Выходной подчинённый элемент значения.
@param Object Объект действия
@param Element Элемент объекта действия
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetPairAction ``

## `` LearningAgentsActions:GetRotationAction ``

Получить значение действия вращения.

@param OutRotation Выходное значение вращения.
@param Object Объект действия
@param Element Элемент объекта действия
@param RelativeRotation Относительное вращение, на которое меняется данное вращение.
@param bActive Должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющий это действие. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с эти действием.
@param VisualLoggerRotationLocation Местоположение отображения вращения в мире визуальным регистратором.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetRotationAction ``

## `` LearningAgentsActions:GetRotationActionAsQuat ``

Получить значение действия вращения в виде кватерниона.

@param OutRotation Выходное значение вращения.
@param Object Объект действия
@param Element Элемент объекта действия
@param RelativeRotation Относительное вращение, на которое меняется данное вращение.
@param bActive Должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющий это действие. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с эти действием.
@param VisualLoggerRotationLocation Местоположение отображения вращения в мире визуальным регистратором.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetRotationActionAsQuat ``

## `` LearningAgentsActions:GetScaleAction ``

Получить значение действия масштабирования.

@param OutScale Выходное значение масштабирования.
@param Object Объект действия
@param Element Элемент объекта действия
@param RelativeScale Масштаб, относительно которого необходимо изменить данный масштаб.
@param bActive Должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющий это действие. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с эти действием.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetScaleAction ``

## `` LearningAgentsActions:GetStaticArrayAction ``

Получить записи действия статичного массива.

@param OutElements Выходные подчинённые элементы.
@param Object Объект действия
@param Element Элемент объекта действия
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetStaticArrayAction ``

## `` LearningAgentsActions:GetStaticArrayActionNum ``

Получить количество записей в действии статичного массива.

@param OutNum Выходное количество записей.
@param Object Объект действия
@param Element Элемент объекта действия
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetStaticArrayActionNum ``

## `` LearningAgentsActions:GetStructAction ``

Получить подчинённые действия для действия структуры.

@param OutElements Выходные подчинённые действия.
@param Object Объект действия
@param Element Элемент объекта действия
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetStructAction ``

## `` LearningAgentsActions:GetStructActionElement ``

Получить подчинённое действие по названию для действия структуры.

@param OutElement Выходное поддействие.
@param Object Объект действия
@param Element Элемент объекта действия
@param ElementName Название подчинённого действия.
@param bActive Должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@return true, если предоставленный элемент имеет подчинённое действие; в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetStructActionElement ``

## `` LearningAgentsActions:GetStructActionNum ``

Получить количество подчинённых действий действия структуры.

@param OutNum Выходное количество подчинённых действий.
@param Object Объект действия
@param Element Элемент объекта действия
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetStructActionNum ``

## `` LearningAgentsActions:GetStructActionToArrays ``

Получить подчинённые действия для действия структуры.

@param OutElementNames Выходные имена поддействий.
@param OutElements Выходные подчинённые действия.
@param Object Объект действия
@param Element Элемент объекта действия
@param bActive Определяет, должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetStructActionToArrays ``

## `` LearningAgentsActions:GetTransformAction ``

Получить значение действия преобразования.

@param OutTransform Выходное значение преобразования.
@param Object Объект действия
@param Element Элемент объекта действия
@param RelativeTransform Относительное преобразование.
@param bActive Должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющий это действие. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с эти действием.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetTransformAction ``

## `` LearningAgentsActions:GetVelocityAction ``

Получить значение действия скорости.

@param OutVelocity Выходное значение скорости.
@param Object Объект действия
@param Element Элемент объекта действия
@param RelativeTransform Относительное преобразование, с помощью которого меняется данная скорость.
@param bActive Должно ли действие считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего действия. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющий это действие. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с эти действием.
@param VisualLoggerVelocityLocation Местоположение отображения скорости в мире визуальным регистратором.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Возвращает значение true, если предоставленный элемент имеет правильный тип, в противном случае — false.

`` /Script/LearningAgents.LearningAgentsActions:GetVelocityAction ``

## `` LearningAgentsActions:LogAction ``

Записывает в журнал элемент объекта действия. Используется для отладки.

@param Object                                Объект действия
@param ObjectElement                 Элемент объекта действия

`` /Script/LearningAgents.LearningAgentsActions:LogAction ``

## `` LearningAgentsActions:SpecifyAngleAction ``

Указывает новый угол действия. Представляет действие, угол которого отобран из Гауссова распределения, центрированного вокруг нуля.

@param Schema Схема действия
@param NormalizationSettings Нормализация, используемая для этого действия, в градусах.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyAngleAction ``

## `` LearningAgentsActions:SpecifyBitmaskAction ``

Задаёт новое действие битовой маски. Представляет действие, являющееся инклюзивным выбором среди записей перечисления, отобранных из распределения
Бернулли.

@param Schema Схема действия
@param Enum Тип перечисления.
@param PriorProbabilities Предварительные значения вероятности каждого элемента перечисления. Если оставить пустым, вероятность каждого элемента будет равна 0,5.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyBitmaskAction ``

## `` LearningAgentsActions:SpecifyBitmaskActionFromArray ``

Задаёт новое действие битовой маски. Представляет действие, являющееся инклюзивным выбором среди записей перечисления, отобранных из распределения
Бернулли.

@param Schema Схема действия
@param Enum Тип перечисления.
@param PriorProbabilities Предварительные значения вероятности каждого элемента перечисления. Если оставить пустым, вероятность каждого элемента будет равна 0,5.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyBitmaskActionFromArray ``

## `` LearningAgentsActions:SpecifyBoolAction ``

Задаёт новое действие логического значения. Представляет действие, которое может принимать значение true или false.

@param Schema Схема действия
@param PriorProbability Предварительная вероятность того, что это действие имеет значение true.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyBoolAction ``

## `` LearningAgentsActions:SpecifyContinuousAction ``

Задаёт новое непрерывное действие. Представляет действие, составленное из нескольких значений с плавающей запятой, взятых из распределения Гаусса.

@param Schema Схема действия
@param Size Количество значений с плавающей запятой в действии.
@param Normalization Нормализация, используемая для этого действия.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyContinuousAction ``

## `` LearningAgentsActions:SpecifyDirectionAction ``

Указывает новое действие направления. Представляет действие направления, взятое из распределения Гаусса и нормализованное.

@param Schema Схема действия
@param bActive Включить указанное действие в качестве допустимого сетевого вывода или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyDirectionAction ``

## `` LearningAgentsActions:SpecifyEitherAction ``

Задаёт новое действие "Или". Это представляет действие, которое является либо действием A, либо действием B.

@param Schema Схема действия
@param A Подчинённое действие A.
@param B Подчинённое действие B.
@param PriorProbabilityOfA Предварительная вероятность выбора действия A, а не B.
@param bActive Включать указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyEitherAction ``

## `` LearningAgentsActions:SpecifyEncodingAction ``

Задаёт новое действие кодирования. Представляет действие декодирования другого подчинённого действия с помощью небольшой нейронной сети.

@param Schema Схема действия
@param Element Подчинённое действие.
@param EncodingSize Размер кодировки, используемый для декодирования этого подчинённого действия.
@param HiddenLayerNum Число скрытых слоёв, используемых для декодирования этого подчинённого действия.
@param ActivationFunction Функция активации, используемая для декодирования этого подчинённого действия.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyEncodingAction ``

## `` LearningAgentsActions:SpecifyEnumAction ``

Задаёт новое действие перечисления. Представляет действие, являющееся исключительным выбором среди записей перечисления, отобранных из распределения по категориям.

@param Schema Схема действия
@param Enum Тип перечисления.
@param PriorProbabilities Предварительные значения вероятности каждого элемента перечисления. Если оставить пустым, распределение элементов будет равномерным. В сумме должно давать единицу.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyEnumAction ``

## `` LearningAgentsActions:SpecifyEnumActionFromArray ``

Задаёт новое действие перечисления. Представляет действие, являющееся исключительным выбором среди записей перечисления, отобранных из распределения по категориям.

@param Schema Схема действия
@param Enum Тип перечисления.
@param PriorProbabilities Предварительные значения вероятности каждого элемента перечисления. Если оставить пустым, распределение элементов будет равномерным. В сумме должно давать единицу.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyEnumActionFromArray ``

## `` LearningAgentsActions:SpecifyExclusiveDiscreteAction ``

Задаёт новое исключительное дискретное действие. Представляет действие, являющееся исключительным выбором из числа дискретных вариантов,
отобранных из распределения по категориям.

@param Schema Схема действия
@param Size Количество дискретных вариантов в действии.
@param PriorProbabilities Предварительные значения вероятности каждого варианта. Если оставить пустым, распределение вариантов будет равномерным. В сумме должно давать единицу.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyExclusiveDiscreteAction ``

## `` LearningAgentsActions:SpecifyExclusiveUnionAction ``

Задаёт новое действие исключительного объединения. Представляет действие, являющееся исключительным выбором из числа именованных подчинённых действий, отобранных
из распределения по категориям.

@param Schema Схема действия
@param Elements Подчинённые действия.
@param PriorProbabilities Предварительные значения вероятности каждого варианта. Если оставить пустым, распределение вариантов будет равномерным. В сумме должно давать единицу.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyExclusiveUnionAction ``

## `` LearningAgentsActions:SpecifyExclusiveUnionActionFromArrays ``

Задаёт новое действие исключительного объединения. Представляет действие, являющееся исключительным выбором из числа именованных подчинённых действий, отобранных
из распределения по категориям.

@param Schema Схема действия
@param ElementNames Названия подчинённых действий.
@param Elements Соответствующие подчинённые действия. Должны иметь тот же размер, что и ElementNames.
@param PriorProbabilities Предварительные значения вероятности каждого варианта. Если оставить пустым, распределение вариантов будет равномерным. В сумме должно давать единицу.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyExclusiveUnionActionFromArrays ``

## `` LearningAgentsActions:SpecifyFloatAction ``

Указывает новое действие со значением с плавающей запятой. Представляет действие с единичным значением с плавающей запятой, взятым из распределения Гаусса. Может использоваться как
универсальное для ситуаций, когда отсутствует действие для конкретного типа.

@param Schema Схема действия
@param NormalizationSettings Нормализация, используемая для этого действия.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyFloatAction ``

## `` LearningAgentsActions:SpecifyInclusiveDiscreteAction ``

Задаёт новое инклюзивное дискретное действие. Представляет действие, являющееся включительным выбором из числа дискретных вариантов,
отобранных из распределения Бернулли.

@param Schema Схема действия
@param Size Количество дискретных вариантов в действии.
@param PriorProbabilities Предварительные значения вероятности каждого варианта. Если оставить пустым, вероятность каждого варианта будет равна 0,5.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyInclusiveDiscreteAction ``

## `` LearningAgentsActions:SpecifyInclusiveUnionAction ``

Задаёт новое действие инклюзивного объединения. Представляет действие, являющееся инклюзивным выбором из числа именованных подчинённых действий,
отобранных из распределения Бернулли.

@param Schema Схема действия
@param Elements Подчинённые действия.
@param PriorProbabilities Предварительные значения вероятности каждого варианта. Если оставить пустым, вероятность каждого варианта будет равна 0,5.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyInclusiveUnionAction ``

## `` LearningAgentsActions:SpecifyInclusiveUnionActionFromArrays ``

Задаёт новое действие инклюзивного объединения. Представляет действие, являющееся инклюзивным выбором из числа именованных подчинённых действий,
отобранных из распределения Бернулли.

@param Schema Схема действия
@param ElementNames Названия подчинённых действий.
@param Elements Соответствующие подчинённые действия. Должны иметь тот же размер, что и ElementNames.
@param PriorProbabilities Предварительные значения вероятности каждого варианта. Если оставить пустым, вероятность каждого варианта будет равна 0,5.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyInclusiveUnionActionFromArrays ``

## `` LearningAgentsActions:SpecifyLocationAction ``

Указывает новое расположение действия. Представляет действие, расположение которого берётся из распределения Гаусса.

@param Schema Схема действия
@param NormalizationSettings Нормализация, используемая для этого действия, в см.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyLocationAction ``

## `` LearningAgentsActions:SpecifyNamedExclusiveDiscreteAction ``

Указывает новое именованное исключительное дискретное действие. Представляет действие, являющееся исключительным выбором из числа дискретных вариантов,
отобранных из распределения по категориям.

@param Schema Схема действия
@param Names Названия дискретных вариантов в действии.
@param PriorProbabilities Предварительные значения вероятности каждого варианта. Если оставить пустым, распределение вариантов будет равномерным. В сумме должно давать единицу.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyNamedExclusiveDiscreteAction ``

## `` LearningAgentsActions:SpecifyNamedInclusiveDiscreteAction ``

Указывает новое именованное включительное дискретное действие. Представляет действие, являющееся включительным выбором из числа дискретных вариантов,
отобранных из распределения Бернулли.

@param Schema Схема действия
@param Names Названия дискретных вариантов в действии.
@param PriorProbabilities Предварительные значения вероятности каждого варианта. Если оставить пустым, вероятность каждого варианта будет равна 0,5.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyNamedInclusiveDiscreteAction ``

## `` LearningAgentsActions:SpecifyNullAction ``

Задаёт новое пустое действие. Представляет пустое действие и может использоваться, если требуется действие без значения.

@param Schema Схема действия
@param Tag Тег нового действия. Используется при валидации и отладке объекта действия.
@return Вновь созданный элемент схемы действие.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyNullAction ``

## `` LearningAgentsActions:SpecifyOptionalAction ``

Задаёт новое необязательное действие. Представляет действие, которое может генерироваться или нет.

@param Schema Схема действия
@param Element Подчинённое действие.
@param PriorProbabilities Предварительное значение вероятности отбора этого действия.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyOptionalAction ``

## `` LearningAgentsActions:SpecifyPairAction ``

Задаёт новое действие образования пары. Представляет действие, которое состоит из подчинённых действий ключа и значения.

@param Schema Схема действия
@param Key Подчинённое действие — ключ.
@param Value Подчинённое действие — значение.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyPairAction ``

## `` LearningAgentsActions:SpecifyRotationAction ``

Указывает новое действие вращения. Представляет действие вращения, взятого из распределения Гаусса в пространстве с углом и осью.

@param Schema Схема действия
@param NormalizationSettings Настройки нормализации, используемые для этого действия, в градусах.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyRotationAction ``

## `` LearningAgentsActions:SpecifyScaleAction ``

Указывает новое действие масштабирования. Представляет действие масштабирования, взятого из распределения Гаусса в логарифмическом пространстве.

@param Schema Схема действия
@param ScaleScale Масштаб, используемый для этого действия.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyScaleAction ``

## `` LearningAgentsActions:SpecifyStaticArrayAction ``

Задаёт новое действие статичного массива. Представляет действие массива фиксированного размера, взятое из подчинённого действия.

@param Schema Схема действия
@param Element Подчинённое действие.
@param Num Количество элементов в массиве.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyStaticArrayAction ``

## `` LearningAgentsActions:SpecifyStructAction ``

Задаёт новое действие структуры. Представляет действие, которое состоит из ряда именованных подчинённых действий.

@param Schema Схема действия
@param Elements Подчинённые действия.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyStructAction ``

## `` LearningAgentsActions:SpecifyStructActionFromArrays ``

Задаёт новое действие структуры. Представляет действие, которое состоит из ряда именованных подчинённых действий.

@param Schema Схема действия
@param ElementNames Названия подчинённых действий.
@param Elements Соответствующие подчинённые действия. Должны иметь тот же размер, что и ElementNames.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyStructActionFromArrays ``

## `` LearningAgentsActions:SpecifyTransformAction ``

Указывает новое действие преобразования.

@param Schema Схема действия
@param LocationNormalization Нормализация, используемая для части расположения преобразования в этом действии, в см.
@param RotationNormalization Нормализация, используемая для части вращения преобразования в этом действии, в градусах.
@param ScaleNormalization Нормализация, используемая для части масштабирования преобразования в этом действии.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyTransformAction ``

## `` LearningAgentsActions:SpecifyVelocityAction ``

Задаёт новое действие скорости. Представляет действие скорости, взятое из распределения Гаусса.

@param Schema Схема действия
@param NormalizationSettings Нормализация, используемая для этого действия, в см/с.
@param bActive Включить указанное действие как допустимый сетевой вывод или нет. Если установлено значение "неактивно", это действие будет считаться пустым. Этот флаг позволяет легко переключать состояния указанных действий.
@param Tag Тег этого нового действия. Используется при проверке и отладке объекта действия.
@return Вновь созданный элемент схемы действия.

`` /Script/LearningAgents.LearningAgentsActions:SpecifyVelocityAction ``

## `` LearningAgentsActions:ValidateActionModifierMatchesSchema ``

Подтверждает, что данный модификатор действия соответствует схеме. Регистрирует ошибки, связанные с несоответствующими модификаторами.

@param Schema                                Схема действия
@param SchemaElement                 Элемент схемы действия
@param Modifier                              Модификатор действия
@param ModifierElement               Элемент модификатора действия
@returns                                             Возвращает true, если модификатор соответствует схеме

`` /Script/LearningAgents.LearningAgentsActions:ValidateActionModifierMatchesSchema ``

## `` LearningAgentsActions:ValidateActionObjectMatchesSchema ``

Подтверждает, что данный объект действия соответствует схеме. Регистрирует ошибки, связанные с несоответствующими объектами.

@param Schema                                Схема действия
@param SchemaElement                 Элемент схемы действия
@param Object                                Объект действия
@param ObjectElement                 Элемент объекта действия
@returns                                             Возвращает true, если объект соответствует схеме

`` /Script/LearningAgents.LearningAgentsActions:ValidateActionObjectMatchesSchema ``

## `` LearningAgentsController:EvaluateAgentController ``

Этот обратный вызов переопределяется контроллером и создаёт элемент объекта действия из элемента объекта наблюдения.

@param OutActionObjectElement                Выходной элемент объекта действия.
@param InActionObject                                Объект действия, используемый для создания выходного элемента объекта действия.
@param InObservationObject                   Входной объект наблюдения.
@param InObservationObjectElement    Входной элемент объекта наблюдения.
@param AgentId                                               Идентификатор агента, связанный с наблюдением.

`` /Script/LearningAgents.LearningAgentsController:EvaluateAgentController ``

## `` LearningAgentsController:EvaluateAgentControllers ``

Этот обратный вызов может быть переопределён контроллером и создаёт массив элементов объекта действия из массива элементов
объекта наблюдения. По умолчанию вызывает EvaluateAgentController для каждого агента.

@param OutActionObjectElements               Выходные элементы объекта действия. Этот параметр должен быть идентичен массивам входных AgentIds и
                                     InObservationObjectElements.
@param InActionObject                                Объект действия, используемый для создания выходных элементов.
@param InObservationObject                   Входной объект наблюдения.
@param InObservationObjectElements   Входные элементы объекта наблюдения.
@param AgentIds                                              Идентификаторы агентов, связанные с каждым наблюдением.

`` /Script/LearningAgents.LearningAgentsController:EvaluateAgentControllers ``

## `` LearningAgentsController:EvaluateController ``

Вызывать эту функцию, когда наступит очередь оценить контроллер и определить действия для агентов. Следует вызывать после
GatherObservations, но перед PerformActions. Вызовет событие EvaluateAgentController этого контроллера.

`` /Script/LearningAgents.LearningAgentsController:EvaluateController ``

## `` LearningAgentsController:GetInteractor ``

Получает интерактор агента, связанный с данным компонентом.

@param AgentClass Класс, в котором будет создаваться интерактор агента (в схеме).

`` /Script/LearningAgents.LearningAgentsController:GetInteractor ``

## `` LearningAgentsController:MakeController ``

Создаёт новый контроллер для заданного интерактора агента.

@param InManager                                             Диспетчер ввода
@param InInteractor                                  Компонент интерактора ввода
@param Class                         Класс контроллера
@param Name                          Название контроллера

`` /Script/LearningAgents.LearningAgentsController:MakeController ``

## `` LearningAgentsController:RunController ``

Вызывает GatherObservations, затем EvaluateController, затем PerformActions

`` /Script/LearningAgents.LearningAgentsController:RunController ``

## `` LearningAgentsController:SetupController ``

Инициализирует объект для использования с заданным интерактором агента.

`` /Script/LearningAgents.LearningAgentsController:SetupController ``

## `` LearningAgentsCritic:EvaluateCritic ``

Вызов этой функции запустит базовую нейросеть на ранее буферизованных наблюдениях, чтобы заполнить
буфер выходных значений. Она должна вызываться после EncodeObservations соответствующего интерактора агента.

`` /Script/LearningAgents.LearningAgentsCritic:EvaluateCritic ``

## `` LearningAgentsCritic:GetCriticNetworkAsset ``

Получает текущий используемый сетевой ресурс

`` /Script/LearningAgents.LearningAgentsCritic:GetCriticNetworkAsset ``

## `` LearningAgentsCritic:GetEstimatedDiscountedReturn ``

Получает оценку средней выгоды со скидкой, ожидаемой агентом согласно данным критика. Т. е. общая
сумма будущих вознаграждений, умноженная на коэффициент переоценки, который использовался во время обучения. Это значение может пригодиться, если
нужно принять какое-либо решение, основанное на том, насколько хорошо, по мнению агента, он справляется со своей задачей. Должна
вызываться только после EvaluateCritic.

@param AgentID       AgentId для поиска расчётного значения со скидкой
@return                     Возвращает расчётное среднее значение выгоды со скидкой согласно данным критика

`` /Script/LearningAgents.LearningAgentsCritic:GetEstimatedDiscountedReturn ``

## `` LearningAgentsCritic:MakeCritic ``

Создаёт критика для использования с заданными интерактором агента и настройками критика.

@param InManager                                             Диспетчер ввода
@param InInteractor                                  Объект интерактора ввода
@param InPolicy                                              Объект политики ввода
@param Class                                                 Класс критика
@param Name                                                  Название критика
@param CriticNeuralNetworkAsset              Используемый сетевой ресурс (необязательно). Если значение не задано, ресурс пуст или задано значение
                                                                             bReinitializeNetwork, то будет создан
                                                                             новый объект нейронной сети в соответствии с заданными настройками CriticSettings.
@param bReinitializeCriticNetwork    Инициализировать или нет сеть критика повторно
@param CriticSettings                                Настройки критика, используемые при создании новой сети критика
@param Seed                                                  Случайное начальное значение для инициализации значений веса критика

`` /Script/LearningAgents.LearningAgentsCritic:MakeCritic ``

## `` LearningAgentsCritic:SetupCritic ``

Инициализирует данный критик для использования с заданными интерактором агента и настройками критика.

@param InManager                                             Диспетчер ввода
@param InInteractor                                  Объект интерактора ввода
@param InPolicy                                              Объект политики ввода
@param CriticNeuralNetworkAsset              Используемый сетевой ресурс (необязательно). Если значение не задано, ресурс пуст или задано значение
                                                                             bReinitializeNetwork, то будет создан
                                                                             новый объект нейронной сети в соответствии с заданными настройками CriticSettings.
@param bReinitializeCriticNetwork    Инициализировать или нет сеть критика повторно
@param CriticSettings                                Настройки критика, используемые при создании новой сети критика
@param Seed                                                  Случайное начальное значение для инициализации значений веса критика

`` /Script/LearningAgents.LearningAgentsCritic:SetupCritic ``

## `` LearningAgentsInteractor:GatherAgentObservation ``

Этот обратный вызов должен быть перезаписан интерактором; он собирает наблюдения для одиночного агента. Структура элементов наблюдения,
выводимых этой функцией, должна соответствовать той, что определена в схеме.

@param OutObservationObjectElement           Элемент наблюдения вывода.
@param InObservationObject                           Объект наблюдения.
@param AgentId                                                       Идентификатор агента, для которого выполняется сбор наблюдений.

`` /Script/LearningAgents.LearningAgentsInteractor:GatherAgentObservation ``

## `` LearningAgentsInteractor:GatherAgentObservations ``

Этот обратный вызов может быть перезаписан интерактором; он собирает все наблюдения для заданных агентов. Структура элементов наблюдения,
выводимых этой функцией, должна соответствовать той, что определена в схеме. Реализация по умолчанию вызывает GatherAgentObservation для каждого агента.

@param OutObservationObjectElements          Элементы наблюдения вывода. Этот параметр должен быть идентичен AgentIds.
@param InObservationObject                           Объект наблюдения.
@param AgentIds                                                      Набор идентификаторов агентов, для которых выполняется сбор наблюдений.

`` /Script/LearningAgents.LearningAgentsInteractor:GatherAgentObservations ``

## `` LearningAgentsInteractor:GatherObservations ``

Собирает все наблюдения для всех агентов. Вызовет GatherAgentObservations.

`` /Script/LearningAgents.LearningAgentsInteractor:GatherObservations ``

## `` LearningAgentsInteractor:GetActionDistributionVectorSize ``

Получает размер вектора распределения действий, используемого этим интерактором.

`` /Script/LearningAgents.LearningAgentsInteractor:GetActionDistributionVectorSize ``

## `` LearningAgentsInteractor:GetActionEncodedVectorSize ``

Получает размер закодированного вектора действий, используемого этим интерактором.

`` /Script/LearningAgents.LearningAgentsInteractor:GetActionEncodedVectorSize ``

## `` LearningAgentsInteractor:GetActionModifierVector ``

Получает текущий модификатор буферизированного вектора действия для заданного агента.

@param OutActionModifierVector                          Вектор модификатора действия вывода
@param OutActionCompatibilityHash            хеш-сумма совместимости вывода, используемая для определения совместимости вектора со схемами.
@param AgentId                                                       Идентификатор агента, для которого нужно найти вектор наблюдения.

`` /Script/LearningAgents.LearningAgentsInteractor:GetActionModifierVector ``

## `` LearningAgentsInteractor:GetActionModifierVectorSize ``

Получает размер вектора модификатора действий, используемого этим интерактором.

`` /Script/LearningAgents.LearningAgentsInteractor:GetActionModifierVectorSize ``

## `` LearningAgentsInteractor:GetActionVector ``

Получает текущий буферизированный вектор для заданного агента.

@param OutActionVector                                       Выходной вектор действия
@param OutActionCompatibilityHash            Выходной хеш совместимости, используемый для определения совместимости вектора со схемами.
@param AgentId                                                       Идентификатор агента, для которого нужно найти вектор действия.

`` /Script/LearningAgents.LearningAgentsInteractor:GetActionVector ``

## `` LearningAgentsInteractor:GetActionVectorSize ``

Получает размер вектора действий, используемого этим интерактором.

`` /Script/LearningAgents.LearningAgentsInteractor:GetActionVectorSize ``

## `` LearningAgentsInteractor:GetObservationEncodedVectorSize ``

Получает размер закодированного вектора наблюдения, используемого этим интерактором.

`` /Script/LearningAgents.LearningAgentsInteractor:GetObservationEncodedVectorSize ``

## `` LearningAgentsInteractor:GetObservationVector ``

Получить текущий буферизированный вектор наблюдения для заданного агента.

@param OutObservationVector                          Выходной вектор наблюдения
@param OutObservationCompatibilityHash       Выходной хеш совместимости, используемый для определения совместимости вектора со схемами.
@param AgentId                                                       Идентификатор агента, для которого нужно найти вектор наблюдения.

`` /Script/LearningAgents.LearningAgentsInteractor:GetObservationVector ``

## `` LearningAgentsInteractor:GetObservationVectorSize ``

Получает размер вектора наблюдения, используемого этим интерактором.

`` /Script/LearningAgents.LearningAgentsInteractor:GetObservationVectorSize ``

## `` LearningAgentsInteractor:HasActionModifierVector ``

Возвращает значение true, если был вызван метод MakeActionModifiers или SetActionModifierVector и вектор действия для заданного агента уже установлен.

`` /Script/LearningAgents.LearningAgentsInteractor:HasActionModifierVector ``

## `` LearningAgentsInteractor:HasActionVector ``

Возвращает значение true, если был вызван метод DecodeAndSampleActions для политики или был вызван SetActionVector, и вектор действия уже установлен для заданного агента.

`` /Script/LearningAgents.LearningAgentsInteractor:HasActionVector ``

## `` LearningAgentsInteractor:HasObservationVector ``

Возвращает значение true, если был вызван метод GatherObservations или SetObservationVector, и вектор наблюдения уже настроен для заданного агента.

`` /Script/LearningAgents.LearningAgentsInteractor:HasObservationVector ``

## `` LearningAgentsInteractor:MakeActionModifiers ``

Создаёт все модификаторы действий для всех агентов. Будет вызывать MakeAgentActionModifiers. Нужно вызывать, даже когда модификаторы действий не используются.

`` /Script/LearningAgents.LearningAgentsInteractor:MakeActionModifiers ``

## `` LearningAgentsInteractor:MakeAgentActionModifier ``

Этот обратный вызов также может быть переопределён интерактором для создания модификатора действия для одного агента. Структура элементов
модификатора действия, выводимых этой функцией, должна соответствовать той, что определена в схеме.

@param OutActionModifierElement                      Выходной элемент модификатора действия.
@param InActionModifier                                      Объект модификатора действия.
@param InObservationObject                           Входной объект наблюдения.
@param InObservationObjectElement            Входной элемент объекта наблюдения.
@param AgentId                                                       Идентификатор агента, для которого нужно создать модификаторы действий.

`` /Script/LearningAgents.LearningAgentsInteractor:MakeAgentActionModifier ``

## `` LearningAgentsInteractor:MakeAgentActionModifiers ``

Этот обратный вызов также может быть переопределён интерактором для создания всех модификаторов действий для заданных агентов. Структура элементов
модификатора действия, выводимых этой функцией, должна соответствовать той, что определена в схеме. Реализация по умолчанию вызывает
MakeAgentActionModifier для каждого агента.

@param OutActionModifierElements                     Выходные элементы модификатора действия. Этот параметр должен быть идентичен AgentIds.
@param InActionModifier                                      Объект модификатора действия.
@param InObservationObject                           Входной объект наблюдения.
@param InObservationObjectElements           Входные элементы объекта наблюдения.
@param AgentIds                                                      Набор идентификаторов агентов, для которых нужно создать модификаторы действий.

`` /Script/LearningAgents.LearningAgentsInteractor:MakeAgentActionModifiers ``

## `` LearningAgentsInteractor:MakeInteractor ``

Создаёт интерактор.

@param InManager                                             Диспетчер ввода
@param Class                                  Класс интерактора
@param Name                          Название интерактора

`` /Script/LearningAgents.LearningAgentsInteractor:MakeInteractor ``

## `` LearningAgentsInteractor:PerformActions ``

Выполняет все действия для всех агентов. Вызывает PerformAgentActions.

`` /Script/LearningAgents.LearningAgentsInteractor:PerformActions ``

## `` LearningAgentsInteractor:PerformAgentAction ``

Этот обратный вызов должен быть перезаписан интерактором и выполняет действие для данного агента в мире. Структура
элементов действия, вводимых в эту функцию, должна соответствовать той, что определена в схеме.

@param InActionObject                                        Объект действия.
@param InActionObjectElement                         Элемент  действий ввода.
@param AgentId                                                       Идентификатор агента, для которого необходимо выполнить действия.

`` /Script/LearningAgents.LearningAgentsInteractor:PerformAgentAction ``

## `` LearningAgentsInteractor:PerformAgentActions ``

Этот обратный вызов может быть перезаписан интерактором и выполняет все действия для данных агентов в мире.
Структура элементов действия, вводимых в эту функцию, должна соответствовать той, что определена в схеме. Реализация по умолчанию вызывает
PerformAgentAction для каждого агента.

@param InActionObject                                        Объект действия.
@param InActionObjectElements                        Элемент  действий ввода. Этот параметр будет идентичен AgentIds.
@param AgentIds                                                      Набор идентификаторов агентов, для которых выполняются действия.

`` /Script/LearningAgents.LearningAgentsInteractor:PerformAgentActions ``

## `` LearningAgentsInteractor:SetActionModifierVector ``

Задаёт текущий модификатор буферизированного вектора действия для заданного агента.

@param ActionModifierVector                          Вектор модификатора действия
@param InActionCompatibilityHash                     Хеш совместимости, используемый для определения совместимости вектора со схемами.
@param AgentId                                                       Идентификатор агента, для которого задаётся вектор наблюдения.
@param bIncrementIteration                           Условие для увеличения номера итерации, используемого для отслеживания связанных действий и наблюдений.

`` /Script/LearningAgents.LearningAgentsInteractor:SetActionModifierVector ``

## `` LearningAgentsInteractor:SetActionVector ``

Задаёт текущий буферизированный вектор действия для заданного агента.

@param ActionVector                                          Вектор действия
@param InActionCompatibilityHash                     Хеш совместимости, используемый для определения совместимости вектора со схемами.
@param AgentId                                                       Идентификатор агента, для которого задаётся вектор наблюдения.
@param bIncrementIteration                           Условие для увеличения номера итерации, используемого для отслеживания связанных действий и наблюдений.

`` /Script/LearningAgents.LearningAgentsInteractor:SetActionVector ``

## `` LearningAgentsInteractor:SetObservationVector ``

Задаёт текущий буферизированный вектор наблюдения для заданного агента.

@param ObservationVector                                          Вектор наблюдения
@param InObservationCompatibilityHash                     Хеш совместимости, используемый для определения совместимости вектора со схемами.
@param AgentId                                                       Идентификатор агента, для которого задаётся вектор наблюдения.
@param bIncrementIteration                           Условие для увеличения номера итерации, используемого для отслеживания связанных действий и наблюдений.

`` /Script/LearningAgents.LearningAgentsInteractor:SetObservationVector ``

## `` LearningAgentsInteractor:SetupInteractor ``

Инициализирует интерактор.

@param InManager                                             Диспетчер ввода

`` /Script/LearningAgents.LearningAgentsInteractor:SetupInteractor ``

## `` LearningAgentsInteractor:SpecifyAgentAction ``

Этот обратный вызов должен быть перезаписан интерактором и определяет структуру действий с использованием схемы действий

@param OutActionSchemaElement                        Элемент схемы вывода
@param InActionSchema                                        Схема действий

`` /Script/LearningAgents.LearningAgentsInteractor:SpecifyAgentAction ``

## `` LearningAgentsInteractor:SpecifyAgentObservation ``

Этот обратный вызов должен быть перезаписан интерактором и определяет структуру наблюдений с использованием схемы наблюдений

@param OutObservationSchemaElement           Элемент выходной схемы
@param InObservationSchema                           Схема наблюдений

`` /Script/LearningAgents.LearningAgentsInteractor:SpecifyAgentObservation ``

## `` LearningAgentsManager:AddAgent ``

Добавляет данный объект в качестве агента к диспетчеру.
@param Agent Добавляемый объект.
@return Новый присвоенный идентификатор агента.

`` /Script/LearningAgents.LearningAgentsManager:AddAgent ``

## `` LearningAgentsManager:AddAgents ``

Добавляет заданные объекты в качестве агентов к диспетчеру.
@param OutAgentIds Новые присвоенные выходные идентификаторы агентов
@param InAgents Добавляемые объекты.

`` /Script/LearningAgents.LearningAgentsManager:AddAgents ``

## `` LearningAgentsManager:AddListener ``

Добавляет слушатель для отслеживания диспетчером.

`` /Script/LearningAgents.LearningAgentsManager:AddListener ``

## `` LearningAgentsManager:GetAgent ``

Получает агент с указанным идентификатором. При вызове из схемы с соответствующим элементом AgentClass автоматически
генерируется объект указанного типа. Если не содержится в схеме, необходимо использовать одну из других перегрузок GetAgent.

@param AgentId Идентификатор получаемого агента.
@param AgentClass Класс, в котором будет создаваться объект агента (в схеме).
@return Объект агента.

`` /Script/LearningAgents.LearningAgentsManager:GetAgent ``

## `` LearningAgentsManager:GetAgentId ``

Получает идентификатор агента, связанный с заданным агентом.

@param Agent Объект агента.
@return Идентификатор агента.

`` /Script/LearningAgents.LearningAgentsManager:GetAgentId ``

## `` LearningAgentsManager:GetAgentIds ``

Получает идентификаторы агента, связанные с заданным набором агентов.

@param OutAgentIds Идентификаторы агентов.
@param InAgents Объекты агента.

`` /Script/LearningAgents.LearningAgentsManager:GetAgentIds ``

## `` LearningAgentsManager:GetAgentNum ``

Получает количество добавленных агентов

@return Количество добавленных агентов.

`` /Script/LearningAgents.LearningAgentsManager:GetAgentNum ``

## `` LearningAgentsManager:GetAgents ``

Получает агенты, связанные с этим набором идентификаторов. Вызов из схемы с соответствующим AgentClass
автоматически приводит объект заданного типа.

@param AgentIds Идентификаторы агентов, которые необходимо получить.
@param AgentClass Класс для приведения объектов агента (в схеме).
@param OutAgents Выходной массив объектов агентов.

`` /Script/LearningAgents.LearningAgentsManager:GetAgents ``

## `` LearningAgentsManager:GetAllAgents ``

Получает все добавленные агенты. Вызов из схемы с соответствующим AgentClass автоматически
генерирует объект заданного типа.

@param AgentClass Класс для приведения объектов агента (в схеме).
@param OutAgents Выходной массив объектов агентов.
@param OutAgentIds Выходной массив идентификаторов агентов.

`` /Script/LearningAgents.LearningAgentsManager:GetAllAgents ``

## `` LearningAgentsManager:GetMaxAgentNum ``

Возвращает максимальное количество агентов, на обработку которых настроен этот диспетчер.

`` /Script/LearningAgents.LearningAgentsManager:GetMaxAgentNum ``

## `` LearningAgentsManager:HasAgent ``

Возвращает значение true, если указанный идентификатор является агентом, используемым диспетчером; в противном случае false.

`` /Script/LearningAgents.LearningAgentsManager:HasAgent ``

## `` LearningAgentsManager:HasAgentObject ``

Возвращает значение true, если указанный объект является агентом, используемым диспетчером; в противном случае false.

`` /Script/LearningAgents.LearningAgentsManager:HasAgentObject ``

## `` LearningAgentsManager:RemoveAgent ``

Удаляет агента с указанным идентификатором из диспетчера.
@param AgentId Идентификатор агента, который необходимо удалить.

`` /Script/LearningAgents.LearningAgentsManager:RemoveAgent ``

## `` LearningAgentsManager:RemoveAgents ``

Удаляет агенты с заданными идентификаторами из диспетчера.
@param AgentIds Идентификаторы агентов, которые необходимо удалить.

`` /Script/LearningAgents.LearningAgentsManager:RemoveAgents ``

## `` LearningAgentsManager:RemoveAllAgents ``

Удаляет все агенты из диспетчера.

`` /Script/LearningAgents.LearningAgentsManager:RemoveAllAgents ``

## `` LearningAgentsManager:RemoveListener ``

Удаляет слушатель из отслеживания этим диспетчером.

`` /Script/LearningAgents.LearningAgentsManager:RemoveListener ``

## `` LearningAgentsManager:RequestAddAgent ``

Планирует задачу по добавлению заданного объекта в качестве агента к диспетчеру, предотвращая синхронные изменения массивов агентов в игровом потоке.
@param Agent Добавляемый объект.
@return Новый присвоенный идентификатор агента.

`` /Script/LearningAgents.LearningAgentsManager:RequestAddAgent ``

## `` LearningAgentsManager:RequestRemoveAgent ``

Планирует задачу по удалению агента с заданным идентификатором из диспетчера, предотвращая синхронные изменения массивов агентов в игровом потоке.
@param AgentId Идентификатор агента, который необходимо удалить.

`` /Script/LearningAgents.LearningAgentsManager:RequestRemoveAgent ``

## `` LearningAgentsManager:ResetAgent ``

Сбрасывает агент с заданным идентификатором в диспетчере. Указывает компонентам на необходимость сбросить любое состояние, связанное с этим агентом.
@param AgentId Идентификатор агента, который необходимо сбросить.

`` /Script/LearningAgents.LearningAgentsManager:ResetAgent ``

## `` LearningAgentsManager:ResetAgents ``

Сбрасывает агенты с заданными идентификаторами в диспетчере. Указывает компонентам на необходимость сбросить любое состояние, связанное с этим агентом.
@param AgentIds Идентификаторы агентов, которые необходимо сбросить.

`` /Script/LearningAgents.LearningAgentsManager:ResetAgents ``

## `` LearningAgentsManager:ResetAllAgents ``

Сбрасывает всех агентов диспетчера.

`` /Script/LearningAgents.LearningAgentsManager:ResetAllAgents ``

## `` LearningAgentsManager:SetMaxAgentNum ``

Задаёт максимальное количество агентов, на обработку которых настроен этот диспетчер.

`` /Script/LearningAgents.LearningAgentsManager:SetMaxAgentNum ``

## `` LearningAgentsManagerListener:GetAgent ``

Получает агента с заданным идентификатором из диспетчера. Вызов из схемы с соответствующим AgentClass
автоматически генерирует объект заданного типа. Если не содержится в схеме, необходимо вызывать методы
GetAgent диспетчера напрямую.

@param AgentId                       Идентификатор получаемого агента.
@param AgentClass            Класс для приведения объекта агента (в схеме).
@return                                      Объект агента.

`` /Script/LearningAgents.LearningAgentsManagerListener:GetAgent ``

## `` LearningAgentsManagerListener:GetAgentManager ``

Получает диспетчер агентов, связанный с этим объектом.

`` /Script/LearningAgents.LearningAgentsManagerListener:GetAgentManager ``

## `` LearningAgentsManagerListener:GetAgents ``

Получает агентов, связанных с набором идентификаторов, из диспетчера. Вызов из схемы с соответствующим
AgentClass автоматически приводит объект заданного типа. Если не содержится в схеме, необходимо вызвать метод
GetAgents диспетчера напрямую.

@param AgentIds                      Идентификаторы агентов, которых необходимо получить.
@param AgentClass            Класс для приведения объектов агента (в схеме).
@param OutAgents                     Выходной массив объектов агентов.

`` /Script/LearningAgents.LearningAgentsManagerListener:GetAgents ``

## `` LearningAgentsManagerListener:GetAllAgents ``

Получает всех добавленных агентов из диспетчера. Вызов из схемы с соответствующим AgentClass
автоматически приводит объект заданного типа.

@param AgentClass            Класс для приведения объектов агента (в схеме).
@param OutAgents                     Выходной массив объектов агентов.
@param OutAgentIds           Выходной массив идентификаторов агентов.

`` /Script/LearningAgents.LearningAgentsManagerListener:GetAllAgents ``

## `` LearningAgentsManagerListener:IsSetup ``

Возвращает значение true, если объект настроен. В противном случае — false.

`` /Script/LearningAgents.LearningAgentsManagerListener:IsSetup ``

## `` LearningAgentsManagerListener:OnAgentsAdded ``

Вызывается всякий раз, когда агенты добавляются в диспетчер.

@param AgentIds              Массив добавленных идентификаторов агентов

`` /Script/LearningAgents.LearningAgentsManagerListener:OnAgentsAdded ``

## `` LearningAgentsManagerListener:OnAgentsManagerTick ``

Вызывается всякий раз по такту объекта диспетчера.
        .
@param AgentIds              Массив идентификаторов агентов по такту
@param DeltaTime             Дельта времени, связанная с тактом

`` /Script/LearningAgents.LearningAgentsManagerListener:OnAgentsManagerTick ``

## `` LearningAgentsManagerListener:OnAgentsRemoved ``

Вызывается всякий раз, когда агенты удаляются из диспетчера.

@param AgentIds              Массив удалённых идентификаторов агентов

`` /Script/LearningAgents.LearningAgentsManagerListener:OnAgentsRemoved ``

## `` LearningAgentsManagerListener:OnAgentsReset ``

Вызывается всякий раз, когда агенты сбрасываются на диспетчере.

@param AgentIds              Массив сброшенных идентификаторов агентов

`` /Script/LearningAgents.LearningAgentsManagerListener:OnAgentsReset ``

## `` LearningAgentsNeuralNetwork:LoadNetworkFromAsset ``

Копировать другой ресурс в эту сеть.

@param NeuralNetworkAsset Ресурс, с которого будет выполняться загрузка.

`` /Script/LearningAgents.LearningAgentsNeuralNetwork:LoadNetworkFromAsset ``

## `` LearningAgentsNeuralNetwork:LoadNetworkFromSnapshot ``

Загрузить эту сеть из снимка состояния.

@param File Файл снимка состояния.

`` /Script/LearningAgents.LearningAgentsNeuralNetwork:LoadNetworkFromSnapshot ``

## `` LearningAgentsNeuralNetwork:ResetNetwork ``

Сбрасывает этот сетевой ресурс на пустое значение.

`` /Script/LearningAgents.LearningAgentsNeuralNetwork:ResetNetwork ``

## `` LearningAgentsNeuralNetwork:SaveNetworkToAsset ``

Копировать эту сеть в другой ресурс.

@param NeuralNetworkAsset Ресурс, в который будет выполняться сохранение.

`` /Script/LearningAgents.LearningAgentsNeuralNetwork:SaveNetworkToAsset ``

## `` LearningAgentsNeuralNetwork:SaveNetworkToSnapshot ``

Сохранить эту сеть в снимок состояния.

@param File Файл снимка состояния.

`` /Script/LearningAgents.LearningAgentsNeuralNetwork:SaveNetworkToSnapshot ``

## `` LearningAgentsObservations:FindEnumByName ``

Найти тип Enum по названию. Можно использовать, чтобы найти типы Enum, определённые в C++. Этот вызов может требовать значительного объёма ресурсов, поэтому его следует кэшировать.

`` /Script/LearningAgents.LearningAgentsObservations:FindEnumByName ``

## `` LearningAgentsObservations:GetLocationAlongSplineObservation ``

Получить наблюдения сплайна

`` /Script/LearningAgents.LearningAgentsObservations:GetLocationAlongSplineObservation ``

## `` LearningAgentsObservations:GetNullObservation ``

Получить основные наблюдения

`` /Script/LearningAgents.LearningAgentsObservations:GetNullObservation ``

## `` LearningAgentsObservations:GetProportionAlongRayObservation ``

Получить наблюдения отслеживания лучей

`` /Script/LearningAgents.LearningAgentsObservations:GetProportionAlongRayObservation ``

## `` LearningAgentsObservations:LogObservation ``

Записывает в журнал элемент объекта наблюдения. Используется для отладки.

@param Object                                Объект наблюдения
@param ObjectElement                 Элемент объекта наблюдения

`` /Script/LearningAgents.LearningAgentsObservations:LogObservation ``

## `` LearningAgentsObservations:MakeAngleObservation ``

Создать новое наблюдение угла. Углы следует указывать в градусах.

@param Object Объект наблюдения
@param Angle Интересующий агента угол.
@param RelativeAngle Угол, относительно которого должен кодироваться предоставленный угол.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeAngleObservation ``

## `` LearningAgentsObservations:MakeAngleObservationRadians ``

Создать новое наблюдение угла. Углы следует указывать в радианах.

@param Object Объект наблюдения
@param Angle Интересующий агента угол.
@param RelativeAngle Угол, относительно которого должен кодироваться предоставленный угол.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeAngleObservationRadians ``

## `` LearningAgentsObservations:MakeArrayObservation ``

Создать новое наблюдение-массив.

@param Object Объект наблюдения
@param Elements Подчинённые наблюдения. Количество элементов должно быть меньше или равно максимальному, указанному с помощью Specify.
@param MaxNum Максимальное количество элементов, возможное для этого наблюдения. Должно соответствовать указанному с помощью Specify.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeArrayObservation ``

## `` LearningAgentsObservations:MakeBitmaskObservation ``

Создать новое наблюдение битовой маски.

@param Object Объект наблюдения
@param Enum Тип перечисления для этого наблюдения. Должно соответствовать указанному с помощью Specify.
@param BitmaskValue Значение битовой маски.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeBitmaskObservation ``

## `` LearningAgentsObservations:MakeBoolObservation ``

Создать новое наблюдение логического типа.

@param Object Объект наблюдения
@param Value Новое значение этого наблюдения.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeBoolObservation ``

## `` LearningAgentsObservations:MakeContinuousObservation ``

Создать новое непрерывное наблюдение. Размер Values должен соответствовать размеру, заданному с помощью Specify.

@param Object Объект наблюдения
@param Values Значения наблюдения.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeContinuousObservation ``

## `` LearningAgentsObservations:MakeConv1dObservation ``

Создать новое наблюдение одномерной свёртки.

@param Object Объект наблюдения
@param Element Кодируемый элемент наблюдения.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeConv1dObservation ``

## `` LearningAgentsObservations:MakeConv2dObservation ``

Создать новое наблюдение двумерной свёртки.

@param Object Объект наблюдения
@param Element Кодируемый элемент наблюдения.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeConv2dObservation ``

## `` LearningAgentsObservations:MakeCountObservation ``

Создать новое наблюдение количества.

@param Object Объект наблюдения
@param Num Количество элементов. Должно быть меньше или равно MaxNum.
@param MaxNum Максимально возможное количество элементов.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeCountObservation ``

## `` LearningAgentsObservations:MakeDirectionAlongSplineObservation ``

Создать новое наблюдение направления вдоль сплайна.

@param Object Объект наблюдения
@param SplineComponent Наблюдаемый сплайн.
@param DistanceAlongSpline Расстояние вдоль этого сплайна.
@param RelativeTransform Преобразование, относительно которого должно кодироваться предоставленное направление.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerArrowLength Длина стрелки, указывающей направление.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeDirectionAlongSplineObservation ``

## `` LearningAgentsObservations:MakeDirectionObservation ``

Создать новое наблюдение направления.

@param Object Объект наблюдения
@param Direction Интересующее агента направление.
@param RelativeTransform Преобразование, относительно которого должно кодироваться предоставленное направление.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerDirectionLocation Местоположение отображения направления в мире визуальным регистратором.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerArrowLength Длина стрелки, указывающей направление.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeDirectionObservation ``

## `` LearningAgentsObservations:MakeEitherAObservation ``

Создать новое наблюдение «Или A». Использовать, чтобы предоставить вариант A.

@param Object Объект наблюдения
@param Element Заданное подчинённое наблюдение.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeEitherAObservation ``

## `` LearningAgentsObservations:MakeEitherBObservation ``

Создать новое наблюдение «Или B». Использовать, чтобы задать вариант B.

@param Object Объект наблюдения
@param Element Заданное подчинённое наблюдение.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeEitherBObservation ``

## `` LearningAgentsObservations:MakeEitherObservation ``

Создать новое наблюдение «Или».

@param Object Объект наблюдения
@param Element Заданное подчинённое наблюдение.
@param Option Индикатор того, является ли это наблюдением A или B..
@param bActive Определяет, должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeEitherObservation ``

## `` LearningAgentsObservations:MakeEncodingObservation ``

Создать новое наблюдение кодирования. Необходимо использовать в сочетании со SpecifyEncodingObservation.

@param Object Объект наблюдения
@param Element Кодируемый элемент наблюдения.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeEncodingObservation ``

## `` LearningAgentsObservations:MakeEnumObservation ``

Создать новое наблюдение перечисления.

@param Object Объект наблюдения
@param Enum Тип перечисления для этого наблюдения. Должно соответствовать указанному с помощью Specify.
@param EnumValue Значение перечисления.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeEnumObservation ``

## `` LearningAgentsObservations:MakeExclusiveDiscreteObservation ``

Создать новое исключительное дискретное наблюдение.

@param Object Объект наблюдения
@param DiscreteIndex Индекс дискретного наблюдения.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeExclusiveDiscreteObservation ``

## `` LearningAgentsObservations:MakeExclusiveUnionObservation ``

Создать новое наблюдение эксклюзивного объединения.

@param Object Объект наблюдения
@param ElementName Название выбранного подчинённого наблюдения.
@param Element Соответствующее выбранное подчинённое наблюдение.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeExclusiveUnionObservation ``

## `` LearningAgentsObservations:MakeFloatObservation ``

Создать новое наблюдение числа с плавающей запятой.

@param Object Объект наблюдения
@param Value Новое значение этого наблюдения.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeFloatObservation ``

## `` LearningAgentsObservations:MakeInclusiveDiscreteObservation ``

Создать новое инклюзивное дискретное наблюдение.

@param Object Объект наблюдения
@param DiscreteIndices Индексы дискретных наблюдений.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeInclusiveDiscreteObservation ``

## `` LearningAgentsObservations:MakeInclusiveUnionObservation ``

Создать новое наблюдение включительного объединения.

@param Object Объект наблюдения
@param Elements Выбранные подчинённые наблюдения.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeInclusiveUnionObservation ``

## `` LearningAgentsObservations:MakeInclusiveUnionObservationFromArrays ``

Создать новое наблюдение включительного объединения.

@param Object Объект наблюдения
@param ElementNames Названия выбранных подчинённых наблюдений.
@param Elements Соответствующие выбранные подчинённые наблюдения.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeInclusiveUnionObservationFromArrays ``

## `` LearningAgentsObservations:MakeLidarObservation ``

Создать новое наблюдение LiDAR.

@param Object объект наблюдения
@param RayStart Местоположение начала локального луча.
@param RayEnd Местоположение конца локального луча.
@param RayTransform Преобразование, используемое для преобразования начала и окончания локального луча в систему координат мира.
@param CollisionChannel Канал столкновений, с которым производится столкновение.
@param ActorToIgnore Актор, который нужно игнорировать во время рейкастинга.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeLidarObservation ``

## `` LearningAgentsObservations:MakeLocationAlongSplineObservation ``

Создать новое наблюдение расположения вдоль сплайна.

@param Object Объект наблюдения
@param SplineComponent Наблюдаемый сплайн.
@param DistanceAlongSpline Расстояние вдоль этого сплайна.
@param RelativeTransform Преобразование, относительно которого должно кодироваться предоставленное расположение.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeLocationAlongSplineObservation ``

## `` LearningAgentsObservations:MakeLocationObservation ``

Создать новое наблюдение расположения.

@param Object Объект наблюдения
@param Location Интересующее агента расположение.
@param RelativeTransform Преобразование, относительно которого должно кодироваться предоставленное расположение.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeLocationObservation ``

## `` LearningAgentsObservations:MakeMapObservation ``

Создать новое наблюдение ассоциативного массива.

@param Object Объект наблюдения
@param Elements Подчинённые наблюдения. Количество элементов должно быть меньше или равно максимальному, указанному с помощью Specify.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeMapObservation ``

## `` LearningAgentsObservations:MakeMapObservationFromArrays ``

Создать новое наблюдение ассоциативного массива.

@param Object Объект наблюдения
@param Elements Подчинённые наблюдения. Количество элементов должно быть меньше или равно максимальному, указанному с помощью Specify.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeMapObservationFromArrays ``

## `` LearningAgentsObservations:MakeNamedExclusiveDiscreteObservation ``

Создать новое эксклюзивное дискретное наблюдение с названием.

@param Object Объект наблюдения
@param ElementName Название дискретного наблюдения.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeNamedExclusiveDiscreteObservation ``

## `` LearningAgentsObservations:MakeNamedInclusiveDiscreteObservation ``

Создать новое инклюзивное дискретное наблюдение с названием.

@param Object Объект наблюдения
@param ElementNames Названия дискретных наблюдений.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeNamedInclusiveDiscreteObservation ``

## `` LearningAgentsObservations:MakeNullObservation ``

Создать новое пустое наблюдение.

@param Object объект наблюдения
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному на этапе указания.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeNullObservation ``

## `` LearningAgentsObservations:MakeOptionalNullObservation ``

Создать новое необязательное пустое наблюдение. Использовать, чтобы предоставить необязательное пустое наблюдение.

@param Object Объект наблюдения
@param bActive Определяет, должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeOptionalNullObservation ``

## `` LearningAgentsObservations:MakeOptionalObservation ``

Создать новое необязательное наблюдение.

@param Object Объект наблюдения
@param Element Заданное подчинённое наблюдение.
@param Option Индикатор, показывающий необходимость использования этого наблюдения.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeOptionalObservation ``

## `` LearningAgentsObservations:MakeOptionalValidObservation ``

Создать новое действительное необязательное наблюдение. Использовать, чтобы предоставить действительное необязательное наблюдение.

@param Object Объект наблюдения
@param Element Заданное подчинённое наблюдение.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeOptionalValidObservation ``

## `` LearningAgentsObservations:MakePairObservation ``

Создать новое наблюдение пары.

@param Object объект наблюдения
@param Key Подчинённое наблюдение ключа.
@param Key Значение подчинённого наблюдения.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakePairObservation ``

## `` LearningAgentsObservations:MakeProportionAlongRayObservation ``

Создать новое наблюдение пропорции вдоль луча.

@param Object объект наблюдения
@param RayStart Местоположение начала локального луча.
@param RayEnd Местоположение конца локального луча.
@param RayTransform Преобразование, используемое для преобразования начала и окончания локального луча в систему координат мира.
@param CollisionChannel Канал столкновений, с которым производится столкновение.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeProportionAlongRayObservation ``

## `` LearningAgentsObservations:MakeProportionAlongSplineObservation ``

Создать новое наблюдение пропорции вдоль сплайна.

@param Object Объект наблюдения
@param SplineComponent Наблюдаемый сплайн.
@param DistanceAlongSpline Расстояние вдоль этого сплайна.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeProportionAlongSplineObservation ``

## `` LearningAgentsObservations:MakeRotationObservation ``

Создать новое наблюдение вращения.

@param Object объект наблюдения
@param Rotation Интересующее агента вращение.
@param RelativeRotation Вращение, относительно которого должно кодироваться предоставленное вращение.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerRotationLocation Местоположение отображения вращения в мире визуальным регистратором.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeRotationObservation ``

## `` LearningAgentsObservations:MakeRotationObservationFromQuat ``

Создать новое наблюдение из кватерниона.

@param Object объект наблюдения
@param Rotation Интересующее агента вращение.
@param RelativeRotation Вращение, относительно которого должно кодироваться предоставленное вращение.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerRotationLocation Местоположение отображения вращения в мире визуальным регистратором.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeRotationObservationFromQuat ``

## `` LearningAgentsObservations:MakeScaleObservation ``

Создать новое наблюдение масштаба.

@param Object Объект наблюдения
@param Scale Интересующий агента масштаб.
@param RelativeScale Масштаб, относительно которого должен кодироваться указанный масштаб.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerScaleLocation Местоположение отображения масштаба в мире визуальным регистратором.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeScaleObservation ``

## `` LearningAgentsObservations:MakeSetObservation ``

Создать новое наблюдение набора.

@param Object Объект наблюдения
@param Elements Подчинённые наблюдения. Количество элементов должно быть меньше или равно максимальному, указанному с помощью Specify.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeSetObservation ``

## `` LearningAgentsObservations:MakeSetObservationFromArray ``

Создать новое наблюдение набора.

@param Object Объект наблюдения
@param Elements Подчинённые наблюдения. Количество элементов должно быть меньше или равно максимальному, указанному с помощью Specify.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeSetObservationFromArray ``

## `` LearningAgentsObservations:MakeStaticArrayObservation ``

Создать новое наблюдение статичного массива.

@param Object Объект наблюдения
@param Elements Подчинённые наблюдения. Здесь количество элементов должно быть меньше или равно указанному с помощью Specify.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeStaticArrayObservation ``

## `` LearningAgentsObservations:MakeStructObservation ``

Создать новое наблюдение структуры.

@param Object объект наблюдения
@param Elements Подчинённые наблюдения с названиями. Должно соответствовать указанному с помощью Specify.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeStructObservation ``

## `` LearningAgentsObservations:MakeStructObservationFromArrays ``

Создать новое наблюдение структуры.

@param Object Объект наблюдения
@param ElementNames Названия подчинённых наблюдений. Должно соответствовать указанному с помощью Specify.
@param Elements Соответствующие подчинённые наблюдения. Должно соответствовать указанному с помощью Specify.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeStructObservationFromArrays ``

## `` LearningAgentsObservations:MakeTransformObservation ``

Создать новое наблюдение преобразования.

@param Object Объект наблюдения
@param Transform Интересующее агента преобразование.
@param RelativeTransform Преобразование, относительно которого должно кодироваться указанное преобразование.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeTransformObservation ``

## `` LearningAgentsObservations:MakeVelocityObservation ``

Создать новое наблюдение скорости.

@param Object Объект наблюдения 
@param Velocity Скорость, представляющая интерес для агента.
@param RelativeTransform Преобразование, относительно которого должна кодироваться указанная скорость.
@param bActive Должно ли наблюдение считаться активным. Должно соответствовать значению, заданному с помощью Specify.
@param Tag Тег соответствующего наблюдения. Должно соответствовать тегу, заданному с помощью Specify.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект прослушивания, осуществляющий это наблюдение. Это значение должно быть задано для использования логирования.
@param VisualLoggerAgentId Идентификатор агента, связанный с этим наблюдением.
@param VisualLoggerVelocityLocation Местоположение отображения скорости в мире визуальным регистратором.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Вновь созданный элемент объекта наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:MakeVelocityObservation ``

## `` LearningAgentsObservations:ProjectTransformOntoGroundPlane ``

Проецировать преобразование на плоскость земли, оставив только вращение вокруг вертикальной оси

`` /Script/LearningAgents.LearningAgentsObservations:ProjectTransformOntoGroundPlane ``

## `` LearningAgentsObservations:SpecifyAngleObservation ``

Указывает новое наблюдение угла. Будет кодироваться как двухмерный базисный вектор в декартовой системе координат, так что 0 и 350 находятся вблизи друг друга в
кодированном пространстве.

@param Schema Схема наблюдения
@param bActive Включать наблюдение как допустимый сетевой ввод или нет. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Недавно созданный элемент схемы наблюдения SpecifyAngleObservation

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyAngleObservation ``

## `` LearningAgentsObservations:SpecifyArrayObservation ``

Указывает новое наблюдение массива. Это отражает наблюдение, составленное из массива другого наблюдения. Этот массив может иметь переменный
размер (до некоторого фиксированного максимума), при этом учитывается порядок элементов. На внутреннем уровне это наблюдение использует "внимание" и
его расчёт может выполняться медленнее, а обучение проводиться сложнее, чем у других наблюдений. По этой причине его не следует часто использовать.

@param Schema Схема наблюдения
@param Element Подчинённое наблюдение, представляющее элементы этого массива.
@param MaxNum Максимальное количество элементов, которое можно включить в массив.
@param AttentionEncodingSize Размер кодировки, использованный механизмом внимания.
@param AttentionHeadNum Количество голов, используемых механизмом внимания.
@param ValueEncodingSize Размер кодирования выхода, используемый механизмом внимания.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyArrayObservation ``

## `` LearningAgentsObservations:SpecifyBitmaskObservation ``

Указывает новое наблюдение битовой маски. Представляет инклюзивный выбор элементов заданного Enum. Для использования с Enum, определённым в
C++, следует воспользоваться вспомогательной функцией FindEnumByName.

@param Schema Схема наблюдения
@param Enum Используемый тип перечисления.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyBitmaskObservation ``

## `` LearningAgentsObservations:SpecifyBoolObservation ``

Указывает новое наблюдение логического значения. Истинное или ложное наблюдение.

@param Schema Схема наблюдения
@param bActive Включать наблюдение как допустимый сетевой ввод или нет. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyBoolObservation ``

## `` LearningAgentsObservations:SpecifyContinuousObservation ``

Указывает новое непрерывное наблюдение. Представляет наблюдение, составленное из нескольких значений с плавающей запятой.

@param Schema Схема наблюдения
@param Size Количество значений с плавающей запятой в наблюдении.
@param Scale Масштаб, используемый для нормализации этого наблюдения.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@param NormalizationSettings Необязательные настройки нормализации, содержащие масштаб и смещение для каждого элемента, а также информацию о том, применять нормализацию или нет.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyContinuousObservation ``

## `` LearningAgentsObservations:SpecifyConv1dObservation ``

Указывает новую одномерную свёртку наблюдения для другого наблюдения (упрощённые входные данные в буфере, канал × длина).

@param Schema Схема наблюдения
@param Element Подчинённое наблюдение, которое нужно свернуть.
@param FConv1dObservationParams Параметры свёртки.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyConv1dObservation ``

## `` LearningAgentsObservations:SpecifyConv2dObservation ``

Указывает новую двухмерную свёртку наблюдения для другого наблюдения (упрощённые входные данные в буфере, каналы × высота на входе × ширина на входе), отступ из нулей.

@param Schema Схема наблюдения
@param Element Подчинённое наблюдение, которое нужно свернуть.
@param FConv2dObservationParams Параметры свёртки.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyConv2dObservation ``

## `` LearningAgentsObservations:SpecifyCountObservation ``

Задаёт новое наблюдение счётчика. Представляет счётчик значений вроде размеров или индексов массива.

@param Schema Схема наблюдения
@param bActive Включать наблюдение как допустимый сетевой ввод или нет. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyCountObservation ``

## `` LearningAgentsObservations:SpecifyDirectionAlongSplineObservation ``

Указывает новое наблюдение направления вдоль сплайна. Наблюдает за направлением вдоль сплайна на заданном расстоянии вдоль этого сплайна.

@param Schema Схема наблюдения
@param bActive Включать наблюдение как допустимый сетевой ввод или нет. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyDirectionAlongSplineObservation ``

## `` LearningAgentsObservations:SpecifyDirectionObservation ``

Указывает новое наблюдение направления. Позволяет агенту наблюдать за направлением какой-либо сущности.

@param Schema Схема наблюдения
@param bActive Включать наблюдение как допустимый сетевой ввод или нет. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyDirectionObservation ``

## `` LearningAgentsObservations:SpecifyEitherObservation ``

Указывает новое наблюдение "Или". Представляет наблюдение, которое будет подчинённым наблюдением A или подчинённым наблюдением B.

@param Schema Схема наблюдения
@param A Первое подчинённое наблюдение.
@param A Второе подчинённое наблюдение.
@param EncodingSize Размер кодировки, используемый для кодирования каждого подчинённого наблюдения.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyEitherObservation ``

## `` LearningAgentsObservations:SpecifyEncodingObservation ``

Задаёт новое наблюдение кодирования. Представляет наблюдение кодирования другого подчинённого наблюдения с помощью небольшой
нейронной сети.

@param Schema Схема наблюдения
@param Element Подчинённое наблюдение, которое нужно закодировать.
@param EncodingSize Размер кодировки, используемый для кодирования этого подчинённого наблюдения.
@param HiddenLayerNum Число скрытых слоёв, используемых для кодирования этого подчинённого наблюдения.
@param ActivationFunction Функция активации, используемая для кодирования этого подчинённого наблюдения.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyEncodingObservation ``

## `` LearningAgentsObservations:SpecifyEnumObservation ``

Указывает новое наблюдение перечисления. Представляет эксклюзивный выбор элементов заданного Enum. Для использования с Enum, определённым в C++,
следует воспользоваться вспомогательной функцией FindEnumByName.

@param Schema Схема наблюдения
@param Enum Используемый тип перечисления.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyEnumObservation ``

## `` LearningAgentsObservations:SpecifyExclusiveDiscreteObservation ``

Указывает новое эксклюзивное дискретное наблюдение. Представляет дискретное наблюдение, в котором предлагается эксклюзивный выбор из нескольких вариантов.

@param Schema Схема наблюдения
@param Size Количество дискретных вариантов в наблюдении.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyExclusiveDiscreteObservation ``

## `` LearningAgentsObservations:SpecifyExclusiveUnionObservation ``

Указывает новое наблюдение эксклюзивного объединения. Представляет наблюдение, выбираемое эксклюзивно из набора именованных подчинённых наблюдений.
Другими словами, при создании этого наблюдения необходимо указать только одно наблюдение из заданных подчинённых наблюдений.

@param Schema Схема наблюдения
@param Elements Подчинённые наблюдения, составляющие это объединение.
@param EncodingSize Размер кодировки, используемый для кодирования каждого подчинённого наблюдения.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyExclusiveUnionObservation ``

## `` LearningAgentsObservations:SpecifyExclusiveUnionObservationFromArrays ``

Указывает новое наблюдение эксклюзивного объединения. Представляет наблюдение, выбираемое эксклюзивно из набора именованных подчинённых наблюдений.
Другими словами, при создании этого наблюдения необходимо указать только одно наблюдение из заданных подчинённых наблюдений.

@param Schema Схема наблюдения
@param ElementNames Названия подчинённых наблюдений, составляющих это объединение.
@param Elements Соответствующие подчинённые наблюдения, составляющие это объединение. Должны иметь тот же размер, что и ElementNames.
@param EncodingSize Размер кодировки, используемый для кодирования каждого подчинённого наблюдения.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyExclusiveUnionObservationFromArrays ``

## `` LearningAgentsObservations:SpecifyFloatObservation ``

Указывает новое наблюдение со значением с плавающей запятой. Простое наблюдение, используемое как универсальное во всех ситуациях, где
наблюдение конкретного типа отсутствует.

@param Schema Схема наблюдения
@param NormalizationSettings Нормализация, используемая для нормализации этого наблюдения.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyFloatObservation ``

## `` LearningAgentsObservations:SpecifyInclusiveDiscreteObservation ``

Указывает новое инклюзивное дискретное наблюдение. Представляет дискретное наблюдение, в котором предлагается инклюзивный выбор из нескольких вариантов.

@param Schema Схема наблюдения
@param Size Количество дискретных вариантов в наблюдении.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyInclusiveDiscreteObservation ``

## `` LearningAgentsObservations:SpecifyInclusiveUnionObservation ``

Указывает новое наблюдение инклюзивного объединения. Представляет наблюдение, выбираемое инклюзивно из набора именованных подчинённых наблюдений.
Другими словами, при создании этого наблюдения можно указать любое сочетание наблюдений из заданных подчинённых наблюдений. На внутреннем уровне
это наблюдение использует "внимание" и его расчёт может выполняться медленнее, а обучение проводиться сложнее, чем у других наблюдений. По этой причине его
не следует часто использовать.

@param Schema Схема наблюдения
@param Elements Подчинённые наблюдения, составляющие это объединение.
@param AttentionEncodingSize Размер кодировки, использованный механизмом внимания.
@param AttentionHeadNum Количество голов, используемых механизмом внимания.
@param ValueEncodingSize Размер кодирования выхода, используемый механизмом внимания.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyInclusiveUnionObservation ``

## `` LearningAgentsObservations:SpecifyInclusiveUnionObservationFromArrays ``

Указывает новое наблюдение инклюзивного объединения. Представляет наблюдение, выбираемое инклюзивно из набора именованных подчинённых наблюдений.
Другими словами, при создании этого наблюдения можно указать любое сочетание наблюдений из заданных подчинённых наблюдений. На внутреннем уровне
это наблюдение использует "внимание" и его расчёт может выполняться медленнее, а обучение проводиться сложнее, чем у других наблюдений. По этой причине его
не следует часто использовать.

@param Schema Схема наблюдения
@param ElementNames Названия подчинённых наблюдений, составляющих это объединение.
@param Elements Соответствующие подчинённые наблюдения, составляющие это объединение. Должны иметь тот же размер, что и ElementNames.
@param AttentionEncodingSize Размер кодировки, использованный механизмом внимания.
@param AttentionHeadNum Количество голов, используемых механизмом внимания.
@param ValueEncodingSize Размер кодирования выхода, используемый механизмом внимания.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyInclusiveUnionObservationFromArrays ``

## `` LearningAgentsObservations:SpecifyLidarObservation ``

Указывает новое наблюдение LiDAR. Наблюдает за дальностью движения вдоль луча до столкновения. Лучи, проходящие
полное расстояние, кодируются как единица, а мгновенно сталкивающиеся лучи — как ноль.

@param Schema Схема наблюдения
@param bActive Включать наблюдение как допустимый сетевой ввод или нет. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyLidarObservation ``

## `` LearningAgentsObservations:SpecifyLocationAlongSplineObservation ``

Указывает новое расположение наблюдения вдоль сплайна. Наблюдает за расположением сплайна на заданном расстоянии вдоль этого сплайна.

@param Schema Схема наблюдения
@param LocationScale Масштаб, используемый для нормализации этого наблюдения, в см.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@param NormalizationSettings Необязательные настройки нормализации, содержащие масштабы и смещения для каждого элемента, а также информацию о том, применять нормализацию или нет.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyLocationAlongSplineObservation ``

## `` LearningAgentsObservations:SpecifyLocationObservation ``

Указывает новое расположение наблюдения. Позволяет агенту наблюдать за расположением какой-либо сущности.

@param Schema Схема наблюдения
@param NormalizationSettings Нормализация, используемая для нормализации этого наблюдения, в см.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyLocationObservation ``

## `` LearningAgentsObservations:SpecifyMapObservation ``

Указывает новое наблюдение карты. Представляет наблюдение, составленное из карты других наблюдений ключей и пар. Эта карта может иметь переменный
размер (до некоторого фиксированного максимума), при этом её элементы считаются неупорядоченными. На внутреннем уровне это наблюдение использует "внимание" и
его расчёт может выполняться медленнее, а обучение проводиться сложнее, чем у других наблюдений. По этой причине его не следует часто использовать.

@param Schema Схема наблюдения
@param KeyElement Подчинённое наблюдение, представляющее ключи этой карты.
@param ValueElement Подчинённое наблюдение, представляющее значения этой карты.
@param MaxNum Максимальное количество элементов, которое можно включить в карту.
@param AttentionEncodingSize Размер кодировки, использованный механизмом внимания.
@param AttentionHeadNum Количество голов, используемых механизмом внимания.
@param ValueEncodingSize Размер кодирования выхода, используемый механизмом внимания.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyMapObservation ``

## `` LearningAgentsObservations:SpecifyNamedExclusiveDiscreteObservation ``

Указывает новое эксклюзивное дискретное наблюдение с названием. Представляет дискретное наблюдение, в котором предлагается эксклюзивный выбор из нескольких вариантов.

@param Schema Схема наблюдения
@param ElementNames Названия дискретных опций наблюдения.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyNamedExclusiveDiscreteObservation ``

## `` LearningAgentsObservations:SpecifyNamedInclusiveDiscreteObservation ``

Указывает новое инклюзивное дискретное наблюдение с названием. Представляет дискретное наблюдение, в котором предлагается инклюзивный выбор из нескольких вариантов.

@param Schema Схема наблюдения
@param ElementNames Названия дискретных опций наблюдения.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyNamedInclusiveDiscreteObservation ``

## `` LearningAgentsObservations:SpecifyNullObservation ``

Указывает новое пустое наблюдение. Представляет пустое наблюдение и может оказаться полезной, если потребуется наблюдение без значения.

@param Schema Схема наблюдения
@param Tag Тег нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Новый созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyNullObservation ``

## `` LearningAgentsObservations:SpecifyOptionalObservation ``

Указывает новое необязательное наблюдение. Представляет наблюдение, которое может предоставляться или нет.

@param Schema Схема наблюдения
@param Elements Подчинённое наблюдение, которое может быть или не быть предоставлено.
@param EncodingSize Размер кодировки, используемый для кодирования этого подчинённого наблюдения.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyOptionalObservation ``

## `` LearningAgentsObservations:SpecifyPairObservation ``

Указывает новое наблюдение пары. Представляет наблюдение, составленное из двух подчинённых наблюдений.

@param Schema Схема наблюдения
@param Key Первое подчинённое наблюдение.
@param Value Второе подчинённое наблюдение.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyPairObservation ``

## `` LearningAgentsObservations:SpecifyProportionAlongRayObservation ``

Указывает новое наблюдение пропорции вдоль луча. Наблюдает за дальностью движения вдоль луча до столкновения. Лучи, проходящие
полное расстояние, кодируются как ноль, а мгновенно сталкивающиеся лучи — как единица.

@param Schema Схема наблюдения
@param bActive Включать наблюдение как допустимый сетевой ввод или нет. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyProportionAlongRayObservation ``

## `` LearningAgentsObservations:SpecifyProportionAlongSplineObservation ``

Задаёт новое наблюдение пропорции вдоль сплайна. Наблюдает за пропорцией вдоль сплайна на заданном расстоянии. В случае с цикличными сплайнами
рассматривается как угол от 0 до 360 градусов и кодируется так, чтобы 0 и 350 располагались вблизи друг от друга в
пространстве кодирования, а в случае с нецикличными сплайнами рассматривается как значение от 0 до 1.

@param Schema Схема наблюдения
@param bActive Включить наблюдение как допустимый сетевой ввод или нет. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyProportionAlongSplineObservation ``

## `` LearningAgentsObservations:SpecifyRotationObservation ``

Указывает новое наблюдение вращения. Позволяет агенту наблюдать за вращением какой-либо сущности. Вращения кодируются как два столбца
матрицы вращения, чтобы обеспечить непрерывность кодировки.

@param Schema Схема наблюдения
@param bActive Включать наблюдение как допустимый сетевой ввод или нет. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyRotationObservation ``

## `` LearningAgentsObservations:SpecifyScaleObservation ``

Указывает новое наблюдение масштаба. Позволяет агенту наблюдать за масштабом какой-либо сущности. Этот тип наблюдений не поддерживает отрицательные значения
масштаба.

@param Schema Схема наблюдения
@param bActive Включать наблюдение как допустимый сетевой ввод или нет. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyScaleObservation ``

## `` LearningAgentsObservations:SpecifySetObservation ``

Указывает новое наблюдение набора. Представляет наблюдение, составленное из набора другого наблюдения. Этот набор может иметь переменный
размер (до некоторого фиксированного максимума), при этом его элементы считаются неупорядоченными. На внутреннем уровне это наблюдение использует "внимание" и его расчёт
может выполняться медленнее, а обучение проводиться сложнее, чем у других наблюдений. По этой причине его не следует часто использовать.

@param Schema Схема наблюдения
@param Element Подчинённое наблюдение, представляющее элементы этого массива.
@param MaxNum Максимальное количество элементов, которое можно включить в набор.
@param AttentionEncodingSize Размер кодировки, использованный механизмом внимания.
@param AttentionHeadNum Количество голов, используемых механизмом внимания.
@param ValueEncodingSize Размер кодирования выхода, используемый механизмом внимания.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifySetObservation ``

## `` LearningAgentsObservations:SpecifyStaticArrayObservation ``

Указывает новое наблюдение статичного массива. Представляет наблюдение, составленное из массива фиксированного размера другого наблюдения.

@param Schema Схема наблюдения
@param Element Подчинённое наблюдение, представляющее элементы этого массива.
@param Num Количество элементов в массиве фиксированного размера.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyStaticArrayObservation ``

## `` LearningAgentsObservations:SpecifyStructObservation ``

Указывает новое наблюдение структуры. Представляет группу именованных подчинённых наблюдений.

@param Schema Схема наблюдения
@param Elements Подчинённые наблюдения, составляющие эту структуру.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyStructObservation ``

## `` LearningAgentsObservations:SpecifyStructObservationFromArrays ``

Указывает новое наблюдение структуры. Представляет группу именованных подчинённых наблюдений.

@param Schema Схема наблюдения
@param ElementNames Названия подчинённых наблюдений, составляющих эту структуру.
@param Elements Соответствующие подчинённые наблюдения, составляющие эту структуру. Должны иметь тот же размер, что и ElementNames.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyStructObservationFromArrays ``

## `` LearningAgentsObservations:SpecifyTransformObservation ``

Указывает новое наблюдение преобразования. Позволяет агенту наблюдать за преобразованием какой-либо сущности.

@param Schema Схема наблюдения
@param NormalizationSettings Нормализация, используемая для нормализации части расположения этого наблюдения преобразования, в см.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyTransformObservation ``

## `` LearningAgentsObservations:SpecifyVelocityObservation ``

Указывает новое наблюдение скорости. Позволяет агенту наблюдать за скоростью какой-либо сущности.

@param Schema Схема наблюдения
@param VelocityScale Масштаб, используемый для нормализации этого наблюдения в см/с.
@param bActive Включать ли наблюдение как допустимый сетевой ввод. Если установлено значение "неактивно", это наблюдение будет считаться пустым наблюдением. Этот флаг позволяет легко переключать указанное наблюдение.
@param Tag Тег этого нового наблюдения. Используется при проверке и отладке объекта наблюдения.
@return Вновь созданный элемент схемы наблюдения.

`` /Script/LearningAgents.LearningAgentsObservations:SpecifyVelocityObservation ``

## `` LearningAgentsObservations:ValidateObservationObjectMatchesSchema ``

Подтверждает, что данный объект наблюдения соответствует схеме. Регистрирует ошибки, связанные с несоответствующими объектами.

@param Schema                                Схема наблюдения
@param SchemaElement                 Элемент схемы наблюдения
@param Object                                Объект наблюдения
@param ObjectElement                 Элемент объекта наблюдения
@returns                                             Возвращает true, если объект соответствует схеме

`` /Script/LearningAgents.LearningAgentsObservations:ValidateObservationObjectMatchesSchema ``

## `` LearningAgentsPolicy:DecodeAndSampleActions ``

Декодирует и производит выборку векторов действий с помощью сети декодера. Следует вызывать одновременно после MakeActionModifiers и EvaluatePolicy,
но перед PerformActions.

@param ActionNoiseScale              Масштаб шума действия при выборке. Если установить это значение равным нулю, будет всегда выполняться выборка среднего (ожидаемого) действия.

`` /Script/LearningAgents.LearningAgentsPolicy:DecodeAndSampleActions ``

## `` LearningAgentsPolicy:EncodeObservations ``

Кодирует буферизованные векторы наблюдения с помощью сети кодировщика. Следует вызывать после GatherObservations и перед EvaluatePolicy.

`` /Script/LearningAgents.LearningAgentsPolicy:EncodeObservations ``

## `` LearningAgentsPolicy:EvaluatePolicy ``

Вызов этой функции запустит базовую нейросеть на ранее закодированных наблюдениях, чтобы заполнить
закодированные действия. Следует вызывать после EncodeObservations и перед DecodeAndSampleActions.

`` /Script/LearningAgents.LearningAgentsPolicy:EvaluatePolicy ``

## `` LearningAgentsPolicy:GetDecoderNetworkAsset ``

Получает текущий используемый сетевой ресурс кодировщика

`` /Script/LearningAgents.LearningAgentsPolicy:GetDecoderNetworkAsset ``

## `` LearningAgentsPolicy:GetEncoderNetworkAsset ``

Получает текущий используемый сетевой ресурс кодировщика

`` /Script/LearningAgents.LearningAgentsPolicy:GetEncoderNetworkAsset ``

## `` LearningAgentsPolicy:GetMemoryState ``

Получает текущее состояние памяти заданного агента в виде абстрактного вектора, обученного согласно политике.

@param OutMemoryState        Выходное состояние памяти агента
@param AgentId                       AgentId, состояние памяти которого требуется получить

`` /Script/LearningAgents.LearningAgentsPolicy:GetMemoryState ``

## `` LearningAgentsPolicy:GetMemoryStateSize ``

Получает размер состояния памяти

`` /Script/LearningAgents.LearningAgentsPolicy:GetMemoryStateSize ``

## `` LearningAgentsPolicy:GetPolicyNetworkAsset ``

Получает текущий используемый сетевой ресурс политики

`` /Script/LearningAgents.LearningAgentsPolicy:GetPolicyNetworkAsset ``

## `` LearningAgentsPolicy:MakePolicy ``

Создаёт данный объект для использования с заданным интерактором агента и настройками политики.

@param InManager                                             Диспетчер ввода
@param InInteractor                                  Компонент интерактора ввода
@param Class                                                 Класс политики
@param Name                                                  Название политики
@param EncoderNeuralNetworkAsset             Используемый ресурс сети шифровальщика (необязательно). Если значение не задано, ресурс пуст или задано значение
                                                                             bReinitializeEncoderNetwork, то будет создан новый объект
                                                                             нейронной сети.
@param PolicyNeuralNetworkAsset              Используемый ресурс сети политики (необязательно). Если значение не задано, ресурс пуст или задано значение
                                                                             bReinitializePolicyNetwork, то будет создан
                                                                             новый объект нейронной сети в соответствии с заданными настройками PolicySettings.
@param DecoderNeuralNetworkAsset             Используемый ресурс сети декодера (необязательно). Если значение не задано, ресурс пуст или задано значение
                                                                             bReinitializeDecoderNetwork, то будет создан новый объект
                                                                             нейронной сети.
@param bReinitializeEncoderNetwork   Выполнять или нет повторную инициализацию сети шифровальщика
@param bReinitializePolicyNetwork    Выполнять или нет повторную инициализацию сети политики
@param bReinitializeDecoderNetwork   Выполнять или нет повторную инициализацию сети декодера
@param PolicySettings                                Настойки политики, используемые при создании новой сети политики
@param Seed                                                  Случайное начальное значение, используемое при инициализации значений веса сети и выборки политики

`` /Script/LearningAgents.LearningAgentsPolicy:MakePolicy ``

## `` LearningAgentsPolicy:RunInference ``

Вызывает GatherObservations, EncodeObservations, EvaluatePolicy, DecodeAndSampleActions и PerformActions

`` /Script/LearningAgents.LearningAgentsPolicy:RunInference ``

## `` LearningAgentsPolicy:SetMemoryState ``

Задаёт текущее состояние памяти заданного агента в виде абстрактного вектора, обученного в соответствии с политикой.

@param AgentId                       AgentId, состояние памяти которого требуется задать
@param InMemoryState         Входное состояние памяти агента

`` /Script/LearningAgents.LearningAgentsPolicy:SetMemoryState ``

## `` LearningAgentsPolicy:SetupPolicy ``

Инициализирует этот объект для использования с заданным интерактором агента и настройками политики.

@param InManager                                             Диспетчер ввода
@param InInteractor                                  Компонент интерактора ввода
@param EncoderNeuralNetworkAsset             Используемый ресурс сети шифровальщика (необязательно). Если значение не задано, ресурс пуст или задано значение
                                                                             bReinitializeEncoderNetwork, то будет создан новый объект
                                                                             нейронной сети.
@param PolicyNeuralNetworkAsset              Используемый ресурс сети политики (необязательно). Если значение не задано, ресурс пуст или задано значение
                                                                             bReinitializePolicyNetwork, то будет создан
                                                                             новый объект нейронной сети в соответствии с заданными настройками PolicySettings.
@param DecoderNeuralNetworkAsset             Используемый ресурс сети декодера (необязательно). Если значение не задано, ресурс пуст или задано значение
                                                                             bReinitializeDecoderNetwork, то будет создан новый объект
                                                                             нейронной сети.
@param bReinitializeEncoderNetwork   Выполнять или нет повторную инициализацию сети шифровальщика
@param bReinitializePolicyNetwork    Выполнять или нет повторную инициализацию сети политики
@param bReinitializeDecoderNetwork   Выполнять или нет повторную инициализацию сети декодера
@param PolicySettings                                Настойки политики, используемые при создании новой сети политики
@param Seed                                                  Случайное начальное значение, используемое при инициализации значений веса сети и выборки политики

`` /Script/LearningAgents.LearningAgentsPolicy:SetupPolicy ``

