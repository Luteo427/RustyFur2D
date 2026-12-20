# XRCreative

[Все модули](README.md)

## `` XRCreativeAvatar:AddInputMappingContext ``

Добавляет явно предоставленный контекст назначения ввода в систему ввода

`` /Script/XRCreative.XRCreativeAvatar:AddInputMappingContext ``

## `` XRCreativeAvatar:BP_OnVRInitialize ``

Вызывается при запуске режима VR в редакторе. Аналогично действию "Начать игру" в редакторе.

`` /Script/XRCreative.XRCreativeAvatar:BP_OnVRInitialize ``

## `` XRCreativeAvatar:PlayHapticEffect ``

Воспроизвести ресурс тактильной обратной связи на заданной руке — поддерживаются только левая и правая
@param HapticEffect                  Воспроизводимый тактильный эффект
@param Hand                                  На какой руке воспроизвести тактильный эффект
@param ControllerID                  Идентификатор PlayerController в режиме игры в редакторе или в среде выполнения (не требуется в редакторе)
@param Scale                                 Масштаб интенсивности воспроизведения в диапазоне от 0,0 до 1,0

`` /Script/XRCreative.XRCreativeAvatar:PlayHapticEffect ``

## `` XRCreativeAvatar:RegisterObjectForInput ``

Регистрирует заданный объект с помощью компонента ввода Avatar
Это обеспечивает корректную работу динамических привязок ввода, таких как события ввода в схемах Blueprint
Примечание: обязательно вызовите UnregisterObjectForInput, когда закончите работу с объектом,
в противном случае события ввода будут генерироваться до тех пор, пока функция очистки памяти фактически не уничтожит объект

@param Object Регистрируемый объект

`` /Script/XRCreative.XRCreativeAvatar:RegisterObjectForInput ``

## `` XRCreativeAvatar:RemoveInputMappingContext ``

Удаляет явно предоставленный контекст назначения ввода в систему ввода

`` /Script/XRCreative.XRCreativeAvatar:RemoveInputMappingContext ``

## `` XRCreativeAvatar:SpawnTransientActor ``

Включает специальную обработку для миров скомпилированного редактора.

`` /Script/XRCreative.XRCreativeAvatar:SpawnTransientActor ``

## `` XRCreativeAvatar:StopHapticEffect ``

Мгновенно остановить тактильную обратную связь для заданной руки — поддерживаются только левая и правая
@param Hand                                  На какой руке остановить тактильный эффект
@param ControllerID                  Идентификатор PlayerController в режиме игры в редакторе или в среде выполнения (не требуется в редакторе)

`` /Script/XRCreative.XRCreativeAvatar:StopHapticEffect ``

## `` XRCreativeAvatar:UnregisterObjectForInput ``

Отменяет регистрацию указанного объекта с компонентом ввода аватара

@param Object Объект, регистрация которого отменяется

`` /Script/XRCreative.XRCreativeAvatar:UnregisterObjectForInput ``

## `` XRCreativeCombinedTransformGizmoActor:GetOwnerAvatar ``

Получить аватар XRCreative, создавший этот графический ориентир

`` /Script/XRCreative.XRCreativeCombinedTransformGizmoActor:GetOwnerAvatar ``

## `` XRCreativePointerComponent:GetFilteredTraceEnd ``

Если для bScaledByImpact задано значение false, то это сглаженный результат фильтра примерно в единицах "TraceMaxLength", примерно в направлении +X.
Если для bScaledByImpact задано значение true, величина сокращается, чтобы соответствовать длине блокирующего попадания (если таковой имеется).

`` /Script/XRCreative.XRCreativePointerComponent:GetFilteredTraceEnd ``

## `` XRCreativePointerComponent:GetRawTraceEnd ``

Если bScaledByImpact имеет значение false, возвращается необработанный ввод в фильтр сглаживания на расстоянии TraceMaxLength единиц в направлении +X.
Если bScaledByImpact имеет значение true, величина уменьшается до длины блокирующего попадания (если таковое имеется).

`` /Script/XRCreative.XRCreativePointerComponent:GetRawTraceEnd ``

## `` XRCreativeSubsystem:EnterVRMode ``

Войти в режим VR

`` /Script/XRCreative.XRCreativeSubsystem:EnterVRMode ``

## `` XRCreativeSubsystem:ExitVRMode ``

Выйти из режима VR

`` /Script/XRCreative.XRCreativeSubsystem:ExitVRMode ``

## `` XRCreativeToolActor:InitializeTool ``

Вызывается вручную аватаром, который их создаёт.

`` /Script/XRCreative.XRCreativeToolActor:InitializeTool ``

## `` XRCreativeTransformInteraction:ForceUpdateGizmoState ``

Повторно создать графический ориентир. Вызывать при изменении внешнего состояния, например набор выбранных объектов

`` /Script/XRCreative.XRCreativeTransformInteraction:ForceUpdateGizmoState ``

