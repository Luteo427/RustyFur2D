# PhysicsControl

[Все модули](README.md)

## `` PhysicsControlAsset:Compile ``

Сворачивает наследуемые и создаваемые профили и т. д., чтобы создать ресурс профиля, доступный для чтения без
необходимости последующей обработки.

Результат — `` void ``.

Категория — Actions.

Флаги — Final, RequiredAPI, Native, Public, EditorOnly.

`` /Script/PhysicsControl.PhysicsControlAsset:Compile ``

## `` PhysicsControlAsset:GetDirtyProfiles ``

Возвращает список всех профилей, которым требуется компиляция

Результат — `` TArray<FName> ``.

Категория — Actions.

Флаги — Final, RequiredAPI, Native, Public, EditorOnly, Const.

`` /Script/PhysicsControl.PhysicsControlAsset:GetDirtyProfiles ``

## `` PhysicsControlAsset:IsCompilationNeeded ``

Возвращает значение true, если компиляция изменит какие-либо из ранее скомпилированных данных. Процесс может быть достаточно медленным,
поскольку он просто компилирует и сравнивает результат с данными, которые уже имеются.

Результат — `` bool ``.

Категория — Actions.

Флаги — Final, RequiredAPI, Native, Public, EditorOnly, Const.

`` /Script/PhysicsControl.PhysicsControlAsset:IsCompilationNeeded ``

## `` PhysicsControlAsset:IsSetupDirty ``

Возвращает значение true, если для данных настроек требуется компиляция и элементы управления и т. п. необходимо заново инициализировать.

Результат — `` bool ``.

Категория — Actions.

Флаги — Final, RequiredAPI, Native, Public, EditorOnly, Const.

`` /Script/PhysicsControl.PhysicsControlAsset:IsSetupDirty ``

## `` PhysicsControlAsset:ShowCompiledData ``

Показывает все элементы управления и прочие создаваемые компоненты

Результат — `` void ``.

Категория — Actions.

Флаги — Final, RequiredAPI, Native, Public, EditorOnly, Const.

`` /Script/PhysicsControl.PhysicsControlAsset:ShowCompiledData ``

## `` PhysicsControlBPLibrary:AddControlParameters ``

Добавить один параметр управления к контейнеру параметров.

Результат — `` void ``.

Категория — Animation|PhysicsControl.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameters `` | `` FPhysicsControlControlAndModifierParameters `` | out, reference | — |
| `` OutParameters `` | `` FPhysicsControlControlAndModifierParameters `` | out | — |
| `` Name `` | `` FName `` | const | — |
| `` ControlData `` | `` FPhysicsControlSparseData `` | out, reference, const | — |

`` /Script/PhysicsControl.PhysicsControlBPLibrary:AddControlParameters ``

## `` PhysicsControlBPLibrary:AddModifierParameters ``

Добавить один параметр модификатора тела к контейнеру параметров.

Результат — `` void ``.

Категория — Animation|PhysicsControl.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameters `` | `` FPhysicsControlControlAndModifierParameters `` | out, reference | — |
| `` OutParameters `` | `` FPhysicsControlControlAndModifierParameters `` | out | — |
| `` Name `` | `` FName `` | const | — |
| `` ModifierData `` | `` FPhysicsControlModifierSparseData `` | out, reference, const | — |

`` /Script/PhysicsControl.PhysicsControlBPLibrary:AddModifierParameters ``

## `` PhysicsControlBPLibrary:AddMultipleControlParameters ``

Добавить массив параметров управления (все с одинаковыми данными) к контейнеру параметров.

Результат — `` void ``.

Категория — Animation|PhysicsControl.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameters `` | `` FPhysicsControlControlAndModifierParameters `` | out, reference | — |
| `` OutParameters `` | `` FPhysicsControlControlAndModifierParameters `` | out | — |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` ControlData `` | `` FPhysicsControlSparseData `` | out, reference, const | — |

`` /Script/PhysicsControl.PhysicsControlBPLibrary:AddMultipleControlParameters ``

## `` PhysicsControlBPLibrary:AddMultipleModifierParameters ``

Добавить массив параметров модификатора тела к контейнеру параметров.

Результат — `` void ``.

Категория — Animation|PhysicsControl.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameters `` | `` FPhysicsControlControlAndModifierParameters `` | out, reference | — |
| `` OutParameters `` | `` FPhysicsControlControlAndModifierParameters `` | out | — |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` ModifierData `` | `` FPhysicsControlModifierSparseData `` | out, reference, const | — |

`` /Script/PhysicsControl.PhysicsControlBPLibrary:AddMultipleModifierParameters ``

## `` PhysicsControlBPLibrary:BlendControlParametersThroughSet ``

Добавляет параметры регулятора к выходным параметрам для имени каждого регулятора в предоставленном массиве.
Значение каждого из добавленных параметров регулятора представляет собой результат линейной интерполяции двух
заданных параметров, которые смешиваются от начального к конечному параметру для
всех элементов в массиве. Обратите внимание, что скорее всего, это будет полезно, только если имена регуляторов
упорядочены, например, сверху вниз по конечности.

Результат — `` void ``.

Категория — Animation|PhysicsControl.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameters `` | `` FPhysicsControlControlAndModifierParameters `` | out, reference | — |
| `` InStartControlParameters `` | `` FPhysicsControlNamedControlParameters `` | out, reference, const | — |
| `` InEndControlParameters `` | `` FPhysicsControlNamedControlParameters `` | out, reference, const | — |
| `` ControlNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` OutParameters `` | `` FPhysicsControlControlAndModifierParameters `` | out | — |

`` /Script/PhysicsControl.PhysicsControlBPLibrary:BlendControlParametersThroughSet ``

## `` PhysicsControlBPLibrary:BlendModifierParametersThroughSet ``

Добавляет параметры модификатора тела к выходным параметрам для каждого имени модификатора в предоставленном
массиве. Значение каждого из добавленных параметров модификатора представляет собой результат линейной интерполяции двух
заданных параметров, которые смешиваются от начального к конечному параметру для
всех элементов в массиве. Обратите внимание, что скорее всего, это будет полезно, только если имена модификаторов
упорядочены, например, сверху вниз по конечности.

Результат — `` void ``.

Категория — Animation|PhysicsControl.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameters `` | `` FPhysicsControlControlAndModifierParameters `` | out, reference | — |
| `` InStartModifierParameters `` | `` FPhysicsControlNamedModifierParameters `` | out, reference, const | — |
| `` InEndModifierParameters `` | `` FPhysicsControlNamedModifierParameters `` | out, reference, const | — |
| `` ModifierNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` OutParameters `` | `` FPhysicsControlControlAndModifierParameters `` | out | — |

`` /Script/PhysicsControl.PhysicsControlBPLibrary:BlendModifierParametersThroughSet ``

## `` PhysicsControlBPLibrary:BlendParameters ``

Возвращает линейную интерполяцию двух наборов параметров. Любые параметры, которые существуют в одном
из входных наборов, но не в другом, будут добавлены к выходному значению с весом 1.

Результат — `` void ``.

Категория — Animation|PhysicsControl.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParametersA `` | `` FPhysicsControlControlAndModifierParameters `` | out, reference | — |
| `` InParametersB `` | `` FPhysicsControlControlAndModifierParameters `` | out, reference | — |
| `` InInterpolationWeight `` | `` float `` | const | — |
| `` OutParameters `` | `` FPhysicsControlControlAndModifierParameters `` | out | — |

`` /Script/PhysicsControl.PhysicsControlBPLibrary:BlendParameters ``

## `` PhysicsControlBPLibrary:ConvertToRigidBodyWithControl ``

Получить ссылку на узел твёрдого тела с элементами управления из ссылки на узел анимации

Результат — `` FRigidBodyWithControlReference ``.

Категория — Animation|PhysicsControl.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` Result `` | `` EAnimNodeReferenceConversionResult `` | out | — |

`` /Script/PhysicsControl.PhysicsControlBPLibrary:ConvertToRigidBodyWithControl ``

## `` PhysicsControlBPLibrary:ConvertToRigidBodyWithControlPure ``

Получить узел твёрдого тела с элементами управления из узла анимации (чистое значение)

Результат — `` void ``.

Категория — Animation|PhysicsControl.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` RigidBodyWithControl `` | `` FRigidBodyWithControlReference `` | out | — |
| `` Result `` | `` bool `` | out | — |

`` /Script/PhysicsControl.PhysicsControlBPLibrary:ConvertToRigidBodyWithControlPure ``

## `` PhysicsControlBPLibrary:DisableCollisionBetweenBodies ``

Отключает коллизию между двумя физическими телами в среде выполнения. Работает для двух костей одной и той же
скелетной сетки, кости скелетной сетки и отдельного примитива или двух несвязанных примитивов.

Примечания:
- Оба тела должны находиться в одной физической сцене / вычислителе.
- Оба тела должны быть динамическими или кинематическими; статичные частицы не поддерживаются базовым
  диспетчером игнорирования коллизий Chaos.
- Эффект является временным: он не сохраняется при повторном создании тела (смена уровня детализации, SetSkeletalMesh,
  SetPhysicsAsset, уничтожение физического состояния). Чтобы восстановить отключение после такого события, вызовите
  эту функцию снова.

Возвращает true в случае успеха; false в случае ошибки проверки (компонент null, отсутствующая кость,
несовпадающие вычислители, статичное тело и т. д.) — в этом случае записывается предупреждение в журнал.

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, Native, Static, Private, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FirstComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` FirstBoneName `` | `` FName `` | const | — |
| `` SecondComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` SecondBoneName `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlBPLibrary:DisableCollisionBetweenBodies ``

## `` PhysicsControlBPLibrary:DisableCollisionBetweenBodyArrays ``

Массовый вариант DisableCollisionBetweenBodies. Отключает столкновения для каждой
комбинации (FirstBoneNames[i], SecondBoneNames[j]) за один вызов. Пустой массив костей или
пустое/None имя кости означает "использовать единственное тело компонента" (например, для
компонента статической сетки) и обрабатывается как одноэлементный массив NAME_None. Пары с самим собой (одно и то
же тело с обеих сторон) пропускаются. См. DisableCollisionBetweenBodies для ограничений,
применяемых к каждой паре.

Возвращает true, только если каждая пара успешно применена. Ошибки проверки отдельных пар записываются
в журнал как предупреждения и пропускаются. Оставшиеся допустимые пары всё равно применяются, а возвращаемое значение
равно false, указывая на частичное применение.

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FirstComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` FirstBoneNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` SecondComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` SecondBoneNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/PhysicsControl.PhysicsControlBPLibrary:DisableCollisionBetweenBodyArrays ``

## `` PhysicsControlBPLibrary:EnableCollisionBetweenBodies ``

Снова включает столкновение между двумя физическими телами, которое ранее было подавлено функцией
DisableCollisionBetweenBodies. Работает для двух костей одной и той же скелетной сетки, кости
скелетной сетки и отдельного примитива или двух несвязанных примитивов. Вызов этой функции для
пары, которая в данный момент не отключена, не даёт эффекта.

Примечания:
- Оба тела должны находиться в одной физической сцене / вычислителе.
- Оба тела должны быть динамическими или кинематическими; статичные частицы не поддерживаются базовым
  диспетчером игнорирования коллизий Chaos.
- Повторное создание тела (смена уровня детализации, SetSkeletalMesh, SetPhysicsAsset, уничтожение физического состояния)
  уже восстанавливает коллизии по умолчанию, поэтому этот вызов необходим только для отмены всё ещё активной функции
  DisableCollisionBetweenBodies.

Возвращает true в случае успеха; false в случае ошибки проверки (компонент null, отсутствующая кость,
несовпадающие вычислители, статичное тело и т. д.) — в этом случае записывается предупреждение в журнал.

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, Native, Static, Private, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FirstComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` FirstBoneName `` | `` FName `` | const | — |
| `` SecondComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` SecondBoneName `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlBPLibrary:EnableCollisionBetweenBodies ``

## `` PhysicsControlBPLibrary:EnableCollisionBetweenBodyArrays ``

Массовый вариант EnableCollisionBetweenBodies. Повторно включает столкновения для каждой
комбинации (FirstBoneNames[i], SecondBoneNames[j]) за один вызов. Пустой массив костей или
пустое/None имя кости означает "использовать единственное тело компонента" (например, для
компонента статической сетки) и обрабатывается как одноэлементный массив NAME_None. Пары с самим собой и
пары, которые сейчас не отключены, не выполняют никаких действий. См. EnableCollisionBetweenBodies для
ограничений, применяемых к каждой паре.

Возвращает true, только если каждая пара успешно применена. Ошибки проверки отдельных пар записываются
в журнал как предупреждения и пропускаются. Оставшиеся допустимые пары всё равно применяются, а возвращаемое значение
равно false, указывая на частичное применение.

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FirstComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` FirstBoneNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` SecondComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` SecondBoneNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/PhysicsControl.PhysicsControlBPLibrary:EnableCollisionBetweenBodyArrays ``

## `` PhysicsControlBPLibrary:GetBodyModifierNamesInSet ``

Получить имена всех модификаторов тела в виде указанного набора под управлением узла твёрдого тела с элементами управления.

Результат — `` TArray<FName> ``.

Категория — Animation|PhysicsControl.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RigidBodyWithControl `` | `` FRigidBodyWithControlReference `` | out, reference, const | — |
| `` SetName `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlBPLibrary:GetBodyModifierNamesInSet ``

## `` PhysicsControlBPLibrary:GetControlNamesInSet ``

Получить имена всех элементов управления в виде указанного набора под управлением узла твёрдого тела с элементами управления.

Результат — `` TArray<FName> ``.

Категория — Animation|PhysicsControl.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RigidBodyWithControl `` | `` FRigidBodyWithControlReference `` | out, reference, const | — |
| `` SetName `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlBPLibrary:GetControlNamesInSet ``

## `` PhysicsControlBPLibrary:SetOverridePhysicsAsset ``

Задать ресурс физики в узле графа анимации Rigid Body With Control (Узел твёрдого тела с элементами управления).

Результат — `` FRigidBodyWithControlReference ``.

Категория — Animation|PhysicsControl.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FRigidBodyWithControlReference `` | out, reference, const | — |
| `` PhysicsAsset `` | `` UPhysicsAsset* `` | — | — |

`` /Script/PhysicsControl.PhysicsControlBPLibrary:SetOverridePhysicsAsset ``

## `` PhysicsControlComponent:AddBodyModifierToSet ``

Добавляет в набор модификатор тела. При необходимости будет добавлен новый набор. Например, вы можете
создать набор модификаторов тела с названием "Feet", вызвав этот метод дважды и передавая модификаторы
левой и правой стоп.

Результат — `` void ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewSet `` | `` FPhysicsControlNames `` | out | — |
| `` BodyModifier `` | `` FName `` | const | — |
| `` Set `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:AddBodyModifierToSet ``

## `` PhysicsControlComponent:AddBodyModifiersToSet ``

Добавляет в набор модификаторы тела. При необходимости будет добавлен новый набор. Например, вы можете
создать набор модификаторов руки, вызвав этот метод дважды и передавая модификаторы
левой и правой рук.

Результат — `` void ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewSet `` | `` FPhysicsControlNames `` | out | — |
| `` BodyModifiers `` | `` TArray<FName> `` | out, reference, const | — |
| `` Set `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:AddBodyModifiersToSet ``

## `` PhysicsControlComponent:AddControlToSet ``

Добавляет элемент управления в набор. При необходимости будет добавлен новый набор. Например, вы можете
создать набор элементов управления руки "ParentSpace_Feet", вызвав этот метод дважды и передавая элементы управления
левой и правой ног ParentSpace.

@return Возвращает новый/обновлённый набор элементов управления на случай, если вы хотите его сохранить

Результат — `` void ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewSet `` | `` FPhysicsControlNames `` | out | — |
| `` Control `` | `` FName `` | const | — |
| `` Set `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:AddControlToSet ``

## `` PhysicsControlComponent:AddControlsToSet ``

Добавляет элементы управления в набор. При необходимости будет добавлен новый набор. Например, вы можете
создать набор элементов управления руки ParentSpace, вызвав этот метод дважды и передавая модификаторы
левой и правой рук элементов управления ParentSpace.

@return Возвращает новый/обновлённый набор элементов управления на случай, если вы хотите его сохранить

Результат — `` void ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewSet `` | `` FPhysicsControlNames `` | out | — |
| `` Controls `` | `` TArray<FName> `` | out, reference, const | — |
| `` Set `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:AddControlsToSet ``

## `` PhysicsControlComponent:CreateBodyModifier ``

Создаёт новый модификатор тела для компонентов сетки

@param Component Компонент сетки, используемый модификатором как целевой
@param BoneName Название кости, если используется скелетная сетка
@param Set В какой набор включить модификатор тела (необязательно). Обратите внимание, что он автоматически
       добавляется в набор "All" (все)
@param BodyModifierData Начальные свойства модификатора

Результат — `` FName ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` UPrimitiveComponent* `` | — | — |
| `` BoneName `` | `` FName `` | const | — |
| `` Set `` | `` FName `` | const | — |
| `` BodyModifierData `` | `` FPhysicsControlModifierData `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:CreateBodyModifier ``

## `` PhysicsControlComponent:CreateBodyModifiersFromLimbBones ``

Создаёт набор элементов управления, управляющих скелетной сеткой, сгруппированной в конечности

@param AllControls Единый контейнер для всех создаваемых элементов управления
@param LimbBones Ассоциативный массив, связывающий конечности и кости, которые в них содержатся. Обычно создаётся
       с помощью GetLimbBonesFromSkeletalMesh
@param BodyModifierData Начальные свойства модификатора

@return Возвращает ассоциативный массив, содержащий модификаторы для каждой конечности

Результат — `` TMap<FName,FPhysicsControlNames> ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AllBodyModifiers `` | `` FPhysicsControlNames `` | out | — |
| `` LimbBones `` | `` TMap<FName,FPhysicsControlLimbBones> `` | out, reference, const | — |
| `` BodyModifierData `` | `` FPhysicsControlModifierData `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:CreateBodyModifiersFromLimbBones ``

## `` PhysicsControlComponent:CreateBodyModifiersFromSkeletalMeshBelow ``

Создаёт новые модификаторы тела для компонентов скелетной сетки

@param SkeletalMeshComponent Скелетная сетка, которая будет иметь модификаторы тела
@param BoneName Название кости, ниже которой по иерархии создаются модификаторы
@param bIncludeSelf Включать или не включать BoneName при создании модификаторов
@param Set В какой набор включить модификатор тела (необязательно). Обратите внимание, что он автоматически
 добавляется в набор "All" (все)
@param BodyModifierData Начальные свойства модификатора

Результат — `` TArray<FName> ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMeshComponent `` | `` USkeletalMeshComponent* `` | — | — |
| `` BoneName `` | `` FName `` | const | — |
| `` bIncludeSelf `` | `` bool `` | const | — |
| `` Set `` | `` FName `` | const | — |
| `` BodyModifierData `` | `` FPhysicsControlModifierData `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:CreateBodyModifiersFromSkeletalMeshBelow ``

## `` PhysicsControlComponent:CreateControl ``

Создаёт новый элемент управления для компонентов сетки

@param ControlData   Описывает начальную силу и прочие параметры нового элемента управления
@param ControlTarget Описывает начальную цель нового элемента управления
@param Set В какой набор включить элемент управления (необязательно). Обратите внимание, что он автоматически
       добавляется в набор "Все"
@param NamePrefix Необязательная строка, добавляемая перед названием создаваемого элемента управления.
@return Возвращает название нового элемента управления

Результат — `` FName ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParentComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` ParentBoneName `` | `` FName `` | — | — |
| `` ChildComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` ChildBoneName `` | `` FName `` | const | — |
| `` ControlData `` | `` FPhysicsControlData `` | const | — |
| `` ControlTarget `` | `` FPhysicsControlTarget `` | const | — |
| `` Set `` | `` FName `` | — | — |
| `` NamePrefix `` | `` FString `` | — | — |

`` /Script/PhysicsControl.PhysicsControlComponent:CreateControl ``

## `` PhysicsControlComponent:CreateControlsAndBodyModifiersFromLimbBones ``

Создаёт коллекции элементов управления и модификаторы тел для персонажа на основании переданного описания.
Итог:
- элементы управления мировым пространством
- элементы управления пространством родительского элемента
- модификаторы тела
для всех частей тела. Кроме того, их добавляют в наборы, чтобы на них можно было ссылаться впоследствии. Каждый элемент управления
добавляется в три набора:
- "All" (все)
- "ControlType - т. е. "WorldSpace" или "ParentSpace", каждый из которых в итоге будет содержать все элементы управления такого типа
- "ControlType_LimbName" - например, "WorldSpace_ArmLeft" или "ParentSpace_Head"
Каждый модификатор тела добавляется в набор "All" (все) и набор, названный по конечности — например, "Spine" или "LegRight".
Также можно указать компонент сетки, который будет использоваться для объекта "мир", чтобы элементы управления миром могли
работать в пространстве другого объекта (или кости, если это компонент скелетной сетки)

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AllWorldSpaceControls `` | `` FPhysicsControlNames `` | out | — |
| `` LimbWorldSpaceControls `` | `` TMap<FName,FPhysicsControlNames> `` | out | — |
| `` AllParentSpaceControls `` | `` FPhysicsControlNames `` | out | — |
| `` LimbParentSpaceControls `` | `` TMap<FName,FPhysicsControlNames> `` | out | — |
| `` AllBodyModifiers `` | `` FPhysicsControlNames `` | out | — |
| `` LimbBodyModifiers `` | `` TMap<FName,FPhysicsControlNames> `` | out | — |
| `` SkeletalMeshComponent `` | `` USkeletalMeshComponent* `` | — | — |
| `` LimbSetupData `` | `` TArray<FPhysicsControlLimbSetupData> `` | out, reference, const | — |
| `` WorldSpaceControlData `` | `` FPhysicsControlData `` | const | — |
| `` ParentSpaceControlData `` | `` FPhysicsControlData `` | const | — |
| `` BodyModifierData `` | `` FPhysicsControlModifierData `` | const | — |
| `` WorldComponent `` | `` UPrimitiveComponent* `` | — | `` None `` |
| `` WorldBoneName `` | `` FName `` | — | `` None `` |

`` /Script/PhysicsControl.PhysicsControlComponent:CreateControlsAndBodyModifiersFromLimbBones ``

## `` PhysicsControlComponent:CreateControlsAndBodyModifiersFromPhysicsControlAsset ``

Использует ресурс профиля управления (которые уже должен был назначен в наших данных) для
создания элементов управления и модификаторов тела.
Также можно указать компонент сетки, который будет использоваться для объекта "мир", чтобы элементы управления миром могли
работать в пространстве другого объекта (или кости, если это компонент скелетной сетки)

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMeshComponent `` | `` USkeletalMeshComponent* `` | — | — |
| `` WorldComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` WorldBoneName `` | `` FName `` | — | — |

`` /Script/PhysicsControl.PhysicsControlComponent:CreateControlsAndBodyModifiersFromPhysicsControlAsset ``

## `` PhysicsControlComponent:CreateControlsFromLimbBones ``

Создаёт набор элементов управления, управляющих скелетной сеткой, сгруппированной в конечности

@param AllControls Единый контейнер для всех создаваемых элементов управления
@param LimbBones Ассоциативный массив, связывающий конечности и кости, которые в них содержатся. Обычно создаётся
                 с помощью GetLimbBonesFromSkeletalMesh
@param ControlType Тип создаваемого элемента управления. Он определяет родительский элемент для каждого элемента управления
@param ControlData Описывает начальную силу и прочие параметры нового элемента управления
@param WorldComponent Необязательный компонент для использования в качестве родительского объекта для всех создаваемых элементов управления
       "пространства мира". Игнорируется, если создаваемые элементы управления не относятся к пространству мира.
@param WorldBoneName Дополнительное имя кости для идентификации объекта мира, если WorldComponent на самом деле является
       компонентом скелетной сетки.
@param NamePrefix Необязательная строка, добавляемая перед названием каждого создаваемого элемента управления.
@return Возвращает ассоциативный массив, содержащий элементы управления для каждой конечности

Результат — `` TMap<FName,FPhysicsControlNames> ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AllControls `` | `` FPhysicsControlNames `` | out | — |
| `` LimbBones `` | `` TMap<FName,FPhysicsControlLimbBones> `` | out, reference, const | — |
| `` ControlType `` | `` EPhysicsControlType `` | const | — |
| `` ControlData `` | `` FPhysicsControlData `` | const | — |
| `` WorldComponent `` | `` UPrimitiveComponent* `` | — | `` None `` |
| `` WorldBoneName `` | `` FName `` | — | `` None `` |
| `` NamePrefix `` | `` FString `` | — | — |

`` /Script/PhysicsControl.PhysicsControlComponent:CreateControlsFromLimbBones ``

## `` PhysicsControlComponent:CreateControlsFromLimbBonesAndConstraintProfile ``

Создаёт набор элементов управления ParentSpace, управляющих скелетной сеткой, сгруппированной в конечности, инициализируя
их с использованием профиля ограничений

@param AllControls Единый контейнер для всех создаваемых элементов управления
@param LimbBones Ассоциативный массив, связывающий конечности и кости, которые в них содержатся. Обычно создаётся
                 с помощью GetLimbBonesFromSkeletalMesh
@param ConstraintProfile Профиль ограничений, используемый для инициализации силы и
 демпфирования (и прочих параметров) элементов управления. Обратите внимание, что элементы управления создаются в
"родительском пространстве", то есть управление каждой частью будет осуществляться относительно её родительского элемента. Сила и демпфирование определяются в
 соответствии с параметрами, которые имел бы соответствующий шарнир в физическом ресурсе, учитывая указанный
 профиль ограничений (или профиль по умолчанию, если профиль не найден), хотя они не будут совпадать в точности в случае привода
 линейного перемещения и различающихся значений x/y/z или привода углового перемещения с использованием поворота и вращения вместо сферической
 линейной интерполяции. Также обратите внимание, что для ограничений
 шарнира скорость анимации не используется в качестве целевой, поэтому
 при создании элементов управления таким способом в элементе управления устанавливается нулевой множитель скорости скелетной анимации.
@param bEnabled Если true, то элемент управления включается немедленно. Если false, то для его включения необходимо вызвать
 SetControlEnabled(true).
@return Возвращает ассоциативный массив, содержащий элементы управления для каждой конечности

Результат — `` TMap<FName,FPhysicsControlNames> ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AllControls `` | `` FPhysicsControlNames `` | out | — |
| `` LimbBones `` | `` TMap<FName,FPhysicsControlLimbBones> `` | out, reference, const | — |
| `` ConstraintProfile `` | `` FName `` | const | — |
| `` bEnabled `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:CreateControlsFromLimbBonesAndConstraintProfile ``

## `` PhysicsControlComponent:CreateControlsFromSkeletalMesh ``

Создаёт набор элементов управления, управляющих скелетной сеткой

@param SkeletalMeshComponent Скелетная сетка, к которой будут относиться элементы управления
@param BoneNames Названия костей, для которых должны быть созданы элементы управления. Каждая кость будет дочерним элементом в элементе управления
@param ControlType Тип создаваемого элемента управления. Он определяет родительский элемент для каждого элемента управления
@param ControlData Описывает начальную силу и прочие параметры нового элемента управления
@param Set В какой набор включить элемент управления (необязательно). Обратите внимание, что он автоматически
        добавляется в набор "Все"
@return Возвращает массив созданных элементов управления

Результат — `` TArray<FName> ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMeshComponent `` | `` USkeletalMeshComponent* `` | — | — |
| `` BoneNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` ControlType `` | `` EPhysicsControlType `` | const | — |
| `` ControlData `` | `` FPhysicsControlData `` | const | — |
| `` Set `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:CreateControlsFromSkeletalMesh ``

## `` PhysicsControlComponent:CreateControlsFromSkeletalMeshAndConstraintProfile ``

Создаёт набор элементов управления ParentSpace, управляющих скелетной сеткой, инициализируя их
с использованием профиля ограничений

@param SkeletalMeshComponent Скелетная сетка, к которой будут относиться элементы управления
@param BoneNames Названия костей, для которых должны быть созданы элементы управления. Каждая кость будет дочерним элементом в элементе управления
@param ConstraintProfile Профиль ограничений, используемый для инициализации силы
 и демпфирования (и прочих параметров) элементов управления. Обратите внимание, что элементы управления создаются в
"родительском пространстве", то есть управление каждой частью будет осуществляться относительно её родительского элемента. Сила и демпфирование определяются в
 соответствии с параметрами, которые имел бы соответствующий шарнир в физическом ресурсе, учитывая указанный
 профиль ограничений (или профиль по умолчанию, если профиль не найден), хотя они не будут совпадать в точности в случае привода
 линейного перемещения и различающихся значений x/y/z или привода углового перемещения с использованием поворота и вращения вместо сферической
 линейной интерполяции. Также обратите внимание, что для ограничений
 шарнира скорость анимации не используется в качестве целевой, поэтому
 при создании элементов управления таким способом в элементе управления устанавливается нулевой множитель скорости скелетной анимации.
@param Set В какой набор включить элемент управления (необязательно). Обратите внимание, что он автоматически
 добавляется в набор "All" (все)
@param bEnabled Если true, то элемент управления включается немедленно. Если false, то для его включения необходимо вызвать
 SetControlEnabled(true).
@return Возвращает массив созданных элементов управления

Результат — `` TArray<FName> ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMeshComponent `` | `` USkeletalMeshComponent* `` | — | — |
| `` BoneNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` ConstraintProfile `` | `` FName `` | const | — |
| `` Set `` | `` FName `` | const | — |
| `` bEnabled `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:CreateControlsFromSkeletalMeshAndConstraintProfile ``

## `` PhysicsControlComponent:CreateControlsFromSkeletalMeshAndConstraintProfileBelow ``

Создаёт набор элементов управления ParentSpace, управляющих скелетной сеткой, инициализируя
их с использованием профиля ограничений

@param SkeletalMeshComponent Скелетная сетка, к которой будут относиться элементы управления
@param BoneName Название кости, ниже которой по иерархии создаются элементы управления. Каждая кость будет дочерним элементом в элементе управления
@param bIncludeSelf Включать или нет BoneName при создании элементов управления
@param ConstraintProfile Профиль ограничений, используемый для инициализации силы
 и демпфирования (и прочих параметров) элементов управления. Обратите внимание, что элементы управления создаются в
"родительском пространстве", то есть управление каждой частью будет осуществляться относительно её родительского элемента. Сила и демпфирование определяются в
 соответствии с параметрами, которые имел бы соответствующий шарнир в физическом ресурсе, учитывая указанный
 профиль ограничений (или профиль по умолчанию, если профиль не найден), хотя они не будут совпадать в точности в случае привода
 линейного перемещения и различающихся значений x/y/z или привода углового перемещения с использованием поворота и вращения вместо сферической
 линейной интерполяции. Также обратите внимание, что для ограничений
 шарнира скорость анимации не используется в качестве целевой, поэтому
 при создании элементов управления таким способом в элементе управления устанавливается нулевой множитель скорости скелетной анимации.
@param Set В какой набор включить элемент управления (необязательно). Обратите внимание, что он автоматически
 добавляется в набор "All" (все)
@param bEnabled Если true, то элемент управления включается немедленно. Если false, то для его включения необходимо вызвать
 SetControlEnabled(true).
@return Возвращает массив созданных элементов управления

Результат — `` TArray<FName> ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMeshComponent `` | `` USkeletalMeshComponent* `` | — | — |
| `` BoneName `` | `` FName `` | const | — |
| `` bIncludeSelf `` | `` bool `` | const | — |
| `` ConstraintProfile `` | `` FName `` | const | — |
| `` Set `` | `` FName `` | const | — |
| `` bEnabled `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:CreateControlsFromSkeletalMeshAndConstraintProfileBelow ``

## `` PhysicsControlComponent:CreateControlsFromSkeletalMeshBelow ``

Создаёт набор элементов управления, управляющих скелетной сеткой

@param SkeletalMeshComponent Скелетная сетка, к которой будут относиться элементы управления
@param BoneName Название кости, ниже которой по иерархии создаются элементы управления. Каждая кость будет дочерним элементом в элементе управления
@param bIncludeSelf Включать или нет BoneName при создании элементов управления
@param ControlType Тип создаваемого элемента управления. Он определяет родительский элемент для каждого элемента управления
@param ControlData Описывает начальную силу и прочие параметры нового элемента управления
@param Set В какой набор включить элемент управления (необязательно). Обратите внимание, что он автоматически
        добавляется в набор "Все"
@return Возвращает массив созданных элементов управления

Результат — `` TArray<FName> ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMeshComponent `` | `` USkeletalMeshComponent* `` | — | — |
| `` BoneName `` | `` FName `` | const | — |
| `` bIncludeSelf `` | `` bool `` | const | — |
| `` ControlType `` | `` EPhysicsControlType `` | const | — |
| `` ControlData `` | `` FPhysicsControlData `` | const | — |
| `` Set `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:CreateControlsFromSkeletalMeshBelow ``

## `` PhysicsControlComponent:CreateNamedBodyModifier ``

Создаёт новый модификатор тела для компонентов сетки

@param Название создаваемого модификатора тела. Если это название уже используется, то создать не получится.
@param Component Компонент сетки, используемый в качестве цели для модификатора
@param BoneName Название кости, если используется скелетная сетка
@param Set В какой набор включить модификатор тела (необязательно). Обратите внимание, что он автоматически
       добавляется в набор "All" (все)
@param BodyModifierData Начальные свойства модификатора

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` Component `` | `` UPrimitiveComponent* `` | — | — |
| `` BoneName `` | `` FName `` | const | — |
| `` Set `` | `` FName `` | const | — |
| `` BodyModifierData `` | `` FPhysicsControlModifierData `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:CreateNamedBodyModifier ``

## `` PhysicsControlComponent:CreateNamedControl ``

Создаёт новый элемент управления для компонентов сетки

@param Name Название создаваемого элемента управления. Если это название уже используется, то создать не получится.
@param ControlData   Описывает начальную силу и прочие параметры нового элемента управления
@param ControlTarget Описывает начальную цель нового элемента управления
@param Set В какой набор включить элемент управления (необязательно). Обратите внимание, что он автоматически
        добавляется в набор "Все"
@return Возвращает true, если создан новый элемент управления, и false, если элемент управления с указанным названием уже существует

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | — | — |
| `` ParentComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` ParentBoneName `` | `` FName `` | const | — |
| `` ChildComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` ChildBoneName `` | `` FName `` | const | — |
| `` ControlData `` | `` FPhysicsControlData `` | const | — |
| `` ControlTarget `` | `` FPhysicsControlTarget `` | const | — |
| `` Set `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:CreateNamedControl ``

## `` PhysicsControlComponent:DestroyAllControlsAndBodyModifiers ``

Уничтожает все элементы управления и модификаторы тел

Результат — `` void ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/PhysicsControl.PhysicsControlComponent:DestroyAllControlsAndBodyModifiers ``

## `` PhysicsControlComponent:DestroyBodyModifier ``

Уничтожает модификатор тела или модификаторы тела в наборе
Стандартные наборы включают "All" и такие варианты, как "ArmLeft", в зависимости от того, как были созданы модификаторы тела.

@param Name Название модификатора тела или набора модификаторов тела, которые должны быть уничтожены.
@param bApplyToModifiersWithName Если true, модификаторы тела с этим названием будут изменены
@param bApplyToSetsWithName Если true, модификаторы тела в наборах с этим названием будут изменены
@return Возвращает true, если модификатор или набор параметров тела найден/уничтожен

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` bApplyToModifiersWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:DestroyBodyModifier ``

## `` PhysicsControlComponent:DestroyBodyModifiers ``

Уничтожает модификаторы тела или модификаторы тела в наборе
Стандартные наборы включают "All" и такие варианты, как "ArmLeft", в зависимости от того, как были созданы модификаторы тела.

@param Names Названия модификаторов тела или наборов модификаторов тела, которые должны быть уничтожены. Если они есть в массиве
 FPhysicsControlNameArray, его можно разделить.
@param bApplyToModifiersWithName Если true, модификаторы тела с этим названием будут изменены
@param bApplyToSetsWithName Если true, модификаторы тела в наборах с этим названием будут изменены
@return Возвращает true, если все модификаторы или наборы параметров тела найдены/уничтожены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` bApplyToModifiersWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:DestroyBodyModifiers ``

## `` PhysicsControlComponent:DestroyBodyModifiersInSet ``

Уничтожает модификаторы тела

@param Set Набор разрушаемых модификаторов тела. Стандартные наборы включают "All" и такие варианты, как
       "ArmLeft", в зависимости от того, как были созданы модификаторы тела.
@return Возвращает значение true, если можно найти/уничтожить набор и все его модификаторы

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Set `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:DestroyBodyModifiersInSet ``

## `` PhysicsControlComponent:DestroyControl ``

Уничтожает регулятор или набор регуляторов
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Название уничтожаемого регулятора (или набора регуляторов).
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:DestroyControl ``

## `` PhysicsControlComponent:DestroyControls ``

Уничтожает регуляторы или наборы регуляторов
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Названия уничтожаемых регуляторов (или их наборов). Обратите внимание, что если они содержатся
       в массиве FPhysicsControlNameArray, его можно разделить.
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:DestroyControls ``

## `` PhysicsControlComponent:DestroyControlsInSet ``

Разрушает все элементы управления в наборе

@param Set Набор разрушаемых элементов управления. Стандартные наборы включают "All", "WorldSpace",
"ParentSpace" и такие варианты, как "WorldSpace_ArmLeft", в зависимости от того, как были созданы регуляторы.

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Set `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:DestroyControlsInSet ``

## `` PhysicsControlComponent:GetAllBodyModifierNames ``

Возвращает ссылку на все названия модификаторов тел, которые были созданы.

Результат — `` TArray<FName> ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PhysicsControl.PhysicsControlComponent:GetAllBodyModifierNames ``

## `` PhysicsControlComponent:GetAllControlNames ``

Возвращает ссылку на все названия управляющих элементов, которые были созданы.

Результат — `` TArray<FName> ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PhysicsControl.PhysicsControlComponent:GetAllControlNames ``

## `` PhysicsControlComponent:GetBodyModifierExists ``

Указывает, существует ли модификатор тела с этим названием (не выводит предупреждение, если это не так)

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:GetBodyModifierExists ``

## `` PhysicsControlComponent:GetBodyModifierNamesInSet ``

Возвращает ссылку на все названия модификаторов тел, которые были созданы и находятся в указанном
наборе, что может представлять собой конечность или набор, созданный впоследствии. Стандартные наборы включают "All" (все) и такие варианты, как
"ArmLeft", в зависимости от того, как были созданы модификаторы тела.

Результат — `` TArray<FName> ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Set `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:GetBodyModifierNamesInSet ``

## `` PhysicsControlComponent:GetCachedBoneOrientation ``

Получает ориентацию запрошенной кости, которая будет использоваться в качестве цели (в пространстве мира). Цели для ненайденных костей
получат значение "Идентификация". Обратите внимание, что эти цели будут рассчитаны и кэшированы
в начале компонента управления физикой, поэтому при использовании встроенного такта они могут оказаться устаревшими и непригодными.
Если обновить компонент вручную, можно получить доступ к этим целевым преобразованиям до применения
собственных целей.

Результат — `` FRotator ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMeshComponent `` | `` USkeletalMeshComponent* `` | const | — |
| `` BoneName `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:GetCachedBoneOrientation ``

## `` PhysicsControlComponent:GetCachedBoneOrientations ``

Получает ориентации запрошенных костей, которые будут использоваться в качестве целей (в пространстве мира). Цели для ненайденных костей
получат значение "Идентификация". Обратите внимание, что эти цели будут рассчитаны и кэшированы
в начале компонента управления физикой, поэтому при использовании встроенного такта они могут оказаться устаревшими и непригодными.
Если обновить компонент вручную, можно получить доступ к этим целевым преобразованиям до применения
собственных целей.

Результат — `` TArray<FRotator> ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMeshComponent `` | `` USkeletalMeshComponent* `` | const | — |
| `` BoneNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:GetCachedBoneOrientations ``

## `` PhysicsControlComponent:GetCachedBonePosition ``

Получает положение запрошенной кости, которая будет использоваться в качестве цели (в пространстве мира). Цели для ненайденных костей
будут установлены на ноль. Обратите внимание, что эти цели будут рассчитаны и кэшированы
в начале компонента управления физикой, поэтому при использовании встроенного такта они могут оказаться устаревшими и непригодными.
Если обновить компонент вручную, можно получить доступ к этим целевым преобразованиям до применения
собственных целей.

Результат — `` FVector ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMeshComponent `` | `` USkeletalMeshComponent* `` | const | — |
| `` BoneName `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:GetCachedBonePosition ``

## `` PhysicsControlComponent:GetCachedBonePositions ``

Получает положения запрошенных костей, которые будут использоваться в качестве целей (в пространстве мира). Цели для ненайденных костей
будут установлены на ноль. Обратите внимание, что эти цели будут рассчитаны и кэшированы
в начале компонента управления физикой, поэтому при использовании встроенного такта они могут оказаться устаревшими и непригодными.
Если обновить компонент вручную, можно получить доступ к этим целевым преобразованиям до применения
собственных целей.

Результат — `` TArray<FVector> ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMeshComponent `` | `` USkeletalMeshComponent* `` | const | — |
| `` BoneNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:GetCachedBonePositions ``

## `` PhysicsControlComponent:GetCachedBoneTransform ``

Получает преобразования запрошенной кости, которая будет использоваться в качестве цели (в пространстве мира). Цели для ненайденных костей
получат значение "Идентификация". Обратите внимание, что эти цели будут рассчитаны и кэшированы
в начале компонента управления физикой, поэтому при использовании встроенного такта они могут оказаться устаревшими и непригодными.
Если обновить компонент вручную, можно получить доступ к этим целевым преобразованиям до применения
собственных целей.

Результат — `` FTransform ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMeshComponent `` | `` USkeletalMeshComponent* `` | const | — |
| `` BoneName `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:GetCachedBoneTransform ``

## `` PhysicsControlComponent:GetCachedBoneTransforms ``

Получает преобразования запрошенных костей, которые будут использоваться в качестве целей (в пространстве мира). Цели для ненайденных костей
получат значение "Идентификация". Обратите внимание, что эти цели будут рассчитаны и кэшированы
в начале компонента управления физикой, поэтому при использовании встроенного такта они могут оказаться устаревшими и непригодными.
Если обновить компонент вручную, можно получить доступ к этим целевым преобразованиям до применения
собственных целей.

Результат — `` TArray<FTransform> ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMeshComponent `` | `` USkeletalMeshComponent* `` | const | — |
| `` BoneNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:GetCachedBoneTransforms ``

## `` PhysicsControlComponent:GetControlData ``

@param Name     Название элемента контроля, к которому происходит обращение.
@param Control  Данные элемента контроля, которые будут внесены в случае его обнаружения
@return     Возвращает значение true, если элемент контроля был найден, в противном случае — false

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` ControlData `` | `` FPhysicsControlData `` | out | — |

`` /Script/PhysicsControl.PhysicsControlComponent:GetControlData ``

## `` PhysicsControlComponent:GetControlEnabled ``

@param Name     Название элемента управления, к которому происходит обращение.
@return            Возвращает true, если элемент управления включён

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:GetControlEnabled ``

## `` PhysicsControlComponent:GetControlExists ``

Указывает, существует ли элемент управления с этим названием (не выводит предупреждение, если это не так)

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:GetControlExists ``

## `` PhysicsControlComponent:GetControlMultiplier ``

@param Name     Название элемента контроля, к которому происходит обращение.
@param Control  Множители элемента контроля, которые будут внесены в случае его обнаружения
@return     Возвращает значение true, если элемент контроля был найден, в противном случае — false

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` ControlMultiplier `` | `` FPhysicsControlMultiplier `` | out | — |

`` /Script/PhysicsControl.PhysicsControlComponent:GetControlMultiplier ``

## `` PhysicsControlComponent:GetControlNamesInSet ``

Возвращает ссылку на все названия элементов управления, которые были созданы и находятся в указанном
наборе, что может представлять собой конечность или набор, созданный впоследствии. Стандартные наборы включают "All", "WorldSpace",
"ParentSpace" и такие варианты, как "WorldSpace_ArmLeft", в зависимости от того, как были созданы регуляторы.

Результат — `` TArray<FName> ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Set `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:GetControlNamesInSet ``

## `` PhysicsControlComponent:GetControlTarget ``

@param Name     Название элемента контроля, к которому происходит обращение.
@param Control  Цель элемента контроля в случае его обнаружения
@return     Возвращает значение true, если элемент контроля был найден, в противном случае — false

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` ControlTarget `` | `` FPhysicsControlTarget `` | out | — |

`` /Script/PhysicsControl.PhysicsControlComponent:GetControlTarget ``

## `` PhysicsControlComponent:GetLimbBonesFromSkeletalMesh ``

Рассчитывает, какие кости принадлежат той или иной конечности в скелетной сетке

@param SkeletalMeshComponent Скелетная сетка, которая будет анализироваться
@param LimbSetupData Здесь следует указать список конечностей, которые нужно "обнаружить". Обратите внимание,
                     что конечности следует перечислять, начиная с "крайних" (т. е. внешних) частей скелета
       и обычно заканчивая позвоночником. Кроме того, сегмент позвоночника обычно задаётся
 с помощью первой кости позвоночника, но с указанием, что она включает
 родительский элемент (обычно таз).
@return Ассоциативный массив, связывающий названия конечностей с костями

Результат — `` TMap<FName,FPhysicsControlLimbBones> ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMeshComponent `` | `` USkeletalMeshComponent* `` | — | — |
| `` LimbSetupData `` | `` TArray<FPhysicsControlLimbSetupData> `` | out, reference, const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:GetLimbBonesFromSkeletalMesh ``

## `` PhysicsControlComponent:GetSetsContainingBodyModifier ``

Возвращает названия всех наборов, содержащих модификатор тел (может быть пустым, например, если он не существует)

Результат — `` TArray<FName> ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Control `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:GetSetsContainingBodyModifier ``

## `` PhysicsControlComponent:GetSetsContainingControl ``

Возвращает названия всех наборов, содержащих элемент управления (может быть пустым, например, если он не существует)

Результат — `` TArray<FName> ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Control `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:GetSetsContainingControl ``

## `` PhysicsControlComponent:InvokeControlProfile ``

Ищет профиль, который должен существовать в зарегистрированном ресурсе профиля управления, и вызывает его.

@param ProfileName Название применяемого профиля регулятора
@param ControlSetMask Необязательное название набора регуляторов, которое будет использоваться в качестве маски, чтобы изменялись
 только регуляторы из этого набора. Стандартные названия наборов регуляторов
 включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
 в зависимости от того, как были созданы регуляторы. Если не задано, маска применяться не будет.
@param BodyModifierSetMask Необязательное название набора модификаторов тела,
 которое будет использоваться в качестве маски, чтобы изменялись только модификаторы из этого набора. Стандартные наборы модификаторов тела
включают "All" и такие варианты, как "ArmLeft", в зависимости от того,
как были созданы модификаторы тела. Если не задано, маска применяться не будет.
@return true в случае успеха и false, если профиль не найден.

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ProfileName `` | `` FName `` | const | — |
| `` ControlSetMask `` | `` FName `` | const | — |
| `` BodyModifierSetMask `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:InvokeControlProfile ``

## `` PhysicsControlComponent:LogBodyModifiers ``

Регистрирует все модификаторы тела и их наборы в командной строке и файле журнала

Результат — `` void ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

`` /Script/PhysicsControl.PhysicsControlComponent:LogBodyModifiers ``

## `` PhysicsControlComponent:LogControls ``

Регистрирует все элементы управления и их наборы в командной строке и файле журнала

Результат — `` void ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

`` /Script/PhysicsControl.PhysicsControlComponent:LogControls ``

## `` PhysicsControlComponent:LogControlsAndBodyModifiers ``

Регистрирует все элементы управления и модификаторы тел, а также их множества и файл журнала

Результат — `` void ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

`` /Script/PhysicsControl.PhysicsControlComponent:LogControlsAndBodyModifiers ``

## `` PhysicsControlComponent:ResetBodyModifierToCachedBoneTransform ``

Указывает телу, связанному с модификатором, или модификаторам в наборе, на необходимость установить (путём
телепортации)своё положение и скорость в соответствии с кэшированной целью анимации. Влияет только на тела
компонентов скелетной сетки.
Стандартные наборы включают "All" и такие варианты, как "ArmLeft", в зависимости от того, как были созданы модификаторы тела.

@param Name Название модификатора тела или набора модификаторов тела, которые должны использоваться для идентификации сбрасываемого тела (тел).
@param Behavior Когда должен произойти сброс.
@param bApplyToModifiersWithName Если true, модификаторы тела с этим названием будут изменены
@param bApplyToSetsWithName Если true, модификаторы тела в наборах с этим названием будут изменены

Результат — `` void ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` Behavior `` | `` EResetToCachedTargetBehavior `` | const | `` ResetImmediately `` |
| `` bApplyToModifiersWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:ResetBodyModifierToCachedBoneTransform ``

## `` PhysicsControlComponent:ResetBodyModifiersInSetToCachedBoneTransforms ``

Вызывает ResetBodyModifierToCachedTarget для каждого модификатора тела в наборе

Результат — `` void ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SetName `` | `` FName `` | const | — |
| `` Behavior `` | `` EResetToCachedTargetBehavior `` | const | `` ResetImmediately `` |

`` /Script/PhysicsControl.PhysicsControlComponent:ResetBodyModifiersInSetToCachedBoneTransforms ``

## `` PhysicsControlComponent:ResetBodyModifiersToCachedBoneTransforms ``

Вызывает ResetBodyModifierToCachedTarget для каждого из модификаторов тела или модификаторов тела в наборе
Стандартные наборы включают "All" и такие варианты, как "ArmLeft", в зависимости от того, как были созданы модификаторы тела.
@param bApplyToModifiersWithName Если true, модификаторы тела с этим названием будут изменены
@param bApplyToSetsWithName Если true, модификаторы тела в наборах с этим названием будут изменены

Результат — `` void ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` Behavior `` | `` EResetToCachedTargetBehavior `` | const | `` ResetImmediately `` |
| `` bApplyToModifiersWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:ResetBodyModifiersToCachedBoneTransforms ``

## `` PhysicsControlComponent:ResetControlPoint ``

Сбрасывает контрольную точку на центр масс сетки

@param Name Название обновляемого элемента управления.

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:ResetControlPoint ``

## `` PhysicsControlComponent:SetBodyModifierCollisionType ``

Устанавливает тип столкновения для модификатора тела или модификаторов тела в наборе
Стандартные наборы включают "All" и такие варианты, как "ArmLeft", в зависимости от того, как были созданы модификаторы тела.

@param Name Название модификатора тела или набора для обновления.
@param CollisionType Тип столкновения, устанавливаемый для тела
@param bApplyToModifiersWithName Если true, модификаторы тела с этим названием будут изменены
@param bApplyToSetsWithName Если true, модификаторы тела в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` CollisionType `` | `` TEnumAsByte<ECollisionEnabled::Type> `` | const | `` QueryAndPhysics `` |
| `` bApplyToModifiersWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifierCollisionType ``

## `` PhysicsControlComponent:SetBodyModifierData ``

Изменяет существующие данные модификатора тела в модификаторе тела или модификаторах тела в наборе
Стандартные наборы включают "All" и такие варианты, как "ArmLeft", в зависимости от того, как были созданы модификаторы тела.

@param Name Название модификатора или набора для обновления.
@param ModifierData Новые данные
@param bApplyToModifiersWithName Если true, модификаторы тела с этим названием будут изменены
@param bApplyToSetsWithName Если true, модификаторы тела в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` ModifierData `` | `` FPhysicsControlModifierData `` | const | — |
| `` bApplyToModifiersWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifierData ``

## `` PhysicsControlComponent:SetBodyModifierDatas ``

Изменяет существующие данные модификатора тела в модификаторах тела или модификаторов тела в наборе
Стандартные наборы включают "All" и такие варианты, как "ArmLeft", в зависимости от того, как были созданы модификаторы тела.

@param Name Название модификаторов или наборов для обновления. Обратите внимание, что если они содержатся
       в массиве FPhysicsControlNameArray, его можно разделить.
@param ModifierData Новые данные
@param bApplyToModifiersWithName Если true, модификаторы тела с этим названием будут изменены
@param bApplyToSetsWithName Если true, модификаторы тела в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` ModifierData `` | `` FPhysicsControlModifierData `` | const | — |
| `` bApplyToModifiersWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifierDatas ``

## `` PhysicsControlComponent:SetBodyModifierDatasInSet ``

Изменяет существующие данные модификатора тела

@param Set Набор обновляемых модификаторов тела. Стандартные наборы включают в себя "Все" и такие варианты, как
       "ArmLeft", в зависимости от того, как были созданы модификаторы тела.
@param ModifierData Новые данные

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Set `` | `` FName `` | const | — |
| `` ModifierData `` | `` FPhysicsControlModifierData `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifierDatasInSet ``

## `` PhysicsControlComponent:SetBodyModifierGravityMultiplier ``

Устанавливает множитель гравитации для модификатора тела или модификаторов тела в наборе
Стандартные наборы включают "All" и такие варианты, как "ArmLeft", в зависимости от того, как были созданы модификаторы тела.

@param Name Название модификатора тела или набора для обновления.
@param GravityMultiplier Величина гравитации, применяемая при симуляции
@param bApplyToModifiersWithName Если true, модификаторы тела с этим названием будут изменены
@param bApplyToSetsWithName Если true, модификаторы тела в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` GravityMultiplier `` | `` float `` | const | `` 1.000000 `` |
| `` bApplyToModifiersWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifierGravityMultiplier ``

## `` PhysicsControlComponent:SetBodyModifierKinematicTarget ``

Задаёт преобразование кинематической цели для модификатора тела.

@param Name Название модификатора тела или набора для обновления.
@param KinematicTargetPosition Положение, используемое в качестве кинематической цели связанного тела,
       если оно кинематическое
@param KinematicTargetOrientation Ориентация, используемая в качестве кинематической цели связанного тела,
       если оно кинематическое
@param bMakeKinematic Если установлено, то тело станет кинематическим. Если не установлено, то оно не изменится.
@return Возвращает true, если модификатор тела найден, в противном случае — false

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` KinematicTargetPosition `` | `` FVector `` | const | — |
| `` KinematicTargetOrienation `` | `` FRotator `` | const | — |
| `` bMakeKinematic `` | `` bool `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifierKinematicTarget ``

## `` PhysicsControlComponent:SetBodyModifierKinematicTargetSpace ``

Устанавливает конкретные кинематические цели в пространстве применяемые для модификатора тела или модификаторов тела в наборе
Стандартные наборы включают "All" и такие варианты, как "ArmLeft", в зависимости от того, как были созданы модификаторы тела.

@param Name Название модификатора тела или набора для обновления.
@param KinematicTargetSpace Пространство, в котором должна примениться кинематическая цель.
@param bApplyToModifiersWithName Если true, модификаторы тела с этим названием будут изменены
@param bApplyToSetsWithName Если true, модификаторы тела в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` KinematicTargetSpace `` | `` EPhysicsControlKinematicTargetSpace `` | const | — |
| `` bApplyToModifiersWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifierKinematicTargetSpace ``

## `` PhysicsControlComponent:SetBodyModifierMovementType ``

Задаёт тип перемещения для модификатора тела или модификаторов тела в наборе

@param Name Название модификатора тела или набора для обновления.
@param MovementType Включить/отключить симуляцию для тела
@param bApplyToModifiersWithName Если true, модификаторы тела с этим названием будут изменены
@param bApplyToSetsWithName Если true, модификаторы тела в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` MovementType `` | `` EPhysicsMovementType `` | const | `` Simulated `` |
| `` bApplyToModifiersWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifierMovementType ``

## `` PhysicsControlComponent:SetBodyModifierPhysicsBlendWeight ``

Устанавливает вес размытия физических объектов для модификатора тела или модификаторов тела в наборе
Стандартные наборы включают "All" и такие варианты, как "ArmLeft", в зависимости от того, как были созданы модификаторы тела.

@param Name Название модификатора тела или набора для обновления.
@param PhysicsBlendWeight Вес смешивания между преобразованием тела
       при анимации и преобразованием, полученным при симуляции.
@param bApplyToModifiersWithName Если true, модификаторы тела с этим названием будут изменены
@param bApplyToSetsWithName Если true, модификаторы тела в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` PhysicsBlendWeight `` | `` float `` | const | `` 1.000000 `` |
| `` bApplyToModifiersWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifierPhysicsBlendWeight ``

## `` PhysicsControlComponent:SetBodyModifierSparseData ``

Изменяет существующие данные модификатора тела в модификаторе тела или модификаторах тела в наборе

@param Name Название модификатора тела или набора для обновления.
@param ModifierData Новые данные
@param bApplyToModifiersWithName Если true, модификаторы тела с этим названием будут изменены
@param bApplyToSetsWithName Если true, модификаторы тела в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` ModifierData `` | `` FPhysicsControlModifierSparseData `` | const | — |
| `` bApplyToModifiersWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifierSparseData ``

## `` PhysicsControlComponent:SetBodyModifierSparseDatas ``

Изменяет существующие данные модификатора тела в модификаторах тела или модификаторов тела в наборе
Стандартные наборы включают "All" и такие варианты, как "ArmLeft", в зависимости от того, как были созданы модификаторы тела.

@param Name Название модификаторов или наборов для обновления. Обратите внимание, что если они содержатся в массиве FPhysicsControlNameArray,
       его можно разделить.
@param ModifierData Новые данные
@param bApplyToModifiersWithName Если true, модификаторы тела с этим названием будут изменены
@param bApplyToSetsWithName Если true, модификаторы тела в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` ModifierData `` | `` FPhysicsControlModifierSparseData `` | const | — |
| `` bApplyToModifiersWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifierSparseDatas ``

## `` PhysicsControlComponent:SetBodyModifierSparseDatasInSet ``

Изменяет существующие данные модификатора тела

@param Set Набор обновляемых модификаторов тела. Стандартные наборы включают в себя "Все" и такие варианты, как
       "ArmLeft", в зависимости от того, как были созданы модификаторы тела.
@param ModifierData Новые данные

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Set `` | `` FName `` | const | — |
| `` ModifierData `` | `` FPhysicsControlModifierSparseData `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifierSparseDatasInSet ``

## `` PhysicsControlComponent:SetBodyModifierUpdateKinematicFromSimulation ``

Устанавливает, должен или нет модификатор тела обновлять кинематику из результатов симуляции
для модификатора тела или модификаторов тела в наборе
Стандартные наборы включают "All" и такие варианты, как "ArmLeft", в зависимости от того, как были созданы модификаторы тела.

@param Name Название модификатора тела или набора для обновления.
@param bUpdateKinematicFromSimulation Следует ли обновлять тело на основании результатов симуляции,
 когда оно является кинематическим, или оно должно отслеживать кинематическую цель напрямую. Скорее всего,
 эта функция будет полезна при использовании асинхронной физики, чтобы кинематические части вели себя так же,
 как динамические.
@param bApplyToModifiersWithName Если true, модификаторы тела с этим названием будут изменены
@param bApplyToSetsWithName Если true, модификаторы тела в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` bUpdateKinematicFromSimulation `` | `` bool `` | const | — |
| `` bApplyToModifiersWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifierUpdateKinematicFromSimulation ``

## `` PhysicsControlComponent:SetBodyModifiersCollisionType ``

Устанавливает тип столкновения для модификаторов тела или модификаторов тела в наборах
Стандартные наборы включают "All" и такие варианты, как "ArmLeft", в зависимости от того, как были созданы модификаторы тела.

@param Name Название модификаторов тела или наборов для обновления. Если они есть в массиве
 FPhysicsControlNameArray, его можно разделить.
@param CollisionType Тип столкновения, устанавливаемый для тел
@param bApplyToModifiersWithName Если true, модификаторы тела с этим названием будут изменены
@param bApplyToSetsWithName Если true, модификаторы тела в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` CollisionType `` | `` TEnumAsByte<ECollisionEnabled::Type> `` | const | `` QueryAndPhysics `` |
| `` bApplyToModifiersWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifiersCollisionType ``

## `` PhysicsControlComponent:SetBodyModifiersGravityMultiplier ``

Устанавливает множитель гравитации для модификаторов тела или модификаторов тела в наборах
Стандартные наборы включают "All" и такие варианты, как "ArmLeft", в зависимости от того, как были созданы модификаторы тела.

@param Name Название модификаторов тела или наборов для обновления. Если они есть в массиве
 FPhysicsControlNameArray, его можно разделить.
@param GravityMultiplier Величина гравитации, применяемая при симуляции
@param bApplyToModifiersWithName Если true, модификаторы тела с этим названием будут изменены
@param bApplyToSetsWithName Если true, модификаторы тела в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` GravityMultiplier `` | `` float `` | const | `` 1.000000 `` |
| `` bApplyToModifiersWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifiersGravityMultiplier ``

## `` PhysicsControlComponent:SetBodyModifiersInSetCollisionType ``

Задаёт тип столкновения для модификаторов тела

@param Set Набор обновляемых модификаторов тела. Стандартные наборы включают "All" и такие варианты, как
       "ArmLeft", в зависимости от того, как были созданы модификаторы тела.
@param CollisionType Тип столкновения, устанавливаемый для тел

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Set `` | `` FName `` | const | — |
| `` CollisionType `` | `` TEnumAsByte<ECollisionEnabled::Type> `` | const | `` QueryAndPhysics `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifiersInSetCollisionType ``

## `` PhysicsControlComponent:SetBodyModifiersInSetGravityMultiplier ``

Задаёт множитель гравитации для модификаторов тела

@param Set Набор обновляемых модификаторов тела. Стандартные наборы включают "All" и такие варианты, как
       "ArmLeft", в зависимости от того, как были созданы модификаторы тела.
@param GravityMultiplier Величина гравитации, применяемая при симуляции

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Set `` | `` FName `` | const | — |
| `` GravityMultiplier `` | `` float `` | const | `` 1.000000 `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifiersInSetGravityMultiplier ``

## `` PhysicsControlComponent:SetBodyModifiersInSetKinematicTargetSpace ``

Устанавливает конкретные применяемые кинематические цели в пространстве

@param Set Набор обновляемых модификаторов тела. Стандартные наборы включают "All" и такие варианты, как
       "ArmLeft", в зависимости от того, как были созданы модификаторы тела.
@param KinematicTargetSpace Пространство, в котором должна примениться кинематическая цель.

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Set `` | `` FName `` | const | — |
| `` KinematicTargetSpace `` | `` EPhysicsControlKinematicTargetSpace `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifiersInSetKinematicTargetSpace ``

## `` PhysicsControlComponent:SetBodyModifiersInSetMovementType ``

Задаёт тип перемещения для модификаторов тела.

@param Set Набор обновляемых модификаторов тела. Стандартные наборы включают "All" и такие варианты, как
       "ArmLeft", в зависимости от того, как были созданы модификаторы тела.
@param MovementType Включить/отключить симуляцию для тел

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Set `` | `` FName `` | const | — |
| `` MovementType `` | `` EPhysicsMovementType `` | const | `` Simulated `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifiersInSetMovementType ``

## `` PhysicsControlComponent:SetBodyModifiersInSetPhysicsBlendWeight ``

Задаёт вес размытия физических объектов для модификаторов тела.

@param Set Набор обновляемых модификаторов тела. Стандартные наборы включают "All" и такие варианты, как
       "ArmLeft", в зависимости от того, как были созданы модификаторы тела.
@param PhysicsBlendWeight Вес смешивания между преобразованием тела
       при анимации и преобразованием, полученным при симуляции.

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Set `` | `` FName `` | const | — |
| `` PhysicsBlendWeight `` | `` float `` | const | `` 1.000000 `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifiersInSetPhysicsBlendWeight ``

## `` PhysicsControlComponent:SetBodyModifiersInSetUpdateKinematicFromSimulation ``

Устанавливает, должны ли модификаторы тела обновлять кинематику на основании результатов симуляции

@param Set Набор обновляемых модификаторов тела. Стандартные наборы включают "All" и такие варианты, как
       "ArmLeft", в зависимости от того, как были созданы модификаторы тела.
@param bUpdateKinematicFromSimulation Следует ли обновлять тело на основании результатов симуляции,
 когда оно является кинематическим, или оно должно отслеживать кинематическую цель напрямую. Скорее всего,
 эта функция будет полезна при использовании асинхронной физики, чтобы кинематические части вели себя так же,
 как динамические.

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Set `` | `` FName `` | const | — |
| `` bUpdateKinematicFromSimulation `` | `` bool `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifiersInSetUpdateKinematicFromSimulation ``

## `` PhysicsControlComponent:SetBodyModifiersKinematicTargetSpace ``

Устанавливает конкретные кинематические цели в пространстве применяемые для модификаторов тела или модификаторов тела в наборах
Стандартные наборы включают "All" и такие варианты, как "ArmLeft", в зависимости от того, как были созданы модификаторы тела.

@param Name Название модификаторов тела или наборов для обновления. Если они есть в массиве
 FPhysicsControlNameArray, его можно разделить.
@param KinematicTargetSpace Пространство, в котором должна примениться кинематическая цель.
@param bApplyToModifiersWithName Если true, модификаторы тела с этим названием будут изменены
@param bApplyToSetsWithName Если true, модификаторы тела в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` KinematicTargetSpace `` | `` EPhysicsControlKinematicTargetSpace `` | const | — |
| `` bApplyToModifiersWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifiersKinematicTargetSpace ``

## `` PhysicsControlComponent:SetBodyModifiersMovementType ``

Задаёт тип перемещения для модификаторов тела или модификаторов тела в наборах

@param Names Название модификаторов тела или наборов для обновления. Если они есть в массиве
 FPhysicsControlNameArray, его можно разделить.
@param bApplyToModifiersWithName Если true, будут изменяться модификаторы тела с этим названием
@param bApplyToSetsWithName Если true, модификаторы тела с этим названием будут изменены
@param MovementType Включить/отключить симуляцию для тел

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` MovementType `` | `` EPhysicsMovementType `` | const | `` Simulated `` |
| `` bApplyToModifiersWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifiersMovementType ``

## `` PhysicsControlComponent:SetBodyModifiersPhysicsBlendWeight ``

Устанавливает вес размытия физических объектов для модификаторов тела или модификаторов тела в наборах
Стандартные наборы включают "All" и такие варианты, как "ArmLeft", в зависимости от того, как были созданы модификаторы тела.

@param Name Название модификаторов тела или наборов для обновления. Если они есть в массиве
 FPhysicsControlNameArray, его можно разделить.
@param PhysicsBlendWeight Вес смешивания между преобразованием тела
       при анимации и преобразованием, полученным при симуляции.
@param bApplyToModifiersWithName Если true, модификаторы тела с этим названием будут изменены
@param bApplyToSetsWithName Если true, модификаторы тела в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` PhysicsBlendWeight `` | `` float `` | const | `` 1.000000 `` |
| `` bApplyToModifiersWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifiersPhysicsBlendWeight ``

## `` PhysicsControlComponent:SetBodyModifiersUpdateKinematicFromSimulation ``

Устанавливает, должны или нет модификаторы тела обновлять кинематику из результатов
симуляции для модификаторов тела или модификаторов тела в наборах
Стандартные наборы включают "All" и такие варианты, как "ArmLeft", в зависимости от того, как были созданы модификаторы тела.

@param Name Название модификаторов тела или наборов для обновления. Если они есть в массиве
 FPhysicsControlNameArray, его можно разделить.
@param bUpdateKinematicFromSimulation Следует ли обновлять тело на основании результатов симуляции,
 когда оно является кинематическим, или оно должно отслеживать кинематическую цель напрямую. Скорее всего,
 эта функция будет полезна при использовании асинхронной физики, чтобы кинематические части вели себя так же,
 как динамические.
@param bApplyToModifiersWithName Если true, модификаторы тела с этим названием будут изменены
@param bApplyToSetsWithName Если true, модификаторы тела в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` bUpdateKinematicFromSimulation `` | `` bool `` | const | — |
| `` bApplyToModifiersWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetBodyModifiersUpdateKinematicFromSimulation ``

## `` PhysicsControlComponent:SetCachedBoneData ``

Позволяет вызывающему элементу переопределить цель, которая будет рассчитана и кэширована
в начале обновления компонента управления физикой. Эта функция вряд ли пригодится при использовании встроенного такта,
но если вы обновляете компонент вручную, то можете вызвать её после UpdateTargetCaches,
но перед UpdateControls.

@return Возвращает значение true в случае успеха и false, если для кости не удалось найти кэшированную цель.

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMeshComponent `` | `` USkeletalMeshComponent* `` | const | — |
| `` BoneName `` | `` FName `` | const | — |
| `` TM `` | `` FTransform `` | out, reference, const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:SetCachedBoneData ``

## `` PhysicsControlComponent:SetCachedBoneVelocitiesToZero ``

Обнуляет кэшированные скорости костей, забывая все ранее использованные преобразования. Это может быть полезно,
если поза внезапно меняется, а вы не хотите, чтобы это изменение отражалось на моделируемых скоростях.

Результат — `` void ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/PhysicsControl.PhysicsControlComponent:SetCachedBoneVelocitiesToZero ``

## `` PhysicsControlComponent:SetControlAngularData ``

Изменяет существующие угловые данные в регуляторе (или их наборе), т. е. силу
и прочие параметры, управляющие движением к цели
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Название обновляемого регулятора (или их набора).
@param Strength Сила, используемая для управления угловым движением
@param DampingRatio Величина демпфирования, связанная с угловой силой. При значении 1 выполняется сильно амортизированное движение
@param ExtraDamping Степень дополнительного углового демпфирования
@param MaxTorque Максимальный крутящий момент, используемый для управления угловым движением. Ноль означает отсутствие ограничений.
@param bEnableControl Включает регулятор, если он в данный момент отключён
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` Strength `` | `` float `` | const | `` 1.000000 `` |
| `` DampingRatio `` | `` float `` | const | `` 1.000000 `` |
| `` ExtraDamping `` | `` float `` | const | `` 0.000000 `` |
| `` MaxTorque `` | `` float `` | const | `` 0.000000 `` |
| `` bEnableControl `` | `` bool `` | const | `` true `` |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlAngularData ``

## `` PhysicsControlComponent:SetControlData ``

Изменяет существующие данные в регуляторе (или их наборе), т. е. силу
и прочие параметры, управляющие движением к цели
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Название обновляемого регулятора (или их набора).
@param ControlData Новые данные регулятора
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` ControlData `` | `` FPhysicsControlData `` | const | — |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlData ``

## `` PhysicsControlComponent:SetControlDatas ``

Изменяет существующие данные в регуляторах (или их наборах), т. е. силу
и прочие параметры, управляющие движением к целям
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Названия обновляемых регуляторов (или их наборов). Если они есть в массиве
 FPhysicsControlNameArray, его можно разделить.
@param ControlData Новые данные регулятора
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` ControlData `` | `` FPhysicsControlData `` | const | — |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlDatas ``

## `` PhysicsControlComponent:SetControlDatasInSet ``

Изменяет существующие данные регуляторов, т. е. значения силы и прочие параметры регуляторов, управляющие движением к целям

@param Set Набор обновляемых регуляторов. Стандартные наборы включают "All", "WorldSpace",
       "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft", в зависимости от того, как были созданы регуляторы.
@param ControlData Новые данные регулятора

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Set `` | `` FName `` | const | — |
| `` ControlData `` | `` FPhysicsControlData `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlDatasInSet ``

## `` PhysicsControlComponent:SetControlDisableCollision ``

@param Name Название обновляемого регулятора (или их набора). Стандартные наборы включают "All", "WorldSpace",
       "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft", в зависимости от того, как были созданы регуляторы.
@param bDisableCollision Если параметр задан, то регулятор отключит столкновение между телами, которые он соединяет.
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` bDisableCollision `` | `` bool `` | const | — |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlDisableCollision ``

## `` PhysicsControlComponent:SetControlEnabled ``

Активирует или деактивирует регулятор (или их набор).
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Название обновляемого регулятора (или их набора).
@param bEnable Включить/отключить регулятор
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` bEnable `` | `` bool `` | const | `` true `` |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlEnabled ``

## `` PhysicsControlComponent:SetControlLinearData ``

Изменяет существующие линейные данные в регуляторе (или их наборах), т. е. силу
и прочие параметры, управляющие движением к цели
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Название обновляемого регулятора (или их набора).
@param Strength Сила, используемая для управления линейным движением
@param DampingRatio Величина демпфирования, связанная с линейной силой. При значении 1 выполняется сильно амортизированное движение
@param ExtraDamping Степень дополнительного линейного демпфирования
@param MaxForce Максимальная сила, используемая для управления линейным движением. Ноль означает отсутствие ограничений.
@param bEnableControl Включает регулятор, если он в данный момент отключён
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` Strength `` | `` float `` | const | `` 1.000000 `` |
| `` DampingRatio `` | `` float `` | const | `` 1.000000 `` |
| `` ExtraDamping `` | `` float `` | const | `` 0.000000 `` |
| `` MaxForce `` | `` float `` | const | `` 0.000000 `` |
| `` bEnableControl `` | `` bool `` | const | `` true `` |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlLinearData ``

## `` PhysicsControlComponent:SetControlMultiplier ``

Изменяет существующие данные в регуляторе (или их наборе) с помощью множителей
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Название обновляемого регулятора (или их набора).
@param ControlMultipliers Новые множители регулятора
@param bEnableControl Включает регулятор, если он в данный момент отключён
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` ControlMultiplier `` | `` FPhysicsControlMultiplier `` | const | — |
| `` bEnableControl `` | `` bool `` | const | `` true `` |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlMultiplier ``

## `` PhysicsControlComponent:SetControlMultipliers ``

Изменяет существующие данные в регуляторах (или их наборах) с помощью множителей
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Названия обновляемых регуляторов (или их наборов). Если они есть в массиве
 FPhysicsControlNameArray, его можно разделить.
@param ControlMultiplier Новый множитель регуляторы
@param bEnableControl Включает регуляторы, если они в данный момент отключены
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` ControlMultiplier `` | `` FPhysicsControlMultiplier `` | const | — |
| `` bEnableControl `` | `` bool `` | const | `` true `` |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlMultipliers ``

## `` PhysicsControlComponent:SetControlMultipliersInSet ``

Изменяет существующие данные регулятора с помощью множителей

@param Set Набор обновляемых регуляторов. Стандартные наборы включают "All", "WorldSpace",
       "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft", в зависимости от того, как были созданы регуляторы.
@param ControlMultiplier Новый множитель регулятора
@param bEnableControl Включает регуляторы, если они в настоящий момент отключены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Set `` | `` FName `` | const | — |
| `` ControlMultiplier `` | `` FPhysicsControlMultiplier `` | const | — |
| `` bEnableControl `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlMultipliersInSet ``

## `` PhysicsControlComponent:SetControlParent ``

Обновляет часть родительского объекта регулятора (или их набора). Обратите внимание, что это не изменит
название регулятора (чтобы не ввести в заблуждение), наборы, в которые он включён, и т. д.
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` ParentComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` ParentBoneName `` | `` FName `` | const | — |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlParent ``

## `` PhysicsControlComponent:SetControlParents ``

Обновляет часть родительского объекта регуляторов (или их наборов). Обратите внимание, что это не изменит
название регуляторов (чтобы не ввести в заблуждение), наборы, в которые они включены, и т. д.
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` ParentComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` ParentBoneName `` | `` FName `` | const | — |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlParents ``

## `` PhysicsControlComponent:SetControlParentsInSet ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Set `` | `` FName `` | const | — |
| `` ParentComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` ParentBoneName `` | `` FName `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlParentsInSet ``

## `` PhysicsControlComponent:SetControlPoint ``

Устанавливает точку, в которой регуляторы будут "продвигать" дочерний объект.

@param Name Название обновляемого регулятора.
@param Position Положение контрольной точки на дочернем объекте сетки (актуально, только если этот
       объект используется и симулируется)

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` Position `` | `` FVector `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlPoint ``

## `` PhysicsControlComponent:SetControlSparseData ``

Изменяет существующие данные в регуляторе (или их наборе), т. е. силу
и прочие параметры, управляющие движением к цели
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Название обновляемого регулятора (или их набора).
@param ControlData Новые данные регулятора
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` ControlData `` | `` FPhysicsControlSparseData `` | const | — |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlSparseData ``

## `` PhysicsControlComponent:SetControlSparseDatas ``

Изменяет существующие данные в регуляторах (или их наборах), т. е. силу
и прочие параметры, управляющие движением к целям
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Названия обновляемых регуляторов (или их наборов). Если они есть в массиве
 FPhysicsControlNameArray, его можно разделить.
@param ControlData Новые данные регулятора
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` ControlData `` | `` FPhysicsControlSparseData `` | const | — |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlSparseDatas ``

## `` PhysicsControlComponent:SetControlSparseDatasInSet ``

Изменяет существующие данные регуляторов, т. е. значения силы и прочие параметры регуляторов, управляющие движением к целям

@param Set Набор обновляемых регуляторов. Стандартные наборы включают "All", "WorldSpace",
       "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft", в зависимости от того, как были созданы регуляторы.
@param ControlData Новые данные регулятора

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Set `` | `` FName `` | const | — |
| `` ControlData `` | `` FPhysicsControlSparseData `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlSparseDatasInSet ``

## `` PhysicsControlComponent:SetControlSparseMultiplier ``

Изменяет существующие данные в регуляторе (или их наборе) с помощью множителей
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Название обновляемого регулятора (или их набора).
@param ControlMultipliers Новые множители регулятора
@param bEnableControl Включает регулятор, если он в данный момент отключён
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` ControlMultiplier `` | `` FPhysicsControlSparseMultiplier `` | const | — |
| `` bEnableControl `` | `` bool `` | const | `` true `` |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlSparseMultiplier ``

## `` PhysicsControlComponent:SetControlSparseMultipliers ``

Изменяет существующие данные в регуляторах (или их наборах) с помощью множителей
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Названия обновляемых регуляторов (или их наборов). Обратите внимание, что если они содержатся в массиве
 FPhysicsControlNameArray,       его можно разделить.
@param ControlMultiplier Новый множитель регуляторы
@param bEnableControl Включает регуляторы, если они в данный момент отключены
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` ControlMultiplier `` | `` FPhysicsControlSparseMultiplier `` | const | — |
| `` bEnableControl `` | `` bool `` | const | `` true `` |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlSparseMultipliers ``

## `` PhysicsControlComponent:SetControlSparseMultipliersInSet ``

Изменяет существующие данные регулятора с помощью множителей

@param Set Набор обновляемых регуляторов. Стандартные наборы включают "All", "WorldSpace",
       "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft", в зависимости от того, как были созданы регуляторы.
@param ControlMultiplier Новый множитель регулятора
@param bEnableControl Включает регуляторы, если они в настоящий момент отключены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Set `` | `` FName `` | const | — |
| `` ControlMultiplier `` | `` FPhysicsControlSparseMultiplier `` | const | — |
| `` bEnableControl `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlSparseMultipliersInSet ``

## `` PhysicsControlComponent:SetControlTarget ``

Изменяет существующую цель регулятора (или их набора) — т. е. то, подо что они подстраиваются,
относительно родительских объектов
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Название обновляемого регулятора (или их набора).
@param ControlTarget Новая цель регулятора
@param bEnableControl Включает регулятор, если он в данный момент отключён
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` ControlTarget `` | `` FPhysicsControlTarget `` | const | — |
| `` bEnableControl `` | `` bool `` | const | `` true `` |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlTarget ``

## `` PhysicsControlComponent:SetControlTargetOrientation ``

Изменяет существующую цель регулятора (или их набора) — т. е. то, подо что они подстраиваются,
относительно родительских объектов
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Название обновляемого регулятора (или их набора).
@param Orientation Новая цель ориентации для регулятора
@param AngularVelocityDeltaTime Если значение не равно нулю, угловая скорость цели будет рассчитана с использованием её текущего
       положения. Если значение равно нулю, то скорость цели тоже будет нулевой.
@param bEnableControl Включает регулятор, если он в данный момент отключён
@param bApplyControlPointToTarget Если true, то положение/ориентация цели обрабатывается как
       для "виртуального" объекта. В этом случае система пытается переместить объект,
       чтобы он соответствовал положению этого "виртуального" объекта, который был помещён в
       преобразование цели. Использовать, когда нужно указать преобразование
       цели для объекта в целом. Если установлено значение false, то преобразование цели
       используется как есть и система перемещает контрольную точку в направлении этого
       преобразования.
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены
@return Возвращает значение true, если элемент управления (набор) можно найти

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` Orientation `` | `` FRotator `` | const | — |
| `` AngularVelocityDeltaTime `` | `` float `` | const | — |
| `` bEnableControl `` | `` bool `` | const | `` true `` |
| `` bApplyControlPointToTarget `` | `` bool `` | const | `` false `` |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlTargetOrientation ``

## `` PhysicsControlComponent:SetControlTargetOrientations ``

Изменяет существующую цель регуляторов (или их наборов) — т. е. то, подо что они подстраиваются,
относительно родительских объектов
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Название обновляемого регулятора (или их набора).
@param Orientation Новая цель ориентации для регулятора
@param AngularVelocityDeltaTime Если значение не равно нулю, угловая скорость цели будет рассчитана с использованием её текущего
       положения. Если значение равно нулю, то скорость цели тоже будет нулевой.
@param bEnableControl Включает регулятор, если он в данный момент отключён
@param bApplyControlPointToTarget Если true, то положение/ориентация цели обрабатывается как
       для "виртуального" объекта. В этом случае система пытается переместить объект,
       чтобы он соответствовал положению этого "виртуального" объекта, который был помещён в
       преобразование цели. Использовать, когда нужно указать преобразование
       цели для объекта в целом. Если установлено значение false, то преобразование цели
       используется как есть и система перемещает контрольную точку в направлении этого
       преобразования.
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены
@return Возвращает значение true, если можно найти все элементы управления

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` Orientation `` | `` FRotator `` | const | — |
| `` AngularVelocityDeltaTime `` | `` float `` | const | — |
| `` bEnableControl `` | `` bool `` | const | `` true `` |
| `` bApplyControlPointToTarget `` | `` bool `` | const | `` false `` |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlTargetOrientations ``

## `` PhysicsControlComponent:SetControlTargetOrientationsFromArray ``

Вызывает SetControlTargetPosition для каждого элемента имён элементов управления и позиций. Эти массивы должны соответствовать
по размеру.
@return Возвращает значение true, если массивы управления/позиции совпадают, false, если нет.

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` Orientations `` | `` TArray<FRotator> `` | out, reference, const | — |
| `` VelocityDeltaTime `` | `` float `` | const | — |
| `` bEnableControl `` | `` bool `` | const | `` true `` |
| `` bApplyControlPointToTarget `` | `` bool `` | const | `` false `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlTargetOrientationsFromArray ``

## `` PhysicsControlComponent:SetControlTargetOrientationsInSet ``

Вызывает SetControlTargetOrientation для каждого из элементов управления в наборе
@return Возвращает true, если набор и все элементы управления можно обнаружить

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SetName `` | `` FName `` | const | — |
| `` Orientation `` | `` FRotator `` | const | — |
| `` AngularVelocityDeltaTime `` | `` float `` | const | — |
| `` bEnableControl `` | `` bool `` | const | `` true `` |
| `` bApplyControlPointToTarget `` | `` bool `` | const | `` false `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlTargetOrientationsInSet ``

## `` PhysicsControlComponent:SetControlTargetPoses ``

Вычисляет и задаёт существующую цель регулятора. При этом берётся "виртуальное" положение/ориентация родительского
и дочернего элементов и вычисляется относительный регулятор. При этом для bApplyControlPointToTarget будет установлено значение true.

@param Name              Название обновляемого регулятора.
@param ParentPosition    Положение виртуального/целевого родительского элемента
@param ParentOrientation Ориентация виртуального/целевого родительского элемента
@param ChildPosition Положение виртуального/целевого дочернего элемента
@param ChildOrientation Ориентация виртуального/целевого дочернего элемента
@param VelocityDeltaTime Если значение не равно нулю, скорость цели будет рассчитана с учётом текущего положения
       цели. Если значение равно нулю, то скорость цели тоже будет нулевой.
@param bEnableControl Включает регулятор, если он в настоящий момент отключён
@return                Возвращает true, если регулятор был найден и изменён, в противном случае — false

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` ParentPosition `` | `` FVector `` | const | — |
| `` ParentOrientation `` | `` FRotator `` | const | — |
| `` ChildPosition `` | `` FVector `` | const | — |
| `` ChildOrientation `` | `` FRotator `` | const | — |
| `` VelocityDeltaTime `` | `` float `` | const | — |
| `` bEnableControl `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlTargetPoses ``

## `` PhysicsControlComponent:SetControlTargetPosition ``

Изменяет существующую цель регулятора (или их набора) — т. е. то, подо что они подстраиваются,
относительно родительских объектов
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Название обновляемого регулятора (или их набора).
@param Position          Новая цель положения для регулятора
@param VelocityDeltaTime Если значение не равно нулю, скорость цели будет рассчитана с использованием её текущего
       положения. Если значение равно нулю, то скорость цели тоже будет нулевой.
@param bEnableControl Включает регулятор, если он в данный момент отключён
@param bApplyControlPointToTarget Если true, то положение/ориентация цели обрабатывается как
       для "виртуального" объекта. В этом случае система пытается переместить объект,
       чтобы он соответствовал положению этого "виртуального" объекта, который был помещён в
       преобразование цели. Использовать, когда нужно указать преобразование
       цели для объекта в целом. Если установлено значение false, то преобразование цели
       используется как есть и система перемещает контрольную точку в направлении этого
       преобразования.
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены
@return Возвращает значение true, если элемент управления (набор) можно найти

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` Position `` | `` FVector `` | const | — |
| `` VelocityDeltaTime `` | `` float `` | const | — |
| `` bEnableControl `` | `` bool `` | const | `` true `` |
| `` bApplyControlPointToTarget `` | `` bool `` | const | `` false `` |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlTargetPosition ``

## `` PhysicsControlComponent:SetControlTargetPositionAndOrientation ``

Изменяет существующую цель регулятора (или их набора) — т. е. то, подо что они подстраиваются,
относительно родительских объектов
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Название обновляемого регулятора (или их набора).
@param Position Новая цель положения для регулятора
@param Orientation Новая цель ориентации для регулятора
@param VelocityDeltaTime Если значение не равно нулю, скорость цели будет рассчитана с использованием её текущего
       положения. Если значение равно нулю, то скорость цели тоже будет нулевой.
@param bEnableControl Включает регулятор, если он в данный момент отключён
@param bApplyControlPointToTarget Если true, то положение/ориентация цели обрабатывается как
       для "виртуального" объекта. В этом случае система пытается переместить объект, чтобы он соответствовал положению
      этого "виртуального" объекта, который был помещён в преобразование цели. Использовать, когда нужно указать преобразование
       цели для объекта в целом. Если установлено значение false, то преобразование цели
       используется как есть и система перемещает контрольную точку в направлении этого
       преобразования.
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены
@return Возвращает значение true, если элемент управления (набор) можно найти

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` Position `` | `` FVector `` | const | — |
| `` Orientation `` | `` FRotator `` | const | — |
| `` VelocityDeltaTime `` | `` float `` | const | — |
| `` bEnableControl `` | `` bool `` | const | `` true `` |
| `` bApplyControlPointToTarget `` | `` bool `` | const | `` false `` |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlTargetPositionAndOrientation ``

## `` PhysicsControlComponent:SetControlTargetPositions ``

Изменяет существующую цель регуляторов (или их наборов) — т. е. то, подо что они подстраиваются,
относительно родительских объектов
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Названия обновляемых регуляторов (или их наборов).
@param Position Новая цель положения для регулятора
@param VelocityDeltaTime Если значение не равно нулю, скорость цели будет рассчитана с использованием её текущего
       положения. Если значение равно нулю, то скорость цели тоже будет нулевой.
@param bEnableControl Включает регулятор, если он в данный момент отключён
@param bApplyControlPointToTarget Если true, то положение/ориентация цели обрабатывается как
       для "виртуального" объекта. В этом случае система пытается переместить объект, чтобы он соответствовал положению
      этого "виртуального" объекта, который был помещён в преобразование цели. Использовать, когда нужно указать преобразование
       цели для объекта в целом. Если установлено значение false, то преобразование цели
       используется как есть и система перемещает контрольную точку в направлении этого
       преобразования.
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены
@return Возвращает значение true, если можно найти все элементы управления (наборы)

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` Position `` | `` FVector `` | const | — |
| `` VelocityDeltaTime `` | `` float `` | const | — |
| `` bEnableControl `` | `` bool `` | const | `` true `` |
| `` bApplyControlPointToTarget `` | `` bool `` | const | `` false `` |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlTargetPositions ``

## `` PhysicsControlComponent:SetControlTargetPositionsAndOrientations ``

Изменяет существующую цель регуляторов (или их наборов) — т. е. то, подо что они подстраиваются,
относительно родительских объектов
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Названия обновляемых регуляторов (или их наборов).
@param Position Новая цель положения для регулятора
@param Orientation Новая цель ориентации для регулятора
@param VelocityDeltaTime Если значение не равно нулю, скорость цели будет рассчитана с использованием её текущего
       положения. Если значение равно нулю, то скорость цели тоже будет нулевой.
@param bEnableControl Включает регулятор, если он в данный момент отключён
@param bApplyControlPointToTarget Если true, то положение/ориентация цели обрабатывается как
       для "виртуального" объекта. В этом случае система пытается переместить объект, чтобы он соответствовал положению
      этого "виртуального" объекта, который был помещён в преобразование цели. Использовать, когда нужно указать преобразование
       цели для объекта в целом. Если установлено значение false, то преобразование цели
       используется как есть и система перемещает контрольную точку в направлении этого
       преобразования.
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены
@return Возвращает значение true, если были найдены все названия элементов управления

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` Position `` | `` FVector `` | const | — |
| `` Orientation `` | `` FRotator `` | const | — |
| `` VelocityDeltaTime `` | `` float `` | const | — |
| `` bEnableControl `` | `` bool `` | const | `` true `` |
| `` bApplyControlPointToTarget `` | `` bool `` | const | `` false `` |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlTargetPositionsAndOrientations ``

## `` PhysicsControlComponent:SetControlTargetPositionsAndOrientationsFromArray ``

Вызывает SetControlTargetPositionAndOrientation для каждого элемента имён элементов управления, ориентаций и позиций.
Эти массивы должны соответствовать по размеру.
@return Возвращает значение true, если массивы управления/позиции/ориентации совпадают, false, если нет.

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` Positions `` | `` TArray<FVector> `` | out, reference, const | — |
| `` Orientations `` | `` TArray<FRotator> `` | out, reference, const | — |
| `` VelocityDeltaTime `` | `` float `` | const | — |
| `` bEnableControl `` | `` bool `` | const | `` true `` |
| `` bApplyControlPointToTarget `` | `` bool `` | const | `` false `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlTargetPositionsAndOrientationsFromArray ``

## `` PhysicsControlComponent:SetControlTargetPositionsAndOrientationsInSet ``

Вызывает SetControlTargetPositionAndOrientation для каждого из элементов управления в наборе
@return Возвращает true, если набор был найден

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SetName `` | `` FName `` | const | — |
| `` Position `` | `` FVector `` | const | — |
| `` Orientation `` | `` FRotator `` | const | — |
| `` VelocityDeltaTime `` | `` float `` | const | — |
| `` bEnableControl `` | `` bool `` | const | `` true `` |
| `` bApplyControlPointToTarget `` | `` bool `` | const | `` false `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlTargetPositionsAndOrientationsInSet ``

## `` PhysicsControlComponent:SetControlTargetPositionsFromArray ``

Вызывает SetControlTargetPosition для каждого элемента имён элементов управления и позиций. Эти массивы должны соответствовать
по размеру.
@return Возвращает значение true, если массивы управления/позиции совпадают, false, если нет.

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` Positions `` | `` TArray<FVector> `` | out, reference, const | — |
| `` VelocityDeltaTime `` | `` float `` | const | — |
| `` bEnableControl `` | `` bool `` | const | `` true `` |
| `` bApplyControlPointToTarget `` | `` bool `` | const | `` false `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlTargetPositionsFromArray ``

## `` PhysicsControlComponent:SetControlTargetPositionsInSet ``

Вызывает SetControlTargetPosition для каждого из элементов управления в наборе
@return Возвращает true, если название набора и его элементы управления можно обнаружить

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SetName `` | `` FName `` | const | — |
| `` Position `` | `` FVector `` | const | — |
| `` VelocityDeltaTime `` | `` float `` | const | — |
| `` bEnableControl `` | `` bool `` | const | `` true `` |
| `` bApplyControlPointToTarget `` | `` bool `` | const | `` false `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlTargetPositionsInSet ``

## `` PhysicsControlComponent:SetControlTargets ``

Изменяет существующую цель регуляторов (или их наборов) — т. е. то, подо что они подстраиваются,
относительно родительских объектов
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Названия обновляемых регуляторов (или их наборов). Обратите внимание, что если они содержатся в массиве
 FPhysicsControlNameArray,       его можно разделить.
@param ControlTarget Новая цель регуляторов

@param bEnableControl Включает регуляторы, если оны в данный момент отключены
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` ControlTarget `` | `` FPhysicsControlTarget `` | const | — |
| `` bEnableControl `` | `` bool `` | const | `` true `` |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlTargets ``

## `` PhysicsControlComponent:SetControlTargetsInSet ``

Изменяет существующие цели регулятора — т. е. то, подо что они подстраиваются, относительно родительских объектов

@param Set Набор обновляемых регуляторов. Стандартные наборы включают "All", "WorldSpace",
       "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft", в зависимости от того, как были созданы регуляторы.
@param ControlTarget Новая цель для регуляторов
@param bEnableControl Включает регуляторы, если они в настоящий момент отключены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Set `` | `` FName `` | const | — |
| `` ControlTarget `` | `` FPhysicsControlTarget `` | const | — |
| `` bEnableControl `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlTargetsInSet ``

## `` PhysicsControlComponent:SetControlUseSkeletalAnimation ``

Определяет, использует ли регулятор (или их набор) скелетную анимацию для целей
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Название обновляемого регулятора (или их набора).
@param bUseSkeletalAnimation Если true, то цели будут представлять собой сочетание скелетной анимации (если
 она есть) и заданной цели регулятора
@param AngularTargetVelocityMultiplier Если используется скелетная анимация, это определяет величину
 угловой скорости, извлечённой из анимации, которая используется в качестве целей регуляторов
@param LinearTargetVelocityMultiplier Если используется скелетная анимация, это определяет величину
       линейной скорости, извлечённой из анимации, которая используется в качестве целей регуляторов
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |
| `` bUseSkeletalAnimation `` | `` bool `` | const | `` true `` |
| `` AngularTargetVelocityMultiplier `` | `` float `` | const | `` 1.000000 `` |
| `` LinearTargetVelocityMultiplier `` | `` float `` | const | `` 1.000000 `` |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlUseSkeletalAnimation ``

## `` PhysicsControlComponent:SetControlsDisableCollision ``

@param Name Названия обновляемых регуляторов (или их наборов). Стандартные наборы включают "All", "WorldSpace",
       "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft", в зависимости от того, как были созданы регуляторы.
@param bDisableCollision Если параметр задан, то регулятор отключит столкновение между телами, которые он соединяет.
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` bDisableCollision `` | `` bool `` | const | — |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlsDisableCollision ``

## `` PhysicsControlComponent:SetControlsEnabled ``

Активирует или деактивирует регуляторы (или их наборы)
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Названия обновляемых регуляторов (или их наборов). Если они есть в массиве
 FPhysicsControlNameArray, его можно разделить.
@param bEnable Включить/отключить регуляторы
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` bEnable `` | `` bool `` | const | `` true `` |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlsEnabled ``

## `` PhysicsControlComponent:SetControlsInSetDisableCollision ``

@param Set Набор обновляемых регуляторов. Стандартные наборы включают "All", "WorldSpace",
       "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft", в зависимости от того, как были созданы регуляторы.
@param bDisableCollision Если параметр задан, то регулятор отключит столкновение между телами, которые он соединяет.

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Set `` | `` FName `` | const | — |
| `` bDisableCollision `` | `` bool `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlsInSetDisableCollision ``

## `` PhysicsControlComponent:SetControlsInSetDriveLimitViolationResponse ``

Устанавливает реакцию на нарушение углового предела ведущего элемента на активном ограничении физического ресурса для каждого элемента управления
в наборе. Эта реакция управляет корректировкой вращения целевого положения
ведущего элемента, когда оно может нарушить угловые ограничения шарнира, предотвращая конфликт между ведущим элементом и лимитом.
Действует только, когда элемент управления использует скелетную сетку с ограничением физического ресурса.

@param Set      Обновляемый набор регуляторов.
@param Response Ответ, который нужно применить, когда целевое положение ведущего элемента нарушает ограничение шарнира.

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Set `` | `` FName `` | const | — |
| `` Response `` | `` EAngularDriveLimitViolationResponse `` | const | — |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlsInSetDriveLimitViolationResponse ``

## `` PhysicsControlComponent:SetControlsInSetEnabled ``

Активирует или деактивирует регуляторы

@param Set Набор обновляемых регуляторов. Стандартные наборы включают "All", "WorldSpace",
       "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft", в зависимости от того, как были созданы регуляторы.
@param bEnable Включить/отключить регуляторы

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Set `` | `` FName `` | const | — |
| `` bEnable `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlsInSetEnabled ``

## `` PhysicsControlComponent:SetControlsInSetUseSkeletalAnimation ``

Устанавливает необходимость использования скелетной анимации для целей в регуляторах

@param Set Набор обновляемых регуляторов. Стандартные наборы включают "All", "WorldSpace",
       "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft", в зависимости от того, как были созданы регуляторы.
@param bUseSkeletalAnimation Если true, то цели будут представлять собой сочетание скелетной анимации (если
 она есть) и заданной цели регулятора
@param AngularTargetVelocityMultiplier Если используется скелетная анимация, это определяет величину
 угловой скорости, извлечённой из анимации, которая используется в качестве целей регуляторов
@param LinearTargetVelocityMultiplier Если используется скелетная анимация, это определяет величину
       линейной скорости, извлечённой из анимации, которая используется в качестве целей регуляторов

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Set `` | `` FName `` | const | — |
| `` bUseSkeletalAnimation `` | `` bool `` | const | `` true `` |
| `` AngularTargetVelocityMultiplier `` | `` float `` | const | `` 1.000000 `` |
| `` LinearTargetVelocityMultiplier `` | `` float `` | const | `` 1.000000 `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlsInSetUseSkeletalAnimation ``

## `` PhysicsControlComponent:SetControlsUseSkeletalAnimation ``

Определяет, используют ли регуляторы (или их наборы) скелетную анимацию для целей
Стандартные названия наборов включают "All", "WorldSpace", "ParentSpace" и такие варианты, как "WorldSpace_ArmLeft",
в зависимости от того, как были созданы регуляторы.

@param Name Названия обновляемых регуляторов (или их наборов). Если они есть в массиве
 FPhysicsControlNameArray, его можно разделить.
@param bUseSkeletalAnimation Если true, то цели будут представлять собой сочетание скелетной анимации (если
 она есть) и заданной цели регулятора
@param AngularTargetVelocityMultiplier Если используется скелетная анимация, это определяет величину
 угловой скорости, извлечённой из анимации, которая используется в качестве целей регуляторов
@param LinearTargetVelocityMultiplier Если используется скелетная анимация, это определяет величину
       линейной скорости, извлечённой из анимации, которая используется в качестве целей регуляторов
@param bApplyToControlsWithName Если true, регуляторы с этим названием будут изменены
@param bApplyToSetsWithName Если true, регуляторы в наборах с этим названием будут изменены

Результат — `` bool ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Names `` | `` TArray<FName> `` | out, reference, const | — |
| `` bUseSkeletalAnimation `` | `` bool `` | const | `` true `` |
| `` AngularTargetVelocityMultiplier `` | `` float `` | const | `` 1.000000 `` |
| `` LinearTargetVelocityMultiplier `` | `` float `` | const | `` 1.000000 `` |
| `` bApplyToControlsWithName `` | `` bool `` | const | `` true `` |
| `` bApplyToSetsWithName `` | `` bool `` | const | `` true `` |

`` /Script/PhysicsControl.PhysicsControlComponent:SetControlsUseSkeletalAnimation ``

## `` PhysicsControlComponent:UpdateControls ``

Позволяет вручную подавать тактовые сигналы, чтобы ваш код выполнялся в промежутках между обновлением целевых кэшей и обновлением
элементов управления и модификаторов тела. Это позволяет считывать целевые значения из анимации и использовать
эти значения для создания собственных элементов управления и т. д.

Чтобы использовать эту функцию, нужно отключить тактовые сигналы компонента управления физикой и убедиться, что
для соответствующего компонента скелетной сетки (если он используется) заранее активированы тактовые сигналы. Затем явно
вызывайте (по порядку) UpdateTargetCaches и UpdateControls по мере обработки тактового сигнала.

Результат — `` void ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DeltaTime `` | `` float `` | — | — |

`` /Script/PhysicsControl.PhysicsControlComponent:UpdateControls ``

## `` PhysicsControlComponent:UpdateTargetCaches ``

Позволяет вручную подавать тактовые сигналы, чтобы ваш код выполнялся в промежутках между обновлением целевых кэшей и обновлением
элементов управления. Это позволяет считывать целевые значения из анимации и использовать эти значения
для создания собственных элементов управления и т. д.

Чтобы использовать эту функцию, нужно отключить тактовые сигналы компонента управления физикой и убедиться, что
для соответствующего компонента скелетной сетки (если он используется) заранее активированы тактовые сигналы. Затем явно
вызывайте (по порядку) UpdateTargetCaches и UpdateControls по мере обработки тактового сигнала.

Результат — `` void ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DeltaTime `` | `` float `` | — | — |

`` /Script/PhysicsControl.PhysicsControlComponent:UpdateTargetCaches ``

## `` PhysicsControlInitializerComponent:CreateControls ``

При этом создаются все элементы управления, указанные в начальных свойствах. Можно вызвать явно
или вы можете выбрать его вызов в BeginPlay с использованием CreateControlsAtBeginPlay.

Результат — `` void ``.

Категория — PhysicsControl.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PhysicsControlComponent `` | `` UPhysicsControlComponent* `` | — | — |

`` /Script/PhysicsControl.PhysicsControlInitializerComponent:CreateControls ``

