# ControlRig

[Все модули](README.md)

## `` AnimNodeControlRigLibrary:ConvertToControlRig ``

Получить контекст регулятора каркаса из контекста узла анимации

Результат — `` FControlRigReference ``.

Категория — Animation|ControlRig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` Result `` | `` EAnimNodeReferenceConversionResult `` | out | — |

`` /Script/ControlRig.AnimNodeControlRigLibrary:ConvertToControlRig ``

## `` AnimNodeControlRigLibrary:ConvertToControlRigPure ``

Получить контекст регулятора каркаса из контекста узла анимации (чистый)

Результат — `` void ``.

Категория — Animation|ControlRig.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` ControlRig `` | `` FControlRigReference `` | out | — |
| `` Result `` | `` bool `` | out | — |

`` /Script/ControlRig.AnimNodeControlRigLibrary:ConvertToControlRigPure ``

## `` AnimNodeControlRigLibrary:SetControlRigClass ``

Задать класс регулятора каркаса в узле

Результат — `` FControlRigReference ``.

Категория — Animation|ControlRig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FControlRigReference `` | out, reference, const | — |
| `` ControlRigClass `` | `` TSubclassOf<UControlRig> `` | — | — |

`` /Script/ControlRig.AnimNodeControlRigLibrary:SetControlRigClass ``

## `` ControlRig:ClearControlSelection ``

@param bSetupUndo Если true, стек запишет изменение для отмены/повтора действия

Результат — `` bool ``.

Категория — Control Rig.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.ControlRig:ClearControlSelection ``

## `` ControlRig:CreateTransformableControlHandle ``

Создаёт преобразуемый обработчик управления для указанного элемента управления, который будет использоваться системой ограничений. Необходимо использование объекта UObject из
      ConstraintsScriptingLibrary::GetManager(UWorld* InWorld)

Результат — `` UTransformableControlHandle* ``.

Категория — Control Rig | Constraints.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ControlName `` | `` FName `` | out, reference, const | — |

`` /Script/ControlRig.ControlRig:CreateTransformableControlHandle ``

## `` ControlRig:CurrentControlSelection ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FName> ``.

Категория — Control Rig.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ControlRig:CurrentControlSelection ``

## `` ControlRig:FindControlRigs ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<UControlRig*> ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Outer `` | `` UObject* `` | — | — |
| `` OptionalClass `` | `` TSubclassOf<UControlRig> `` | — | — |

`` /Script/ControlRig.ControlRig:FindControlRigs ``

## `` ControlRig:GetHierarchy ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigHierarchy* ``.

Категория — Control Rig.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/ControlRig.ControlRig:GetHierarchy ``

## `` ControlRig:GetHostingActor ``

Найти актор, к которому привязан каркас, если таковой имеется

Результат — `` AActor* ``.

Категория — Control Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ControlRig:GetHostingActor ``

## `` ControlRig:GetInteractionRig ``

В метаданных движка назначение этой функции не описано.

Результат — `` UControlRig* ``.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ControlRig:GetInteractionRig ``

## `` ControlRig:GetInteractionRigClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` TSubclassOf<UControlRig> ``.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ControlRig:GetInteractionRigClass ``

## `` ControlRig:GetSortedControls ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FName> ``.

Категория — Control Rig.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ControlRig:GetSortedControls ``

## `` ControlRig:IsControlSelected ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Control Rig.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControlName `` | `` FName `` | out, reference, const | — |

`` /Script/ControlRig.ControlRig:IsControlSelected ``

## `` ControlRig:OnControlSelectedBP__DelegateSignature ``

To support Blueprints/scripting, we need a different delegate type (a 'Dynamic' delegate) which supports looser style UFunction binding (using names).

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Rig `` | `` UControlRig* `` | — | — |
| `` Control `` | `` FRigControlElement `` | out, reference, const | — |
| `` bSelected `` | `` bool `` | — | — |

`` /Script/ControlRig.ControlRig:OnControlSelectedBP__DelegateSignature ``

## `` ControlRig:RequestConstruction ``

Запрашивает выполнение отработки при очередном исполнении

Результат — `` void ``.

Категория — Control Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ControlRig.ControlRig:RequestConstruction ``

## `` ControlRig:SelectControl ``

Выбирает элемент в иерархии или отменяет его выбор
@param InControlName Ключ выбираемого элемента
@param bSelect Если false, выбор элемента будет отменён
@param bSetupUndo Если true, изменение будет записано в стек для отмены/повтора действия

Результат — `` void ``.

Категория — Control Rig.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControlName `` | `` FName `` | out, reference, const | — |
| `` bSelect `` | `` bool `` | — | `` true `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.ControlRig:SelectControl ``

## `` ControlRig:SetInteractionRig ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InInteractionRig `` | `` UControlRig* `` | — | — |

`` /Script/ControlRig.ControlRig:SetInteractionRig ``

## `` ControlRig:SetInteractionRigClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InInteractionRigClass `` | `` TSubclassOf<UControlRig> `` | — | — |

`` /Script/ControlRig.ControlRig:SetInteractionRigClass ``

## `` ControlRig:SupportsBackwardsSolve ``

Содержит событие обратного вычисления

Результат — `` bool ``.

Категория — Control Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ControlRig:SupportsBackwardsSolve ``

## `` ControlRigComponent:AddMappedCompleteSkeletalMesh ``

Добавляет к каркасу все подходящие кости, не следует использовать до события OnPreInitialize

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMeshComponent `` | `` USkeletalMeshComponent* `` | — | — |
| `` InDirection `` | `` EControlRigComponentMapDirection `` | const | `` Output `` |

`` /Script/ControlRig.ControlRigComponent:AddMappedCompleteSkeletalMesh ``

## `` ControlRigComponent:AddMappedComponents ``

Добавляет к каркасу серию назначенных костей, не следует использовать до события OnPreInitialize

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Components `` | `` TArray<FControlRigComponentMappedComponent> `` | — | — |

`` /Script/ControlRig.ControlRigComponent:AddMappedComponents ``

## `` ControlRigComponent:AddMappedElements ``

Добавляет в компонент предоставленные назначенные элементы, не следует использовать до события OnPreInitialize

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewMappedElements `` | `` TArray<FControlRigComponentMappedElement> `` | — | — |

`` /Script/ControlRig.ControlRigComponent:AddMappedElements ``

## `` ControlRigComponent:AddMappedSkeletalMesh ``

Добавляет к каркасу серию назначенных костей, не следует использовать до события OnPreInitialize

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMeshComponent `` | `` USkeletalMeshComponent* `` | — | — |
| `` Bones `` | `` TArray<FControlRigComponentMappedBone> `` | — | — |
| `` Curves `` | `` TArray<FControlRigComponentMappedCurve> `` | — | — |
| `` InDirection `` | `` EControlRigComponentMapDirection `` | const | `` Output `` |

`` /Script/ControlRig.ControlRigComponent:AddMappedSkeletalMesh ``

## `` ControlRigComponent:CanExecute ``

Возвращает значение true, если компонент может исполнить свой аниматор

Результат — `` bool ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/ControlRig.ControlRigComponent:CanExecute ``

## `` ControlRigComponent:ClearMappedElements ``

Удаляет все назначенные элементы из компонента

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ControlRig.ControlRigComponent:ClearMappedElements ``

## `` ControlRigComponent:DoesElementExist ``

Возвращает true, если элемент с заданным именем и типом существует в каркасе
@param Name Имя элемента для поиска
@param ElementType Тип элемента для поиска

@return Возвращает true, если элемент существует

Результат — `` bool ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | — | — |
| `` ElementType `` | `` ERigElementType `` | — | `` Bone `` |

`` /Script/ControlRig.ControlRigComponent:DoesElementExist ``

## `` ControlRigComponent:GetAbsoluteTime ``

Получить местное время ControlRig в секундах с момента его последней инициализации

Результат — `` float ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ControlRigComponent:GetAbsoluteTime ``

## `` ControlRigComponent:GetBoneTransform ``

Возвращает результат преобразования кости в запрашиваемом пространстве
@param BoneName Имя кости, для которой запрашивается результат преобразования
@param Space Пространство, для которого запрашивается результат преобразования

@return Возвращает результат преобразования кости в запрашиваемом пространстве

Результат — `` FTransform ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoneName `` | `` FName `` | — | — |
| `` Space `` | `` EControlRigComponentSpace `` | — | `` RigSpace `` |

`` /Script/ControlRig.ControlRigComponent:GetBoneTransform ``

## `` ControlRigComponent:GetControlBool ``

Возвращает значение элемента логического управления
@param ControlName Имя элемента управления для которого извлекается значение

@return Возвращает логическое значение элемента управления

Результат — `` bool ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ControlName `` | `` FName `` | — | — |

`` /Script/ControlRig.ControlRigComponent:GetControlBool ``

## `` ControlRigComponent:GetControlFloat ``

Возвращает значение элемента управления с плавающей запятой
@param ControlName Имя элемента управления, для которого извлекается значение

@return Возвращает значение элемента управления с плавающей запятой

Результат — `` float ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ControlName `` | `` FName `` | — | — |

`` /Script/ControlRig.ControlRigComponent:GetControlFloat ``

## `` ControlRigComponent:GetControlInt ``

Возвращает значение элемента управления с целым числом
@param ControlName Имя элемента управления, для которого извлекается значение

@return Возвращает значение числа int32 элемента управления

Результат — `` int32 ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ControlName `` | `` FName `` | — | — |

`` /Script/ControlRig.ControlRigComponent:GetControlInt ``

## `` ControlRigComponent:GetControlOffset ``

Возвращает значение преобразования смещения элемента управления
@param ControlName Имя элемента управления, для которого извлекается значение преобразования смещения
@param Space Пространство, откуда извлекается значение преобразования смещения

@return Возвращает значение преобразования смещения элемента управления

Результат — `` FTransform ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ControlName `` | `` FName `` | — | — |
| `` Space `` | `` EControlRigComponentSpace `` | — | `` RigSpace `` |

`` /Script/ControlRig.ControlRigComponent:GetControlOffset ``

## `` ControlRigComponent:GetControlPosition ``

Возвращает значение положения элемента управления
@param ControlName Имя элемента управления, для которого извлекается значение
@param Space Пространство, из которого извлекается значение элемента управления

@return Возвращает значение положения элемента управления

Результат — `` FVector ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ControlName `` | `` FName `` | — | — |
| `` Space `` | `` EControlRigComponentSpace `` | — | `` LocalSpace `` |

`` /Script/ControlRig.ControlRigComponent:GetControlPosition ``

## `` ControlRigComponent:GetControlRig ``

Получить ControlRig, размещённый этим компонентом

Результат — `` UControlRig* ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/ControlRig.ControlRigComponent:GetControlRig ``

## `` ControlRigComponent:GetControlRotator ``

Возвращает значение элемента управления вращением
@param ControlName Имя элемента управления, для которого извлекается значение
@param Space Пространство, из которого извлекается значение элемента управления

@return Возвращает значение вращения элемента управления

Результат — `` FRotator ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ControlName `` | `` FName `` | — | — |
| `` Space `` | `` EControlRigComponentSpace `` | — | `` LocalSpace `` |

`` /Script/ControlRig.ControlRigComponent:GetControlRotator ``

## `` ControlRigComponent:GetControlScale ``

Возвращает значение элемента управления масштабом
@param ControlName Имя элемента управления, для которого извлекается значение
@param Space Пространство, из которого извлекается значение элемента управления

@return Возвращает значение масштаба элемента управления

Результат — `` FVector ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ControlName `` | `` FName `` | — | — |
| `` Space `` | `` EControlRigComponentSpace `` | — | `` LocalSpace `` |

`` /Script/ControlRig.ControlRigComponent:GetControlScale ``

## `` ControlRigComponent:GetControlTransform ``

Возвращает значение элемента управления преобразованием
@param ControlName Имя элемента управления, для которого извлекается значение
@param Space Пространство, из которого извлекается значение элемента управления

@return Возвращает значение преобразования элемента управления

Результат — `` FTransform ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ControlName `` | `` FName `` | — | — |
| `` Space `` | `` EControlRigComponentSpace `` | — | `` RigSpace `` |

`` /Script/ControlRig.ControlRigComponent:GetControlTransform ``

## `` ControlRigComponent:GetControlVector2D ``

Возвращает значение элемента управления Vector3D
@param ControlName Имя элемента управления для которого извлекается значение

@return Возвращает значение элемента управления Vector3D

Результат — `` FVector2D ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ControlName `` | `` FName `` | — | — |

`` /Script/ControlRig.ControlRigComponent:GetControlVector2D ``

## `` ControlRigComponent:GetElementNames ``

Возвращает все имена заданного типа элемента (кость, управление и т. д.)
@param ElementType Тип элементов, для которых необходимо вернуть имена

@return Возвращает все имена для заданного типа элемента (кость, управление и т. д.)

Результат — `` TArray<FName> ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ElementType `` | `` ERigElementType `` | — | `` Bone `` |

`` /Script/ControlRig.ControlRigComponent:GetElementNames ``

## `` ControlRigComponent:GetInitialBoneTransform ``

Возвращает начальное преобразование кости в запрашиваемом пространстве
@param BoneName Имя кости, для которой запрашивается преобразование
@param Space Пространство, для которого запрашивается преобразование

@return Возвращает преобразование кости в запрашиваемом пространстве

Результат — `` FTransform ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoneName `` | `` FName `` | — | — |
| `` Space `` | `` EControlRigComponentSpace `` | — | `` RigSpace `` |

`` /Script/ControlRig.ControlRigComponent:GetInitialBoneTransform ``

## `` ControlRigComponent:GetInitialSpaceTransform ``

Возвращает начальное преобразование пространства в запрашиваемом пространстве
@param SpaceName Имя пространства, для которого запрашивается преобразование
@param Space Пространство, из которого запрашивается преобразование

@return Возвращает начальное преобразование пространства в запрашиваемом пространстве

Результат — `` FTransform ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SpaceName `` | `` FName `` | — | — |
| `` Space `` | `` EControlRigComponentSpace `` | — | `` RigSpace `` |

`` /Script/ControlRig.ControlRigComponent:GetInitialSpaceTransform ``

## `` ControlRigComponent:GetSpaceTransform ``

Возвращает преобразование пространства в запрашиваемом пространстве
@param SpaceName Имя пространства, для которого запрашивается преобразование
@param Space Пространство, из которого запрашивается преобразование

@return Возвращает преобразование пространства в запрашиваемом пространстве

Результат — `` FTransform ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SpaceName `` | `` FName `` | — | — |
| `` Space `` | `` EControlRigComponentSpace `` | — | `` RigSpace `` |

`` /Script/ControlRig.ControlRigComponent:GetSpaceTransform ``

## `` ControlRigComponent:Initialize ``

Инициализирует память Регулятора каркаса и вызывает событие строительства

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ControlRig.ControlRigComponent:Initialize ``

## `` ControlRigComponent:OnPostConstruction ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ControlRig.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` UControlRigComponent* `` | — | — |

`` /Script/ControlRig.ControlRigComponent:OnPostConstruction ``

## `` ControlRigComponent:OnPostForwardsSolve ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ControlRig.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` UControlRigComponent* `` | — | — |

`` /Script/ControlRig.ControlRigComponent:OnPostForwardsSolve ``

## `` ControlRigComponent:OnPostInitialize ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ControlRig.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` UControlRigComponent* `` | — | — |

`` /Script/ControlRig.ControlRigComponent:OnPostInitialize ``

## `` ControlRigComponent:OnPreConstruction ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ControlRig.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` UControlRigComponent* `` | — | — |

`` /Script/ControlRig.ControlRigComponent:OnPreConstruction ``

## `` ControlRigComponent:OnPreForwardsSolve ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ControlRig.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` UControlRigComponent* `` | — | — |

`` /Script/ControlRig.ControlRigComponent:OnPreForwardsSolve ``

## `` ControlRigComponent:OnPreInitialize ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ControlRig.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` UControlRigComponent* `` | — | — |

`` /Script/ControlRig.ControlRigComponent:OnPreInitialize ``

## `` ControlRigComponent:SetBoneInitialTransformsFromSkeletalMesh ``

Настройка начальных преобразований / исходных положений костей на основе скелетной сетки

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSkeletalMesh `` | `` USkeletalMesh* `` | — | — |

`` /Script/ControlRig.ControlRigComponent:SetBoneInitialTransformsFromSkeletalMesh ``

## `` ControlRigComponent:SetBoneTransform ``

Устанавливает преобразование кости в требуемом пространстве
@param BoneName Имя кости, для которой нужно установить преобразование
@param Space Пространство для установки преобразования
@param Weight Вес, с которым следует применять изменения (от 0,0 до 1,0)
@param bPropagateToChildren Если true, дочерние кости будут перемещены вместе с затронутой костью

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoneName `` | `` FName `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` Space `` | `` EControlRigComponentSpace `` | — | `` RigSpace `` |
| `` Weight `` | `` float `` | — | `` 1.000000 `` |
| `` bPropagateToChildren `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ControlRigComponent:SetBoneTransform ``

## `` ControlRigComponent:SetControlBool ``

Задаёт значение логического элемента управления
@param ControlName Имя задаваемого элемента управления
@param Value Новое значение элемента управления

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ControlName `` | `` FName `` | — | — |
| `` Value `` | `` bool `` | — | — |

`` /Script/ControlRig.ControlRigComponent:SetControlBool ``

## `` ControlRigComponent:SetControlFloat ``

Задаёт плавающее значение элемента управления
@param ControlName Имя задаваемого элемента управления
@param Value Новое значение элемента управления

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ControlName `` | `` FName `` | — | — |
| `` Value `` | `` float `` | — | — |

`` /Script/ControlRig.ControlRigComponent:SetControlFloat ``

## `` ControlRigComponent:SetControlInt ``

Задаёт значение integer элемента управления
@param ControlName Имя задаваемого элемента управления
@param Value Новое значение элемента управления

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ControlName `` | `` FName `` | — | — |
| `` Value `` | `` int32 `` | — | — |

`` /Script/ControlRig.ControlRigComponent:SetControlInt ``

## `` ControlRigComponent:SetControlOffset ``

Устанавливает преобразование смещения элемента управления
@param ControlName Имя элемента управления, который нужно установить
@param OffsetTransform Новое преобразование смещения для элемента управления
@param Space Пространство для установки преобразования смещения

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ControlName `` | `` FName `` | — | — |
| `` OffsetTransform `` | `` FTransform `` | — | — |
| `` Space `` | `` EControlRigComponentSpace `` | — | `` RigSpace `` |

`` /Script/ControlRig.ControlRigComponent:SetControlOffset ``

## `` ControlRigComponent:SetControlPosition ``

Задаёт значение положения элемента управления
@param ControlName Имя задаваемого элемента управления
@param Value Новое значение элемента управления
@param Space Диапазон возможных значений

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ControlName `` | `` FName `` | — | — |
| `` Value `` | `` FVector `` | — | — |
| `` Space `` | `` EControlRigComponentSpace `` | — | `` LocalSpace `` |

`` /Script/ControlRig.ControlRigComponent:SetControlPosition ``

## `` ControlRigComponent:SetControlRigAssetReference ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControlRigAssetReference `` | `` FControlRigAssetStrongReference `` | — | — |

`` /Script/ControlRig.ControlRigComponent:SetControlRigAssetReference ``

## `` ControlRigComponent:SetControlRigClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControlRigClass `` | `` TSubclassOf<UControlRig> `` | — | — |

`` /Script/ControlRig.ControlRigComponent:SetControlRigClass ``

## `` ControlRigComponent:SetControlRotator ``

Задаёт значение поворота элемента управления
@param ControlName Имя задаваемого элемента управления
@param Value Новое значение элемента управления
@param Space Диапазон возможных значений

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ControlName `` | `` FName `` | — | — |
| `` Value `` | `` FRotator `` | — | — |
| `` Space `` | `` EControlRigComponentSpace `` | — | `` LocalSpace `` |

`` /Script/ControlRig.ControlRigComponent:SetControlRotator ``

## `` ControlRigComponent:SetControlScale ``

Задаёт значение масштаба элемента управления
@param ControlName Имя задаваемого элемента управления
@param Value Новое значение элемента управления
@param Space Диапазон возможных значений

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ControlName `` | `` FName `` | — | — |
| `` Value `` | `` FVector `` | — | — |
| `` Space `` | `` EControlRigComponentSpace `` | — | `` LocalSpace `` |

`` /Script/ControlRig.ControlRigComponent:SetControlScale ``

## `` ControlRigComponent:SetControlTransform ``

Задаёт значение преобразования элемента управления
@param ControlName Имя задаваемого элемента управления
@param Value Новое значение элемента управления
@param Space Диапазон возможных значений

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ControlName `` | `` FName `` | — | — |
| `` Value `` | `` FTransform `` | — | — |
| `` Space `` | `` EControlRigComponentSpace `` | — | `` RigSpace `` |

`` /Script/ControlRig.ControlRigComponent:SetControlTransform ``

## `` ControlRigComponent:SetControlVector2D ``

Задаёт значение двухмерного вектора элемента управления
@param ControlName Имя задаваемого элемента управления
@param Value Новое значение элемента управления

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ControlName `` | `` FName `` | — | — |
| `` Value `` | `` FVector2D `` | — | — |

`` /Script/ControlRig.ControlRigComponent:SetControlVector2D ``

## `` ControlRigComponent:SetInitialBoneTransform ``

Задаёт начальное преобразование кости в требуемом пространстве
@param BoneName Имя кости, для которой задаётся преобразование
@param InitialTransform Исходное преобразование кости
@param Space Пространство, в котором задаётся преобразование
@param bPropagateToChildren Если имеет значение "true", дочерние кости будут перемещены вместе с изменяемой костью

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoneName `` | `` FName `` | — | — |
| `` InitialTransform `` | `` FTransform `` | — | — |
| `` Space `` | `` EControlRigComponentSpace `` | — | `` RigSpace `` |
| `` bPropagateToChildren `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.ControlRigComponent:SetInitialBoneTransform ``

## `` ControlRigComponent:SetInitialSpaceTransform ``

Задаёт преобразование пространства в требуемом пространстве
@param SpaceName Название пространства, для которого нужно задать преобразование
@param Space Пространство, в котором нужно задать преобразование

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SpaceName `` | `` FName `` | — | — |
| `` InitialTransform `` | `` FTransform `` | — | — |
| `` Space `` | `` EControlRigComponentSpace `` | — | `` RigSpace `` |

`` /Script/ControlRig.ControlRigComponent:SetInitialSpaceTransform ``

## `` ControlRigComponent:SetMappedElements ``

Заменяет назначенные элементы компонента значениями из существующего массива, не используется до события OnPreInitialize

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewMappedElements `` | `` TArray<FControlRigComponentMappedElement> `` | — | — |

`` /Script/ControlRig.ControlRigComponent:SetMappedElements ``

## `` ControlRigComponent:SetObjectBinding ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InObjectToBind `` | `` UObject* `` | — | — |

`` /Script/ControlRig.ControlRigComponent:SetObjectBinding ``

## `` ControlRigComponent:Update ``

Обновляет каркас и задаёт его такты.

Результат — `` void ``.

Категория — ControlRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DeltaTime `` | `` float `` | — | `` 0.000000 `` |

`` /Script/ControlRig.ControlRigComponent:Update ``

## `` ControlRigComponentDelegate__DelegateSignature ``

Bindable event for external objects to hook into ControlRig-level execution

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` UControlRigComponent* `` | — | — |

`` /Script/ControlRig.ControlRigComponentDelegate__DelegateSignature ``

## `` ControlRigControlActor:Clear ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Control Actor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ControlRig.ControlRigControlActor:Clear ``

## `` ControlRigControlActor:Refresh ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Control Actor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ControlRig.ControlRigControlActor:Refresh ``

## `` ControlRigControlActor:ResetControlActor ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Control Actor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ControlRig.ControlRigControlActor:ResetControlActor ``

## `` ControlRigLayerInstance:GetSourceAnimInstance ``

В метаданных движка назначение этой функции не описано.

Результат — `` UAnimInstance* ``.

Категория — Animation|ControlRigLayer.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/ControlRig.ControlRigLayerInstance:GetSourceAnimInstance ``

## `` ControlRigPoseAsset:DoesMirrorMatch ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Pose.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | out, reference, const | — |

`` /Script/ControlRig.ControlRigPoseAsset:DoesMirrorMatch ``

## `` ControlRigPoseAsset:GetControlNames ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FName> ``.

Категория — Pose.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ControlRigPoseAsset:GetControlNames ``

## `` ControlRigPoseAsset:GetCurrentPose ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Pose.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControlRig `` | `` UControlRig* `` | — | — |
| `` OutPose `` | `` FControlRigControlPose `` | out | — |

`` /Script/ControlRig.ControlRigPoseAsset:GetCurrentPose ``

## `` ControlRigPoseAsset:PastePose ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Pose.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControlRig `` | `` UControlRig* `` | — | — |
| `` bDoKey `` | `` bool `` | — | `` false `` |
| `` bDoMirror `` | `` bool `` | — | `` false `` |
| `` bDoAdditive `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.ControlRigPoseAsset:PastePose ``

## `` ControlRigPoseAsset:ReplaceControlName ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Pose.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CurrentName `` | `` FName `` | out, reference, const | — |
| `` NewName `` | `` FName `` | out, reference, const | — |

`` /Script/ControlRig.ControlRigPoseAsset:ReplaceControlName ``

## `` ControlRigPoseAsset:SavePose ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Pose.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControlRig `` | `` UControlRig* `` | — | — |
| `` bUseAll `` | `` bool `` | — | — |
| `` bSaveValues `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ControlRigPoseAsset:SavePose ``

## `` ControlRigPoseAsset:SelectControls ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Pose.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControlRig `` | `` UControlRig* `` | — | — |
| `` bDoMirror `` | `` bool `` | — | `` false `` |
| `` bClearSelection `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ControlRigPoseAsset:SelectControls ``

## `` ControlRigPoseAsset:SetUpMirrorMatchTable ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Pose.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControlRig `` | `` UControlRig* `` | — | — |

`` /Script/ControlRig.ControlRigPoseAsset:SetUpMirrorMatchTable ``

## `` ControlRigReplay:CreateNewAsset ``

В метаданных движка назначение этой функции не описано.

Результат — `` UControlRigReplay* ``.

Категория — ControlRigReplay.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDesiredPackagePath `` | `` FString `` | — | — |
| `` InBlueprintPathName `` | `` FString `` | — | — |
| `` InAssetClass `` | `` UClass* `` | — | — |

`` /Script/ControlRig.ControlRigReplay:CreateNewAsset ``

## `` ControlRigReplay:GetPlaybackMode ``

В метаданных движка назначение этой функции не описано.

Результат — `` EControlRigReplayPlaybackMode ``.

Категория — ControlRigReplay.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ControlRigReplay:GetPlaybackMode ``

## `` ControlRigReplay:GetTimeRange ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector2D ``.

Категория — ControlRigReplay.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ControlRigReplay:GetTimeRange ``

## `` ControlRigReplay:IsPaused ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — ControlRigReplay.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ControlRigReplay:IsPaused ``

## `` ControlRigReplay:IsRecording ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — ControlRigReplay.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ControlRigReplay:IsRecording ``

## `` ControlRigReplay:IsReplaying ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — ControlRigReplay.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ControlRigReplay:IsReplaying ``

## `` ControlRigReplay:PauseReplay ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — ControlRigReplay.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ControlRig.ControlRigReplay:PauseReplay ``

## `` ControlRigReplay:SetPlaybackMode ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ControlRigReplay.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMode `` | `` EControlRigReplayPlaybackMode `` | — | — |

`` /Script/ControlRig.ControlRigReplay:SetPlaybackMode ``

## `` ControlRigReplay:StartRecording ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — ControlRigReplay.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControlRig `` | `` UControlRig* `` | — | — |

`` /Script/ControlRig.ControlRigReplay:StartRecording ``

## `` ControlRigReplay:StartReplay ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — ControlRigReplay.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControlRig `` | `` UControlRig* `` | — | — |
| `` InMode `` | `` EControlRigReplayPlaybackMode `` | — | `` ReplayInputs `` |

`` /Script/ControlRig.ControlRigReplay:StartReplay ``

## `` ControlRigReplay:StopRecording ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — ControlRigReplay.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ControlRig.ControlRigReplay:StopRecording ``

## `` ControlRigReplay:StopReplay ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — ControlRigReplay.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ControlRig.ControlRigReplay:StopReplay ``

## `` ControlRigShapeActor:GetGlobalTransform ``

В метаданных движка назначение этой функции не описано.

Результат — `` FTransform ``.

Категория — ControlRig|Shape.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ControlRigShapeActor:GetGlobalTransform ``

## `` ControlRigShapeActor:IsEnabled ``

Получить значение, указывающее, включён элемент управления или выключен

Результат — `` bool ``.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ControlRigShapeActor:IsEnabled ``

## `` ControlRigShapeActor:IsHovered ``

Получить информацию о том, наведён ли курсор на этот элемент управления

Результат — `` bool ``.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ControlRigShapeActor:IsHovered ``

## `` ControlRigShapeActor:IsSelectedInEditor ``

Получить значение, указывающее, выбран элемент управления или его выбор отменён

Результат — `` bool ``.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ControlRigShapeActor:IsSelectedInEditor ``

## `` ControlRigShapeActor:OnEnabledChanged ``

Событие, вызываемое при изменении статуса активности этого элемента управления

Результат — `` void ``.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIsEnabled `` | `` bool `` | — | — |

`` /Script/ControlRig.ControlRigShapeActor:OnEnabledChanged ``

## `` ControlRigShapeActor:OnHoveredChanged ``

Событие, вызываемое при изменении статуса наведения курсора на этот элемент управления

Результат — `` void ``.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIsSelected `` | `` bool `` | — | — |

`` /Script/ControlRig.ControlRigShapeActor:OnHoveredChanged ``

## `` ControlRigShapeActor:OnManipulatingChanged ``

Событие, вызываемое при изменении статуса манипуляции этим элементом управления

Результат — `` void ``.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIsManipulating `` | `` bool `` | — | — |

`` /Script/ControlRig.ControlRigShapeActor:OnManipulatingChanged ``

## `` ControlRigShapeActor:OnSelectionChanged ``

Событие, вызываемое при изменении статуса выбора этого элемента управления

Результат — `` void ``.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIsSelected `` | `` bool `` | — | — |

`` /Script/ControlRig.ControlRigShapeActor:OnSelectionChanged ``

## `` ControlRigShapeActor:OnTransformChanged ``

Событие, вызываемое при изменении преобразования этого элемента управления

Результат — `` void ``.

Флаги — RequiredAPI, Event, Public, HasOutParms, HasDefaults, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewTransform `` | `` FTransform `` | out, reference, const | — |

`` /Script/ControlRig.ControlRigShapeActor:OnTransformChanged ``

## `` ControlRigShapeActor:SetEnabled ``

Включить/отключить элемент управления

Результат — `` void ``.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInEnabled `` | `` bool `` | — | — |

`` /Script/ControlRig.ControlRigShapeActor:SetEnabled ``

## `` ControlRigShapeActor:SetGlobalTransform ``

возвращает преобразование корневого компонента на основе привязки
при отсутствии привязки основывается на 0

Результат — `` void ``.

Категория — ControlRig|Shape.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTransform `` | `` FTransform `` | out, reference, const | — |

`` /Script/ControlRig.ControlRigShapeActor:SetGlobalTransform ``

## `` ControlRigShapeActor:SetHovered ``

Задать элемент управления для наведения

Результат — `` void ``.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInHovered `` | `` bool `` | — | — |

`` /Script/ControlRig.ControlRigShapeActor:SetHovered ``

## `` ControlRigShapeActor:SetSelectable ``

Выбрать элемент управления / снять с него выбор

Результат — `` void ``.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInSelectable `` | `` bool `` | — | — |

`` /Script/ControlRig.ControlRigShapeActor:SetSelectable ``

## `` ControlRigShapeActor:SetSelected ``

Выбрать элемент управления / снять с него выбор

Результат — `` void ``.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInSelected `` | `` bool `` | — | — |

`` /Script/ControlRig.ControlRigShapeActor:SetSelected ``

## `` ControlRigShapeLibraryLink:GetShapeLibrary ``

В метаданных движка назначение этой функции не описано.

Результат — `` TSoftObjectPtr<UControlRigShapeLibrary> ``.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ControlRigShapeLibraryLink:GetShapeLibrary ``

## `` ControlRigShapeLibraryLink:SetShapeLibrary ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InShapeLibrary `` | `` TSoftObjectPtr<UControlRigShapeLibrary> `` | — | — |

`` /Script/ControlRig.ControlRigShapeLibraryLink:SetShapeLibrary ``

## `` ControlRigTestData:GetFrameIndexForTime ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — ControlRigTestData.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSeconds `` | `` double `` | — | — |
| `` bInput `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.ControlRigTestData:GetFrameIndexForTime ``

## `` ControlRigTransformWorkflowOptions:ProvideWorkflows ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FRigVMUserWorkflow> ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSubject `` | `` UObject* `` | const | — |

`` /Script/ControlRig.ControlRigTransformWorkflowOptions:ProvideWorkflows ``

## `` ControlRigWorkflowOptions:EnsureAtLeastOneRigElementSelected ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Options.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ControlRigWorkflowOptions:EnsureAtLeastOneRigElementSelected ``

## `` ModularRig:ExecuteEventOnAllModules ``

@param InEvent Название запускаемого события
@return Возвращает пути ко всем модулям, успешно запустившим событие

Результат — `` TArray<FName> ``.

Категория — ModularRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InEvent `` | `` FName `` | — | — |

`` /Script/ControlRig.ModularRig:ExecuteEventOnAllModules ``

## `` ModularRig:ExecuteEventOnModuleByNameForBP ``

@param InEvent Название запускаемого события
@param InModuleName Название модуля, на котором запускается событие
@return Возвращает true, если событие успешно запущено

Результат — `` bool ``.

Категория — ModularRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InEvent `` | `` FName `` | — | — |
| `` InModuleName `` | `` FName `` | — | — |

`` /Script/ControlRig.ModularRig:ExecuteEventOnModuleByNameForBP ``

## `` ModularRig:ExecuteEventOnModuleForBP ``

@param InEvent Название запускаемого события
@param InModulePath Название модуля, на котором запускается событие
@return Возвращает true, если событие успешно запущено

Результат — `` bool ``.

Категория — ModularRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InEvent `` | `` FName `` | — | — |
| `` InModulePath `` | `` FString `` | — | — |

`` /Script/ControlRig.ModularRig:ExecuteEventOnModuleForBP ``

## `` ModularRig:GetEventsForAllModules ``

@return Возвращает все события, поддерживаемые модулями в этой модульной оснастке

Результат — `` TArray<FName> ``.

Категория — ModularRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ModularRig:GetEventsForAllModules ``

## `` ModularRig:GetEventsForModule ``

@param InModulePath Путь к модулю, для которого будут получены события
@return Возвращает названия всех событий, поддерживаемых для пути к данному модулю

Результат — `` TArray<FName> ``.

Категория — ModularRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModulePath `` | `` FString `` | — | — |

`` /Script/ControlRig.ModularRig:GetEventsForModule ``

## `` ModularRig:GetEventsForModuleByName ``

@param InModuleName Название модуля, для которого нужно получить события
@return Возвращает названия всех поддерживаемых событий для указанного названия модуля

Результат — `` TArray<FName> ``.

Категория — ModularRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModuleName `` | `` FName `` | — | — |

`` /Script/ControlRig.ModularRig:GetEventsForModuleByName ``

## `` ModularRig:GetModuleNames ``

@return Возвращает пути ко всем модулям в этом каркасе

Результат — `` TArray<FName> ``.

Категория — ModularRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ModularRig:GetModuleNames ``

## `` ModularRig:GetModulePaths ``

@return Возвращает пути ко всем модулям в этой оснастке

Результат — `` TArray<FString> ``.

Категория — ModularRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ModularRig:GetModulePaths ``

## `` ModularRig:GetModuleRig ``

@param InModulePath Путь к модулю, для которого извлекается каркас
@return Возвращает экземпляр каркаса для указанного названия модуля

Результат — `` UControlRig* ``.

Категория — ModularRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModulePath `` | `` FString `` | — | — |

`` /Script/ControlRig.ModularRig:GetModuleRig ``

## `` ModularRig:GetModuleRigByName ``

@param InModuleName Название модуля, для которого извлекается каркас
@return Возвращает экземпляр каркаса для указанного названия модуля

Результат — `` UControlRig* ``.

Категория — ModularRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModuleName `` | `` FName `` | — | — |

`` /Script/ControlRig.ModularRig:GetModuleRigByName ``

## `` ModularRig:GetParentModuleNameForBP ``

@param InModuleName Название модуля, для которого нужно получить название родительского модуля
@return Возвращает родительское название для указанного названия модуля (или пустую строку)

Результат — `` FName ``.

Категория — ModularRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModuleName `` | `` FName `` | — | — |

`` /Script/ControlRig.ModularRig:GetParentModuleNameForBP ``

## `` ModularRig:GetParentPathForBP ``

@param InModulePath Путь к модулю, для которого будет получен путь к родительскому элементу
@return Возвращает путь к родительскому элементу пути к данному модулю (или пустую строку)

Результат — `` FString ``.

Категория — ModularRig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModulePath `` | `` FString `` | — | — |

`` /Script/ControlRig.ModularRig:GetParentPathForBP ``

## `` ModularRigController:AddModule ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — Control Rig | Modules.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModuleName `` | `` FName `` | out, reference, const | — |
| `` InClass `` | `` TSubclassOf<UControlRig> `` | — | — |
| `` InParentModuleName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ModularRigController:AddModule ``

## `` ModularRigController:AddTargetToArrayConnector ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Control Rig | Modules.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InConnectorKey `` | `` FRigElementKey `` | out, reference, const | — |
| `` InTargetKey `` | `` FRigElementKey `` | out, reference, const | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |
| `` bAutoResolveOtherConnectors `` | `` bool `` | — | `` true `` |
| `` bCheckValidConnection `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ModularRigController:AddTargetToArrayConnector ``

## `` ModularRigController:AutoConnectModules ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Control Rig | Modules.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModuleNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` bReplaceExistingConnections `` | `` bool `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ModularRigController:AutoConnectModules ``

## `` ModularRigController:AutoConnectSecondaryConnectors ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Control Rig | Modules.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InConnectorKeys `` | `` TArray<FRigElementKey> `` | out, reference, const | — |
| `` bReplaceExistingConnections `` | `` bool `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ModularRigController:AutoConnectSecondaryConnectors ``

## `` ModularRigController:BindModuleVariable ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — ControlRig | Modules.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModuleName `` | `` FName `` | out, reference, const | — |
| `` InVariableName `` | `` FName `` | out, reference, const | — |
| `` InSourcePath `` | `` FString `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ModularRigController:BindModuleVariable ``

## `` ModularRigController:CanConnectConnectorToElement ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Control Rig | Modules.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InConnectorKey `` | `` FRigElementKey `` | out, reference, const | — |
| `` InTargetKey `` | `` FRigElementKey `` | out, reference, const | — |
| `` OutErrorMessage `` | `` FText `` | out | — |

`` /Script/ControlRig.ModularRigController:CanConnectConnectorToElement ``

## `` ModularRigController:CanConnectConnectorToElements ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Control Rig | Modules.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InConnectorKey `` | `` FRigElementKey `` | out, reference, const | — |
| `` InTargetKeys `` | `` TArray<FRigElementKey> `` | out, reference, const | — |
| `` OutErrorMessage `` | `` FText `` | out | — |

`` /Script/ControlRig.ModularRigController:CanConnectConnectorToElements ``

## `` ModularRigController:ConnectConnectorToElement ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Control Rig | Modules.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InConnectorKey `` | `` FRigElementKey `` | out, reference, const | — |
| `` InTargetKey `` | `` FRigElementKey `` | out, reference, const | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |
| `` bAutoResolveOtherConnectors `` | `` bool `` | — | `` true `` |
| `` bCheckValidConnection `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ModularRigController:ConnectConnectorToElement ``

## `` ModularRigController:ConnectConnectorToElements ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Control Rig | Modules.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InConnectorKey `` | `` FRigElementKey `` | out, reference, const | — |
| `` InTargetKeys `` | `` TArray<FRigElementKey> `` | out, reference, const | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |
| `` bAutoResolveOtherConnectors `` | `` bool `` | — | `` true `` |
| `` bCheckValidConnection `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ModularRigController:ConnectConnectorToElements ``

## `` ModularRigController:DeleteModule ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — ControlRig | Modules.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModuleName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ModularRigController:DeleteModule ``

## `` ModularRigController:DeselectModule ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — ControlRig | Modules.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModuleName `` | `` FName `` | out, reference, const | — |

`` /Script/ControlRig.ModularRigController:DeselectModule ``

## `` ModularRigController:DisconnectConnector ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Control Rig | Modules.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InConnectorKey `` | `` FRigElementKey `` | out, reference, const | — |
| `` bDisconnectSubModules `` | `` bool `` | — | `` false `` |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ModularRigController:DisconnectConnector ``

## `` ModularRigController:DisconnectCyclicConnectors ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FRigElementKey> ``.

Категория — Control Rig | Modules.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ModularRigController:DisconnectCyclicConnectors ``

## `` ModularRigController:ExportModuleSettingsToString ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — ControlRig | Modules.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModuleNames `` | `` TArray<FName> `` | — | — |

`` /Script/ControlRig.ModularRigController:ExportModuleSettingsToString ``

## `` ModularRigController:GetAllModules ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FName> ``.

Категория — ControlRig | Modules.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ModularRigController:GetAllModules ``

## `` ModularRigController:GetConnectorsForModule ``

@param InModuleName Название модуля, для которого нужно получить ссылку
@return Возвращает все соединители, связанные с указанным названием модуля

Результат — `` TArray<FRigElementKey> ``.

Категория — ControlRig | Modules.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModuleName `` | `` FName `` | — | — |

`` /Script/ControlRig.ModularRigController:GetConnectorsForModule ``

## `` ModularRigController:GetModuleReference ``

@param InModuleName Название модуля, для которого нужно получить ссылку
@return Возвращает модуль для указанного названия

Результат — `` FRigModuleReference ``.

Категория — ControlRig | Modules.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModuleName `` | `` FName `` | — | — |

`` /Script/ControlRig.ModularRigController:GetModuleReference ``

## `` ModularRigController:GetSelectedModules ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FName> ``.

Категория — ControlRig | Modules.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.ModularRigController:GetSelectedModules ``

## `` ModularRigController:ImportModuleSettingsFromString ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — ControlRig | Modules.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InContent `` | `` FString `` | — | — |
| `` InOptionalModuleNames `` | `` TArray<FName> `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ModularRigController:ImportModuleSettingsFromString ``

## `` ModularRigController:MirrorModule ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — ControlRig | Modules.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModuleName `` | `` FName `` | out, reference, const | — |
| `` InSettings `` | `` FRigVMMirrorSettings `` | out, reference, const | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ModularRigController:MirrorModule ``

## `` ModularRigController:RenameModule ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — ControlRig | Modules.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModuleName `` | `` FName `` | out, reference, const | — |
| `` InNewName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ModularRigController:RenameModule ``

## `` ModularRigController:ReorderModule ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — ControlRig | Modules.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModuleName `` | `` FName `` | out, reference, const | — |
| `` InModuleIndex `` | `` int32 `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ModularRigController:ReorderModule ``

## `` ModularRigController:ReparentModule ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — ControlRig | Modules.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModuleName `` | `` FName `` | out, reference, const | — |
| `` InNewParentModuleName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ModularRigController:ReparentModule ``

## `` ModularRigController:ResetConfigValueInModule ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Control Rig | Modules.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModuleName `` | `` FName `` | out, reference, const | — |
| `` InPath `` | `` FString `` | — | — |
| `` bClearOverride `` | `` bool `` | — | `` true `` |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ModularRigController:ResetConfigValueInModule ``

## `` ModularRigController:SelectModule ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — ControlRig | Modules.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModuleName `` | `` FName `` | out, reference, const | — |
| `` InSelected `` | `` bool `` | const | `` true `` |

`` /Script/ControlRig.ModularRigController:SelectModule ``

## `` ModularRigController:SetConfigValueInModule ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Control Rig | Modules.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModuleName `` | `` FName `` | out, reference, const | — |
| `` InVariableName `` | `` FName `` | out, reference, const | — |
| `` InValue `` | `` FString `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ModularRigController:SetConfigValueInModule ``

## `` ModularRigController:SetModuleSelection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — ControlRig | Modules.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModuleNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/ControlRig.ModularRigController:SetModuleSelection ``

## `` ModularRigController:SwapModuleClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — ControlRig | Modules.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModuleName `` | `` FName `` | out, reference, const | — |
| `` InNewClass `` | `` TSubclassOf<UControlRig> `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ModularRigController:SwapModuleClass ``

## `` ModularRigController:SwapModuleSource ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — ControlRig | Modules.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModuleName `` | `` FName `` | out, reference, const | — |
| `` InNewSource `` | `` FControlRigAssetStrongReference `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ModularRigController:SwapModuleSource ``

## `` ModularRigController:SwapModulesOfClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — ControlRig | Modules.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOldClass `` | `` TSubclassOf<UControlRig> `` | — | — |
| `` InNewClass `` | `` TSubclassOf<UControlRig> `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ModularRigController:SwapModulesOfClass ``

## `` ModularRigController:SwapModulesWithSource ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — ControlRig | Modules.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOldClass `` | `` FControlRigAssetStrongReference `` | — | — |
| `` InNewClass `` | `` FControlRigAssetStrongReference `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ModularRigController:SwapModulesWithSource ``

## `` ModularRigController:UnBindModuleVariable ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — ControlRig | Modules.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InModuleName `` | `` FName `` | out, reference, const | — |
| `` InVariableName `` | `` FName `` | out, reference, const | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.ModularRigController:UnBindModuleVariable ``

## `` RigHierarchy:Contains_ForBlueprint ``

Возвращает true, если указан допустимый ключ элемента
@param InKey Проверяемый индекс
@return Возвращает true, если указан допустимый ключ элемента

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:Contains_ForBlueprint ``

## `` RigHierarchy:CopyHierarchy ``

Копирует содержимое иерархии сюда

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InHierarchy `` | `` URigHierarchy* `` | — | — |

`` /Script/ControlRig.RigHierarchy:CopyHierarchy ``

## `` RigHierarchy:CopyPose ``

Копирует содержимое иерархии сюда

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InHierarchy `` | `` URigHierarchy* `` | — | — |
| `` bCurrent `` | `` bool `` | — | — |
| `` bInitial `` | `` bool `` | — | — |
| `` bWeights `` | `` bool `` | — | — |
| `` bMatchPoseInGlobalIfNeeded `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:CopyPose ``

## `` RigHierarchy:FindBone_ForBlueprintOnly ``

Возвращает элемент кости по заданному ключу, только в целях сценариев, для использования cpp применять Find<FRigBoneElement>()
@param InKey Ключ элемента кости, который требуется получить.

Результат — `` FRigBoneElement ``.

Категория — URigHierarchy.

Флаги — Final, Native, Private, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | out, reference, const | — |

`` /Script/ControlRig.RigHierarchy:FindBone_ForBlueprintOnly ``

## `` RigHierarchy:FindControl_ForBlueprintOnly ``

Возвращает элемент управления по заданному ключу, только в целях сценариев, для использования cpp применять Find<FRigControlElement>()
@param InKey Ключ элемента управления, который требуется получить.

Результат — `` FRigControlElement ``.

Категория — URigHierarchy.

Флаги — Final, Native, Private, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | out, reference, const | — |

`` /Script/ControlRig.RigHierarchy:FindControl_ForBlueprintOnly ``

## `` RigHierarchy:FindNull_ForBlueprintOnly ``

Возвращает нулевой элемент по заданному ключу, только в целях сценариев, для использования cpp применять Find<FRigControlElement>()
@param InKey Ключ нулевого элемента, который требуется получить.

Результат — `` FRigNullElement ``.

Категория — URigHierarchy.

Флаги — Final, Native, Private, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | out, reference, const | — |

`` /Script/ControlRig.RigHierarchy:FindNull_ForBlueprintOnly ``

## `` RigHierarchy:GetAllComponentKeys ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FRigComponentKey> ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.RigHierarchy:GetAllComponentKeys ``

## `` RigHierarchy:GetAllKeys_ForBlueprint ``

Возвращает ключи всех элементов этой иерархии
@param bTraverse Если true, ключи возвращаются в порядке глубины первой касательной
@return Возвращает ключи всех элементов

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bTraverse `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.RigHierarchy:GetAllKeys_ForBlueprint ``

## `` RigHierarchy:GetBoneKeys ``

Возвращает все элементы кости
@param bTraverse Возвращает элементы в порядке глубины первой касательной

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bTraverse `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.RigHierarchy:GetBoneKeys ``

## `` RigHierarchy:GetBoneType_ForBlueprintOnly ``

Возвращает тип кости для кости, определяемой ключом.
@param InKey Ключ элемента кости
@return Возвращает ERigBoneType или ERigBoneType::User, если ключ имеет недопустимое значение

Результат — `` ERigBoneType ``.

Категория — URigHierarchy.

Флаги — Final, Native, Private, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | out, reference, const | — |

`` /Script/ControlRig.RigHierarchy:GetBoneType_ForBlueprintOnly ``

## `` RigHierarchy:GetBoolArrayMetadata ``

Запрашивает и возвращает значение метаданных массива логических значений
@param InItem Ключ элемента для возврата метаданных
@param InMetadataName Название метаданных для запроса

Результат — `` TArray<bool> ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetBoolArrayMetadata ``

## `` RigHierarchy:GetBoolMetadata ``

Запрашивает и возвращает значение метаданных массива логических значений
@param InItem Ключ элемента для возврата метаданных
@param InMetadataName Название метаданных для запроса
@param DefaultValue Значение по умолчанию, к которому нужно вернуться

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` bool `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetBoolMetadata ``

## `` RigHierarchy:GetChildren ``

Возвращает дочерние элементы заданного ключа элемента
@param InKey Ключ элемента, для которого нужно получить дочерние элементы
@param bRecursive Если true, возвращаются также элементы на более низких уровнях иерархии
@return Возвращает дочерние элементы

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` bRecursive `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:GetChildren ``

## `` RigHierarchy:GetComponentContent ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElement `` | `` FRigElementKey `` | — | — |
| `` InComponentIndex `` | `` int32 `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetComponentContent ``

## `` RigHierarchy:GetComponentKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRigComponentKey ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElement `` | `` FRigElementKey `` | — | — |
| `` InComponentIndex `` | `` int32 `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetComponentKey ``

## `` RigHierarchy:GetComponentKeys ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FRigComponentKey> ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElement `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetComponentKeys ``

## `` RigHierarchy:GetComponentName ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElement `` | `` FRigElementKey `` | — | — |
| `` InComponentIndex `` | `` int32 `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetComponentName ``

## `` RigHierarchy:GetComponentType ``

В метаданных движка назначение этой функции не описано.

Результат — `` UScriptStruct* ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElement `` | `` FRigElementKey `` | — | — |
| `` InComponentIndex `` | `` int32 `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetComponentType ``

## `` RigHierarchy:GetConnectorKeys ``

Возвращает все элементы соединителя
@param bTraverse Возвращает элементы в порядке глубины первого обхода

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bTraverse `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.RigHierarchy:GetConnectorKeys ``

## `` RigHierarchy:GetConnectorStates ``

Возвращает состояние всех коннекторов

Результат — `` TArray<FRigConnectorState> ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.RigHierarchy:GetConnectorStates ``

## `` RigHierarchy:GetControlKeys ``

Возвращает все элементы управления
@param bTraverse Возвращает элементы в порядке глубины первой касательной

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bTraverse `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.RigHierarchy:GetControlKeys ``

## `` RigHierarchy:GetControlPreferredEulerAngles ``

Возвращает предпочитаемые углы Эйлера для элемента управления (вращение локального преобразования)
@param InKey Ключ элемента для получения текущего значения
@param InRotationOrder Порядок вращения, используемый при получении углов Эйлера
@param bInitial Если true, возвращаются предпочитаемые углы Эйлера для первоначального или, в противном случае, текущего преобразования
@return Возвращает текущие предпочитаемые углы Эйлера

Результат — `` FVector ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` InRotationOrder `` | `` EEulerRotationOrder `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:GetControlPreferredEulerAngles ``

## `` RigHierarchy:GetControlPreferredEulerAnglesByIndex ``

Возвращает предпочитаемые углы Эйлера для элемента управления (вращение локального преобразования)
@param InElementIndex Индекс элемента для поиска
@param InRotationOrder Порядок вращения, используемый при получении углов Эйлера
@param bInitial Если true, возвращаются предпочитаемые углы Эйлера для первоначального или, в противном случае, текущего преобразования
@return Возвращает текущие предпочитаемые углы Эйлера

Результат — `` FVector ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |
| `` InRotationOrder `` | `` EEulerRotationOrder `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:GetControlPreferredEulerAnglesByIndex ``

## `` RigHierarchy:GetControlPreferredEulerRotationOrder ``

Возвращает предпочитаемый порядок вращения Эйлера для элемента управления
@param InKey Ключ элемента для получения текущего значения
@param bFromSettings Если true, поиск порядка вращения будет выполняться в настройках элемента управления, в противном случае будет браться текущее установленное значение анимации
@return Возвращает текущий предпочитаемый порядок вращения Эйлера

Результат — `` EEulerRotationOrder ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` bFromSettings `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.RigHierarchy:GetControlPreferredEulerRotationOrder ``

## `` RigHierarchy:GetControlPreferredEulerRotationOrderByIndex ``

Возвращает предпочитаемый порядок вращения Эйлера для элемента управления
@param InElementIndex Индекс элемента для поиска
@param bFromSettings Если true, поиск порядка вращения будет выполняться в настройках элемента управления, в противном случае будет браться текущее установленное значение анимации
@return Возвращает текущий предпочитаемый порядок вращения Эйлера

Результат — `` EEulerRotationOrder ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |
| `` bFromSettings `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.RigHierarchy:GetControlPreferredEulerRotationOrderByIndex ``

## `` RigHierarchy:GetControlPreferredRotator ``

Возвращает предпочитаемый для элемента управления вращатель (локальный вращатель для преобразования)
@param InKey Ключ элемента для получения текущего значения
@param bInitial Если true, вернётся предпочитаемый вращатель для первоначального или, в противном случае, текущего преобразования
@return Возвращает текущий предпочитаемый вращатель

Результат — `` FRotator ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:GetControlPreferredRotator ``

## `` RigHierarchy:GetControlPreferredRotatorByIndex ``

Возвращает предпочитаемый для элемента управления вращатель (локальный вращатель для трансформации)
@param InElementIndex Подсматриваемый индекс элемента
@param bInitial Если значение — true, предпочитаемый вращатель для первоначального или, в ином случае, текущего преобразования
@return Возвращает текущий предпочитаемый вращатель

Результат — `` FRotator ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:GetControlPreferredRotatorByIndex ``

## `` RigHierarchy:GetControlSettings_ForBlueprintOnly ``

Возвращает настройки для элемента управления, определяемого ключом.
@param InKey Ключ элемента управления
@return Возвращает FRigControlSettings или значение, созданное по умолчанию, если ключ имеет недопустимое значение

Результат — `` FRigControlSettings ``.

Категория — URigHierarchy.

Флаги — Final, Native, Private, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | out, reference, const | — |

`` /Script/ControlRig.RigHierarchy:GetControlSettings_ForBlueprintOnly ``

## `` RigHierarchy:GetControlValue ``

Возвращает текущее значение элемента управления по его ключу
@param InKey Ключ элемента, для которого будет получено текущее значение
@param InValueType Тип возвращаемого значения
@return Возвращает текущее значение элемента управления

Результат — `` FRigControlValue ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` InValueType `` | `` ERigControlValueType `` | — | `` Current `` |

`` /Script/ControlRig.RigHierarchy:GetControlValue ``

## `` RigHierarchy:GetControlValueByIndex ``

Возвращает текущее значение элемента управления по его индексу
@param InElementIndex Индекс элемента, для которого будет получено текущее значение
@param InValueType Тип возвращаемого значения
@return Возвращает текущее значение элемента управления

Результат — `` FRigControlValue ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |
| `` InValueType `` | `` ERigControlValueType `` | — | `` Current `` |

`` /Script/ControlRig.RigHierarchy:GetControlValueByIndex ``

## `` RigHierarchy:GetController ``

Возвращает контроллер для этой иерархии.
Примечание. Если контроллер недоступен, вернётся значение nullptr,
даже если параметр bCreateIfNeeded установлен в true. Доступность контроллера
можно проверить методом IsControllerAvailable().
@param bCreateIfNeeded При необходимости создаёт контроллер
@return Возвращает контроллер для этой иерархии

Результат — `` URigHierarchyController* ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bCreateIfNeeded `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.RigHierarchy:GetController ``

## `` RigHierarchy:GetCurveKeys ``

Возвращает все элементы кривой

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.RigHierarchy:GetCurveKeys ``

## `` RigHierarchy:GetCurveValue ``

Возвращает значение кривой по её ключу
@param InKey Ключ элемента, для которого будет получено значение
@return Возвращает значение кривой

Результат — `` float ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetCurveValue ``

## `` RigHierarchy:GetCurveValueByIndex ``

Возвращает значение кривой по её индексу
@param InElementIndex Индекс элемента, для которого будет получено значение
@return Возвращает значение кривой

Результат — `` float ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetCurveValueByIndex ``

## `` RigHierarchy:GetDefaultParent ``

Возвращает родительские элементы заданного ключа дочернего элемента
@param InKey Ключ элемента, для которого нужно получить родительской элемент
@return Возвращает ключ родительского элемента по умолчанию

Результат — `` FRigElementKey ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetDefaultParent ``

## `` RigHierarchy:GetEulerTransformFromControlValue ``

Возвращает содержащееся значение FEulerTransform от значения Регулятора каркаса
@param InValue Значения управления каркасом, из которого выполняется преобразование
@return Возвращает преобразованное значение FEulerTransform

Результат — `` FEulerTransform ``.

Категория — URigHierarchy.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` FRigControlValue `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetEulerTransformFromControlValue ``

## `` RigHierarchy:GetFirstParent ``

Возвращает первый родительский элемент заданного ключа элемента
@param InKey Ключ элемента, для которого нужно получить родительский элемент
@return Возвращает первый родительский элемент

Результат — `` FRigElementKey ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetFirstParent ``

## `` RigHierarchy:GetFloatArrayMetadata ``

Запрашивает и возвращает значение метаданных массива значений с плавающей запятой
@param InItem Ключ элемента для возврата метаданных
@param InMetadataName Название метаданных для запроса

Результат — `` TArray<float> ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetFloatArrayMetadata ``

## `` RigHierarchy:GetFloatFromControlValue ``

Возвращает содержащееся значение с плавающей запятой FEulerTransform от значения Регулятора каркаса
@param InValue Значения Регулятора каркаса, из которого выполняется преобразование
@return Возвращает преобразованное значение FEulerTransform

Результат — `` float ``.

Категория — URigHierarchy.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` FRigControlValue `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetFloatFromControlValue ``

## `` RigHierarchy:GetFloatMetadata ``

Запрашивает и возвращает значение метаданных массива значений с плавающей запятой
@param InItem Ключ элемента для возврата метаданных
@param InMetadataName Название метаданных для запроса
@param DefaultValue Значение по умолчанию, к которому нужно вернуться

Результат — `` float ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` float `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetFloatMetadata ``

## `` RigHierarchy:GetGlobalControlOffsetTransform ``

Возвращает глобальное преобразование смещения для данного элемента управления.
@param InKey Ключ элемента управления, для которого нужно получить преобразование
@param bInitial Если true, будет использоваться начальное преобразование
@return Возвращает глобальное преобразование смещения

Результат — `` FTransform ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:GetGlobalControlOffsetTransform ``

## `` RigHierarchy:GetGlobalControlOffsetTransformByIndex ``

Возвращает глобальное преобразование смещения для заданного элемента управления.
@param InElementIndex Индекс элемента управления, для которого необходимо получить преобразование
@param bInitial Если true, будет использоваться начальное преобразование
@return Глобальное преобразование смещения

Результат — `` FTransform ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:GetGlobalControlOffsetTransformByIndex ``

## `` RigHierarchy:GetGlobalControlShapeTransform ``

Возвращает глобальное преобразование формы для данного элемента управления.
@param InKey Ключ элемента управления, для которого нужно получить преобразование
@param bInitial Если true, будет использоваться начальное преобразование
@return Возвращает глобальное преобразование формы

Результат — `` FTransform ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:GetGlobalControlShapeTransform ``

## `` RigHierarchy:GetGlobalControlShapeTransformByIndex ``

Возвращает глобальное преобразование формы для заданного элемента управления.
@param InElementIndex Индекс элемента управления, для которого необходимо получить преобразование
@param bInitial Если true, будет использоваться начальное преобразование
@return Глобальное преобразование формы

Результат — `` FTransform ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:GetGlobalControlShapeTransformByIndex ``

## `` RigHierarchy:GetGlobalTransform ``

Возвращает глобальное текущее или начальное значение заданного ключа.
Если ключ недействителен, будет возвращаться FTransform::Identity.
@param InKey Ключ, для которого необходимо получить преобразование
@param bInitial Если true, будет использоваться начальное преобразование
@return Возвращает глобальное текущее или начальное значение преобразования.

Результат — `` FTransform ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:GetGlobalTransform ``

## `` RigHierarchy:GetGlobalTransformByIndex ``

Возвращает глобальное текущее или начальное значение индекса элемента.
Если индекс недействителен, будет возвращаться FTransform::Identity.
@param InElementIndex Индекс, для которого необходимо получить преобразование
@param bInitial Если true, будет использоваться начальное преобразование
@return Глобальное текущее или начальное значение преобразования.

Результат — `` FTransform ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:GetGlobalTransformByIndex ``

## `` RigHierarchy:GetIndex_ForBlueprint ``

Возвращает индекс элемента по его ключу
@param InKey Ключ элемента, для которого будет получен индекс
@return Возвращает индекс элемента или INDEX_NONE

Результат — `` int32 ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetIndex_ForBlueprint ``

## `` RigHierarchy:GetInt32ArrayMetadata ``

Запрашивает и возвращает значение метаданных массива значений int32
@param InItem Ключ элемента для возврата метаданных
@param InMetadataName Название метаданных для запроса

Результат — `` TArray<int32> ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetInt32ArrayMetadata ``

## `` RigHierarchy:GetInt32Metadata ``

Запрашивает и возвращает значение метаданных массива значений int32
@param InItem Ключ элемента для возврата метаданных
@param InMetadataName Название метаданных для запроса
@param DefaultValue Значение по умолчанию, к которому нужно вернуться

Результат — `` int32 ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` int32 `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetInt32Metadata ``

## `` RigHierarchy:GetIntFromControlValue ``

Возвращает содержащееся значение int32 от значения Регулятора каркаса
@param InValue Значения Регулятора каркаса, из которого выполняется преобразование
@return Возвращает преобразованное значение int32

Результат — `` int32 ``.

Категория — URigHierarchy.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` FRigControlValue `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetIntFromControlValue ``

## `` RigHierarchy:GetKey ``

Возвращает ключ элемента по его индексу
@param InElementIndex Индекс элемента, для которого будет получен ключ
@return Возвращает ключ элемента по его индексу

Результат — `` FRigElementKey ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetKey ``

## `` RigHierarchy:GetKeys ``

Возвращает ключи массива индексов
@param InElementIndices Индексы для получения ключей
@return Возвращает ключи элементов по заданным индексам

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndices `` | `` TArray<int32> `` | const | — |

`` /Script/ControlRig.RigHierarchy:GetKeys ``

## `` RigHierarchy:GetLinearColorArrayMetadata ``

Запрашивает и возвращает значение метаданных массива значений FLinearColor
@param InItem Ключ элемента для возврата метаданных
@param InMetadataName Название метаданных для запроса

Результат — `` TArray<FLinearColor> ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetLinearColorArrayMetadata ``

## `` RigHierarchy:GetLinearColorMetadata ``

Запрашивает и возвращает значение метаданных массива значений FLinearColor
@param InItem Ключ элемента для возврата метаданных
@param InMetadataName Название метаданных для запроса
@param DefaultValue Значение по умолчанию, к которому нужно вернуться

Результат — `` FLinearColor ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` FLinearColor `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetLinearColorMetadata ``

## `` RigHierarchy:GetLocalControlShapeTransform ``

Возвращает преобразование локальной формы для данного элемента управления.
@param InKey Ключ элемента управления, для которого нужно получить преобразование
@param bInitial Если true, будет использоваться начальное преобразование
@return Возвращает локальное преобразование формы

Результат — `` FTransform ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:GetLocalControlShapeTransform ``

## `` RigHierarchy:GetLocalControlShapeTransformByIndex ``

Возвращает преобразование локальной формы для заданного элемента управления.
@param InElementIndex Индекс элемента управления, для которого необходимо получить преобразование
@param bInitial Если true, будет использоваться начальное преобразование
@return Локальное преобразование формы

Результат — `` FTransform ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:GetLocalControlShapeTransformByIndex ``

## `` RigHierarchy:GetLocalIndex_ForBlueprint ``

Возвращает индекс элемента по его ключу в родительском (или корневом) элементе по умолчанию
@param InKey Ключ элемента, для которого будет получен индекс
@return Возвращает индекс элемента или INDEX_NONE

Результат — `` int32 ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetLocalIndex_ForBlueprint ``

## `` RigHierarchy:GetLocalTransform ``

Возвращает локальное текущее или начальное значение заданного ключа.
Если ключ недействителен, будет возвращаться FTransform::Identity.
@param InKey Ключ, для которого необходимо получить преобразование
@param bInitial Если true, будет использоваться начальное преобразование
@return Возвращает локальное текущее или начальное значение преобразования.

Результат — `` FTransform ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:GetLocalTransform ``

## `` RigHierarchy:GetLocalTransformByIndex ``

Возвращает локальное текущее или начальное значение индекса элемента.
Если индекс недействителен, будет возвращаться FTransform::Identity.
@param InElementIndex Индекс, для которого необходимо получить преобразование
@param bInitial Если true, будет использоваться начальное преобразование
@return Локальное текущее или начальное значение преобразования.

Результат — `` FTransform ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:GetLocalTransformByIndex ``

## `` RigHierarchy:GetMetadataNames ``

Возвращает название метаданных по заданному элементу
@param InItem Ключ элемента, для которого возвращаются ключи метаданных

Результат — `` TArray<FName> ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetMetadataNames ``

## `` RigHierarchy:GetMetadataType ``

Возвращает тип метаданных по названию элемента, под которым они хранятся
@param InItem Ключ элемента для возврата типа метаданных
@param InMetadataName Название метаданных, тип которых нужно вернуть

Результат — `` ERigMetadataType ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetMetadataType ``

## `` RigHierarchy:GetModuleFName ``

Возвращает название модуля, которому принадлежит элемент (или NAME_None, если элемент не принадлежит ни одному модулю)
@return Возвращает название модуля, которому принадлежит элемент (или NAME_None)

Результат — `` FName ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetModuleFName ``

## `` RigHierarchy:GetModuleName ``

Возвращает название модуля, которому принадлежит элемент (или пустую строку, если элемент не принадлежит ни одному модулю)
@return Возвращает название модуля, которому принадлежит элемент (или пустую строку)

Результат — `` FString ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetModuleName ``

## `` RigHierarchy:GetModulePath ``

Возвращает путь к модулю, которому принадлежит элемент (или пустую строку, если элемент не принадлежит модулю)
@return Путь, которому принадлежит элемент (или пустую строку)

Результат — `` FString ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetModulePath ``

## `` RigHierarchy:GetModulePathFName ``

Возвращает путь к модулю, которому принадлежит элемент (или NAME_None, если элемент не принадлежит модулю)
@return Путь, которому принадлежит элемент (или NAME_None)

Результат — `` FName ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetModulePathFName ``

## `` RigHierarchy:GetModulePrefix ``

Возвращает префикс модуля, которому принадлежит элемент (или пустую строку, если элемент не принадлежит ни одному модулю)
@return Возвращает префикс модуля, которому принадлежит элемент (или пустую строку)

Результат — `` FString ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetModulePrefix ``

## `` RigHierarchy:GetNameArrayMetadata ``

Запрашивает и возвращает значение метаданных массива значений FName
@param InItem Ключ элемента для возврата метаданных
@param InMetadataName Название метаданных для запроса

Результат — `` TArray<FName> ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetNameArrayMetadata ``

## `` RigHierarchy:GetNameMetadata ``

Запрашивает и возвращает значение метаданных массива значений FName
@param InItem Ключ элемента для возврата метаданных
@param InMetadataName Название метаданных для запроса
@param DefaultValue Значение по умолчанию, к которому нужно вернуться

Результат — `` FName ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` FName `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetNameMetadata ``

## `` RigHierarchy:GetNameSpace ``

Возвращает пространство имён, которому принадлежит элемент (или пустую строку, если элемент не принадлежит модулю или пространству имён)
@return Пространство имён, которому принадлежит элемент (или пустую строку)

Результат — `` FString ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetNameSpace ``

## `` RigHierarchy:GetNameSpaceFName ``

Возвращает пространство имён, которому принадлежит элемент (или NAME_None, если элемент не принадлежит модулю или пространству имён)
@return Пространство имён, которому принадлежит элемент (или NAME_None)

Результат — `` FName ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetNameSpaceFName ``

## `` RigHierarchy:GetNullKeys ``

Возвращает все пустые (null) элементы.
@param bTraverse Возвращает элементы в порядке глубины первой касательной

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bTraverse `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.RigHierarchy:GetNullKeys ``

## `` RigHierarchy:GetNumberOfParents ``

Возвращает количество родительских элементов этого элемента
@param InKey Ключ элемента, для которого будет получено количество родительских элементов
@return Возвращает количество родительских элементов этого элемента

Результат — `` int32 ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetNumberOfParents ``

## `` RigHierarchy:GetParentTransform ``

Возвращает глобальное текущее или начальное значение заданного ключа.
Если у элемента нет родительского элемента, будет возвращаться FTransform::Identity.
@param InKey Ключ элемента, для которого необходимо получить преобразование
@param bInitial Если true, будет использоваться начальное преобразование
@return Возвращает глобальное текущее или начальное значение преобразования для родительского элемента этого элемента.

Результат — `` FTransform ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:GetParentTransform ``

## `` RigHierarchy:GetParentTransformByIndex ``

Возвращает глобальное текущее или начальное значение заданного индекса элемента.
Если у элемента нет родительского элемента, будет возвращаться FTransform::Identity.
@param InElementIndex Индекс элемента, для которого необходимо получить преобразование
@param bInitial Если true, будет использоваться начальное преобразование
@return Глобальное текущее или начальное значение преобразования для родительского элемента этого элемента.

Результат — `` FTransform ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:GetParentTransformByIndex ``

## `` RigHierarchy:GetParentWeight ``

Возвращает вес родительского элемента ниже элемента с несколькими родительскими элементами
@param InChild Ключ элемента с несколькими родительскими элементами
@param InParent Ключ родительского элемента, вес которого нужно определить
@param bInitial Если true, будут использоваться начальные веса
@return Возвращает вес родительского элемента или значение FLT_MAX, если родительский элемент недействителен

Результат — `` FRigElementWeight ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InChild `` | `` FRigElementKey `` | — | — |
| `` InParent `` | `` FRigElementKey `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:GetParentWeight ``

## `` RigHierarchy:GetParentWeightArray ``

Возвращает веса всех родительских элементов ниже элемента с несколькими родительскими элементами
@param InChild Ключ элемента с несколькими родительскими элементами
@param bInitial Если true, будут использоваться начальные веса
@return Возвращает вес родительского элемента или значение FLT_MAX, если родительский элемент недействителен

Результат — `` TArray<FRigElementWeight> ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InChild `` | `` FRigElementKey `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:GetParentWeightArray ``

## `` RigHierarchy:GetParents ``

Возвращает родительские элементы заданного ключа элемента
@param InKey Ключ элемента, для которого нужно получить родительские элементы
@param bRecursive Если true, возвращаются также элементы на более высоких уровнях иерархии
@return Возвращает дочерние элементы

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` bRecursive `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:GetParents ``

## `` RigHierarchy:GetPose ``

Возвращает текущую или начальную позу иерархии
@param bInitial Если true, будет возвращена начальная поза
@return Поза иерархии
@param bIncludeTransientControls Если true, переходные элементы управления будут включены в позу

Результат — `` FRigPose ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInitial `` | `` bool `` | — | `` false `` |
| `` bIncludeTransientControls `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.RigHierarchy:GetPose ``

## `` RigHierarchy:GetPreviousHierarchyName ``

Возвращает предыдущее название элемента или компонента до операции переименования
@param InKey Ключ, для которого требуется запросить старое название

Результат — `` FName ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigHierarchyKey `` | out, reference, const | — |

`` /Script/ControlRig.RigHierarchy:GetPreviousHierarchyName ``

## `` RigHierarchy:GetPreviousHierarchyParent ``

Возвращает предыдущий родительский элемент этого элемента или компонента до операции переназначения
@param InKey Ключ, для которого требуется запросить старый родительский элемент

Результат — `` FRigHierarchyKey ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigHierarchyKey `` | out, reference, const | — |

`` /Script/ControlRig.RigHierarchy:GetPreviousHierarchyParent ``

## `` RigHierarchy:GetPreviousName ``

Возвращает предыдущее название элемента до операции переименования
@param InKey Ключ элемента, для которого требуется запросить старое название

Результат — `` FName ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | out, reference, const | — |

`` /Script/ControlRig.RigHierarchy:GetPreviousName ``

## `` RigHierarchy:GetPreviousParent ``

Возвращает предыдущий родительский элемент этого элемента до операции переназначения
@param InKey Ключ элемента, для которого требуется запросить старый родительский элемент

Результат — `` FRigElementKey ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | out, reference, const | — |

`` /Script/ControlRig.RigHierarchy:GetPreviousParent ``

## `` RigHierarchy:GetQuatArrayMetadata ``

Запрашивает и возвращает значение метаданных массива значений FQuat
@param InItem Ключ элемента для возврата метаданных
@param InMetadataName Название метаданных для запроса

Результат — `` TArray<FQuat> ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetQuatArrayMetadata ``

## `` RigHierarchy:GetQuatMetadata ``

Запрашивает и возвращает значение метаданных массива значений FQuat
@param InItem Ключ элемента для возврата метаданных
@param InMetadataName Название метаданных для запроса
@param DefaultValue Значение по умолчанию, к которому нужно вернуться

Результат — `` FQuat ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` FQuat `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetQuatMetadata ``

## `` RigHierarchy:GetReferenceKeys ``

Возвращает все ссылки.
@param bTraverse Возвращает элементы в порядке глубины первой касательной

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bTraverse `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.RigHierarchy:GetReferenceKeys ``

## `` RigHierarchy:GetRigElementKeyArrayMetadata ``

Запрашивает и возвращает значение метаданных массива значений FRigElementKey
@param InItem Ключ элемента для возврата метаданных
@param InMetadataName Название метаданных для запроса

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetRigElementKeyArrayMetadata ``

## `` RigHierarchy:GetRigElementKeyMetadata ``

Запрашивает и возвращает значение метаданных массива значений FRigElementKey
@param InItem Ключ элемента для возврата метаданных
@param InMetadataName Название метаданных для запроса
@param DefaultValue Значение по умолчанию, к которому нужно вернуться

Результат — `` FRigElementKey ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetRigElementKeyMetadata ``

## `` RigHierarchy:GetRootElementKeys ``

Возвращает все ключи корневого элемента

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.RigHierarchy:GetRootElementKeys ``

## `` RigHierarchy:GetRotatorArrayMetadata ``

Запрашивает и возвращает значение метаданных массива значений FRotator
@param InItem Ключ элемента для возврата метаданных
@param InMetadataName Название метаданных для запроса

Результат — `` TArray<FRotator> ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetRotatorArrayMetadata ``

## `` RigHierarchy:GetRotatorFromControlValue ``

Возвращает содержащееся значение FRotator от значения Регулятора каркаса
@param InValue Значения Регулятора каркаса, из которого выполняется преобразование
@return Возвращает преобразованное значение FRotator

Результат — `` FRotator ``.

Категория — URigHierarchy.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` FRigControlValue `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetRotatorFromControlValue ``

## `` RigHierarchy:GetRotatorMetadata ``

Запрашивает и возвращает значение метаданных массива значений FRotator
@param InItem Ключ элемента для возврата метаданных
@param InMetadataName Название метаданных для запроса
@param DefaultValue Значение по умолчанию, к которому нужно вернуться

Результат — `` FRotator ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` FRotator `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetRotatorMetadata ``

## `` RigHierarchy:GetRuleManager ``

Возвращает диспетчер правил для этой иерархии
Примечание: если диспетчер недоступен, будет возвращать nullptr,
даже если для параметра bCreateIfNeeded установлено значение true.
@param bCreateIfNeeded При необходимости создаёт контроллер
@return Контроллер для этой иерархии

Результат — `` UModularRigRuleManager* ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bCreateIfNeeded `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.RigHierarchy:GetRuleManager ``

## `` RigHierarchy:GetSelectedHierarchyKeys_ForBlueprint ``

Возвращает ключи выбранных элементов и компонентов
@return Возвращает массив текущих выбранных элементов

Результат — `` TArray<FRigHierarchyKey> ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.RigHierarchy:GetSelectedHierarchyKeys_ForBlueprint ``

## `` RigHierarchy:GetSelectedKeys ``

Возвращает ключи выбранных элементов
@InTypeFilter Типы, для которых требуется получить выборку
@return Возвращает массив текущих выбранных элементов

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTypeFilter `` | `` ERigElementType `` | — | `` All `` |

`` /Script/ControlRig.RigHierarchy:GetSelectedKeys ``

## `` RigHierarchy:GetSocketKeys ``

Возвращает все элементы держателя
@param bTraverse Возвращает элементы в порядке глубины первого обхода

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bTraverse `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.RigHierarchy:GetSocketKeys ``

## `` RigHierarchy:GetSocketStates ``

Возвращает состояние всех держателей

Результат — `` TArray<FRigSocketState> ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.RigHierarchy:GetSocketStates ``

## `` RigHierarchy:GetTags ``

Возвращает теги заданного элемента
@param InItem Элемент, по которому выполняется возврат тегов

Результат — `` TArray<FName> ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetTags ``

## `` RigHierarchy:GetTransformArrayMetadata ``

Запрашивает и возвращает значение метаданных массива значений FTransform
@param InItem Ключ элемента для возврата метаданных
@param InMetadataName Название метаданных для запроса

Результат — `` TArray<FTransform> ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetTransformArrayMetadata ``

## `` RigHierarchy:GetTransformFromControlValue ``

Возвращает содержащееся значение FTransform от значения Регулятора каркаса
@param InValue Значения Регулятора каркаса, из которого выполняется преобразование
@return Возвращает преобразованное значение FTransform

Результат — `` FTransform ``.

Категория — URigHierarchy.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` FRigControlValue `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetTransformFromControlValue ``

## `` RigHierarchy:GetTransformMetadata ``

Запрашивает и возвращает значение метаданных массива значений FTransform
@param InItem Ключ элемента для возврата метаданных
@param InMetadataName Название метаданных для запроса
@param DefaultValue Значение по умолчанию, к которому нужно вернуться

Результат — `` FTransform ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` FTransform `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetTransformMetadata ``

## `` RigHierarchy:GetTransformNoScaleFromControlValue ``

Возвращает значение FTransformNoScale из значения Регулятора каркаса
@param InValue Значения Регулятора каркаса, из которого выполняется преобразование
@return Возвращает преобразованное значение FTransformNoScale

Результат — `` FTransformNoScale ``.

Категория — URigHierarchy.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` FRigControlValue `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetTransformNoScaleFromControlValue ``

## `` RigHierarchy:GetVector2DFromControlValue ``

Возвращает содержащееся значение FVector2D от значения Регулятора каркаса
@param InValue Значения Регулятора каркаса, из которого выполняется преобразование
@return Возвращает преобразованное значение FVector2D

Результат — `` FVector2D ``.

Категория — URigHierarchy.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` FRigControlValue `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetVector2DFromControlValue ``

## `` RigHierarchy:GetVectorArrayMetadata ``

Запрашивает и возвращает значение метаданных массива значений FVector
@param InItem Ключ элемента для возврата метаданных
@param InMetadataName Название метаданных для запроса

Результат — `` TArray<FVector> ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetVectorArrayMetadata ``

## `` RigHierarchy:GetVectorFromControlValue ``

Возвращает содержащееся значение FVector от значения Регулятора каркаса
@param InValue Значения Регулятора каркаса, из которого выполняется преобразование
@return Возвращает преобразованное значение FVector

Результат — `` FVector ``.

Категория — URigHierarchy.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` FRigControlValue `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetVectorFromControlValue ``

## `` RigHierarchy:GetVectorMetadata ``

Запрашивает и возвращает значение метаданных массива значений FVector
@param InItem Ключ элемента для возврата метаданных
@param InMetadataName Название метаданных для запроса
@param DefaultValue Значение по умолчанию, к которому нужно вернуться

Результат — `` FVector ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` FVector `` | — | — |

`` /Script/ControlRig.RigHierarchy:GetVectorMetadata ``

## `` RigHierarchy:HasTag ``

Возвращает true, если указанный элемент содержит определённый тег
@param InItem Элемент, для которого выполняется возврат тегов
@param InTag Проверяемый тег

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InTag `` | `` FName `` | — | — |

`` /Script/ControlRig.RigHierarchy:HasTag ``

## `` RigHierarchy:IsComponentSelected ``

Возвращает true, если указанный компонент выбран
@param InKey Проверяемый ключ
@return Возвращает true, если указанный компонент выбран

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigComponentKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:IsComponentSelected ``

## `` RigHierarchy:IsControllerAvailable ``

Возвращает значение true, если контроллер иерархии доступен в настоящее время
Контроллер может быть недоступен при определённых событиях.
Если контроллер недоступен, GetController() вернёт значение nullptr.

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.RigHierarchy:IsControllerAvailable ``

## `` RigHierarchy:IsCurveValueSet ``

Возвращает статус установки значения кривой по данному ключу
@param InKey Ключ элемента, для которого будет получено значение
@return Возвращает true, если значение установлено, и false в противном случае.

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:IsCurveValueSet ``

## `` RigHierarchy:IsCurveValueSetByIndex ``

Возвращает значение кривой по её индексу
@param InElementIndex Индекс элемента, для которого получаем значение.
@return Возвращает значение "true", если значение установлено; в противном случае — "false".

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |

`` /Script/ControlRig.RigHierarchy:IsCurveValueSetByIndex ``

## `` RigHierarchy:IsParentedTo ``

Возвращает true, если это родительский элемент другого элемента
@param InChild Ключ дочернего элемента для проверки родительского элемента
@param InParent Ключ родительского элемента для проверки
@param bConsiderInactiveParents (опционально) Если true, учитывает неактивные родительские элементы; по умолчанию — false.
@return Возвращает true, если указанный родительский и указанный дочерний элементы связаны отношением «родитель/потомок»

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InChild `` | `` FRigElementKey `` | — | — |
| `` InParent `` | `` FRigElementKey `` | — | — |
| `` bConsiderInactiveParents `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:IsParentedTo ``

## `` RigHierarchy:IsProcedural ``

Возвращает true, если указан процедурный элемент.
@param InKey Проверяемый ключ
@return Возвращает true, если это процедурный элемент

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | out, reference, const | — |

`` /Script/ControlRig.RigHierarchy:IsProcedural ``

## `` RigHierarchy:IsSelected ``

Возвращает true, если указанный элемент выбран
@param InKey Проверяемый ключ
@return Возвращает true, если указанный элемент выбран

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:IsSelected ``

## `` RigHierarchy:IsSelectedByIndex ``

Возвращает "true", если указанный элемент выбран
@param InIndex Проверяемый индекс
@return Возвращает "true", если указанный элемент выбран

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InIndex `` | `` int32 `` | — | — |

`` /Script/ControlRig.RigHierarchy:IsSelectedByIndex ``

## `` RigHierarchy:IsValidIndex ``

Возвращает "true", если индекс указанного элемента является допустимым
@param InElementIndex Проверяемый индекс
@return Возвращает "true", если индекс указанного элемента является допустимым

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |

`` /Script/ControlRig.RigHierarchy:IsValidIndex ``

## `` RigHierarchy:MakeControlValueFromBool ``

Создаёт значение Регулятора каркаса из логического значения
@param InValue Значение, из которого создаётся значение Регулятора каркаса
@return Возвращает преобразованное значение Регулятора каркаса

Результат — `` FRigControlValue ``.

Категория — URigHierarchy.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` bool `` | — | — |

`` /Script/ControlRig.RigHierarchy:MakeControlValueFromBool ``

## `` RigHierarchy:MakeControlValueFromEulerTransform ``

Создаёт значение Регулятора каркаса из значения FEulerTransform
@param InValue Значение, из которого создаётся значение Регулятора каркаса
@return Возвращает преобразованное значение Регулятора каркаса

Результат — `` FRigControlValue ``.

Категория — URigHierarchy.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` FEulerTransform `` | — | — |

`` /Script/ControlRig.RigHierarchy:MakeControlValueFromEulerTransform ``

## `` RigHierarchy:MakeControlValueFromFloat ``

Создаёт значение Регулятора каркаса из значения с плавающей запятой
@param InValue Значение, из которого создаётся значение Регулятора каркаса
@return Возвращает преобразованное значение Регулятора каркаса

Результат — `` FRigControlValue ``.

Категория — URigHierarchy.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` float `` | — | — |

`` /Script/ControlRig.RigHierarchy:MakeControlValueFromFloat ``

## `` RigHierarchy:MakeControlValueFromInt ``

Создаёт значение Регулятора каркаса из значения int32
@param InValue Значение, из которого создаётся значение Регулятора каркаса
@return Возвращает преобразованное значение Регулятора каркаса

Результат — `` FRigControlValue ``.

Категория — URigHierarchy.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` int32 `` | — | — |

`` /Script/ControlRig.RigHierarchy:MakeControlValueFromInt ``

## `` RigHierarchy:MakeControlValueFromRotator ``

Создаёт значение Регулятора каркаса из значения FRotator
@param InValue Значение, из которого создаётся значение Регулятора каркаса
@return Возвращает преобразованное значение Регулятора каркаса

Результат — `` FRigControlValue ``.

Категория — URigHierarchy.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` FRotator `` | — | — |

`` /Script/ControlRig.RigHierarchy:MakeControlValueFromRotator ``

## `` RigHierarchy:MakeControlValueFromTransform ``

Создаёт значение Регулятора каркаса из значения FTransform
@param InValue Значение, из которого создаётся значение Регулятора каркаса
@return Возвращает преобразованное значение Регулятора каркаса

Результат — `` FRigControlValue ``.

Категория — URigHierarchy.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` FTransform `` | — | — |

`` /Script/ControlRig.RigHierarchy:MakeControlValueFromTransform ``

## `` RigHierarchy:MakeControlValueFromTransformNoScale ``

Создаёт значение Регулятора каркаса из значения FTransformNoScale
@param InValue Значение, из которого создаётся значение Регулятора каркаса
@return Возвращает преобразованное значение Регулятора каркаса

Результат — `` FRigControlValue ``.

Категория — URigHierarchy.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` FTransformNoScale `` | — | — |

`` /Script/ControlRig.RigHierarchy:MakeControlValueFromTransformNoScale ``

## `` RigHierarchy:MakeControlValueFromVector ``

Создаёт значение Регулятора каркаса из значения FVector
@param InValue Значение, из которого создаётся значение Регулятора каркаса
@return Возвращает преобразованное значение Регулятора каркаса

Результат — `` FRigControlValue ``.

Категория — URigHierarchy.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` FVector `` | — | — |

`` /Script/ControlRig.RigHierarchy:MakeControlValueFromVector ``

## `` RigHierarchy:MakeControlValueFromVector2D ``

Создаёт значение Регулятора каркаса из значения FVector2D
@param InValue Значение, из которого создаётся значение Регулятора каркаса
@return Возвращает преобразованное значение Регулятора каркаса

Результат — `` FRigControlValue ``.

Категория — URigHierarchy.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` FVector2D `` | — | — |

`` /Script/ControlRig.RigHierarchy:MakeControlValueFromVector2D ``

## `` RigHierarchy:Num ``

Возвращает количество элементов в иерархии.
@return Количество элементов в иерархии

Результат — `` int32 ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.RigHierarchy:Num ``

## `` RigHierarchy:NumComponents ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElement `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:NumComponents ``

## `` RigHierarchy:RemoveAllMetadata ``

Удаляет все метаданные заданного элемента
@param InItem Ключ элемента для поиска

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:RemoveAllMetadata ``

## `` RigHierarchy:RemoveMetadata ``

Удаляет все метаданные заданного элемента
@param InItem Ключ элемента для поиска
@param InMetadataName Название метаданных для удаления

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |

`` /Script/ControlRig.RigHierarchy:RemoveMetadata ``

## `` RigHierarchy:Reset ``

Очищает всю иерархию и удаляет все элементы.

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ControlRig.RigHierarchy:Reset ``

## `` RigHierarchy:ResetCurveValues ``

Сбрасывает все кривые до 0,0

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ControlRig.RigHierarchy:ResetCurveValues ``

## `` RigHierarchy:ResetPoseToInitial ``

Сбрасывает текущую позу отфильтрованного списка элементов до начальной/исходной позы.

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTypeFilter `` | `` ERigElementType `` | — | — |

`` /Script/ControlRig.RigHierarchy:ResetPoseToInitial ``

## `` RigHierarchy:ResetToDefault ``

Сбрасывает иерархию до состояния по умолчанию. Это относится к
иерархии объекта по умолчанию.

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ControlRig.RigHierarchy:ResetToDefault ``

## `` RigHierarchy:RestoreConnectorsFromStates ``

Попытаться восстановить соединители из структур состояния

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStates `` | `` TArray<FRigConnectorState> `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:RestoreConnectorsFromStates ``

## `` RigHierarchy:RestoreSocketsFromStates ``

Попытаться восстановить держатели из структур состояния

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStates `` | `` TArray<FRigSocketState> `` | — | — |
| `` bSetupUndoRedo `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:RestoreSocketsFromStates ``

## `` RigHierarchy:SendAutoKeyEvent ``

Отправляет событие автоматического ключа из иерархии в мир
@param InElement Элемент, для которого отправляется автоматический ключ
@param InOffsetInSeconds Смещение времени в секундах
@param bAsynchronous Если true, событие попадает в потокобезопасную очередь

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElement `` | `` FRigElementKey `` | — | — |
| `` InOffsetInSeconds `` | `` float `` | — | `` 0.000000 `` |
| `` bAsynchronous `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.RigHierarchy:SendAutoKeyEvent ``

## `` RigHierarchy:SetBoolArrayMetadata ``

Устанавливает метаданные в виде массива логических значений
@param InItem Ключ элемента, для которого задаются метаданные
@param InMetadataName Название устанавливаемых метаданных
@param InValue Задаваемое значение
@return Возвращает true, если установка метаданных прошла успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` InValue `` | `` TArray<bool> `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetBoolArrayMetadata ``

## `` RigHierarchy:SetBoolMetadata ``

Устанавливает метаданные в виде логического значения
@param InItem Ключ элемента, для которого задаются метаданные
@param InMetadataName Название устанавливаемых метаданных
@param InValue Задаваемое значение
@return Возвращает true, если установка метаданных прошла успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` InValue `` | `` bool `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetBoolMetadata ``

## `` RigHierarchy:SetConnectorSettings ``

Устанавливает настройки соединителя для заданного элемента соединителя по ключу
@param InKey Ключ элемента соединителя, для которого устанавливаются настройки
@param InSettings Новое устанавливаемое значение настроек соединителя
@param bSetupUndo Если true, стек преобразований будет настроен на отмену и повтор действия

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` InSettings `` | `` FRigConnectorSettings `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bForce `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommands `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:SetConnectorSettings ``

## `` RigHierarchy:SetConnectorSettingsByIndex ``

Устанавливает настройки соединителя для данного элемента соединителя по индексу
@param InElementIndex Индекс элемента соединителя, для которого устанавливаются настройки
@param InSettings Новое устанавливаемое значение настроек соединителя
@param bSetupUndo Если true, стек преобразований будет настроен на отмену и повтор действия

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |
| `` InSettings `` | `` FRigConnectorSettings `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bForce `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommands `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:SetConnectorSettingsByIndex ``

## `` RigHierarchy:SetControlOffsetTransform ``

Устанавливает преобразование смещения для данного элемента управления по ключу
@param InKey Ключ элемента управления, для которого устанавливается преобразование смещения
@param InTransform Новое устанавливаемое значение преобразования смещения
@param bInitial Если true, будет использоваться начальное значение
@param bAffectChildren Если false, дочерние элементы не будут перемещаться (сохраняются глобальные значения).
@param bSetupUndo Если true, стек преобразований будет настроен на отмену / повтор действия

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` InTransform `` | `` FTransform `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |
| `` bAffectChildren `` | `` bool `` | — | `` true `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommands `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:SetControlOffsetTransform ``

## `` RigHierarchy:SetControlOffsetTransformByIndex ``

Устанавливает локальное преобразование смещения для заданного элемента управления по индексу
@param InElementIndex Индекс элемента управления, для которого устанавливается преобразование смещения
@param InTransform Новое устанавливаемое значение локального преобразования смещения
@param bInitial Если true, будет использоваться начальное значение
@param bAffectChildren Если false, дочерние элементы не будут перемещаться (сохраняются глобальные значения).
@param bSetupUndo Если true, стек преобразований будет настроен на отмену или повтор действия

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |
| `` InTransform `` | `` FTransform `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |
| `` bAffectChildren `` | `` bool `` | — | `` true `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommands `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:SetControlOffsetTransformByIndex ``

## `` RigHierarchy:SetControlPreferredEulerAngles ``

Устанавливает предпочитаемые углы Эйлера для элемента управления (вращение локального преобразования)
@param InKey Ключ элемента для получения текущего значения
@param InEulerAngles Новые предпочитаемые устанавливаемые углы Эйлера
@param InRotationOrder Порядок вращения, используемый при задании углов Эйлера
@param bInitial Если true, возвращаются предпочитаемые углы Эйлера для первоначального или, в противном случае, текущего преобразования
@param bFixEulerFlips Если true, то для нового значения углов Эйлера будет использоваться кратчайший путь

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` InEulerAngles `` | `` FVector `` | out, reference, const | — |
| `` InRotationOrder `` | `` EEulerRotationOrder `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |
| `` bFixEulerFlips `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:SetControlPreferredEulerAngles ``

## `` RigHierarchy:SetControlPreferredEulerAnglesByIndex ``

Устанавливает предпочитаемые углы Эйлера для элемента управления (вращение локального преобразования)
@param InElementIndex Индекс элемента для поиска
@param InEulerAngles Новые предпочитаемые устанавливаемые углы Эйлера
@param InRotationOrder Порядок вращения, используемый при задании углов Эйлера
@param bInitial Если true, возвращаются предпочитаемые углы Эйлера для первоначального или, в противном случае, текущего преобразования
@param bFixEulerFlips Если true, то для нового значения углов Эйлера будет использоваться кратчайший путь

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |
| `` InEulerAngles `` | `` FVector `` | out, reference, const | — |
| `` InRotationOrder `` | `` EEulerRotationOrder `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |
| `` bFixEulerFlips `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:SetControlPreferredEulerAnglesByIndex ``

## `` RigHierarchy:SetControlPreferredRotationOrder ``

Устанавливает предпочитаемый порядок вращения Эйлера для элемента управления
@param InKey Ключ элемента для получения текущего значения
@param InRotationOrder Порядок вращения, используемый при задании углов Эйлера

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` InRotationOrder `` | `` EEulerRotationOrder `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetControlPreferredRotationOrder ``

## `` RigHierarchy:SetControlPreferredRotationOrderByIndex ``

Устанавливает предпочитаемый порядок вращения Эйлера для элемента управления
@param InElementIndex Индекс элемента для поиска
@param InRotationOrder Порядок вращения, используемый при задании углов Эйлера

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |
| `` InRotationOrder `` | `` EEulerRotationOrder `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetControlPreferredRotationOrderByIndex ``

## `` RigHierarchy:SetControlPreferredRotator ``

Устанавливает предпочитаемый для элемента управления вращатель (вращение локального преобразования)
@param InKey Ключ элемента для получения текущего значения
@param InRotator Новый предпочитаемый устанавливаемый вращатель
@param bInitial Если true, предпочитаемый вращатель для первоначального или, в ином случае, текущего преобразования
@param bFixEulerFlips Если true, для значения нового вращателя будет использоваться кратчайший путь

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` InRotator `` | `` FRotator `` | out, reference, const | — |
| `` bInitial `` | `` bool `` | — | `` false `` |
| `` bFixEulerFlips `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:SetControlPreferredRotator ``

## `` RigHierarchy:SetControlPreferredRotatorByIndex ``

Устанавливает предпочитаемый для элемента управления вращатель (вращение локального преобразования)
@param InElementIndex Индекс элемента для поиска
@param InRotator Новый предпочитаемый устанавливаемый вращатель
@param bInitial Если true, предпочитаемый вращатель для первоначального или, в ином случае, текущего преобразования
@param bFixEulerFlips Если true, для значения нового вращателя будет использоваться кратчайший путь

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |
| `` InRotator `` | `` FRotator `` | out, reference, const | — |
| `` bInitial `` | `` bool `` | — | `` false `` |
| `` bFixEulerFlips `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:SetControlPreferredRotatorByIndex ``

## `` RigHierarchy:SetControlSettings ``

Устанавливает настройки управления для данного элемента управления по ключу
@param InKey Ключ элемента управления, для которого устанавливаются настройки
@param InSettings Новое устанавливаемое значение настроек управления
@param bSetupUndo Если true, стек преобразований будет настроен на отмену / повтор действия

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` InSettings `` | `` FRigControlSettings `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bForce `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommands `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:SetControlSettings ``

## `` RigHierarchy:SetControlSettingsByIndex ``

Устанавливает настройки управления для заданного элемента управления по индексу
@param InElementIndex Индекс элемента управления, для которого устанавливаются настройки
@param InSettings Новое устанавливаемое значение настроек управления
@param bSetupUndo Если true, стек преобразований будет настроен на отмену или повтор

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |
| `` InSettings `` | `` FRigControlSettings `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bForce `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommands `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:SetControlSettingsByIndex ``

## `` RigHierarchy:SetControlShapeTransform ``

Устанавливает преобразование формы для данного элемента управления по ключу
@param InKey Ключ элемента управления, для которого устанавливается преобразование формы
@param InTransform Новое устанавливаемое значение преобразования формы
@param bInitial Если true, будет использоваться начальное значение
@param bSetupUndo Если true, стек преобразований будет настроен на отмену / повтор действия

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` InTransform `` | `` FTransform `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:SetControlShapeTransform ``

## `` RigHierarchy:SetControlShapeTransformByIndex ``

Устанавливает локальное преобразование формы для заданного элемента управления по индексу
@param InElementIndex Индекс элемента управления, для которого устанавливается преобразование формы
@param InTransform Новое устанавливаемое значение локального преобразования формы
@param bInitial Если установлено "true", будет использоваться начальное значение
@param bSetupUndo Если true, стек преобразований будет настроен на отмену или повтор

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |
| `` InTransform `` | `` FTransform `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:SetControlShapeTransformByIndex ``

## `` RigHierarchy:SetControlValue ``

Устанавливает текущее значение элемента управления по его ключу
@param InKey Ключ элемента, для которого будет установлено текущее значение
@param InValue Устанавливаемое значение для элемента управления
@param InValueType Тип устанавливаемого значения
@param bSetupUndo Если true, стек преобразований будет настроен на отмену / повтор действия

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` InValue `` | `` FRigControlValue `` | — | — |
| `` InValueType `` | `` ERigControlValueType `` | — | `` Current `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommands `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:SetControlValue ``

## `` RigHierarchy:SetControlValueByIndex ``

Устанавливает текущее значение элемента управления по его индексу
@param InElementIndex Индекс элемента, для которого будет установлено текущее значение
@param InValue Устанавливаемое значение для элемента управления
@param InValueType Тип устанавливаемого значения
@param bSetupUndo Если true, стек преобразований будет настроен на отмену или повтор действия

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |
| `` InValue `` | `` FRigControlValue `` | — | — |
| `` InValueType `` | `` ERigControlValueType `` | — | `` Current `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommands `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:SetControlValueByIndex ``

## `` RigHierarchy:SetControlVisibility ``

Устанавливает текущую видимость элемента управления по его ключу
@param InKey Ключ элемента, для которого будет установлена видимость
@param bVisibility Устанавливаемая видимость для элемента управления

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` bVisibility `` | `` bool `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetControlVisibility ``

## `` RigHierarchy:SetControlVisibilityByIndex ``

Устанавливает текущую видимость элемента управления по его ключу
@param InElementIndex Индекс элемента, для которого будет установлена видимость
@param bVisibility Устанавливаемая видимость для элемента управления

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |
| `` bVisibility `` | `` bool `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetControlVisibilityByIndex ``

## `` RigHierarchy:SetCurveValue ``

Устанавливает значение кривой по его ключу
@param InKey Ключ элемента, для которого будет установлено значение
@param InValue Устанавливаемое значение на кривой
@param bSetupUndo Если true, стек преобразований будет настроен на отмену / повтор действия

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` InValue `` | `` float `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:SetCurveValue ``

## `` RigHierarchy:SetCurveValueByIndex ``

Устанавливает значение кривой по её индексу.
@param InElementIndex Индекс элемента, для которого устанавливается значение
@param InValue Устанавливаемое значение на кривой
@param bSetupUndo Если true, стек преобразований будет настроен на отмену или повтор

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |
| `` InValue `` | `` float `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:SetCurveValueByIndex ``

## `` RigHierarchy:SetFloatArrayMetadata ``

Устанавливает метаданные в виде массива значений с плавающей запятой
@param InItem Ключ элемента, для которого задаются метаданные
@param InMetadataName Название устанавливаемых метаданных
@param InValue Задаваемое значение
@return Возвращает true, если установка метаданных прошла успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` InValue `` | `` TArray<float> `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetFloatArrayMetadata ``

## `` RigHierarchy:SetFloatMetadata ``

Устанавливает метаданные в виде значения с плавающей запятой
@param InItem Ключ элемента, для которого задаются метаданные
@param InMetadataName Название устанавливаемых метаданных
@param InValue Задаваемое значение
@return Возвращает true, если установка метаданных прошла успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` InValue `` | `` float `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetFloatMetadata ``

## `` RigHierarchy:SetGlobalTransform ``

Устанавливает глобальное текущее или начальное преобразование для заданного ключа.
@param InKey Ключ, для которого устанавливается преобразование
@param InTransform Новое устанавливаемое значение преобразования
@param bInitial Если true, будет использоваться начальное преобразование
@param bAffectChildren Если false, дочерние элементы не будут перемещаться (сохраняются глобальные значения).
@param bSetupUndo Если true, стек преобразований будет настроен на отмену / повтор действия

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` InTransform `` | `` FTransform `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |
| `` bAffectChildren `` | `` bool `` | — | `` true `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:SetGlobalTransform ``

## `` RigHierarchy:SetGlobalTransformByIndex ``

Устанавливает глобальное текущее или начальное преобразование для заданного индекса элемента.
@param InElementIndex Индекс элемента, для которого устанавливается преобразование
@param InTransform Новое устанавливаемое значение преобразования
@param bInitial Если true, будет использоваться начальное преобразование
@param bAffectChildren Если false, дочерние элементы не будут перемещаться (сохраняются глобальные значения).
@param bSetupUndo Если true, стек преобразований будет настроен на отмену или повтор действия

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |
| `` InTransform `` | `` FTransform `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |
| `` bAffectChildren `` | `` bool `` | — | `` true `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:SetGlobalTransformByIndex ``

## `` RigHierarchy:SetInt32ArrayMetadata ``

Устанавливает метаданные в виде массива целочисленных 32-битовых значений
@param InItem Ключ элемента, для которого задаются метаданные
@param InMetadataName Название устанавливаемых метаданных
@param InValue Задаваемое значение
@return Возвращает true, если установка метаданных прошла успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` InValue `` | `` TArray<int32> `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetInt32ArrayMetadata ``

## `` RigHierarchy:SetInt32Metadata ``

Устанавливает метаданные в виде целочисленного 32-битового значения
@param InItem Ключ элемента, для которого задаются метаданные
@param InMetadataName Название устанавливаемых метаданных
@param InValue Задаваемое значение
@return Возвращает true, если установка метаданных прошла успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` InValue `` | `` int32 `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetInt32Metadata ``

## `` RigHierarchy:SetLinearColorArrayMetadata ``

Устанавливает метаданные в виде массива значений FLinearColor
@param InItem Ключ элемента, для которого задаются метаданные
@param InMetadataName Название устанавливаемых метаданных
@param InValue Задаваемое значение
@return Возвращает true, если установка метаданных прошла успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` InValue `` | `` TArray<FLinearColor> `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetLinearColorArrayMetadata ``

## `` RigHierarchy:SetLinearColorMetadata ``

Устанавливает метаданные в виде значения FLinearColor
@param InItem Ключ элемента, для которого задаются метаданные
@param InMetadataName Название устанавливаемых метаданных
@param InValue Задаваемое значение
@return Возвращает true, если установка метаданных прошла успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` InValue `` | `` FLinearColor `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetLinearColorMetadata ``

## `` RigHierarchy:SetLocalTransform ``

Устанавливает локальное текущее или начальное преобразование для заданного ключа.
@param InKey Ключ, для которого устанавливается преобразование
@param InTransform Новое устанавливаемое значение преобразования
@param bInitial Если true, будет использоваться начальное преобразование
@param bSetupUndo Если true, стек преобразований будет настроен на отмену / повтор действия
@param bAffectChildren Если false, дочерние элементы не будут перемещаться (сохраняются глобальные значения).

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` InTransform `` | `` FTransform `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |
| `` bAffectChildren `` | `` bool `` | — | `` true `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommands `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:SetLocalTransform ``

## `` RigHierarchy:SetLocalTransformByIndex ``

Устанавливает локальное текущее или начальное преобразование для заданного индекса элемента.
@param InElementIndex Индекс элемента, для которого устанавливается преобразование
@param InTransform Новое устанавливаемое значение преобразования
@param bInitial Если true, будет использоваться начальное преобразование
@param bSetupUndo Если true, стек преобразований будет настроен на отмену или повтор
@param bAffectChildren Если false, дочерние элементы не будут перемещаться (сохраняются глобальные значения).

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |
| `` InTransform `` | `` FTransform `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |
| `` bAffectChildren `` | `` bool `` | — | `` true `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommands `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:SetLocalTransformByIndex ``

## `` RigHierarchy:SetNameArrayMetadata ``

Устанавливает метаданные в виде массива значений FName
@param InItem Ключ элемента, для которого задаются метаданные
@param InMetadataName Название устанавливаемых метаданных
@param InValue Задаваемое значение
@return Возвращает true, если установка метаданных прошла успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` InValue `` | `` TArray<FName> `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetNameArrayMetadata ``

## `` RigHierarchy:SetNameMetadata ``

Устанавливает метаданные в виде значения FName
@param InItem Ключ элемента, для которого задаются метаданные
@param InMetadataName Название устанавливаемых метаданных
@param InValue Задаваемое значение
@return Возвращает true, если установка метаданных прошла успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` InValue `` | `` FName `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetNameMetadata ``

## `` RigHierarchy:SetParentWeight ``

Устанавливает вес родительского элемента ниже элемента с несколькими родительскими элементами
@param InChild Ключ элемента с несколькими родительскими элементами
@param InParent Ключ родительского элемента, вес которого нужно определить
@param InWeight Новый устанавливаемый вес для родительского элемента
@param bInitial Если true, будут использоваться начальные веса
@param bAffectChildren Если false, дочерние элементы не будут перемещаться (сохраняются глобальные значения).
@return Возвращает true, если изменение веса прошло успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InChild `` | `` FRigElementKey `` | — | — |
| `` InParent `` | `` FRigElementKey `` | — | — |
| `` InWeight `` | `` FRigElementWeight `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |
| `` bAffectChildren `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.RigHierarchy:SetParentWeight ``

## `` RigHierarchy:SetParentWeightArray ``

Устанавливает веса всех родительских элементов в элементе с несколькими родительскими элементами
@param InChild Ключ элемента с несколькими родительскими элементами
@param InWeights Новые устанавливаемые веса для родительских элементов
@param bInitial Если true, будут использоваться начальные веса
@param bAffectChildren Если false, дочерние элементы не будут перемещаться (сохраняются глобальные значения).
@return Возвращает true, если изменение веса прошло успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InChild `` | `` FRigElementKey `` | — | — |
| `` InWeights `` | `` TArray<FRigElementWeight> `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |
| `` bAffectChildren `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.RigHierarchy:SetParentWeightArray ``

## `` RigHierarchy:SetPose_ForBlueprint ``

Устанавливает текущую/начальную позу иерархии
@param InPose Поза для установки на иерархии

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPose `` | `` FRigPose `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetPose_ForBlueprint ``

## `` RigHierarchy:SetQuatArrayMetadata ``

Устанавливает метаданные в виде массива значений FQuat
@param InItem Ключ элемента, для которого задаются метаданные
@param InMetadataName Название устанавливаемых метаданных
@param InValue Задаваемое значение
@return Возвращает true, если установка метаданных прошла успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` InValue `` | `` TArray<FQuat> `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetQuatArrayMetadata ``

## `` RigHierarchy:SetQuatMetadata ``

Устанавливает метаданные в виде значения FQuat
@param InItem Ключ элемента, для которого задаются метаданные
@param InMetadataName Название устанавливаемых метаданных
@param InValue Задаваемое значение
@return Возвращает true, если установка метаданных прошла успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` InValue `` | `` FQuat `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetQuatMetadata ``

## `` RigHierarchy:SetRigElementKeyArrayMetadata ``

Устанавливает метаданные в виде массива значений FRigElementKey
@param InItem Ключ элемента, для которого задаются метаданные
@param InMetadataName Название устанавливаемых метаданных
@param InValue Задаваемое значение
@return Возвращает true, если установка метаданных прошла успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` InValue `` | `` TArray<FRigElementKey> `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetRigElementKeyArrayMetadata ``

## `` RigHierarchy:SetRigElementKeyMetadata ``

Устанавливает метаданные в виде значения FRigElementKey
@param InItem Ключ элемента, для которого задаются метаданные
@param InMetadataName Название устанавливаемых метаданных
@param InValue Задаваемое значение
@return Возвращает true, если установка метаданных прошла успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` InValue `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetRigElementKeyMetadata ``

## `` RigHierarchy:SetRotatorArrayMetadata ``

Устанавливает метаданные в виде массива значений FRotator
@param InItem Ключ элемента, для которого задаются метаданные
@param InMetadataName Название устанавливаемых метаданных
@param InValue Задаваемое значение
@return Возвращает true, если установка метаданных прошла успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` InValue `` | `` TArray<FRotator> `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetRotatorArrayMetadata ``

## `` RigHierarchy:SetRotatorMetadata ``

Устанавливает метаданные в виде значения FRotator
@param InItem Ключ элемента, для которого задаются метаданные
@param InMetadataName Название устанавливаемых метаданных
@param InValue Задаваемое значение
@return Возвращает true, если установка метаданных прошла успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` InValue `` | `` FRotator `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetRotatorMetadata ``

## `` RigHierarchy:SetTag ``

Устанавливает тег на элемент в иерархии
@param InItem Элемент, для которого необходимо установить тег
@param InTag Тег для установки

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InTag `` | `` FName `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetTag ``

## `` RigHierarchy:SetTransformArrayMetadata ``

Устанавливает метаданные в виде массива значений FTransform
@param InItem Ключ элемента, для которого задаются метаданные
@param InMetadataName Название устанавливаемых метаданных
@param InValue Задаваемое значение
@return Возвращает true, если установка метаданных прошла успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` InValue `` | `` TArray<FTransform> `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetTransformArrayMetadata ``

## `` RigHierarchy:SetTransformMetadata ``

Устанавливает метаданные в виде значения FTransform
@param InItem Ключ элемента, для которого задаются метаданные
@param InMetadataName Название устанавливаемых метаданных
@param InValue Задаваемое значение
@return Возвращает true, если установка метаданных прошла успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` InValue `` | `` FTransform `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetTransformMetadata ``

## `` RigHierarchy:SetVectorArrayMetadata ``

Устанавливает метаданные в виде массива значений FVector
@param InItem Ключ элемента, для которого задаются метаданные
@param InMetadataName Название устанавливаемых метаданных
@param InValue Задаваемое значение
@return Возвращает true, если установка метаданных прошла успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` InValue `` | `` TArray<FVector> `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetVectorArrayMetadata ``

## `` RigHierarchy:SetVectorMetadata ``

Устанавливает метаданные в виде значения FVector
@param InItem Ключ элемента, для которого задаются метаданные
@param InMetadataName Название устанавливаемых метаданных
@param InValue Задаваемое значение
@return Возвращает true, если установка метаданных прошла успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItem `` | `` FRigElementKey `` | — | — |
| `` InMetadataName `` | `` FName `` | — | — |
| `` InValue `` | `` FVector `` | — | — |

`` /Script/ControlRig.RigHierarchy:SetVectorMetadata ``

## `` RigHierarchy:SortKeys ``

Сортирует список входных ключей за счёт пересечения иерархии
@param InKeys Ключи для сортировки
@return Возвращает отсортированные ключи

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKeys `` | `` TArray<FRigElementKey> `` | out, reference, const | — |

`` /Script/ControlRig.RigHierarchy:SortKeys ``

## `` RigHierarchy:SwitchToDefaultParent ``

Переключает элемент с несколькими с несколькими родительскими элементами на первый родительский элемент
@param InChild Ключ элемента с несколькими родительскими элементами
@param bInitial Если true, будут использоваться начальные веса
@param bAffectChildren Если false, дочерние элементы не будут перемещаться (сохраняются глобальные значения).
@return Возвращает true, если изменение веса прошло успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InChild `` | `` FRigElementKey `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |
| `` bAffectChildren `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.RigHierarchy:SwitchToDefaultParent ``

## `` RigHierarchy:SwitchToParent ``

Переключает элемент с несколькими с несколькими родительскими элементами на один родительский элемент.
Устанавливает вес нового родительского элемента в 1,0 и отключает
веса всех других возможных родительских элементов.
@param InChild Ключ элемента с несколькими родительскими элементами
@param InParent Ключ родительского элемента, вес которого нужно определить
@param bInitial Если true, будут использоваться начальные веса
@param bAffectChildren Если false, дочерние элементы не будут перемещаться (сохраняются глобальные значения).
@return Возвращает true, если изменение веса прошло успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InChild `` | `` FRigElementKey `` | — | — |
| `` InParent `` | `` FRigElementKey `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |
| `` bAffectChildren `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.RigHierarchy:SwitchToParent ``

## `` RigHierarchy:SwitchToWorldSpace ``

Переключает элемент с несколькими с несколькими родительскими элементами на пространство мира.
Добавляет ссылку на пространство мира.
@param InChild Ключ элемента с несколькими родительскими элементами
@param bInitial Если true, будут использоваться начальные веса
@param bAffectChildren Если false, дочерние элементы не будут перемещаться (сохраняются глобальные значения).
@return Возвращает true, если изменение веса прошло успешно

Результат — `` bool ``.

Категория — URigHierarchy.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InChild `` | `` FRigElementKey `` | — | — |
| `` bInitial `` | `` bool `` | — | `` false `` |
| `` bAffectChildren `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.RigHierarchy:SwitchToWorldSpace ``

## `` RigHierarchy:UnsetCurveValue ``

Устанавливает значение кривой по его ключу
@param InKey Ключ элемента, для которого будет установлено значение
@param bSetupUndo Если true, стек преобразований будет настроен на отмену/повтор действия

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:UnsetCurveValue ``

## `` RigHierarchy:UnsetCurveValueByIndex ``

Устанавливает значение кривой по её индексу.
@param InElementIndex Индекс элемента, для которого устанавливается значение
@param bSetupUndo Если true, стек преобразований будет настроен на отмену или повтор

Результат — `` void ``.

Категория — URigHierarchy.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementIndex `` | `` int32 `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchy:UnsetCurveValueByIndex ``

## `` RigHierarchyController:AddAnimationChannel_ForBlueprint ``

Добавляет управляющий элемент в иерархию
@param InName Предлагаемое имя нового канала анимации — в конечном итоге будет исправлено пространством имён
@param InParentControl Родительский элемент нового канала анимации.
@param InSettings Все настройки канала анимации
@param bSetupUndo Если true, стек будет записывать изменение для отмены / повтора
@return Ключ для вновь созданного канала анимации.

Результат — `` FRigElementKey ``.

Категория — URigHierarchyController.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | — | — |
| `` InParentControl `` | `` FRigElementKey `` | — | — |
| `` InSettings `` | `` FRigControlSettings `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:AddAnimationChannel_ForBlueprint ``

## `` RigHierarchyController:AddAvailableSpace ``

Добавляет новое доступное пространство в заданный элемент управления
@param InControl Элемент управления, для которого нужно добавить доступное пространство
@param InSpace Пространство для добавления в список доступных пространств
@param InDisplayLabel Необязательная отображаемая метка для использования с данным пространством
@param bSetupUndo Если true, стек запишет изменение для отмены/повтора действия
@param bPrintPythonCommand Если true, выводится команда на Python, эквивалентная этому вызову
@return Возвращает значение true в случае успеха.

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControl `` | `` FRigElementKey `` | — | — |
| `` InSpace `` | `` FRigElementKey `` | — | — |
| `` InDisplayLabel `` | `` FName `` | — | `` None `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:AddAvailableSpace ``

## `` RigHierarchyController:AddBone ``

Добавляет кость в иерархию
@param InName Предлагаемое название новой кости — в конечном итоге будет исправлено пространством имён
@param InParent (необязательный) родительский элемент новой кости. Если родительский элемент не требуется, передайте FRigElementKey()
@param InTransform Преобразование новой кости в локальном или глобальном пространстве в зависимости от параметра bTransformInGlobal
@param bTransformInGlobal Установите это значение в true, если переданное преобразование задано в глобальном пространстве, если в локальном пространстве — false.
@param InBoneType Тип добавляемой кости. Позволяет различать импортированные и пользовательские кости.
@param bSetupUndo Если true, стек запишет изменение для отмены / повтора действия
@param bPrintPythonCommand Если true, выводится команда на Python, эквивалентная этому вызову
@return Возвращает ключ новой кости.

Результат — `` FRigElementKey ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | — | — |
| `` InParent `` | `` FRigElementKey `` | — | — |
| `` InTransform `` | `` FTransform `` | — | — |
| `` bTransformInGlobal `` | `` bool `` | — | `` true `` |
| `` InBoneType `` | `` ERigBoneType `` | — | `` User `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:AddBone ``

## `` RigHierarchyController:AddChannelHost ``

Добавляет новый хост канала в канал анимации
@note Это просто перегрузка AddAvailableSpace для возможности чтения
@param InChannel Канал анимации, для которого нужно добавить хост канала
@param InHost Хост, в который нужно добавить канал
@param bSetupUndo Если true, стек запишет изменение для отмены/повтора действия
@param bPrintPythonCommand Если true, выводится команда на Python, эквивалентная этому вызову
@return Возвращает значение true в случае успеха.

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InChannel `` | `` FRigElementKey `` | — | — |
| `` InHost `` | `` FRigElementKey `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:AddChannelHost ``

## `` RigHierarchyController:AddComponent ``

Добавляет компонент в иерархию
@param InComponentStruct Структура сценария компонента для добавления
@param InName Предлагаемое название нового компонента.
@param InElement Элемент, к которому будет добавлен компонент.
@param InContent (Необязательно) сериализованный текст по умолчанию для компонента
@param bSetupUndo Если true, стек запишет изменение для отмены / повтора действия
@param bPrintPythonCommand Если true, будет выведена команда Python, эквивалентная этому вызову
@return Возвращает название вновь созданного компонента

Результат — `` FRigComponentKey ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InComponentStruct `` | `` UScriptStruct* `` | — | — |
| `` InName `` | `` FName `` | — | — |
| `` InElement `` | `` FRigElementKey `` | — | — |
| `` InContent `` | `` FString `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:AddComponent ``

## `` RigHierarchyController:AddConnector ``

Добавляет соединитель в иерархию
@param InName Предлагаемое название нового соединителя — в конечном итоге будет исправлено пространством имён
@param InSettings Все настройки соединителя
@param bSetupUndo Если true, стек запишет изменение для отмены / повтора действия
@param bPrintPythonCommand Если true, выводится команда на Python, эквивалентная этому вызову
@return Возвращает ключ новой кости.

Результат — `` FRigElementKey ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | — | — |
| `` InSettings `` | `` FRigConnectorSettings `` | — | `` () `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:AddConnector ``

## `` RigHierarchyController:AddControl_ForBlueprint ``

Добавляет элемент управления в иерархию
@param InName Предлагаемое название нового элемента управления — в конечном итоге будет исправлено пространством имён
@param InParent (необязательный) родительский элемент нового элемента управления. Если родительский элемент не требуется, передайте FRigElementKey()
@param InSettings Все настройки элемента управления
@param InValue Значение для элемента управления
@param bSetupUndo Если true, стек запишет изменение для отмены / повтора действия
@return Возвращает ключ нового элемента управления.

Результат — `` FRigElementKey ``.

Категория — URigHierarchyController.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | — | — |
| `` InParent `` | `` FRigElementKey `` | — | — |
| `` InSettings `` | `` FRigControlSettings `` | — | — |
| `` InValue `` | `` FRigControlValue `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:AddControl_ForBlueprint ``

## `` RigHierarchyController:AddCurve ``

Добавляет кривую в иерархию
@param InName Предлагаемое название новой кривой — в конечном итоге будет исправлено пространством имён
@param InValue Значение для кривой
@param bSetupUndo Если true, стек запишет изменение для отмены / повтора действия
@param bPrintPythonCommand Если true, выводится команда на Python, эквивалентная этому вызову
@return Возвращает ключ новой кривой.

Результат — `` FRigElementKey ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | — | — |
| `` InValue `` | `` float `` | — | `` 0.000000 `` |
| `` bSetupUndo `` | `` bool `` | — | `` true `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:AddCurve ``

## `` RigHierarchyController:AddNull ``

Добавляет пустой объект в иерархию
@param InName Предлагаемое название нового пустого объекта — в конечном итоге будет исправлено пространством имён
@param InParent (необязательный) родительский элемент нового пустого объекта. Если родительский элемент не требуется, передайте FRigElementKey()
@param InTransform Преобразование нового пустого объекта в локальном или глобальном пространстве в зависимости от параметра bTransformInGlobal
@param bTransformInGlobal Установите это значение в true, если переданное преобразование задано в глобальном пространстве, если в локальном пространстве — false.
@param bSetupUndo Если true, стек запишет изменение для отмены / повтора действия
@param bPrintPythonCommand Если true, выводится команда на Python, эквивалентная этому вызову
@return Возвращает ключ нового пустого объекта.

Результат — `` FRigElementKey ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | — | — |
| `` InParent `` | `` FRigElementKey `` | — | — |
| `` InTransform `` | `` FTransform `` | — | — |
| `` bTransformInGlobal `` | `` bool `` | — | `` true `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:AddNull ``

## `` RigHierarchyController:AddParent ``

Добавляет новый родительский объект в элемент. Если элемент допускает наличие только одного родительского элемента, текущий родительский элемент будет заменён (аналогично методу ::SetParent).
@param InChild Ключ элемента, для которого добавляется родительский элемент
@param InParent Ключ нового родительского элемента, который нужно добавить
@param InWeight Начальный вес родительского элемента
@param bMaintainGlobalTransform Если установлено значение true, дочерний элемент останется в том же месте в пространстве, в противном случае он сохранит локальное преобразование (и потенциальное перемещение).
@param InDisplayLabel Необязательная отображаемая метка для использования с родительским ограничением или пространством.
@param bSetupUndo Если установлено значение true, в стек будет записано изменение для отмены / повтора действия
@return Возвращает значение true в случае успеха.

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InChild `` | `` FRigElementKey `` | — | — |
| `` InParent `` | `` FRigElementKey `` | — | — |
| `` InWeight `` | `` float `` | — | `` 0.000000 `` |
| `` bMaintainGlobalTransform `` | `` bool `` | — | `` true `` |
| `` InDisplayLabel `` | `` FName `` | — | `` None `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:AddParent ``

## `` RigHierarchyController:AddSocket ``

Добавляет держатель в иерархию
@param InName Предлагаемое название нового держателя — в конечном итоге будет исправлено пространством имён
@param InParent (необязательный) родительский элемент нового пустого объекта. Если родительский элемент не требуется, следует передать FRigElementKey()
@param InTransform Преобразование нового держателя в локальном или глобальном пространстве в зависимости от параметра bTransformInGlobal
@param bTransformInGlobal Установить значение true, если переданное преобразование задано в глобальном пространстве, если в локальном пространстве — значение false.
@param InColor Цвет держателя
@param InDescription Описание держателя
@param bSetupUndo Если true, стек запишет изменение для отмены / повтора действия
@param bPrintPythonCommand Если true, выводится команда на Python, эквивалентная этому вызову
@return Возвращает ключ новой кости.

Результат — `` FRigElementKey ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | — | — |
| `` InParent `` | `` FRigElementKey `` | — | — |
| `` InTransform `` | `` FTransform `` | — | — |
| `` bTransformInGlobal `` | `` bool `` | — | `` true `` |
| `` InColor `` | `` FLinearColor `` | out, reference, const | `` (R=1.000000,G=1.000000,B=1.000000,A=1.000000) `` |
| `` InDescription `` | `` FString `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:AddSocket ``

## `` RigHierarchyController:ClearSelection ``

Очищает выбранную область
@param bSetupUndo Если true, стек запишет изменение для отмены/повтора действия
@return Возвращает значение true, если выбор был применён

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:ClearSelection ``

## `` RigHierarchyController:DeselectComponent ``

Отменяет выбор компонента в иерархии
@param InKey Ключ компонента для отмены выбора
@return Возвращает true при успешной отмене выбора

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigComponentKey `` | — | — |

`` /Script/ControlRig.RigHierarchyController:DeselectComponent ``

## `` RigHierarchyController:DeselectElement ``

Отменяет выбор элемента в иерархии
@param InKey Ключ элемента для отмены выбора
@return Возвращает true, если выбор был применён

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchyController:DeselectElement ``

## `` RigHierarchyController:DeselectHierarchyKey ``

Отменяет выбор компонента или элемента в иерархии
@param InKey Ключ компонента или элемента, выбор которого отменяется
@param bSetupUndo Если true, стек запишет изменение для отмены/повтора действия
@return Возвращает значение true, если выбор был применён

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigHierarchyKey `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:DeselectHierarchyKey ``

## `` RigHierarchyController:DuplicateElements ``

Дублировать указанные элементы
@param InKeys Ключи дублируемых элементов
@param bSelectNewElements Если true, новые элементы будут выбраны
@param bSetupUndo Если true, стек запишет изменение для отмены / повтора действия
@param bPrintPythonCommands Если true, выводится команда на Python, эквивалентная этому вызову
@return Возвращает ключи 4D-элементов

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKeys `` | `` TArray<FRigElementKey> `` | — | — |
| `` bSelectNewElements `` | `` bool `` | — | `` true `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommands `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:DuplicateElements ``

## `` RigHierarchyController:ExportSelectionToText ``

Экспортирует выбранные элементы в текст
@return Текстовое представление выбранных элементов

Результат — `` FString ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.RigHierarchyController:ExportSelectionToText ``

## `` RigHierarchyController:ExportToText ``

Экспортирует список элементов в текст
@param InKeys Ключи для экспорта в текст
@return Текстовое представление запрошенных элементов

Результат — `` FString ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKeys `` | `` TArray<FRigElementKey> `` | — | — |

`` /Script/ControlRig.RigHierarchyController:ExportToText ``

## `` RigHierarchyController:GeneratePythonCommands ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FString> ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

`` /Script/ControlRig.RigHierarchyController:GeneratePythonCommands ``

## `` RigHierarchyController:GetControlSettings ``

Возвращает настройки элемента управления для данного элемента
@param InKey Ключ элемента управления, для которого необходимо получить настройки
@return Возвращает настройки заданного элемента управления

Результат — `` FRigControlSettings ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchyController:GetControlSettings ``

## `` RigHierarchyController:GetHierarchy ``

Возвращает иерархию, привязанную в настоящее время к этому контроллеру

Результат — `` URigHierarchy* ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRig.RigHierarchyController:GetHierarchy ``

## `` RigHierarchyController:ImportBones ``

Импортирует существующий скелет в иерархию
@param InSkeleton Импортируемый скелет
@param InNameSpace Пространство имён для использования префикса к названиям костей
@param bReplaceExistingBones Если true, существующие кости будут удалены
@param bRemoveObsoleteBones Если true, кости, которых нет в скелете, будут удалены из иерархии
@param bSelectBones Если true, кости будут выбраны при импорте
@param bSetupUndo Если true, стек запишет изменение для отмены или повтора
@param bPrintPythonCommand Если true, будет выведена команда Python, эквивалентная этому вызову.
@return Ключи импортируемых элементов

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSkeleton `` | `` USkeleton* `` | — | — |
| `` InNameSpace `` | `` FName `` | — | `` None `` |
| `` bReplaceExistingBones `` | `` bool `` | — | `` true `` |
| `` bRemoveObsoleteBones `` | `` bool `` | — | `` true `` |
| `` bSelectBones `` | `` bool `` | — | `` false `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:ImportBones ``

## `` RigHierarchyController:ImportBonesFromAsset ``

Импортирует существующий скелет в иерархию
@param InAssetPath Путь к uasset для импорта из него
@param InNameSpace Пространство имён для использования префикса к названиям костей
@param bReplaceExistingBones Если true, существующие кости будут удалены
@param bRemoveObsoleteBones Если true, кости, которых нет в скелете, будут удалены из иерархии
@param bSelectBones Если true, кости будут выбраны при импорте
@param bSetupUndo Если true, стек запишет изменение для отмены или повтора
@return Ключи импортируемых элементов

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetPath `` | `` FString `` | — | — |
| `` InNameSpace `` | `` FName `` | — | `` None `` |
| `` bReplaceExistingBones `` | `` bool `` | — | `` true `` |
| `` bRemoveObsoleteBones `` | `` bool `` | — | `` true `` |
| `` bSelectBones `` | `` bool `` | — | `` false `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:ImportBonesFromAsset ``

## `` RigHierarchyController:ImportBonesFromSkeletalMesh ``

Импортирует существующий скелет в иерархию, ограничивая список костей костями, существующими в данной скелетной сетке
@param InSkeletalMesh Импортируемый ресурс скелетной сетки
@param InNameSpace Пространство имён для префиксов, которые прикрепляются к названиям костей
@param bReplaceExistingBones Если true, существующие кости будут удалены
@param bRemoveObsoleteBones Если true, кости, которых нет в скелете, будут удалены из иерархии
@param bSelectBones Если true, кости будут выбраны при импорте
@param bSetupUndo Если true, в стек будет записано изменение для отмены или повтора
@return Ключи импортируемых элементов

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` InNameSpace `` | `` FName `` | out, reference, const | — |
| `` bReplaceExistingBones `` | `` bool `` | — | `` true `` |
| `` bRemoveObsoleteBones `` | `` bool `` | — | `` true `` |
| `` bSelectBones `` | `` bool `` | — | `` false `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:ImportBonesFromSkeletalMesh ``

## `` RigHierarchyController:ImportCurves ``

Импортирует все кривые из скелета в иерархию
@param InSkeleton Скелет, из которого импортируются кривые
@param InNameSpace Пространство имён для использования префикса к названиям костей
@param bSelectCurves Если true, кривые будут выбраны при импорте
@param bSetupUndo Если true, стек запишет изменение для отмены или повтора действия
@return Ключи импортируемых элементов

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSkeleton `` | `` USkeleton* `` | — | — |
| `` InNameSpace `` | `` FName `` | — | `` None `` |
| `` bSelectCurves `` | `` bool `` | — | `` false `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:ImportCurves ``

## `` RigHierarchyController:ImportCurvesFromAsset ``

Импортирует все кривые из скелета в иерархию
@param InAssetPath Путь к uasset для импорта из него
@param InNameSpace Пространство имён для использования префикса к названиям костей
@param bSelectCurves Если true, кривые будут выбраны при импорте
@param bSetupUndo Если true, стек запишет изменение для отмены или повтора
@return Ключи импортируемых элементов

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetPath `` | `` FString `` | — | — |
| `` InNameSpace `` | `` FName `` | — | `` None `` |
| `` bSelectCurves `` | `` bool `` | — | `` false `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:ImportCurvesFromAsset ``

## `` RigHierarchyController:ImportCurvesFromSkeletalMesh ``

Импортирует все кривые из скелетной сетки в иерархию
@param InSkeletalMesh Скелетная сетка, из которой импортируются кривые
@param InNameSpace Пространство имён для использования префикса к названиям костей
@param bSelectCurves Если установлено значение true, кривые будут выбраны при импорте
@param bSetupUndo Если установлено значение true, стек запишет изменение для отмены или повтора действия
@return Ключи импортируемых элементов

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` InNameSpace `` | `` FName `` | — | `` None `` |
| `` bSelectCurves `` | `` bool `` | — | `` false `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:ImportCurvesFromSkeletalMesh ``

## `` RigHierarchyController:ImportFromText ``

Импортирует содержимое текстового буфера в иерархию
@param InContent Строковый буфер, представляющий импортируемый контент
@param bReplaceExistingElements Если true, имеющиеся элементы будут заменены или обновлены на содержимое буфера
@param bSelectNewElements Если true, будут выбраны новые элементы
@param bSetupUndo Если true, стек запишет изменение для отмены или повтора
@param bPrintPythonCommands Если true, будет выведена команда Python, эквивалентная этому вызову

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InContent `` | `` FString `` | — | — |
| `` bReplaceExistingElements `` | `` bool `` | — | `` false `` |
| `` bSelectNewElements `` | `` bool `` | — | `` true `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommands `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:ImportFromText ``

## `` RigHierarchyController:ImportPreviewSkeletalMesh ``

Импортирует все кости из скелетной сетки в окне предпросмотра. Используется для модулей каркаса и их скелетов предпросмотра
@param bReplaceExistingBones Если true, существующие кости будут удалены
@param bRemoveObsoleteBones Если true, кости, которых нет в скелете, будут удалены из иерархии
@param bSelectBones Если true, кости будут выбраны при импорте
@param bSetupUndo Если true, стек запишет изменение для отмены или повтора
@return Ключи импортируемых элементов

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` bReplaceExistingBones `` | `` bool `` | — | `` true `` |
| `` bRemoveObsoleteBones `` | `` bool `` | — | `` true `` |
| `` bSelectBones `` | `` bool `` | — | `` false `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:ImportPreviewSkeletalMesh ``

## `` RigHierarchyController:ImportSocketsFromSkeletalMesh ``

Импортирует держатели из существующего скелета в иерархию в виде нулевых объектов
@param InSkeletalMesh Импортируемый ресурс скелетной сетки
@param InNameSpace Пространство имён для префиксов, которые прикрепляются к названиям держателей
@param bReplaceExistingSockets Если true, существующие держатели будут удалены
@param bRemoveObsoleteSockets Если true, держатели, которых нет в скелете, будут удалены из иерархии
@param bSelectSockets Если true, держатели будут выбраны при импорте
@param bSetupUndo Если true, в стек будет записано изменение для отмены или повтора
@return Ключи импортируемых элементов

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` InNameSpace `` | `` FName `` | out, reference, const | — |
| `` bReplaceExistingSockets `` | `` bool `` | — | `` true `` |
| `` bRemoveObsoleteSockets `` | `` bool `` | — | `` true `` |
| `` bSelectSockets `` | `` bool `` | — | `` false `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:ImportSocketsFromSkeletalMesh ``

## `` RigHierarchyController:MirrorElements ``

Зеркально отображает указанные элементы
@param InKeys Ключи зеркально отображаемых элементов
@param InSettings Настройки для операции зеркального отображения
@param bSelectNewElements Если true, новые элементы будут выбраны
@param bSetupUndo Если true, стек запишет изменение для отмены / повтора действия
@param bPrintPythonCommands Если true, выводится команда на Python, эквивалентная этому вызову
@return Возвращает ключи зеркально отображённых элементов

Результат — `` TArray<FRigElementKey> ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKeys `` | `` TArray<FRigElementKey> `` | — | — |
| `` InSettings `` | `` FRigVMMirrorSettings `` | — | — |
| `` bSelectNewElements `` | `` bool `` | — | `` true `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommands `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:MirrorElements ``

## `` RigHierarchyController:RemoveAllParents ``

Удаляет все родительские элементы из элемента иерархии.
@param InChild Ключ элемента, для которого нужно удалить все родительские элементы
@param bMaintainGlobalTransform Если true, дочерний элемент останется в том же месте в пространстве, в противном случае он сохранит локальное преобразование (и потенциальное перемещение).
@param bSetupUndo Если true, стек запишет изменение для отмены / повтора действия
@param bPrintPythonCommand Если true, выводится команда на Python, эквивалентная этому вызову
@return Возвращает значение true в случае успеха.

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InChild `` | `` FRigElementKey `` | — | — |
| `` bMaintainGlobalTransform `` | `` bool `` | — | `` true `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:RemoveAllParents ``

## `` RigHierarchyController:RemoveAvailableSpace ``

Удаляет доступное пространство из заданного элемента управления
@param InControl Элемент управления, из которого нужно удалить доступное пространство
@param InSpace Пространство для удаления из списка доступных пространств
@param bSetupUndo Если true, стек запишет изменение для отмены/повтора действия
@param bPrintPythonCommand Если true, выводится команда на Python, эквивалентная этому вызову
@return Возвращает значение true в случае успеха.

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControl `` | `` FRigElementKey `` | — | — |
| `` InSpace `` | `` FRigElementKey `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:RemoveAvailableSpace ``

## `` RigHierarchyController:RemoveChannelHost ``

Удаляет хост канала из канала анимации
@note Это просто перегрузка RemoveAvailableSpace для возможности чтения
@param InChannel Канал анимации, из которого нужно удалить хост канала
@param InHost Хост, из которого нужно удалить канал
@param bSetupUndo Если true, стек запишет изменение для отмены/повтора действия
@param bPrintPythonCommand Если true, выводится команда на Python, эквивалентная этому вызову
@return Возвращает значение true в случае успеха.

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InChannel `` | `` FRigElementKey `` | — | — |
| `` InHost `` | `` FRigElementKey `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:RemoveChannelHost ``

## `` RigHierarchyController:RemoveComponent ``

Удаляет компонент из иерархии
@param InComponent Компонент для удаления
@param bSetupUndo Если true, в стек будет записано изменение для отмены/повтора действия
@param bPrintPythonCommand Если true, выводится команда на Python, эквивалентная этому вызову
@return True, если компонент был успешно удалён

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InComponent `` | `` FRigComponentKey `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:RemoveComponent ``

## `` RigHierarchyController:RemoveElement ``

Удаляет существующий элемент из иерархии
@param InElement Ключ удаляемого элемента
@param bSetupUndo Если true, стек запишет изменение для отмены или повтора действия
@param bPrintPythonCommand Если true, будет выведена команда Python, эквивалентная этому вызову.
@return В случае успеха возвращает значение "true".

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElement `` | `` FRigElementKey `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:RemoveElement ``

## `` RigHierarchyController:RemoveParent ``

Удаляет существующий родительский элемент из элемента в иерархии. Для элементов, допускающих только один родительский элемент, элемент будет оставлен без родительского элемента (так же, как ::RemoveAllParents)
@param InChild Ключ элемента, для которого нужно удалить родительский элемент
@param InParent Ключ родительского элемента, который нужно удалить
@param bMaintainGlobalTransform Если true, дочерний элемент останется в том же месте в пространстве, в противном случае он сохранит локальное преобразование (и потенциальное перемещение).
@param bSetupUndo Если true, стек запишет изменение для отмены или повтора действия
@param bPrintPythonCommand Если true, будет выведена команда Python, эквивалентная этому вызову.
@return В случае успеха возвращает значение "true".

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InChild `` | `` FRigElementKey `` | — | — |
| `` InParent `` | `` FRigElementKey `` | — | — |
| `` bMaintainGlobalTransform `` | `` bool `` | — | `` true `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:RemoveParent ``

## `` RigHierarchyController:RenameComponent ``

Переименовывает существующий компонент в иерархии
@param InComponent Ключ переименовываемого компонента
@param InName Новое название, которое нужно присвоить компоненту
@param bSetupUndo Если true, стек запишет изменение для отмены или повтора действия
@param bPrintPythonCommand Если true, будет выведена команда Python, эквивалентная этому вызову
@param bClearSelection "true", если выделение нужно очистить после переименования
@return Возвращает новый ключ, используемый для этого компонента

Результат — `` FRigComponentKey ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InComponent `` | `` FRigComponentKey `` | — | — |
| `` InName `` | `` FName `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |
| `` bClearSelection `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.RigHierarchyController:RenameComponent ``

## `` RigHierarchyController:RenameElement ``

Переименовывает существующий элемент из иерархии
@param InElement Ключ переименовываемого элемента
@param InName Новое название, которое нужно присвоить элементу
@param bSetupUndo Если true, стек запишет изменение для отмены или повтора действия
@param bPrintPythonCommand Если true, будет выведена команда Python, эквивалентная этому вызову
@param bClearSelection "true", если выделение нужно очистить после переименования
@return Возвращает новый ключ, используемый для этого элемента

Результат — `` FRigElementKey ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElement `` | `` FRigElementKey `` | — | — |
| `` InName `` | `` FName `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |
| `` bClearSelection `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.RigHierarchyController:RenameElement ``

## `` RigHierarchyController:ReorderElement ``

Изменяет индекс элемента в его родительском элементе по умолчанию (или элемента верхнего уровня)
@param InElement Ключ переименовываемого элемента
@param InIndex Новый индекс элемента, который будет браться в родительском элементе по умолчанию (или элемента верхнего уровня)
@param bSetupUndo Если true, стек запишет изменение для отмены или повтора действия
@param bPrintPythonCommand Если true, будет выведена команда Python, эквивалентная этому вызову.
@return Возвращает true, если порядок элемента был соответствующим образом изменён

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElement `` | `` FRigElementKey `` | — | — |
| `` InIndex `` | `` int32 `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:ReorderElement ``

## `` RigHierarchyController:ReparentComponent ``

Переподчиняет существующий компонент в иерархии
@param InComponentKey Ключ переподчиняемого компонента
@param InParentElementKey Новый элемент, которому переподчиняется ключ
@param bClearSelection True, если выбор необходимо очистить после переподчинения
@return В случае успеха возвращает ключ нового компонента, в противном случае — недействительный ключ

Результат — `` FRigComponentKey ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InComponentKey `` | `` FRigComponentKey `` | — | — |
| `` InParentElementKey `` | `` FRigElementKey `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |
| `` bClearSelection `` | `` bool `` | — | `` true `` |

`` /Script/ControlRig.RigHierarchyController:ReparentComponent ``

## `` RigHierarchyController:SelectComponent ``

Выбирает компонент в иерархии или отменяет его выбор
@param InKey Ключ выбираемого компонента
@param bSelect Если false, выбор компонента будет отменён
@param bClearSelection Если true, выбор будет отменён
@param bSetupUndo Если true, изменение будет записано в стек для отмены/повтора действия
@return Возвращает значение true, если выбор был применён

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigComponentKey `` | — | — |
| `` bSelect `` | `` bool `` | — | `` true `` |
| `` bClearSelection `` | `` bool `` | — | `` false `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:SelectComponent ``

## `` RigHierarchyController:SelectElement ``

Выбирает элемент в иерархии или отменяет его выбор
@param InKey Ключ выбираемого элемента
@param bSelect Если false, выбор элемента будет отменён
@param bClearSelection Если true, выбор будет отменён
@param bSetupUndo Если true, изменение будет записано в стек для отмены/повтора действия
@return Возвращает значение true, если выбор был применён

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` bSelect `` | `` bool `` | — | `` true `` |
| `` bClearSelection `` | `` bool `` | — | `` false `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:SelectElement ``

## `` RigHierarchyController:SelectHierarchyKey ``

Выбирает компонент в иерархии или отменяет его выбор
@param InKey Ключ выбираемого компонента или элемента
@param bSelect Если false, выбор компонента или элемента будет отменён
@param bClearSelection Если true, выбор будет отменён
@param bSetupUndo Если true, изменение будет записано в стек для отмены/повтора действия
@return Возвращает значение true, если выбор был применён

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigHierarchyKey `` | — | — |
| `` bSelect `` | `` bool `` | — | `` true `` |
| `` bClearSelection `` | `` bool `` | — | `` false `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:SelectHierarchyKey ``

## `` RigHierarchyController:SetAvailableSpaceIndex ``

Переупорядочивает доступное пространство для заданного элемента управления
@param InControl Элемент управления, для которого нужно переупорядочить пространство
@param InSpace Пространство, для которого задаётся новый индекс
@param InIndex Новый индекс доступного пространства
@param bSetupUndo Если вкл., стек запишет изменение для отмены/повтора действия
@param bPrintPythonCommand Если true, выводится команда на Python, эквивалентная этому вызову
@return Возвращает значение true в случае успеха.

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControl `` | `` FRigElementKey `` | — | — |
| `` InSpace `` | `` FRigElementKey `` | — | — |
| `` InIndex `` | `` int32 `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:SetAvailableSpaceIndex ``

## `` RigHierarchyController:SetAvailableSpaceLabel ``

Обновляет метку доступного пространства
@param InControl Элемент управления, для которого нужно переупорядочить пространство
@param InSpace Пространство, для которого задаётся новый индекс
@param InDisplayLabel Новая метка доступного пространства
@param bSetupUndo Если вкл., стек запишет изменение для отмены/повтора действия
@param bPrintPythonCommand Если true, выводится команда на Python, эквивалентная этому вызову
@return Возвращает значение true в случае успеха.

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControl `` | `` FRigElementKey `` | — | — |
| `` InSpace `` | `` FRigElementKey `` | — | — |
| `` InDisplayLabel `` | `` FName `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:SetAvailableSpaceLabel ``

## `` RigHierarchyController:SetComponentContent ``

Обновляет контент компонента в иерархии
@param InComponent Компонент для изменения контента
@param InContent Сериализованный текст по умолчанию для компонента
@param bSetupUndo Если true, в стек будет записано изменение для отмены/повтора действия
@param bPrintPythonCommand Если true, выводится команда на Python, эквивалентная этому вызову
@return True, если компонент был обновлён правильно

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InComponent `` | `` FRigComponentKey `` | — | — |
| `` InContent `` | `` FString `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:SetComponentContent ``

## `` RigHierarchyController:SetComponentSelection ``

Задаёт выбор на основе списка ключей компонентов
@param bPrintPythonCommand Если true, будет выведена команда Python, эквивалентная этому вызову
@param InKeys Массив ключей массива компонента для выбора
@return Возвращает true, если выбор был применён

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKeys `` | `` TArray<FRigComponentKey> `` | out, reference, const | — |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:SetComponentSelection ``

## `` RigHierarchyController:SetControlSettings ``

Задаёт настройки элемента управления с помощью его ключа
@param InKey Ключ элемента управления, для которого устанавливаются настройки
@param InSettings Устанавливаемые настройки
@return Возвращает true, если настройки установлены правильно

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FRigElementKey `` | — | — |
| `` InSettings `` | `` FRigControlSettings `` | — | — |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:SetControlSettings ``

## `` RigHierarchyController:SetDisplayName ``

Устанавливает отображаемое название элемента управления
@param InControl Ключ элемента управления, отображаемое название которого нужно изменить
@param InDisplayName Новое отображаемое название элемента управления
@param bRenameElement true, если название элемента управления также нужно изменить
@param bSetupUndo Если true, стек запишет изменение для отмены / повтора действия
@param bPrintPythonCommand Если true, выводится команда на Python, эквивалентная этому вызову
@return Возвращает новое отображаемое название элемента управления

Результат — `` FName ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControl `` | `` FRigElementKey `` | — | — |
| `` InDisplayName `` | `` FName `` | — | — |
| `` bRenameElement `` | `` bool `` | — | `` false `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:SetDisplayName ``

## `` RigHierarchyController:SetHierarchy ``

Устанавливает иерархию, привязанную в настоящее время к этому контроллеру

Результат — `` void ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InHierarchy `` | `` URigHierarchy* `` | — | — |

`` /Script/ControlRig.RigHierarchyController:SetHierarchy ``

## `` RigHierarchyController:SetHierarchySelection ``

Задаёт выбор на основе списка ключей компонентов
@param InKeys Массив ключей выбираемого компонента
@param bPrintPythonCommand Если true, будет выведена команда Python, эквивалентная этому вызову
@param bSetupUndo Если true, изменение будет записано в стек для отмены/повтора действия
@return Возвращает true, если выбор был применён

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKeys `` | `` TArray<FRigHierarchyKey> `` | out, reference, const | — |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:SetHierarchySelection ``

## `` RigHierarchyController:SetParent ``

Задаёт новый родительский объект для элемента. Если элемент допускает наличие больше одного родительского элемента, текущий список родительских элементов будет заменён.
@param InChild Ключ элемента, для которого задаётся родительский элемент
@param InParent Ключ нового родительского элемента, который нужно задать
@param bMaintainGlobalTransform Если true, дочерний элемент останется в том же месте в пространстве, в противном случае он сохранит локальное преобразование (и потенциальное перемещение).
@param bSetupUndo Если true, стек запишет изменение для отмены / повтора действия
@param bPrintPythonCommand Если true, выводится команда на Python, эквивалентная этому вызову
@return Возвращает значение true в случае успеха.

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InChild `` | `` FRigElementKey `` | — | — |
| `` InParent `` | `` FRigElementKey `` | — | — |
| `` bMaintainGlobalTransform `` | `` bool `` | — | `` true `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:SetParent ``

## `` RigHierarchyController:SetSelection ``

Задаёт выбор на основе списка ключей элементов
@param InKeys Массив ключей выбираемых элементов
@param bPrintPythonCommand Если true, будет выведена команда Python, эквивалентная этому вызову
@param bSetupUndo Если true, изменение будет записано в стек для отмены/повтора действия
@return Возвращает true, если выбор был применён

Результат — `` bool ``.

Категория — URigHierarchyController.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKeys `` | `` TArray<FRigElementKey> `` | out, reference, const | — |
| `` bPrintPythonCommand `` | `` bool `` | — | `` false `` |
| `` bSetupUndo `` | `` bool `` | — | `` false `` |

`` /Script/ControlRig.RigHierarchyController:SetSelection ``

## `` RigHierarchyModifiedDynamicEvent__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NotifType `` | `` ERigHierarchyNotification `` | — | — |
| `` Hierarchy `` | `` URigHierarchy* `` | — | — |
| `` Subject `` | `` FRigElementKey `` | — | — |

`` /Script/ControlRig.RigHierarchyModifiedDynamicEvent__DelegateSignature ``

