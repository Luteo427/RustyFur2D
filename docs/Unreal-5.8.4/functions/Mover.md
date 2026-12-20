# Mover

[Все модули](README.md)

## `` AirMovementUtils:ComputeControlledFreeMove ``

Сгенерировать новое движение на основе намерений движения/ориентации и предыдущего состояния, без ограничений, как при полёте

`` /Script/Mover.AirMovementUtils:ComputeControlledFreeMove ``

## `` AirMovementUtils:IsValidLandingSpot ``

Проверяет, представляет ли результат попадания проходимое местоположение, на которое актор может приземлиться

`` /Script/Mover.AirMovementUtils:IsValidLandingSpot ``

## `` AirMovementUtils:TestFallingMoveAlongHitSurface ``

Проверяет потенциальное движение компонента, падающего/скользящего по поверхности, при этом проверяя приземление на поверхность, по которой можно ходить. Предназначено для использования при падении.
Изменяет InOutHit на данные о попадании при последнем движении
Устанавливает OutFloorResult с информацией о любой найденной поверхности, по которой можно ходить
Добавляет в InOutMoveRecord все подшаги движения
Возвращает процент затраченного времени; значение 0,0 означает, что движения не было.

`` /Script/Mover.AirMovementUtils:TestFallingMoveAlongHitSurface ``

## `` AirMovementUtils:TryMoveToFallAlongSurface ``

Пытается соотнести компонент с поверхностью, выполняя проверку приземления на поверхность, по которой можно ходить. Предназначено для использования при падении Возвращает процент затраченного времени; значение 0,0 означает, что движения не было.

`` /Script/Mover.AirMovementUtils:TryMoveToFallAlongSurface ``

## `` AsyncFallingMode:ProcessLanded ``

Вызывается в конце такта в режиме падения. Управляет проверкой любых приземлений, которые должны произойти, и переключением на определённые режимы
(т. е. при приземлении на поверхность, по которой можно ходить, произойдёт переключение в режим ходьбы)

`` /Script/Mover.AsyncFallingMode:ProcessLanded ``

## `` AsyncMovementUtils:TestDepenetratingMove ``

Проверяет потенциальное перемещение компонента без его фактического перемещения, принимая во внимание в первую очередь проблемы перерасчёта проникновения.
Возвращает true, если движение было возможным
Изменяет OutHit на данные о попадании при последнем движении
Добавляет в InOutMoveRecord все подшаги движения

`` /Script/Mover.AsyncMovementUtils:TestDepenetratingMove ``

## `` AsyncMovementUtils:TestSlidingMoveAlongHitSurface ``

Проверяет потенциальное перемещение компонента, скользящего по поверхности, без его реального перемещения.
Возвращает процент затраченного времени; значение 0,0 означает, что движения не было.
Изменяет InOutHit на данные о попадании при последнем движении
Добавляет в InOutMoveRecord все подшаги движения

`` /Script/Mover.AsyncMovementUtils:TestSlidingMoveAlongHitSurface ``

## `` AsyncNavWalkingMode:GetTurnGenerator ``

Возвращает активный генератор поворота. Примечание. Необходимо привести возвращаемое значение к генератору, который вы планируете получить. Также может быть "none"

`` /Script/Mover.AsyncNavWalkingMode:GetTurnGenerator ``

## `` AsyncNavWalkingMode:SetTurnGeneratorClass ``

Задаёт активный генератор поворота для использования с предоставленным классом. Примечание. Чтобы вернуть его к реализации по умолчанию, направьте его в None

`` /Script/Mover.AsyncNavWalkingMode:SetTurnGeneratorClass ``

## `` AsyncWalkingMode:GetTurnGenerator ``

Возвращает активный генератор поворота. Примечание. Необходимо привести возвращаемое значение к генератору, который вы планируете получить. Также может быть "none"

`` /Script/Mover.AsyncWalkingMode:GetTurnGenerator ``

## `` AsyncWalkingMode:SetTurnGeneratorClass ``

Задаёт активный генератор поворота для использования с предоставленным классом. Примечание. Чтобы вернуть его к реализации по умолчанию, направьте его в None

`` /Script/Mover.AsyncWalkingMode:SetTurnGeneratorClass ``

## `` BaseMovementMode:K2_GetMoverComponent ``

Получает MoverComponent, которому принадлежит этот режим перемещения

`` /Script/Mover.BaseMovementMode:K2_GetMoverComponent ``

## `` BaseMovementModeTransition:K2_GetMoverComponent ``

Получает MoverComponent, который впоследствии управляет этим переходом

`` /Script/Mover.BaseMovementModeTransition:K2_GetMoverComponent ``

## `` BasedMovementUtils:GetMovementBaseTransform ``

Получить трансформацию (из локального движения в мировое) для заданной базы MovementBase, опционально в месте нахождения кости. Возвращает значение false, если MovementBase имеет значение nullptr или если BoneName не является допустимой костью.

`` /Script/Mover.BasedMovementUtils:GetMovementBaseTransform ``

## `` BasedMovementUtils:GetMovementBaseVelocity ``

Получить скорость (в пространстве мира) для заданного MovementBase. Возвращает false и устанавливает OutWorldVelocity равным нулю, если MovementBase/Bone недействительны.

`` /Script/Mover.BasedMovementUtils:GetMovementBaseVelocity ``

## `` BasedMovementUtils:GetMovementBaseVelocityAtPoint ``

Получить скорость (в пространстве мира) для заданного MovementBase в указанной точке с учётом его переноса и угловой скорости. Возвращает false и устанавливает OutWorldVelocity равным нулю, если MovementBase/Bone недействительны.

`` /Script/Mover.BasedMovementUtils:GetMovementBaseVelocityAtPoint ``

## `` BasedMovementUtils:IsADynamicBase ``

Определить, может ли MovementBase перемещаться.

`` /Script/Mover.BasedMovementUtils:IsADynamicBase ``

## `` BasedMovementUtils:IsBaseSimulatingPhysics ``

Определить необходимость выполнения движения MovementBase посредством физики.

`` /Script/Mover.BasedMovementUtils:IsBaseSimulatingPhysics ``

## `` BasedMovementUtils:TransformBasedDirectionToWorld ``

Конвертировать локальное направление в мировое направление для заданного MovementBase. Возвращает значение false, если MovementBase имеет значение nullptr или если BoneName не является допустимой костью. Масштабирование игнорируется.

`` /Script/Mover.BasedMovementUtils:TransformBasedDirectionToWorld ``

## `` BasedMovementUtils:TransformBasedLocationToWorld ``

Конвертировать локальное местоположение в мировое местоположение для заданного MovementBase. Возвращает значение false, если MovementBase имеет значение nullptr или если BoneName не является допустимой костью. Масштабирование игнорируется.

`` /Script/Mover.BasedMovementUtils:TransformBasedLocationToWorld ``

## `` BasedMovementUtils:TransformBasedRotatorToWorld ``

Конвертировать локальный вращатель для мирового пространства для заданного MovementBase. Возвращает значение false, если MovementBase имеет значение nullptr или если BoneName не является допустимой костью. Масштабирование игнорируется.

`` /Script/Mover.BasedMovementUtils:TransformBasedRotatorToWorld ``

## `` BasedMovementUtils:TransformDirectionToLocal ``

Конвертировать направление мира в локальное направление для заданного MovementBase (может располагаться относительно ориентации кости). Возвращает значение false, если MovementBase имеет значение nullptr или если BoneName не является допустимой костью. Масштабирование игнорируется.

`` /Script/Mover.BasedMovementUtils:TransformDirectionToLocal ``

## `` BasedMovementUtils:TransformDirectionToWorld ``

Конвертировать локальное направление в мировое направление для заданного MovementBase. Возвращает значение false, если MovementBase имеет значение nullptr или если BoneName не является допустимой костью. Масштабирование игнорируется.

`` /Script/Mover.BasedMovementUtils:TransformDirectionToWorld ``

## `` BasedMovementUtils:TransformLocationToLocal ``

Конвертировать расположение в мире в локальное местоположение для заданного MovementBase (может использоваться местоположение кости). Возвращает значение false, если MovementBase имеет значение nullptr или если BoneName не является допустимой костью. Масштабирование игнорируется.

`` /Script/Mover.BasedMovementUtils:TransformLocationToLocal ``

## `` BasedMovementUtils:TransformLocationToWorld ``

Конвертировать локальное местоположение в мировое местоположение для заданного MovementBase. Возвращает значение false, если MovementBase имеет значение nullptr или если BoneName не является допустимой костью. Масштабирование игнорируется.

`` /Script/Mover.BasedMovementUtils:TransformLocationToWorld ``

## `` BasedMovementUtils:TransformRotatorToLocal ``

Конвертировать вращатель мирового пространства в локальный вращатель для заданного MovementBase (может располагаться относительно ориентации кости). Возвращает значение false, если MovementBase имеет значение nullptr или если BoneName не является допустимой костью. Масштабирование игнорируется.

`` /Script/Mover.BasedMovementUtils:TransformRotatorToLocal ``

## `` BasedMovementUtils:TransformRotatorToWorld ``

Конвертировать локальный вращатель для мирового пространства для заданного MovementBase. Возвращает значение false, если MovementBase имеет значение nullptr или если BoneName не является допустимой костью. Масштабирование игнорируется.

`` /Script/Mover.BasedMovementUtils:TransformRotatorToWorld ``

## `` BasedMovementUtils:TransformWorldDirectionToBased ``

Конвертировать направление мира в локальное направление для заданного MovementBase (может располагаться относительно ориентации кости). Возвращает значение false, если MovementBase имеет значение nullptr или если BoneName не является допустимой костью. Масштабирование игнорируется.

`` /Script/Mover.BasedMovementUtils:TransformWorldDirectionToBased ``

## `` BasedMovementUtils:TransformWorldLocationToBased ``

Конвертировать расположение в мире в локальное местоположение для заданного MovementBase (может использоваться местоположение кости). Возвращает значение false, если MovementBase имеет значение nullptr или если BoneName не является допустимой костью. Масштабирование игнорируется.

`` /Script/Mover.BasedMovementUtils:TransformWorldLocationToBased ``

## `` BasedMovementUtils:TransformWorldRotatorToBased ``

Конвертировать вращатель мирового пространства в локальный вращатель для заданного MovementBase (может располагаться относительно ориентации кости). Возвращает значение false, если MovementBase имеет значение nullptr или если BoneName не является допустимой костью. Масштабирование игнорируется.

`` /Script/Mover.BasedMovementUtils:TransformWorldRotatorToBased ``

## `` CharacterMoverComponent:CanActorJump ``

Этот актор может прыгать?

`` /Script/Mover.CharacterMoverComponent:CanActorJump ``

## `` CharacterMoverComponent:CanCrouch ``

Может в данный момент актор приседать или нет

`` /Script/Mover.CharacterMoverComponent:CanCrouch ``

## `` CharacterMoverComponent:Crouch ``

Заставить актор присесть

`` /Script/Mover.CharacterMoverComponent:Crouch ``

## `` CharacterMoverComponent:GetCrouchIntent ``

Собирается присесть

`` /Script/Mover.CharacterMoverComponent:GetCrouchIntent ``

## `` CharacterMoverComponent:GetHandleJump ``

Возвращает информацию о том, отвечает ли этот компонент за обработку ввода прыжков

`` /Script/Mover.CharacterMoverComponent:GetHandleJump ``

## `` CharacterMoverComponent:GetHandleStanceChanges ``

Возвращает информацию о том, отвечает ли этот компонент за обработку изменений положения персонажа, включая присед

`` /Script/Mover.CharacterMoverComponent:GetHandleStanceChanges ``

## `` CharacterMoverComponent:IsAirborne ``

Этот актор находится в состоянии полёта? (например, полёт, падение)

`` /Script/Mover.CharacterMoverComponent:IsAirborne ``

## `` CharacterMoverComponent:IsCrouching ``

Возвращает значение true, если в данный момент выполняется движение в приседе

`` /Script/Mover.CharacterMoverComponent:IsCrouching ``

## `` CharacterMoverComponent:IsFalling ``

Этот актор находится в состоянии падения? Обратите внимание, что также учитывается движение вверх, вызванное прыжком.

`` /Script/Mover.CharacterMoverComponent:IsFalling ``

## `` CharacterMoverComponent:IsFlying ``

Возвращает значение true, если в данный момент выполняется полёт (перемещение через область, не являющуюся жидкостью, без контакта с землёй)

`` /Script/Mover.CharacterMoverComponent:IsFlying ``

## `` CharacterMoverComponent:IsOnGround ``

Этот актор находится на земле? (например, ходит)

`` /Script/Mover.CharacterMoverComponent:IsOnGround ``

## `` CharacterMoverComponent:IsSlopeSliding ``

Означает скольжение этого актора по непроходимому уклону

`` /Script/Mover.CharacterMoverComponent:IsSlopeSliding ``

## `` CharacterMoverComponent:IsSwimming ``

Этот актор находится в состоянии плавания? (к примеру, "Плавание")

`` /Script/Mover.CharacterMoverComponent:IsSwimming ``

## `` CharacterMoverComponent:Jump ``

Выполнить прыжок на акторе

`` /Script/Mover.CharacterMoverComponent:Jump ``

## `` CharacterMoverComponent:SetHandleJump ``

Если true, этот компонент будет обрабатывать вводы персонажа по умолчанию для прыжков

`` /Script/Mover.CharacterMoverComponent:SetHandleJump ``

## `` CharacterMoverComponent:SetHandleStanceChanges ``

Если true, этот компонент будет изменения стойки и вводы движения в приседе

`` /Script/Mover.CharacterMoverComponent:SetHandleStanceChanges ``

## `` CharacterMoverComponent:UnCrouch ``

Заставить актор встать

`` /Script/Mover.CharacterMoverComponent:UnCrouch ``

## `` FallingMode:ProcessLanded ``

Вызывается в конце такта в режиме падения. Управляет проверкой любых приземлений, которые должны произойти, и переключением на определённые режимы
(т. е. при приземлении на поверхность, по которой можно ходить, произойдёт переключение в режим ходьбы)

`` /Script/Mover.FallingMode:ProcessLanded ``

## `` FloorQueryUtils:TryFindFloor ``

Пытается найти пол под актором устройства перемещения. Требует использования UCommonLegacyMovementSettings.

`` /Script/Mover.FloorQueryUtils:TryFindFloor ``

## `` GroundMovementUtils:ComputeControlledGroundMove ``

Сгенерировать новое движение на основе намерений движения/ориентации и предыдущего состояния, ограниченного плоскостью движения (земли). При необходимости применяется замедление за счёт трения.

`` /Script/Mover.GroundMovementUtils:ComputeControlledGroundMove ``

## `` GroundMovementUtils:ComputeDeflectedMoveOntoRamp ``

Используется для изменения движения вдоль поверхности с наклоном, обычно чтобы предотвратить замедление при беге вверх и вниз по склону

`` /Script/Mover.GroundMovementUtils:ComputeDeflectedMoveOntoRamp ``

## `` GroundMovementUtils:TestGroundedMoveAlongHitSurface ``

Проверяет потенциальное движение по поверхности, по которой можно ходить.
Изменяет InOutHit на данные о попадании при последнем движении
Добавляет в InOutMoveRecord все подшаги движения
Возвращает процент затраченного времени; значение 0,0 означает, что движения не было.

`` /Script/Mover.GroundMovementUtils:TestGroundedMoveAlongHitSurface ``

## `` GroundMovementUtils:TestMoveToAdjustToFloor ``

Проверяет потенциальное перемещение компонента вверх/вниз для адаптации к полу, по которому можно ходить. Предназначено для использования во время движения по земле.
Изменяет InOutCurrentFloor для учета корректировок, если таковые были сделаны
Добавляет в InOutMoveRecord все подшаги перемещения
Возвращает новое местоположение, включая корректировки, если таковые были сделаны

`` /Script/Mover.GroundMovementUtils:TestMoveToAdjustToFloor ``

## `` GroundMovementUtils:TestMoveToKeepMinHeightAboveFloor ``

Проверяет потенциальное вертикальное перемещение компонента, чтобы немного приподнять его над полом, по которому можно ходить. Предназначено для использования при перемещении по поверхности земли.
Изменяет InOutCurrentFloor для учета корректировок, если таковые были сделаны
Добавляет в InOutMoveRecord все подшаги перемещения
Возвращает новое местоположение, включая корректировки, если таковые были сделаны

`` /Script/Mover.GroundMovementUtils:TestMoveToKeepMinHeightAboveFloor ``

## `` GroundMovementUtils:TryWalkToSlideAlongSurface ``

Пытается переместить компонент вдоль поверхности в режиме ходьбы. Возвращает процент затраченного времени; значение 0,0 означает, что движения не было.
Примечание: изменяет нормали и вызывает UMovementUtils::TryMoveToSlideAlongSurface

`` /Script/Mover.GroundMovementUtils:TryWalkToSlideAlongSurface ``

## `` LayeredMoveLogic:GenerateMove ``

Генерировать перемещение, которое будет комбинироваться с другими источниками

`` /Script/Mover.LayeredMoveLogic:GenerateMove ``

## `` LayeredMoveLogic:GenerateMove_Async ``

Асинхронная версия GenerateMove, вызываемая в рабочем потоке симуляции, когда SupportsAsync() возвращает true

`` /Script/Mover.LayeredMoveLogic:GenerateMove_Async ``

## `` LayeredMoveLogic:IsFinished ``

@todo: требуется кэширование информации о том, следует ли считать данные экземпляра постоянными (т. е. игнорировать и выдавать предупреждение, если кто-либо попытается изменить эти данные в схеме Blueprint в этом периоде)

`` /Script/Mover.LayeredMoveLogic:IsFinished ``

## `` LayeredMoveLogic:K2_GetActiveMoveData ``

Получает данные активного перемещения, привязанные к этому активному перемещению. Использовать SetActiveMoveData для записи данных активного перемещения.
Примечание: важно, чтобы узел разрыва соответствовал правильному типу данных, задаваемому логикой многослойного перемещения.

`` /Script/Mover.LayeredMoveLogic:K2_GetActiveMoveData ``

## `` LayeredMoveLogic:K2_SetActiveMoveData ``

Устанавливает данные активного перемещения, привязанные к данному активному перемещению. Использовать GetActiveMoveData для считывания данных текущего активного перемещения.
Примечание: важно, чтобы узел создания имел подходящий тип данных, задаваемый логикой многослойного перемещения.

`` /Script/Mover.LayeredMoveLogic:K2_SetActiveMoveData ``

## `` LayeredMoveLogic:OnEnd ``

Вызывается при завершении этого перемещения

`` /Script/Mover.LayeredMoveLogic:OnEnd ``

## `` LayeredMoveLogic:OnEnd_Async ``

Асинхронная версия OnEnd, вызываемая в рабочем потоке симуляции, когда SupportsAsync() возвращает true

`` /Script/Mover.LayeredMoveLogic:OnEnd_Async ``

## `` LayeredMoveLogic:OnStart ``

Вызывается при начальной активации этого перемещения

`` /Script/Mover.LayeredMoveLogic:OnStart ``

## `` LayeredMoveLogic:OnStart_Async ``

Асинхронная версия OnStart, вызываемая в рабочем потоке симуляции, когда SupportsAsync() возвращает true

`` /Script/Mover.LayeredMoveLogic:OnStart_Async ``

## `` MovementRecordUtils:K2_GetRelevantMoveDelta ``

Получить актуальную дельту перемещения, применённую к актору или записи

`` /Script/Mover.MovementRecordUtils:K2_GetRelevantMoveDelta ``

## `` MovementRecordUtils:K2_GetRelevantVelocity ``

Получить актуальную скорость, применённую к актору или записи

`` /Script/Mover.MovementRecordUtils:K2_GetRelevantVelocity ``

## `` MovementRecordUtils:K2_GetTotalMoveDelta ``

Получить все дельты перемещения, применённые к актору или записи

`` /Script/Mover.MovementRecordUtils:K2_GetTotalMoveDelta ``

## `` MovementRecordUtils:K2_SetDeltaSeconds ``

Устанавливает значение дельты времени, за которое произошли эти перемещения

`` /Script/Mover.MovementRecordUtils:K2_SetDeltaSeconds ``

## `` MovementUtils:ApplyAngularVelocity ``

Применяет желаемую угловую скорость к начальному вращателю с течением времени. Возвращает новый вращатель ориентации.

`` /Script/Mover.MovementUtils:ApplyAngularVelocity ``

## `` MovementUtils:ApplyAngularVelocityToQuat ``

Применяет желаемую угловую скорость к начальному кватерниону с течением времени. Возвращает новую ориентацию кватерниона.

`` /Script/Mover.MovementUtils:ApplyAngularVelocityToQuat ``

## `` MovementUtils:ApplyAngularVelocityToRotator ``

Применяет желаемую угловую скорость к начальному вращателю с течением времени. Возвращает вращатель с новой ориентацией.

`` /Script/Mover.MovementUtils:ApplyAngularVelocityToRotator ``

## `` MovementUtils:ApplyGravityToOrientationIntent ``

Преобразует целевую ориентацию в ориентацию поворота, определяемую силой тяжести

`` /Script/Mover.MovementUtils:ApplyGravityToOrientationIntent ``

## `` MovementUtils:CanEscapeGravity ``

Проверяет достаточность данной скорости для преодоления гравитации

`` /Script/Mover.MovementUtils:CanEscapeGravity ``

## `` MovementUtils:ComputeAngularVelocityDegrees ``

Вычисляет угловую скорость, необходимую для смены ориентации за определённый интервал времени. Используйте дополнительный параметр TurningRateLimit, чтобы ограничить максимальный шаг в градусах в секунду (отрицательное значение = неограниченный).

`` /Script/Mover.MovementUtils:ComputeAngularVelocityDegrees ``

## `` MovementUtils:ComputeCombinedVelocity ``

Возвращает новую скорость на основе предыдущего состояния, намерения движения, влияния режима движения и настроек движения

`` /Script/Mover.MovementUtils:ComputeCombinedVelocity ``

## `` MovementUtils:ComputeDirectionIntent ``

Вычисляет намерение направленного движения на основе входного вектора и связанного с ним типа

`` /Script/Mover.MovementUtils:ComputeDirectionIntent ``

## `` MovementUtils:ComputeSlideDelta ``

Возвращает альтернативную дельту движения для скольжения по поверхности на основе параметров, описывающих заблокированную попытку движения

`` /Script/Mover.MovementUtils:ComputeSlideDelta ``

## `` MovementUtils:ComputeVelocity ``

Возвращает новую скорость движения по земле (в пространстве мира) на основе предыдущего состояния, намерения движения (в пространстве мира) и настроек движения

`` /Script/Mover.MovementUtils:ComputeVelocity ``

## `` MovementUtils:ComputeVelocityFromGravity ``

Возвращает скорость (в единицах в секунду), полученную за счёт ускорения силы тяжести за определённое время

`` /Script/Mover.MovementUtils:ComputeVelocityFromGravity ``

## `` MovementUtils:ComputeVelocityFromPositions ``

Вычисляет скорость на основе начального и конечного положения за определённое время

`` /Script/Mover.MovementUtils:ComputeVelocityFromPositions ``

## `` MovementUtils:ConstrainToPlane ``

Обеспечивает ограничение входного вектора (обычно это скорость, ускорение или дельта движения) плоскостью движения.
@param bMaintainMagnitude — если true, вектор будет масштабироваться после проекции для сохранения его величины

`` /Script/Mover.MovementUtils:ConstrainToPlane ``

## `` MovementUtils:DeduceUpDirectionFromGravity ``

Возвращает направление вверх, вычисленное из ускорения гравитации, но если оно равно нулю, по умолчанию принимается направление вверх из констант устройства перемещения

`` /Script/Mover.MovementUtils:DeduceUpDirectionFromGravity ``

## `` MovementUtils:FindTeleportSpot ``

Пытается найти приемлемое местоположение без коллизий, чтобы разместить TestActor как можно ближе к TestLocation. Ожидает, что TestLocation будет допустимым местоположением на уровне.
Возвращает true, если найдено местоположение без блокирующих коллизий; в этом случае TestLocation перезаписывается новым свободным местоположением.
Возвращает false, если подходящее местоположение не найдено; в этом случае TestLocation не изменяется.

`` /Script/Mover.MovementUtils:FindTeleportSpot ``

## `` MovementUtils:GetGravityVerticalComponent ``

Возвращает компонент вектора в вертикальном направлении гравитационного пространства.

`` /Script/Mover.MovementUtils:GetGravityVerticalComponent ``

## `` MovementUtils:IsExceedingMaxSpeed ``

Проверяет, превышает ли заданная скорость максимальную скорость, с некоторой свободой действий для учёта числовой неточности

`` /Script/Mover.MovementUtils:IsExceedingMaxSpeed ``

## `` MovementUtils:ProjectToGravityFloor ``

Строит проекцию вектора на земле, учитывая направление гравитации.

`` /Script/Mover.MovementUtils:ProjectToGravityFloor ``

## `` MovementUtils:TestEncroachment ``

Указывает, будет или нет актор MoverComp вторгаться в TestLocation при блокировании.

`` /Script/Mover.MovementUtils:TestEncroachment ``

## `` MovementUtils:TestEncroachmentAndAdjust ``

Указывает, будет или нет актор MoverComp вторгаться в TestLocation при блокировании.
При блокировании мы попытаемся подобрать корректировки и установить OutProposedAdjustment соответствующим образом.
OutProposedAdjustment будет обнулено при отсутствии блокирования, либо если корректировка не будет найдена.

`` /Script/Mover.MovementUtils:TestEncroachmentAndAdjust ``

## `` MovementUtils:TryMoveToSlideAlongSurface ``

Пытается переместить компонент вдоль поверхности. Возвращает процент затраченного времени; значение 0,0 означает, что движения не было.
Примечание: эта функция записывает перемещение, объединяющее перемещения, применённые к актору. См. @FMovementRecord

`` /Script/Mover.MovementUtils:TryMoveToSlideAlongSurface ``

## `` MovementUtils:TryMoveToSlideAlongSurfaceNoMovementRecord ``

Пытается переместить компонент вдоль поверхности. Возвращает процент затраченного времени; значение 0,0 означает, что движения не было.
Примечание: эта функция не обновляет запись перемещения, поэтому скорость необходимо получить/установить с использованием другого метода

`` /Script/Mover.MovementUtils:TryMoveToSlideAlongSurfaceNoMovementRecord ``

## `` MovementUtils:TrySafeMoveAndSlideUpdatedComponent ``

Пытается переместить компонент и вычислить повторно возможные случаи пересечения с учётом предложенной дельты движения.
Эта функция обрабатывает блокирующие перемещения и скольжения по поверхности, либо остановки при ударе. Она использует @TryMoveToSlideAlongSurface для скольжения
по поверхности при ударе, поэтому если для скольжения требуется другое поведение (например, скольжение на основе падения), используйте
@TrySafeMoveUpdatedComponent и функцию скольжения, либо установите для @bSlideAlongSurface значение false, а затем используйте отдельную функцию скольжения.
Примечание: эта функция записывает перемещение, объединяющее перемещения, применённые к актору. См. @FMovementRecord.
@param MovingComps Инкапсулирует компоненты, участвующие в перемещении
@param Delta Требуемое изменение местоположения в пространстве мира
@param NewRotation Новый требуемый поворот в пространстве мира
@param bSweep Выполняется или нет поиск пересечений при переходе в требуемое местоположение
@param OutHit Опциональный вывод, описывающий блокирующий удар, прервавший перемещение (при наличии)
@param Teleport Выполнялась или нет телепортация состояния физики (если для этого объекта включено физическое столкновение)
@param MoveRecord Запись перемещений, в которую добавляются перемещения
@param bSlideAlongSurface Если true, актор скользит по блокирующей поверхности. Если false, актор останавливается, если перемещение было заблокировано
@return Возвращает процент применённого перемещения от 0 до 1, где 1 соответствует полному перемещению

`` /Script/Mover.MovementUtils:TrySafeMoveAndSlideUpdatedComponent ``

## `` MovementUtils:TrySafeMoveAndSlideUpdatedComponentNoMovementRecord ``

Пытается переместить компонент и вычислить повторно возможные случаи пересечения с учётом предложенной дельты движения.
Эта функция обрабатывает блокирующие перемещения и скольжения по поверхности, либо остановки при ударе. Она использует @TryMoveToSlideAlongSurface для скольжения
по поверхности при ударе, поэтому если для скольжения требуется другое поведение (например, скольжение на основе падения), используйте
@TrySafeMoveUpdatedComponent и функцию скольжения, либо установите для @bSlideAlongSurface значение false, а затем используйте отдельную функцию скольжения.
Примечание: эта функция не обновляет запись перемещения, поэтому скорость необходимо получить/установить с использованием другого метода
@param MovingComps Инкапсулирует компоненты, участвующие в перемещении
@param Delta Требуемое изменение местоположения в пространстве мира
@param NewRotation Новый требуемый поворот в пространстве мира
@param bSweep Выполняется или нет поиск пересечений при переходе в требуемое местоположение
@param OutHit Опциональный вывод, описывающий блокирующий удар, прервавший перемещение (при наличии)
@param Teleport Выполнялась или нет телепортация состояния физики (если для этого объекта включено физическое столкновение)@param MoveRecord Запись перемещений, в которую добавляются перемещения
@param bSlideAlongSurface Если true, актор скользит по блокирующей поверхности. Если false, актор останавливается, если перемещение было заблокировано
@return Возвращает процент применённого перемещения от 0 до 1, где 1 соответствует полному перемещению

`` /Script/Mover.MovementUtils:TrySafeMoveAndSlideUpdatedComponentNoMovementRecord ``

## `` MovementUtils:TrySafeMoveUpdatedComponent ``

Пытается переместить компонент и устранить возможные случаи пересечения с учётом указанной дельты движения
Примечание: эта функция записывает перемещение, объединяющее перемещения, применённые к актору. См. @FMovementRecord.

`` /Script/Mover.MovementUtils:TrySafeMoveUpdatedComponent ``

## `` MovementUtils:TrySafeMoveUpdatedComponentNoMovementRecord ``

Пытается переместить компонент и устранить возможные случаи пересечения с учётом указанной дельты движения
Примечание: эта функция не обновляет запись перемещения, поэтому скорость необходимо получить/установить с использованием другого метода

`` /Script/Mover.MovementUtils:TrySafeMoveUpdatedComponentNoMovementRecord ``

## `` MoverComponent:AddGameplayTag ``

Добавляет тег игрового процесса к этому компоненту устройства перемещения.
Примечание: дублирующиеся теги не будут добавлены
@param TagToAdd                      Тег для добавления к компоненту устройства перемещения

`` /Script/Mover.MoverComponent:AddGameplayTag ``

## `` MoverComponent:AddGameplayTags ``

Добавляет ряд тегов игрового процесса к данному компоненту устройства перемещения
Примечание: дублирующиеся теги не будут добавлены
@param TagsToAdd                     Теги для добавления/присоединения к компоненту устройства перемещения

`` /Script/Mover.MoverComponent:AddGameplayTags ``

## `` MoverComponent:AddMovementModeFromClass ``

Добавить новый режим перемещения к доступным режимам. Возвращает true, если режим перемещения был успешно добавлен. Возвращает добавленный режим.

`` /Script/Mover.MoverComponent:AddMovementModeFromClass ``

## `` MoverComponent:AddMovementModeFromObject ``

Добавить новый режим перемещения к доступным режимам. Возвращает true, если режим перемещения был успешно добавлен

`` /Script/Mover.MoverComponent:AddMovementModeFromObject ``

## `` MoverComponent:BindProcessGeneratedMovement ``

Привязывает событие для обработки движения после его генерации. Допускает конечные изменения для предложенного движения до его выполнения.

`` /Script/Mover.MoverComponent:BindProcessGeneratedMovement ``

## `` MoverComponent:CancelFeaturesWithTag ``

Отменить любые поставленные в очередь функции движения (многоуровневые перемещения, модификаторы и т. д.), имеющие совпадающий тег игрового процесса. Не влияет на режим активного перемещения.

`` /Script/Mover.MoverComponent:CancelFeaturesWithTag ``

## `` MoverComponent:CancelModifierFromHandle ``

Отменить любые активные или находящиеся в очереди модификаторы при передаче дескриптора.

`` /Script/Mover.MoverComponent:CancelModifierFromHandle ``

## `` MoverComponent:FindSharedSettings_BP ``

Найти объект настроек по типу. Возвращает значение null, если не существует ни одного элемента этого типа

`` /Script/Mover.MoverComponent:FindSharedSettings_BP ``

## `` MoverComponent:FindSharedSettings_Mutable_BP ``

Найти изменяемый объект настроек по типу. Возвращает значение null, если не существует ни одного элемента этого типа

`` /Script/Mover.MoverComponent:FindSharedSettings_Mutable_BP ``

## `` MoverComponent:GetBaseVisualComponentTransform ``

Получает BaseVisualComponentTransform, используемый в случаях, когда необходимо переместить визуальный компонент от корневого. См. @BaseVisualComponentTransform

`` /Script/Mover.MoverComponent:GetBaseVisualComponentTransform ``

## `` MoverComponent:GetGameplayTags ``

Получить активные в данный момент теги игрового процесса, объединяя теги, сообщаемые симуляцией, и теги, добавленные извне.
В асинхронном бэкенде (ChaosMover) или когда задано mover.UseSnapshotGameplayTagsForSyncBackend,
возвращает кэшированный снимок AllGameplayTags. В противном случае выполняется обход текущего состояния синхронизации в реальном времени.

`` /Script/Mover.MoverComponent:GetGameplayTags ``

## `` MoverComponent:GetGravityAcceleration ``

Получить текущее ускорение свободного падения (см/с^2) в мировом пространстве

`` /Script/Mover.MoverComponent:GetGravityAcceleration ``

## `` MoverComponent:GetLastInputCmd ``

Доступ к новейшим использованным входным данным.

`` /Script/Mover.MoverComponent:GetLastInputCmd ``

## `` MoverComponent:GetLastTimeStep ``

Получайте самую актуальную информацию TimeStep

`` /Script/Mover.MoverComponent:GetLastTimeStep ``

## `` MoverComponent:GetMovementBase ``

Получать текущую базу передвижения. Если нет — значение null.

`` /Script/Mover.MoverComponent:GetMovementBase ``

## `` MoverComponent:GetMovementBaseBoneName ``

Получить текущую базовую кость движения, NAME_None, если её нет.

`` /Script/Mover.MoverComponent:GetMovementBaseBoneName ``

## `` MoverComponent:GetMovementIntent ``

Получить намерение направления движения в мировом пространстве с величиной (диапазон 0–1).

`` /Script/Mover.MoverComponent:GetMovementIntent ``

## `` MoverComponent:GetMovementMode ``

Получить текущий режим движения

`` /Script/Mover.MoverComponent:GetMovementMode ``

## `` MoverComponent:GetMovementModeName ``

Получить текущее название режима движения.

`` /Script/Mover.MoverComponent:GetMovementModeName ``

## `` MoverComponent:GetNextMovementModeName ``

Получает название следующего режима движения, если изменение находится в очереди. В противном случае возвращает название текущего режима.

`` /Script/Mover.MoverComponent:GetNextMovementModeName ``

## `` MoverComponent:GetPlanarConstraint ``

Получить доступ к ограничению плоскости, которое может ограничивать направление движения

`` /Script/Mover.MoverComponent:GetPlanarConstraint ``

## `` MoverComponent:GetPredictedTrajectory ``

Получить выборку точки, где актор предположительно будет в будущем, с учётом текущего состояния. Обратите внимание, что это проекция идеального движения без полной симуляции и столкновений.
Информация о первой выборке возвращаемого массива соответствует текущему состоянию устройства перемещения.

`` /Script/Mover.MoverComponent:GetPredictedTrajectory ``

## `` MoverComponent:GetPrimaryVisualComponent ``

Получить доступ к основному визуальному компоненту актора

`` /Script/Mover.MoverComponent:GetPrimaryVisualComponent ``

## `` MoverComponent:GetSimBlackboard ``

Доступ к версии информационной доски устройства перемещения только для чтения

`` /Script/Mover.MoverComponent:GetSimBlackboard ``

## `` MoverComponent:GetSyncState ``

Обращение к самому последнему записанному состоянию синхронизации.

`` /Script/Mover.MoverComponent:GetSyncState ``

## `` MoverComponent:GetTargetOrientation ``

Получить ориентацию, к которой движется актор

`` /Script/Mover.MoverComponent:GetTargetOrientation ``

## `` MoverComponent:GetUpDirection ``

Получить нормализованное направление, которым считается направление "вверх" в пространстве мира. Обычно соответствует гравитации и определяет плоскость, по которой актор пытается двигаться.

`` /Script/Mover.MoverComponent:GetUpDirection ``

## `` MoverComponent:GetUpdatedComponent ``

Доступ к корневому компоненту актора, перемещаемого симуляцией Mover

`` /Script/Mover.MoverComponent:GetUpdatedComponent ``

## `` MoverComponent:GetVelocity ``

Получить текущую скорость (единицы в секунду, мировое пространство)

`` /Script/Mover.MoverComponent:GetVelocity ``

## `` MoverComponent:HandleImpact ``

Обработка блокирующего удара.

`` /Script/Mover.MoverComponent:HandleImpact ``

## `` MoverComponent:HasFeaturesWithTag ``

Проверить любые поставленные в очередь функции движения (многоуровневые перемещения, модификаторы и т. д.) для совпадающего тега игрового процесса.

`` /Script/Mover.MoverComponent:HasFeaturesWithTag ``

## `` MoverComponent:HasGameplayTag ``

Проверить системы устройства перемещения для тега игрового процесса.

@param TagToFind                     Тег для проверки в системах устройства перемещения
@param bExactMatch           Если true, тег должен присутствовать именно в таком виде, если false — TagToFind будет включать его родительские теги при подборе

@return Возвращает true, если найден TagToFind

`` /Script/Mover.MoverComponent:HasGameplayTag ``

## `` MoverComponent:HasGameplayTagInState ``

Проверить системы устройства перемещения для тега игрового процесса. Использовать указанное состояние, а также любые свободные теги в MoverComponent.

@param TagToFind                     Тег, проверяемый в MoverComponent или состоянии
@param bExactMatch           Если true, тег должен присутствовать обязательно; если false, TagToFind будет включать в себя свои родительские теги при подборе

@return True при обнаружении TagToFind

`` /Script/Mover.MoverComponent:HasGameplayTagInState ``

## `` MoverComponent:IsBackendAsync ``

Возвращает true, если текущая серверная часть запускает симуляцию асинхронно в рабочем потоке.
Используйте, чтобы определить, являются ли результаты симуляции (например, положение монтажа) единственным достоверным источником данных
или же игровой поток также независимо обновляет состояние.

`` /Script/Mover.MoverComponent:IsBackendAsync ``

## `` MoverComponent:IsModifierActiveOrQueued ``

Проверяет статус переданного на компонент движения дескриптора модификатора (активный или в очереди)

`` /Script/Mover.MoverComponent:IsModifierActiveOrQueued ``

## `` MoverComponent:IsUsingDeferredGroupMovement ``

Возвращает true, если этот компонент фактически использует сгруппированные обновления движения, проверяя флаг и любые глобальные настройки

`` /Script/Mover.MoverComponent:IsUsingDeferredGroupMovement ``

## `` MoverComponent:K2_FindActiveLayeredMove ``

Получает активное многоуровневое движение посредством записи в целевой экземпляр, если он относится к соответствующему типу. Примечание: при записи в возвращаемую структуру активная структура не изменяется.
@param DidSucceed                    Флаг, показывающий, что данные были действительно записаны в целевой экземпляр структуры
@param TargetAsRawBytes              Экземпляр структуры данных, в который должна выполняться запись; должен относиться к подтипу FLayeredMoveBase

`` /Script/Mover.MoverComponent:K2_FindActiveLayeredMove ``

## `` MoverComponent:K2_FindMovementModifier ``

Получает модификатор движения посредством записи в целевой экземпляр, если он относится к соответствующему типу. Примечание: при записи в возвращаемую структуру активная структура не изменяется.
@param ModifierHandle                Дескриптор отменяемого модификатора
@param bFoundModifier                Флаг, указывающий, что модификатор найден и данные фактически записаны в целевой экземпляр структуры
@param TargetAsRawBytes              Экземпляр структуры данных для записи, который должен относиться к подтипу FMovementModifierBase

`` /Script/Mover.MoverComponent:K2_FindMovementModifier ``

## `` MoverComponent:K2_QueueInstantMovementEffect ``

Поставить эффект мгновенного перемещения в очередь, чтобы он начинался при завершении этого кадра или начале следующего подтакта, в зависимости от того, что наступит раньше. При этом любое передаваемое вами движение клонируется, поэтому нужно всё тщательно подготовить перед размещением в очереди.
@param InstantMovementEffect                 Эффект для постановки в очередь, который должен быть подтипом FInstantMovementEffect.

`` /Script/Mover.MoverComponent:K2_QueueInstantMovementEffect ``

## `` MoverComponent:K2_QueueLayeredMove ``

Поставить в очередь многоуровневое движение, чтобы оно началось в следующем кадре симуляции. При этом будет клонироваться любое пропускаемое движение, поэтому нужно будет выполнить полную настройку перед постановкой в ​​очередь.
@param LayeredMove                   Переход в очередь; должен быть подтипом LayeredMoveBase.

`` /Script/Mover.MoverComponent:K2_QueueLayeredMove ``

## `` MoverComponent:K2_QueueLayeredMoveActivationWithContext ``

Ставит многослойное перемещение в очередь для активации.
Принимает контекст активации для установки данных многослойного перемещения.
Важно, чтобы тип контекста активации соответствовал данным многослойного перемещения

`` /Script/Mover.MoverComponent:K2_QueueLayeredMoveActivationWithContext ``

## `` MoverComponent:K2_QueueMovementModifier ``

Поставить в очередь модификатор движения, чтобы оно началось в следующем кадре симуляции. При этом будет клонироваться любое передаваемое движение, поэтому нужно будет выполнить полную настройку перед постановкой в очередь.
@param MovementModifier Модификатор, который ставится в очередь; должен относиться к подтипу LayeredMoveBase.
@return Возвращает дескриптор модификатора, который можно использовать для запроса или отмены модификатора движения

`` /Script/Mover.MoverComponent:K2_QueueMovementModifier ``

## `` MoverComponent:K2_RegisterMove ``

Регистрирует логику многослойного перемещения

`` /Script/Mover.MoverComponent:K2_RegisterMove ``

## `` MoverComponent:K2_RegisterMoves ``

Регистрирует массив классов логики многослойного перемещения

`` /Script/Mover.MoverComponent:K2_RegisterMoves ``

## `` MoverComponent:K2_ScheduleInstantMovementEffect ``

Запланируйте применение эффекта мгновенного перемещения как можно раньше, обеспечив его выполнение в одном и том же кадре на всех конечных точках сети.
Это добавляет задержку перед применением эффекта, настраиваемую в компоненте NetworkPhysicsSettingsComponent. @see UNetworkPhysicsSettingsComponent, @see FNetworkPhysicsSettings, @see EventSchedulingMinDelaySeconds
При этом любое передаваемое вами движение клонируется, поэтому нужно всё тщательно подготовить перед размещением в очереди.
@param InstantMovementEffect                 Эффект для постановки в очередь, который должен быть подтипом FInstantMovementEffect.

`` /Script/Mover.MoverComponent:K2_ScheduleInstantMovementEffect ``

## `` MoverComponent:K2_UnregisterMove ``

Отменяет регистрацию логики многослойного перемещения

`` /Script/Mover.MoverComponent:K2_UnregisterMove ``

## `` MoverComponent:OnBeginOverlap ``

Обратные вызовы

`` /Script/Mover.MoverComponent:OnBeginOverlap ``

## `` MoverComponent:QueueLayeredMoveActivation ``

Ставит многослойное перемещение в очередь для активации.
НЕ принимает контекст активации, то есть многослойное перемещение будет активировано с использованием данных перемещения по умолчанию.
Примечание: тем не менее, изменение данных перемещения возможно в самой логике многослойного перемещения
См. QueueLayeredMoveActivationWithContext для ознакомления с порядком активации многослойного перемещения с контекстом

`` /Script/Mover.MoverComponent:QueueLayeredMoveActivation ``

## `` MoverComponent:QueueNextMode ``

Поставить в очередь изменение режима движения, чтобы оно произошло в следующем кадре симуляции. Если bShouldReenter имеет значение true, смена режима произойдёт даже при нахождении в этом режиме.

`` /Script/Mover.MoverComponent:QueueNextMode ``

## `` MoverComponent:RemoveGameplayTag ``

Удаляет тег игрового процесса из этого компонента устройства перемещения
@param TagToRemove                   Тег, удаляемый из компонента устройства перемещения

`` /Script/Mover.MoverComponent:RemoveGameplayTag ``

## `` MoverComponent:RemoveGameplayTags ``

Удаляет теги игрового процесса из этого компонента устройства перемещения
@param TagsToRemove                   Теги, удаляемые из компонента устройства перемещения

`` /Script/Mover.MoverComponent:RemoveGameplayTags ``

## `` MoverComponent:RemoveMovementMode ``

Удаляет режим перемещения из списка доступных режимов перемещения. Возвращает число режимов, удалённых из списка доступных режимов перемещения.

`` /Script/Mover.MoverComponent:RemoveMovementMode ``

## `` MoverComponent:SetBaseVisualComponentTransform ``

Задаёт BaseVisualComponentTransform, используемый в случаях, когда необходимо переместить визуальный компонент от корневого. См. @BaseVisualComponentTransform

`` /Script/Mover.MoverComponent:SetBaseVisualComponentTransform ``

## `` MoverComponent:SetGravityOverride ``

Задать величину переопределения гравитации как направленного ускорения в пространстве мира.  Гравитация на Земле должна быть {x=0,y=0,z=-980}

`` /Script/Mover.MoverComponent:SetGravityOverride ``

## `` MoverComponent:SetPlanarConstraint ``

Задаёт ограничение плоскости, способное ограничить направление движения

`` /Script/Mover.MoverComponent:SetPlanarConstraint ``

## `` MoverComponent:SetPrimaryVisualComponent ``

Задаёт основной визуальный компонент этого актора устройства перемещения. Должен быть дочерним для обновленного компонента, который выступает корневым для нашего движения.

`` /Script/Mover.MoverComponent:SetPrimaryVisualComponent ``

## `` MoverComponent:SetUpDirectionOverride ``

Задать переопределение UpDirection. Это фиксированное направление, которое переопределяет направление вверх на основе гравитации.

`` /Script/Mover.MoverComponent:SetUpDirectionOverride ``

## `` MoverComponent:SetUpdatedComponent ``

Задаёт компонент, используемый в качестве корня нашего перемещения

`` /Script/Mover.MoverComponent:SetUpdatedComponent ``

## `` MoverComponent:SetUseDeferredGroupMovement ``

Указывает, может ли компонент устройства перемещения использовать сгруппированные обновления движений, что повышает производительность, но может вызывать более позднее обновление вложений

`` /Script/Mover.MoverComponent:SetUseDeferredGroupMovement ``

## `` MoverComponent:TryGetFloorCheckHitResult ``

Обращение к самому последнему результату соударения с полом.

`` /Script/Mover.MoverComponent:TryGetFloorCheckHitResult ``

## `` MoverComponent:UnbindProcessGeneratedMovement ``

Сбрасывает текущее привязанное событие для обработки движения после его генерации.

`` /Script/Mover.MoverComponent:UnbindProcessGeneratedMovement ``

## `` MoverDataCollectionLibrary:ClearDataFromCollection ``

Удаляет все данные из коллекции

`` /Script/Mover.MoverDataCollectionLibrary:ClearDataFromCollection ``

## `` MoverDataCollectionLibrary:K2_AddDataToCollection ``

Добавить в коллекцию структуру данных, перезаписав существующую структуру того же типа
@param SourceAsRawBytes               Экземпляр структуры данных, добавляемый путём копирования, который должен быть подтипом FMoverDataStructBase

`` /Script/Mover.MoverDataCollectionLibrary:K2_AddDataToCollection ``

## `` MoverDataCollectionLibrary:K2_GetDataFromCollection ``

Извлекает данные из коллекции путём записи в целевой экземпляр, если он содержит один из соответствующих типов.  Изменения необходимо записать обратно с помощью AddDataToCollection.
@param DidSucceed                    флаг, показывающий, что данные были действительно записаны в целевой экземпляр структуры
@param TargetAsRawBytes              Экземпляр структуры данных, в который нужно выполнить запись; должен относиться к подтипу FMoverDataStructBase

`` /Script/Mover.MoverDataCollectionLibrary:K2_GetDataFromCollection ``

## `` MoverDataModelBlueprintLibrary:GetAngularVelocityDegreesFromSyncState ``

Возвращает угловую скорость в градусах в секунду в пространстве мира

`` /Script/Mover.MoverDataModelBlueprintLibrary:GetAngularVelocityDegreesFromSyncState ``

## `` MoverDataModelBlueprintLibrary:GetLocationFromSyncState ``

Возвращает местоположение в пространстве мира

`` /Script/Mover.MoverDataModelBlueprintLibrary:GetLocationFromSyncState ``

## `` MoverDataModelBlueprintLibrary:GetMoveDirectionIntentFromInputs ``

Возвращает намерение направления движения, если таковое имеется, в пространстве мире

`` /Script/Mover.MoverDataModelBlueprintLibrary:GetMoveDirectionIntentFromInputs ``

## `` MoverDataModelBlueprintLibrary:GetMoveDirectionIntentFromSyncState ``

Возвращает намерение направления движения, если таковое имеется, в пространстве мире

`` /Script/Mover.MoverDataModelBlueprintLibrary:GetMoveDirectionIntentFromSyncState ``

## `` MoverDataModelBlueprintLibrary:GetOrientationFromSyncState ``

Возвращает ориентацию в пространстве мира

`` /Script/Mover.MoverDataModelBlueprintLibrary:GetOrientationFromSyncState ``

## `` MoverDataModelBlueprintLibrary:GetVelocityFromSyncState ``

Возвращает скорость в пространстве мира

`` /Script/Mover.MoverDataModelBlueprintLibrary:GetVelocityFromSyncState ``

## `` MoverDataModelBlueprintLibrary:SetDirectionalInput ``

Задаёт вход движения из вектора единичной длины, представляющего намерение (направление) движения

`` /Script/Mover.MoverDataModelBlueprintLibrary:SetDirectionalInput ``

## `` MoverDataModelBlueprintLibrary:SetVelocityInput ``

Задаёт вход движения из вектора, представляющего требуемую скорость (в см/с).

`` /Script/Mover.MoverDataModelBlueprintLibrary:SetVelocityInput ``

## `` MoverDebugComponent:GetPastTrajectory ``

Получить только для чтения выборку точек недавнего местонахождения актора (по увеличению времени). Будет пустым, если отслеживание истории отключено. @see SetHistoryTracking

`` /Script/Mover.MoverDebugComponent:GetPastTrajectory ``

## `` MoverDebugComponent:OnMovementSimTick ``

Начать симуляцию шлейфа

`` /Script/Mover.MoverDebugComponent:OnMovementSimTick ``

## `` MoverDebugComponent:SetHistoryTracking ``

Изменить настройки функции отслеживания истории. Любые значения SecondsToTrack <= 0 отключают эту функцию.

`` /Script/Mover.MoverDebugComponent:SetHistoryTracking ``

## `` MoverInputProducerInterface:ProduceInput ``

Вносит дополнения в командную строку ввода для этого кадра симуляции. Как правило, при этом переводится накопленный пользовательский ввод (или состояния ИИ) в параметры, влияющие на движение.

`` /Script/Mover.MoverInputProducerInterface:ProduceInput ``

## `` MoverSimulation:AttemptTeleport ``

Попытка телепортироваться в TargetTransform. Телепортация не гарантируется. Эта функция предназначена для вызова мгновенным эффектом перемещения в составе применяемого эффекта.
При успехе выдаётся FTeleportSucceededEventData, при ошибке передаётся FTeleportFailedEventData.
@param TimeStep Временной шаг текущего симулируемого шага или подшага. Происходит из функции ApplyMovementEffect.
@param TargetTransform Преобразование, в которое выполняется телепортация. В случае, когда для bUseActorRotation стоит true, вращение этого преобразования игнорируется.
@param bUseActorRotation Если true, вращение при телепортации не будет изменяться. Если false, вращение в TargetTransform будет использоваться для направления телепортируемого объекта.
@param OutputState Это синхронизируемое состояние, изменяемое в результате применения этого эффекта. Аналогично TimeStep должно происходить из функции ApplyMovementEffect.

`` /Script/Mover.MoverSimulation:AttemptTeleport ``

## `` MoverSimulation:GetBlackboard ``

Предупреждение: в дальнейшем стандартная информационная доска будет полностью заменена информационной доской отката

`` /Script/Mover.MoverSimulation:GetBlackboard ``

## `` MoverSimulation:GetBlackboard_Mutable ``

Предупреждение: в дальнейшем стандартная информационная доска будет полностью заменена информационной доской отката

`` /Script/Mover.MoverSimulation:GetBlackboard_Mutable ``

## `` MoverSimulation:GetNextModeName ``

Получает ожидаемый следующий режим: следующий в очереди или текущий режим.

`` /Script/Mover.MoverSimulation:GetNextModeName ``

## `` MoverSimulation:GetRollbackBlackboardPredictionWrapper ``

Получить объект доступа к информационной доске для прогнозирования. Можно считывать данные из неё, но все записи будут временными и удалены после завершения прогнозирования.

`` /Script/Mover.MoverSimulation:GetRollbackBlackboardPredictionWrapper ``

## `` MoverSimulation:QueueNextMode ``

Ставит изменение режима в очередь при следующей возможности. Эта функция должна быть потокобезопасной, и её можно вызывать внутри симуляции или вне её.

`` /Script/Mover.MoverSimulation:QueueNextMode ``

## `` MoverSimulation:RegisterMovementMode ``

Регистрирует новый режим движения для использования в симуляции.

`` /Script/Mover.MoverSimulation:RegisterMovementMode ``

## `` MoverSimulation:UnregisterMovementMode ``

Отменяет регистрацию режима движения в симуляции

`` /Script/Mover.MoverSimulation:UnregisterMovementMode ``

## `` MoverStandaloneLiaisonComponent:AddTickDependency ``

Добавляет тактовую зависимость между другим компонентом и одной из функций такта устройства перемещения.
@param OtherComponent                Компонент, зависимость с которым нужно добавить.
@param TickOrder                             Какой порядок должен иметь OtherComponent относительно TickPhase, например OtherComponent перед SimulateMovement.
@param TickPhase                             Фаза такта устройства перемещения, с которой нужно установить зависимость.

`` /Script/Mover.MoverStandaloneLiaisonComponent:AddTickDependency ``

## `` MoverStandaloneLiaisonComponent:GetEnableProduceInput ``

Определяет, будет или нет у этого экземпляра вызываться такт генерации входных данных.

`` /Script/Mover.MoverStandaloneLiaisonComponent:GetEnableProduceInput ``

## `` MoverStandaloneLiaisonComponent:OnControllerChanged ``

Вызывается при изменении контроллера; используется для управления зависимостями тактовой системы

`` /Script/Mover.MoverStandaloneLiaisonComponent:OnControllerChanged ``

## `` MoverStandaloneLiaisonComponent:SetEnableProduceInput ``

Указывает, будет ли срабатывать такт ввода создания экземпляра. Может оказаться полезным отключить параметр для акторов, перемещение которых не зависит от ввода устройства перемещения.

`` /Script/Mover.MoverStandaloneLiaisonComponent:SetEnableProduceInput ``

## `` MoverStandaloneLiaisonComponent:SetUseAsyncMovementSimulationTick ``

Задаёт, может ли такт симуляции движения этого экземпляра выполняться в рабочих потоках или нет. См. @bUseAsyncMovementSimulationTick

`` /Script/Mover.MoverStandaloneLiaisonComponent:SetUseAsyncMovementSimulationTick ``

## `` MoverStandaloneLiaisonComponent:SetUseAsyncProduceInput ``

Указывает, может или нет входной сигнал создания этого экземпляра выполняться в рабочих потоках. См. @bUseAsyncProduceInput и @SetEnableProduceInput

`` /Script/Mover.MoverStandaloneLiaisonComponent:SetUseAsyncProduceInput ``

## `` NavMoverComponent:ConsumeNavMovementData ``

Записывает внутренние кэшированные запрошенные скорости в переданный MoveInput. Возвращает true, если были получены входные данные для записи.

`` /Script/Mover.NavMoverComponent:ConsumeNavMovementData ``

## `` NavMoverComponent:GetMaxSpeedForNavMovement ``

Получить макс. скорость компонента движения

`` /Script/Mover.NavMoverComponent:GetMaxSpeedForNavMovement ``

## `` NavMoverComponent:GetVelocityForNavMovement ``

Получить текущую скорость компонента движения

`` /Script/Mover.NavMoverComponent:GetVelocityForNavMovement ``

## `` NavMoverComponent:IsSwimming ``

Возвращает значение true, если в данный момент компонент плывёт (перемещение через область, являющуюся жидкостью)

`` /Script/Mover.NavMoverComponent:IsSwimming ``

## `` NavWalkingMode:GetTurnGenerator ``

Возвращает активный генератор поворота. Примечание. Необходимо привести возвращаемое значение к генератору, который вы планируете получить. Также может быть "none"

`` /Script/Mover.NavWalkingMode:GetTurnGenerator ``

## `` NavWalkingMode:SetTurnGeneratorClass ``

Задаёт активный генератор поворота для использования с предоставленным классом. Примечание. Чтобы вернуть его к реализации по умолчанию, направьте его в None

`` /Script/Mover.NavWalkingMode:SetTurnGeneratorClass ``

## `` PlanarConstraintUtils:ConstrainDirectionToPlane ``

Ограничивает направление, присутствующее на плоскости (если включено)

`` /Script/Mover.PlanarConstraintUtils:ConstrainDirectionToPlane ``

## `` PlanarConstraintUtils:ConstrainLocationToPlane ``

Ограничивает местоположение, присутствующее на плоскости (если включено)

`` /Script/Mover.PlanarConstraintUtils:ConstrainLocationToPlane ``

## `` PlanarConstraintUtils:ConstrainNormalToPlane ``

Ограничивает нормаль, присутствующую на плоскости (если включено). Результат будет повторно нормализован.

`` /Script/Mover.PlanarConstraintUtils:ConstrainNormalToPlane ``

## `` PlanarConstraintUtils:SetPlanarConstraintEnabled ``

Задаёт статус активности ограничения

`` /Script/Mover.PlanarConstraintUtils:SetPlanarConstraintEnabled ``

## `` PlanarConstraintUtils:SetPlanarConstraintNormal ``

Устанавливает нормаль плоскости, ограничивающей перемещение. Применяется принудительно, если включено ограничение плоскости.

@param PlaneNormal   Нормаль плоскости. Если длина не равна 0, значение будет нормализовано.

`` /Script/Mover.PlanarConstraintUtils:SetPlanarConstraintNormal ``

## `` PlanarConstraintUtils:SetPlaneConstraintOrigin ``

Задаёт происхождение плоскости, ограничивающей перемещение. Применяется, если включено ограничение плоскости.

`` /Script/Mover.PlanarConstraintUtils:SetPlaneConstraintOrigin ``

## `` PlayMoverMontageCallbackProxy:CreateProxyObjectForPlayMoverMontage ``

Вызывается для внутреннего выполнения запроса

`` /Script/Mover.PlayMoverMontageCallbackProxy:CreateProxyObjectForPlayMoverMontage ``

## `` SimpleFlyingMode:GenerateFlyingMove ``

Переопределите это, чтобы реализовать простой режим полёта

`` /Script/Mover.SimpleFlyingMode:GenerateFlyingMove ``

## `` SimpleWalkingMode:GenerateWalkMove ``

Переопределить эту функцию, чтобы реализовать простой режим ходьбы

`` /Script/Mover.SimpleWalkingMode:GenerateWalkMove ``

## `` TurnGeneratorInterface:GetTurn ``

Возвращает добавочную угловую скорость (градусы в секунду) на основе начального состояния и временного шага Вектор, указывающий направление оси вращения

`` /Script/Mover.TurnGeneratorInterface:GetTurn ``

## `` WalkingMode:GetTurnGenerator ``

Возвращает активный генератор поворота. Примечание. Необходимо привести возвращаемое значение к генератору, который вы планируете получить. Также может быть "none"

`` /Script/Mover.WalkingMode:GetTurnGenerator ``

## `` WalkingMode:SetTurnGeneratorClass ``

Задаёт активный генератор поворота для использования с предоставленным классом. Примечание. Чтобы вернуть его к реализации по умолчанию, направьте его в None

`` /Script/Mover.WalkingMode:SetTurnGeneratorClass ``

## `` WaterMovementUtils:ComputeControlledWaterMove ``

Сгенерировать новое движение для плавания на основе намерений движения/ориентации и предыдущего состояния

`` /Script/Mover.WaterMovementUtils:ComputeControlledWaterMove ``

## `` WaterMovementUtils:UpdateWaterSplineData ``

Обновляет данные сплайна воды, используемые в рассчитанном движении плавания

`` /Script/Mover.WaterMovementUtils:UpdateWaterSplineData ``

