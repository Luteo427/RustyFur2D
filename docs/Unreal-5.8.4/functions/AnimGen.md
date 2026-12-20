# AnimGen

[Все модули](README.md)

## `` AnimGenAutoEncoder:FindAttributeIndex ``

Находит индекс атрибута для указанного имени

`` /Script/AnimGen.AnimGenAutoEncoder:FindAttributeIndex ``

## `` AnimGenAutoEncoder:FindBoneIndex ``

Находит индекс кости AutoEncoder, соответствующий названию кости

`` /Script/AnimGen.AnimGenAutoEncoder:FindBoneIndex ``

## `` AnimGenAutoEncoder:FindBoneIndices ``

Находит индексы костей AutoEncoder, соответствующие заданным названиям костей

`` /Script/AnimGen.AnimGenAutoEncoder:FindBoneIndices ``

## `` AnimGenAutoEncoder:GetAttributeName ``

Получает имя атрибута с указанным индексом

`` /Script/AnimGen.AnimGenAutoEncoder:GetAttributeName ``

## `` AnimGenAutoEncoder:GetAttributeNames ``

Получает массив всех имён атрибутов, на которых проводилось обучение

`` /Script/AnimGen.AnimGenAutoEncoder:GetAttributeNames ``

## `` AnimGenAutoEncoder:GetAttributeNum ``

Получает количество атрибутов, на которых обучен этот AutoEncoder

`` /Script/AnimGen.AnimGenAutoEncoder:GetAttributeNum ``

## `` AnimGenAutoEncoder:GetAttributeType ``

Получает тип атрибута с указанным индексом

`` /Script/AnimGen.AnimGenAutoEncoder:GetAttributeType ``

## `` AnimGenAutoEncoder:GetAttributeTypes ``

Получает массив всех типов атрибутов, на которых проводилось обучение *

`` /Script/AnimGen.AnimGenAutoEncoder:GetAttributeTypes ``

## `` AnimGenAutoEncoder:GetBoneName ``

Получает имя кости для заданного индекса кости AutoEncoder

`` /Script/AnimGen.AnimGenAutoEncoder:GetBoneName ``

## `` AnimGenAutoEncoder:GetBoneNames ``

Получает массив имён костей для AutoEncoder

`` /Script/AnimGen.AnimGenAutoEncoder:GetBoneNames ``

## `` AnimGenAutoEncoder:GetBoneNum ``

Получает количество костей, используемых AutoEncoder

`` /Script/AnimGen.AnimGenAutoEncoder:GetBoneNum ``

## `` AnimGenAutoEncoder:GetBoneParent ``

Получает родительский элемент для заданного индекса кости AutoEncoder

`` /Script/AnimGen.AnimGenAutoEncoder:GetBoneParent ``

## `` AnimGenAutoEncoder:GetBoneParents ``

Получает массив индексов родительских костей для AutoEncoder

`` /Script/AnimGen.AnimGenAutoEncoder:GetBoneParents ``

## `` AnimGenAutoEncoder:GetContentHash ``

Получает значение хэша, которое можно использовать для проверки, изменилось ли базовое содержимое сетей AutoEncoder. На этот хэш не следует полагаться для
надёжного обнаружения изменений, поэтому его следует использовать только в некритических целях (например, обновления интерфейса).

`` /Script/AnimGen.AnimGenAutoEncoder:GetContentHash ``

## `` AnimGenAutoEncoder:GetEncodingSize ``

Получает размер кодирования, используемый автокодировщиком.

`` /Script/AnimGen.AnimGenAutoEncoder:GetEncodingSize ``

## `` AnimGenAutoEncoder:GetPoseVectorSize ``

Получает размер вектора позы, используемый автокодировщиком

`` /Script/AnimGen.AnimGenAutoEncoder:GetPoseVectorSize ``

## `` AnimGenAutoEncoder:Invalidate ``

Сделать AutoEncoder недействительным и сбросить его в состояние по умолчанию

`` /Script/AnimGen.AnimGenAutoEncoder:Invalidate ``

## `` AnimGenAutoEncoder:IsValid ``

Проверить, допустим ли автокодировщик и обучен ли он

`` /Script/AnimGen.AnimGenAutoEncoder:IsValid ``

## `` AnimGenAutoEncoderDebugDraw:DrawDebug ``

Функция отладочной отрисовки, которая вызывается каждый кадр с информацией о текущем состоянии позы

`` /Script/AnimGen.AnimGenAutoEncoderDebugDraw:DrawDebug ``

## `` AnimGenAutoEncoderDebugDraw:InitializeDrawDebug ``

Создать необходимые атрибуты кадра или другие данные. Эта функция вызывается один раз при инициализации класса

`` /Script/AnimGen.AnimGenAutoEncoderDebugDraw:InitializeDrawDebug ``

## `` AnimGenAutoEncoderTrainingSettings:ForceRefresh ``

Принудительно вызывает функцию Update для обновления внутреннего состояния

`` /Script/AnimGen.AnimGenAutoEncoderTrainingSettings:ForceRefresh ``

## `` AnimGenAutoEncoderViewportSettings:RebuildVisualizationEncoding ``

Перестраивает визуализацию кодирования

`` /Script/AnimGen.AnimGenAutoEncoderViewportSettings:RebuildVisualizationEncoding ``

## `` AnimGenBehavior:DrawDebugControl ``

Отладочная отрисовка текущего кадра в данных обучения

`` /Script/AnimGen.AnimGenBehavior:DrawDebugControl ``

## `` AnimGenBehavior:MakeControlSets ``

Создать наборы элементов управления, используемые для обучения, из заданной базы данных и заданных в ней диапазонов кадров.

`` /Script/AnimGen.AnimGenBehavior:MakeControlSets ``

## `` AnimGenBehavior:SpecifyControl ``

Указать структуру управления, используемую этим поведением.

`` /Script/AnimGen.AnimGenBehavior:SpecifyControl ``

## `` AnimGenBehaviorLibrary:ApplySimpleAvoidanceToVelocity ``

Применяет простую эвристику уклонения к скорости движения

`` /Script/AnimGen.AnimGenBehaviorLibrary:ApplySimpleAvoidanceToVelocity ``

## `` AnimGenBehaviorLibrary:ApplyStickDeadzoneAndSensitivity ``

Применить правильную обработку зоны нечувствительности и чувствительности к вводу джойстика

`` /Script/AnimGen.AnimGenBehaviorLibrary:ApplyStickDeadzoneAndSensitivity ``

## `` AnimGenBehaviorLibrary:ApplyTriggerSensitivity ``

Применить чувствительность к значению триггера

`` /Script/AnimGen.AnimGenBehaviorLibrary:ApplyTriggerSensitivity ``

## `` AnimGenBehaviorLibrary:CanLookAtActor ``

Проверяет, может ли актор смотреть на другой актор в соответствии с определёнными порогами расстояния и угла

`` /Script/AnimGen.AnimGenBehaviorLibrary:CanLookAtActor ``

## `` AnimGenBehaviorLibrary:ClampToMaxDistanceFromVector ``

Ограничивает один вектор определённым максимальным расстоянием от другого вектора

`` /Script/AnimGen.AnimGenBehaviorLibrary:ClampToMaxDistanceFromVector ``

## `` AnimGenBehaviorLibrary:CycleNameInArray ``

Циклически перебирает массив имён и возвращает текущее имя

`` /Script/AnimGen.AnimGenBehaviorLibrary:CycleNameInArray ``

## `` AnimGenBehaviorLibrary:DesiredDirectionToRotation ``

Преобразовать желаемое направление в желаемый поворот

`` /Script/AnimGen.AnimGenBehaviorLibrary:DesiredDirectionToRotation ``

## `` AnimGenBehaviorLibrary:DesiredDirectionToRotationQuat ``

Преобразовать желаемое направление в желаемый кватернион вращения

`` /Script/AnimGen.AnimGenBehaviorLibrary:DesiredDirectionToRotationQuat ``

## `` AnimGenBehaviorLibrary:FindLookAtActor ``

Находит актор, на который нужно смотреть, в соответствии с определёнными порогами расстояния и угла

`` /Script/AnimGen.AnimGenBehaviorLibrary:FindLookAtActor ``

## `` AnimGenBehaviorLibrary:FindNearestIndexInFloatArray ``

Найти индекс наиболее похожего значения в массиве чисел с плавающей запятой

`` /Script/AnimGen.AnimGenBehaviorLibrary:FindNearestIndexInFloatArray ``

## `` AnimGenBehaviorLibrary:IsStickInDeadzone ``

Проверить, находится ли стик в мёртвой зоне

`` /Script/AnimGen.AnimGenBehaviorLibrary:IsStickInDeadzone ``

## `` AnimGenBehaviorLibrary:IsStickNotInDeadzone ``

Проверить, не находится ли стик в мёртвой зоне

`` /Script/AnimGen.AnimGenBehaviorLibrary:IsStickNotInDeadzone ``

## `` AnimGenBehaviorLibrary:LocationAndDirectionDifferenceBelowThreshold ``

Проверить, находятся ли местоположения и направления в пределах заданного порога расстояния и угла (в градусах)

`` /Script/AnimGen.AnimGenBehaviorLibrary:LocationAndDirectionDifferenceBelowThreshold ``

## `` AnimGenBehaviorLibrary:LocationDifferenceBelowThreshold ``

Проверить, находятся ли два местоположения в пределах заданного порога расстояния

`` /Script/AnimGen.AnimGenBehaviorLibrary:LocationDifferenceBelowThreshold ``

## `` AnimGenBehaviorLibrary:MakeEncodedBehaviorControl ``

Создать элемент управляющего объекта для закодированного поведения

`` /Script/AnimGen.AnimGenBehaviorLibrary:MakeEncodedBehaviorControl ``

## `` AnimGenBehaviorLibrary:MakeIdleBehaviorControl ``

Создать элемент объекта управления для поведения бездействия

`` /Script/AnimGen.AnimGenBehaviorLibrary:MakeIdleBehaviorControl ``

## `` AnimGenBehaviorLibrary:MakeMoveToTargetBehaviorControl ``

Создать элемент объекта управления для поведения «Переместить к цели».

`` /Script/AnimGen.AnimGenBehaviorLibrary:MakeMoveToTargetBehaviorControl ``

## `` AnimGenBehaviorLibrary:MakeMultiBehaviorControl ``

Создать элемент объекта управления для поведения Multi

`` /Script/AnimGen.AnimGenBehaviorLibrary:MakeMultiBehaviorControl ``

## `` AnimGenBehaviorLibrary:MakeNullOptionalBehaviorControl ``

Создать пустой элемент объекта управления для необязательного поведения

`` /Script/AnimGen.AnimGenBehaviorLibrary:MakeNullOptionalBehaviorControl ``

## `` AnimGenBehaviorLibrary:MakeTaggedBehaviorControl ``

Создать элемент управляющего объекта для поведения с тегами

`` /Script/AnimGen.AnimGenBehaviorLibrary:MakeTaggedBehaviorControl ``

## `` AnimGenBehaviorLibrary:MakeTrajectoryFollowBehaviorControl ``

Создать элемент объекта управления для поведения следования по траектории

`` /Script/AnimGen.AnimGenBehaviorLibrary:MakeTrajectoryFollowBehaviorControl ``

## `` AnimGenBehaviorLibrary:MakeTrajectoryInteractionBehaviorControl ``

Создать элемент объекта управления для поведения взаимодействия с траекторией

`` /Script/AnimGen.AnimGenBehaviorLibrary:MakeTrajectoryInteractionBehaviorControl ``

## `` AnimGenBehaviorLibrary:MakeUncontrolledBehaviorControl ``

Создать элемент объекта управления для неконтролируемого поведения

`` /Script/AnimGen.AnimGenBehaviorLibrary:MakeUncontrolledBehaviorControl ``

## `` AnimGenBehaviorLibrary:MakeValidOptionalBehaviorControl ``

Создать допустимый элемент объекта управления для необязательного поведения

`` /Script/AnimGen.AnimGenBehaviorLibrary:MakeValidOptionalBehaviorControl ``

## `` AnimGenBehaviorLibrary:ProjectOntoFloor ``

Проецирует местоположение на плоскость пола с заданной высотой

`` /Script/AnimGen.AnimGenBehaviorLibrary:ProjectOntoFloor ``

## `` AnimGenBehaviorLibrary:UpdateDesiredRotationFromAxis ``

Обновить желаемое вращение от оси стика

`` /Script/AnimGen.AnimGenBehaviorLibrary:UpdateDesiredRotationFromAxis ``

## `` AnimGenBehaviorLibrary:UpdateDesiredVelocityAndRotationFromAxes ``

Обновить желаемые скорость и вращение от двух осей стика

`` /Script/AnimGen.AnimGenBehaviorLibrary:UpdateDesiredVelocityAndRotationFromAxes ``

## `` AnimGenBehaviorLibrary:UpdateDesiredVelocityAndRotationFromAxisAndCameraTrigger ``

Обновить желаемые скорость и вращение от осей стика и триггера камеры

`` /Script/AnimGen.AnimGenBehaviorLibrary:UpdateDesiredVelocityAndRotationFromAxisAndCameraTrigger ``

## `` AnimGenBehaviorLibrary:UpdateDesiredVelocityFromAxis ``

Обновить желаемую скорость от оси стика

`` /Script/AnimGen.AnimGenBehaviorLibrary:UpdateDesiredVelocityFromAxis ``

## `` AnimGenController:Invalidate ``

Сбросить контроллер в необученное состояние

`` /Script/AnimGen.AnimGenController:Invalidate ``

## `` AnimGenController:IsValid ``

Проверить, допустим ли контроллер и обучен ли он

`` /Script/AnimGen.AnimGenController:IsValid ``

## `` AnimGenControllerTrainingSettings:ForceRefresh ``

Принудительно вызывает функцию Update для обновления внутреннего состояния

`` /Script/AnimGen.AnimGenControllerTrainingSettings:ForceRefresh ``

