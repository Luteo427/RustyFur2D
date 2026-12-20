# FieldSystemEngine

[Все модули](README.md)

## `` BoxFalloff:SetBoxFalloff ``

Скалярное поле прямоугольника, которое будет определено только внутри прямоугольника
@param    Magnitude Величина поля затухания прямоугольника
@param    MinRange Начальное значение функции от 0 до 1 будет масштабироваться в диапазоне от MinRange до MaxRange перед умножением на величину
@param    MaxRange Начальное значение функции от 0 до 1 будет масштабироваться в диапазоне от MinRange до MaxRange перед умножением на величину
@param    Default Полю будет присвоено значение "По умолчанию", если расстояние выборки от прямоугольника будет больше масштаба преобразования
@param    Transform Перенос, вращение и масштаб прямоугольника единицы
@param    Falloff Тип функции затухания, используемой для моделирования превращения поля из поверхности прямоугольника в положение выборки

Результат — `` UBoxFalloff* ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Magnitude `` | `` float `` | — | — |
| `` MinRange `` | `` float `` | — | — |
| `` MaxRange `` | `` float `` | — | — |
| `` Default `` | `` float `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |
| `` Falloff `` | `` TEnumAsByte<EFieldFalloffType> `` | — | — |

`` /Script/FieldSystemEngine.BoxFalloff:SetBoxFalloff ``

## `` CullingField:SetCullingField ``

Расчёт поля ввода в соответствии с результатом в поле выбора.

@param    Culling Используемое поле выбора.
@param    Field Поле ввода, которое будет рассчитываться в соответствии с результатом в поле выбора.
@param    Operation Расчёт поля ввода, если результат в поле выбора равен 0 (внутр.) или отличается от 0 (внешн.).

Результат — `` UCullingField* ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Culling `` | `` UFieldNodeBase* `` | const | — |
| `` Field `` | `` UFieldNodeBase* `` | const | — |
| `` Operation `` | `` TEnumAsByte<EFieldCullingOperationType> `` | — | — |

`` /Script/FieldSystemEngine.CullingField:SetCullingField ``

## `` FieldSystemComponent:AddFieldCommand ``

AddConstructionField
  Эта функция выдаёт потоку физики команду на применение
  типового вычисления определённой пользователем сети полей. Эта команда будет использоваться в
  сценарии конструирования для настройки некоторых свойств частиц (якоря и проч.). См. документацию,
  в которой приведены примеры воссоздания различных версий вышеописанных типовых
  полей с помощью сетей полей

      @param Enabled Включённое состояние этой силы для оценки.
  @param Target Тип поля, поддерживаемого решением.
  @param MetaData Метаданные, используемые для упрощения оценки
  @param Field Базовый узел оценки для сети полей.

Результат — `` void ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Enabled `` | `` bool `` | — | — |
| `` Target `` | `` TEnumAsByte<EFieldPhysicsType> `` | — | — |
| `` MetaData `` | `` UFieldSystemMetaData* `` | — | — |
| `` Field `` | `` UFieldNodeBase* `` | — | — |

`` /Script/FieldSystemEngine.FieldSystemComponent:AddFieldCommand ``

## `` FieldSystemComponent:AddPersistentField ``

AddPersistentField
  Эта функция отправляет потоку физики команду на применение
  типовой оценки определённой пользователем сети полей. Эта команда будет сохраняться и существовать до тех пор,
  пока компонент не будет уничтожен или пока не будет вызвана функция RemovePersistenFields. См. документацию,
  в которой приведены примеры воссоздания различных версий вышеописанных типовых
  полей с помощью сетей полей

      @param Enabled Включённое состояние этой силы для оценки.
  @param Target Тип поля, поддерживаемого решением.
  @param MetaData Метаданные, используемые для упрощения оценки
  @param Field Базовый узел оценки для сети полей.

Результат — `` void ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Enabled `` | `` bool `` | — | — |
| `` Target `` | `` TEnumAsByte<EFieldPhysicsType> `` | — | — |
| `` MetaData `` | `` UFieldSystemMetaData* `` | — | — |
| `` Field `` | `` UFieldNodeBase* `` | — | — |

`` /Script/FieldSystemEngine.FieldSystemComponent:AddPersistentField ``

## `` FieldSystemComponent:ApplyLinearForce ``

ApplyUniformForce
  Эта функция посылает команду потоку физики на применение
 равномерной линейной силы к каждой частице в рамках симуляции.

  @param Enabled Определяет необходимость включения этой силы для расчёта.
  @param Direction Направление линейной силы
  @param Magnitude Величина линейной силы.

Результат — `` void ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Enabled `` | `` bool `` | — | — |
| `` Direction `` | `` FVector `` | — | — |
| `` Magnitude `` | `` float `` | — | — |

`` /Script/FieldSystemEngine.FieldSystemComponent:ApplyLinearForce ``

## `` FieldSystemComponent:ApplyPhysicsField ``

AddTransientField
  Эта функция посылает потоку физики команду на применение
  общей оценки пользовательской сети временных полей. См. документацию,
  чтобы увидеть примеры создания различных версий вышеописанных общих
  полей с помощью сетей полей

      @param Включена ли эта сила для оценки.
  @param Target Тип поля, поддерживаемого анализатором вариантов.
  @param MetaData Метаданные, используемые для упрощения оценки
  @param Field Базовый узел оценки для сети полей.

Результат — `` void ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Enabled `` | `` bool `` | — | — |
| `` Target `` | `` TEnumAsByte<EFieldPhysicsType> `` | — | — |
| `` MetaData `` | `` UFieldSystemMetaData* `` | — | — |
| `` Field `` | `` UFieldNodeBase* `` | — | — |

`` /Script/FieldSystemEngine.FieldSystemComponent:ApplyPhysicsField ``

## `` FieldSystemComponent:ApplyRadialForce ``

ApplyRadialForce
  Эта функция посылает потоку физики команду на применение
 линейной силы, направленной в сторону от позиции.

  @param Enabled Определяет необходимость включения этой силы для расчёта.
  @param Position Исходная точка силы
  @param Magnitude Величина линейной силы.

Результат — `` void ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Enabled `` | `` bool `` | — | — |
| `` Position `` | `` FVector `` | — | — |
| `` Magnitude `` | `` float `` | — | — |

`` /Script/FieldSystemEngine.FieldSystemComponent:ApplyRadialForce ``

## `` FieldSystemComponent:ApplyRadialVectorFalloffForce ``

FalloffRadialForce
  Эта функция отправляет потоку физики команду на применение
 линейной силы от положения в пространстве. Вектор силы ослабевает по мере
  удаления от центра.

  @param Enabled Включённое состояние этой силы для оценки.
  @param Position Точка начала координат силы.
  @param Radius Радиальное воздействие от места расположения. По мере удаления степень воздействия уменьшается.
  @param Magnitude Величина линейной силы.

Результат — `` void ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Enabled `` | `` bool `` | — | — |
| `` Position `` | `` FVector `` | — | — |
| `` Radius `` | `` float `` | — | — |
| `` Magnitude `` | `` float `` | — | — |

`` /Script/FieldSystemEngine.FieldSystemComponent:ApplyRadialVectorFalloffForce ``

## `` FieldSystemComponent:ApplyStayDynamicField ``

SetDynamicState
 Эта функция отправляет потоку физики команду на
 применение кинематики к изменению динамического состояния частиц в пределах поля.

  @param Enabled Включённое состояние этой силы для оценки.
  @param Position Расположение команды
  @param Radius Радиальное воздействие от места расположения

Результат — `` void ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Enabled `` | `` bool `` | — | — |
| `` Position `` | `` FVector `` | — | — |
| `` Radius `` | `` float `` | — | — |

`` /Script/FieldSystemEngine.FieldSystemComponent:ApplyStayDynamicField ``

## `` FieldSystemComponent:ApplyStrainField ``

ApplyExternalStran
  Эта функция посылает потоку физики команду на применение
 поля напряжения на объединённом в скопление наборе геометрии. Функция используется для инициирования
  события разрыва в пределах анализатора вариантов.

  @param Enabled Определяет необходимость включения этой силы для оценки.
  @param Position Точка начала координат силы.
  @param Radius Радиальное влияние относительно положения, более дальние положения являются более слабыми.
  @param Magnitude Величина линейной силы.
  @param Iterations Уровни оценки в иерархии скопления.

Результат — `` void ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Enabled `` | `` bool `` | — | — |
| `` Position `` | `` FVector `` | — | — |
| `` Radius `` | `` float `` | — | — |
| `` Magnitude `` | `` float `` | — | — |
| `` Iterations `` | `` int32 `` | — | — |

`` /Script/FieldSystemEngine.FieldSystemComponent:ApplyStrainField ``

## `` FieldSystemComponent:ApplyUniformVectorFalloffForce ``

FalloffUniformForce
  Эта функция отправляет потоку физики команду на применение
 линейной силы в одном направлении. Вектор силы ослабевает по мере
  удаления от центра.

  @param Enabled Включённое состояние этой силы для оценки.
  @param Position Исходная точка силы
  @param Direction Направление линейной силы.
  @param Radius Радиальное воздействие от места расположения. По мере удаления степень воздействия уменьшается.
  @param Magnitude Величина линейной силы.

Результат — `` void ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Enabled `` | `` bool `` | — | — |
| `` Position `` | `` FVector `` | — | — |
| `` Direction `` | `` FVector `` | — | — |
| `` Radius `` | `` float `` | — | — |
| `` Magnitude `` | `` float `` | — | — |

`` /Script/FieldSystemEngine.FieldSystemComponent:ApplyUniformVectorFalloffForce ``

## `` FieldSystemComponent:RemovePersistentFields ``

RemovePersistentFields
  Эта функция удалит все постоянные поля компонента поля из Chaos и из мира

Результат — `` void ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/FieldSystemEngine.FieldSystemComponent:RemovePersistentFields ``

## `` FieldSystemComponent:ResetFieldSystem ``

RemoveConstructionFields
  Эта функция удалит все поля конструкции компонента поля из Chaos и из мира

Результат — `` void ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/FieldSystemEngine.FieldSystemComponent:ResetFieldSystem ``

## `` FieldSystemMetaDataFilter:SetMetaDataFilterType ``

Задать тип фильтра частиц
@param    FilterType Тип состояния, используемый для выбора состояний частиц, на которые будет применено поле
@param    ObjectType Используется для выбора типа объектов (твёрдое тело, ткань и т. д.), на которые будет применено поле
@param    PositionType Тип положения, используемый для вычисления мест выборки

Результат — `` UFieldSystemMetaDataFilter* ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FilterType `` | `` TEnumAsByte<EFieldFilterType> `` | — | — |
| `` ObjectType `` | `` TEnumAsByte<EFieldObjectType> `` | — | — |
| `` PositionType `` | `` TEnumAsByte<EFieldPositionType> `` | — | — |

`` /Script/FieldSystemEngine.FieldSystemMetaDataFilter:SetMetaDataFilterType ``

## `` FieldSystemMetaDataIteration:SetMetaDataIteration ``

Задать тип итерации
@param    Iterations Количество итераций (в разработке)

Результат — `` UFieldSystemMetaDataIteration* ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Iterations `` | `` int32 `` | — | — |

`` /Script/FieldSystemEngine.FieldSystemMetaDataIteration:SetMetaDataIteration ``

## `` FieldSystemMetaDataProcessingResolution:SetMetaDataaProcessingResolutionType ``

Задать тип разрешения обработки
@param    ResolutionType Тип разрешения обработки, используемый для выбора частиц, на которые будет применено поле

Результат — `` UFieldSystemMetaDataProcessingResolution* ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ResolutionType `` | `` TEnumAsByte<EFieldResolutionType> `` | — | — |

`` /Script/FieldSystemEngine.FieldSystemMetaDataProcessingResolution:SetMetaDataaProcessingResolutionType ``

## `` NoiseField:SetNoiseField ``

Определяет скалярное значение шума Перлина, если в поле находится образец
@param    MinRange Начальное значение функции от 0 до 1 будет масштабироваться в диапазоне от MinRange до MaxRange перед умножением на величину
@param    MaxRange Начальное значение функции от 0 до 1 будет масштабироваться в диапазоне от MinRange до MaxRange перед умножением на величину
@param    Transform Преобразование поля, в котором будет определяться шум Перлина

Результат — `` UNoiseField* ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MinRange `` | `` float `` | — | — |
| `` MaxRange `` | `` float `` | — | — |
| `` Transform `` | `` FTransform `` | — | — |

`` /Script/FieldSystemEngine.NoiseField:SetNoiseField ``

## `` OperatorField:SetOperatorField ``

Вычислить операцию между 2 входящими полями
@param    Magnitude Величина поля оператора
@param    LeftField Входное поле A для обработки
@param    RightField Входное поле B для обработки
@param    Operation Тип математической операции, которую необходимо выполнить между 2 полями

Результат — `` UOperatorField* ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Magnitude `` | `` float `` | — | — |
| `` LeftField `` | `` UFieldNodeBase* `` | const | — |
| `` RightField `` | `` UFieldNodeBase* `` | const | — |
| `` Operation `` | `` TEnumAsByte<EFieldOperationType> `` | — | — |

`` /Script/FieldSystemEngine.OperatorField:SetOperatorField ``

## `` PlaneFalloff:SetPlaneFalloff ``

Скалярное поле плоскости, которое определяется только на определённом расстоянии от плоскости
@param    Magnitude Величина поля затухания плоскости
@param    MinRange Начальное значение функции от 0 до 1 будет масштабироваться в пределах от MinRange до MaxRange перед умножением на величину
@param    MaxRange Начальное значение функции от 0 до 1 будет масштабироваться в пределах от MinRange до MaxRange перед умножением на величину
@param    Default Для поля будет установлено значение по умолчанию, если расстояние проекции образца ((Sample Position – Center Position).dot(Plane Normal)) выше, чем расстояние до плоскости
@param    Distance Предел расстояния поля затухания, которое начинается от центральной точки и распространяющегося в направлении нормали к плоскости
@param    Position Центральная точка поля затухания плоскости
@param    Normal Нормаль к плоскости поля затухания
@param    Falloff Тип функции затухания, использующая модель изменения параметров поля при перемещении от поверхности плоскости в направлении изоповерхности расстояния

Результат — `` UPlaneFalloff* ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Magnitude `` | `` float `` | — | — |
| `` MinRange `` | `` float `` | — | — |
| `` MaxRange `` | `` float `` | — | — |
| `` Default `` | `` float `` | — | — |
| `` Distance `` | `` float `` | — | — |
| `` Position `` | `` FVector `` | — | — |
| `` Normal `` | `` FVector `` | — | — |
| `` Falloff `` | `` TEnumAsByte<EFieldFalloffType> `` | — | — |

`` /Script/FieldSystemEngine.PlaneFalloff:SetPlaneFalloff ``

## `` RadialFalloff:SetRadialFalloff ``

Скалярное поле сферы, которое будет определено только внутри сферы
@param    Magnitude Величина поля затухания сферы
@param    MinRange Начальное значение функции от 0 до 1 будет масштабироваться между в диапазоне MinRange и MaxRange перед умножением на величину
@param    MaxRange Начальное значение функции от 0 до 1 будет масштабироваться между в диапазоне MinRange и MaxRange перед умножением на величину
@param    Default Для поля будет установлено значение по умолчанию, если расстояние выборки от центра будет больше радиуса
@param    Radius Радиус поля затухания сферы
@param    Position Центральное положение поля затухания сферы
@param    Falloff Тип функции затухания, используемый, если она выбрана

Результат — `` URadialFalloff* ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Magnitude `` | `` float `` | — | — |
| `` MinRange `` | `` float `` | — | — |
| `` MaxRange `` | `` float `` | — | — |
| `` Default `` | `` float `` | — | — |
| `` Radius `` | `` float `` | — | — |
| `` Position `` | `` FVector `` | — | — |
| `` Falloff `` | `` TEnumAsByte<EFieldFalloffType> `` | — | — |

`` /Script/FieldSystemEngine.RadialFalloff:SetRadialFalloff ``

## `` RadialIntMask:SetRadialIntMask ``

Эта функция сначала определяет радиальное целочисленное поле, равное внутреннему значению внутри сферы или внешнему значению снаружи. Это поле будет использоваться вместе с входным значением частицы и условием маски для вычисления выходного значения частицы.
- Если Mask-condition = set-always: выходное значение частицы будет равно внутреннему значению, если положение частицы находится внутри сферы; в противном случае — внешнему значению.
- Если Mask-condition = merge-interior: выходное значение частицы будет равно внутреннему значению, если положение частицы находится внутри сферы или если входное значение частицы уже равно внутреннему значению; в противном случае — внешнему значению.
- Если Mask-condition = merge-exteriors: выходное значение частицы будет равно внешнему значению, если положение частицы находится за пределами сферы или если входное значение частицы уже равно внешнему значению; в противном случае — внешнему или внутреннему значению.
@param    Radius Радиус радиального поля
@param    Position Положение центра радиального поля
@param    InteriorValue Если расстояние образца от центра меньше радиуса, промежуточное значение будет установлено как внутреннее значение.
@param    ExteriorValue Если расстояние выборки от центра больше радиуса, промежуточное значение будет установлено как внешнее значение
@param    SetMaskConditionIn Если для условия маски установлено значение "всегда", выходное значение будет являться промежуточным. Если установлено не внутреннее или внешнее значение, выходное значение будет являться промежуточным, если входное значение отличается от внутреннего/внешнего значения

Результат — `` URadialIntMask* ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Radius `` | `` float `` | — | — |
| `` Position `` | `` FVector `` | — | — |
| `` InteriorValue `` | `` int32 `` | — | — |
| `` ExteriorValue `` | `` int32 `` | — | — |
| `` SetMaskConditionIn `` | `` TEnumAsByte<ESetMaskConditionType> `` | — | — |

`` /Script/FieldSystemEngine.RadialIntMask:SetRadialIntMask ``

## `` RadialVector:SetRadialVector ``

Устанавливает значение радиального вектора. Направление определяет нормализованный вектор от положения поля к положению образца. Выходное значение равно этому направлению, умноженному на величину.
@param    Magnitude Величина поля радиального вектора
@param    Position Положение центра поля радиального вектора

Результат — `` URadialVector* ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Magnitude `` | `` float `` | — | — |
| `` Position `` | `` FVector `` | — | — |

`` /Script/FieldSystemEngine.RadialVector:SetRadialVector ``

## `` RandomVector:SetRandomVector ``

Установить случайное векторное значение независимо от положения образца. Выходное значение равно величине, умноженной на случайное направление
@param    Magnitude Величина случайного векторного поля

Результат — `` URandomVector* ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Magnitude `` | `` float `` | — | — |

`` /Script/FieldSystemEngine.RandomVector:SetRandomVector ``

## `` ReturnResultsTerminal:SetReturnResultsTerminal ``

Установившееся поле блок-схемы

Результат — `` UReturnResultsTerminal* ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/FieldSystemEngine.ReturnResultsTerminal:SetReturnResultsTerminal ``

## `` RotatedRadialVector:SetRotatedRadialVector ``

Установить значение повёрнутого радиального вектора. Направление — это нормализованный вектор от положения поля до образца, затем повёрнутый на заданное количество градусов угла вокруг оси.
@param Magnitude Величина поля радиального вектора
@param Position Центральное положение поля радиального вектора
@param Angle Угол поворота в градусах
@param    Axis Ось вращения

Результат — `` URotatedRadialVector* ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Magnitude `` | `` float `` | — | — |
| `` Position `` | `` FVector `` | — | — |
| `` Angle `` | `` float `` | — | — |
| `` Axis `` | `` FVector `` | — | — |

`` /Script/FieldSystemEngine.RotatedRadialVector:SetRotatedRadialVector ``

## `` ToFloatField:SetToFloatField ``

Конвертирует поле с целочисленным положительным значением в поле с плавающим значением
@param    IntegerField Поле с целочисленным положительным значением, конвертируемое в поле с плавающим значением

Результат — `` UToFloatField* ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` IntegerField `` | `` UFieldNodeInt* `` | const | — |

`` /Script/FieldSystemEngine.ToFloatField:SetToFloatField ``

## `` ToIntegerField:SetToIntegerField ``

Конвертирует поле с плавающим значением в поле с целочисленным положительным значением
@param    FloatField Поле с плавающим значением, конвертируемое в поле с целочисленным положительным значением

Результат — `` UToIntegerField* ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FloatField `` | `` UFieldNodeFloat* `` | const | — |

`` /Script/FieldSystemEngine.ToIntegerField:SetToIntegerField ``

## `` UniformInteger:SetUniformInteger ``

Задать универсальное целочисленное значение независимо от положения образца. Выходные данные равны величине
@param    Magnitude Выходные данные поля будут равны величине

Результат — `` UUniformInteger* ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Magnitude `` | `` int32 `` | — | — |

`` /Script/FieldSystemEngine.UniformInteger:SetUniformInteger ``

## `` UniformScalar:SetUniformScalar ``

Задать универсальное скалярное значение независимо от положения образца. Выходные данные равны величине
@param    Magnitude Выходные данные поля будут равны величине

Результат — `` UUniformScalar* ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Magnitude `` | `` float `` | — | — |

`` /Script/FieldSystemEngine.UniformScalar:SetUniformScalar ``

## `` UniformVector:SetUniformVector ``

Задать однородное векторное значение независимо от положения образца. Выходное значение равно величине, умноженной на направление
@param    Magnitude Величина однородного векторного поля
@param    Direction Нормализованное направление однородного векторного поля

Результат — `` UUniformVector* ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Magnitude `` | `` float `` | — | — |
| `` Direction `` | `` FVector `` | — | — |

`` /Script/FieldSystemEngine.UniformVector:SetUniformVector ``

## `` WaveScalar:SetWaveScalar ``

Задать временное скалярное значение волны в соответствии с расстоянием образца от положения поля.
@param    Magnitude Величина волновой функции
@param    Position Центральное положение волнового поля
@param    Wavelength Расстояние между двумя пиками волн
@param    Period Время, за которое волна пройдёт путь от одного пика до другого. Скорость волны пропорциональна длине волны или периоду
@param    Function Волновая функция, используемая для поля
@param    Falloff Тип функции рассеяния, используемый, если она выбрана

Результат — `` UWaveScalar* ``.

Категория — Field.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Magnitude `` | `` float `` | — | — |
| `` Position `` | `` FVector `` | — | — |
| `` Wavelength `` | `` float `` | — | — |
| `` Period `` | `` float `` | — | — |
| `` Time `` | `` float `` | — | — |
| `` Function `` | `` TEnumAsByte<EWaveFunctionType> `` | — | — |
| `` Falloff `` | `` TEnumAsByte<EFieldFalloffType> `` | — | — |

`` /Script/FieldSystemEngine.WaveScalar:SetWaveScalar ``

