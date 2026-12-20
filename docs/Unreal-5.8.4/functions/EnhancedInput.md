# EnhancedInput

[Все модули](README.md)

## `` EnhancedInputActionHandlerDynamicSignature__DelegateSignature ``

@param ActionValue          The combined value of all inputs mapped to this action.
@param ElapsedTime          The amount of time in seconds that has elapsed since this input action has begun processing its input values.
@param TriggeredTime                The amount of time in seconds that this input action has been in the "triggered" state.
@param SourceAction         The input action which caused this event to fire.

Результат — `` void ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActionValue `` | `` FInputActionValue `` | — | — |
| `` ElapsedTime `` | `` float `` | — | — |
| `` TriggeredTime `` | `` float `` | — | — |
| `` SourceAction `` | `` UInputAction* `` | const | — |

`` /Script/EnhancedInput.EnhancedInputActionHandlerDynamicSignature__DelegateSignature ``

## `` EnhancedInputComponent:GetBoundActionValue ``

Функция помощника для вызова значения привязанного действия.

Результат — `` FInputActionValue ``.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Action `` | `` UInputAction* `` | const | — |

`` /Script/EnhancedInput.EnhancedInputComponent:GetBoundActionValue ``

## `` EnhancedInputLibrary:BreakInputActionValue ``

Разбивает ActionValue на компоненты X, Y, Z. Оси, не поддерживаемые типом значения, будут иметь значение 0.

Результат — `` void ``.

Категория — Input.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InActionValue `` | `` FInputActionValue `` | — | — |
| `` X `` | `` double `` | out | — |
| `` Y `` | `` double `` | out | — |
| `` Z `` | `` double `` | out | — |
| `` Type `` | `` EInputActionValueType `` | out | — |

`` /Script/EnhancedInput.EnhancedInputLibrary:BreakInputActionValue ``

## `` EnhancedInputLibrary:Conv_InputActionValueToAxis1D ``

Интерпретировать InputActionValue как (двойной) ввод 1D-оси

Результат — `` double ``.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` FInputActionValue `` | — | — |

`` /Script/EnhancedInput.EnhancedInputLibrary:Conv_InputActionValueToAxis1D ``

## `` EnhancedInputLibrary:Conv_InputActionValueToAxis2D ``

Интерпретировать InputActionValue как ввод (Vector2D) 2D-оси

Результат — `` FVector2D ``.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` FInputActionValue `` | — | — |

`` /Script/EnhancedInput.EnhancedInputLibrary:Conv_InputActionValueToAxis2D ``

## `` EnhancedInputLibrary:Conv_InputActionValueToAxis3D ``

Интерпретировать InputActionValue как (векторный) ввод 3D-оси

Результат — `` FVector ``.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActionValue `` | `` FInputActionValue `` | — | — |

`` /Script/EnhancedInput.EnhancedInputLibrary:Conv_InputActionValueToAxis3D ``

## `` EnhancedInputLibrary:Conv_InputActionValueToBool ``

Интерпретировать InputActionValue как ввод логического значения

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` FInputActionValue `` | — | — |

`` /Script/EnhancedInput.EnhancedInputLibrary:Conv_InputActionValueToBool ``

## `` EnhancedInputLibrary:Conv_InputActionValueToString ``

Конвертирует FInputActionValue в строку

Результат — `` FString ``.

Категория — Utilities|String.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActionValue `` | `` FInputActionValue `` | — | — |

`` /Script/EnhancedInput.EnhancedInputLibrary:Conv_InputActionValueToString ``

## `` EnhancedInputLibrary:Conv_TriggerEventValueToString ``

Преобразует ETriggerEvent в строку

Результат — `` FString ``.

Категория — Utilities|String.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TriggerEvent `` | `` ETriggerEvent `` | const | — |

`` /Script/EnhancedInput.EnhancedInputLibrary:Conv_TriggerEventValueToString ``

## `` EnhancedInputLibrary:FlushPlayerInput ``

Сбрасывает нажимаемые на контроллере игрока кнопки

@see APlayerController::FlushPressedKeys

Результат — `` void ``.

Категория — Input.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerController `` | `` APlayerController* `` | — | — |

`` /Script/EnhancedInput.EnhancedInputLibrary:FlushPlayerInput ``

## `` EnhancedInputLibrary:GetBoundActionValue ``

Внутренняя функция метода доступа GetInputActionvalue для действий, привязка к которым выполнена из UEnhancedInputComponent

Результат — `` FInputActionValue ``.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` Action `` | `` UInputAction* `` | const | — |

`` /Script/EnhancedInput.EnhancedInputLibrary:GetBoundActionValue ``

## `` EnhancedInputLibrary:GetMappingName ``

Возвращает название распределения с учётом используемого поведения настройки. Если в настройках назначаемых клавиш название не найдено, будет возвращено название, установленное в назначаемых опциях игрока, если bIsPlayerMappable имеет значение true.

Результат — `` FName ``.

Категория — Input.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActionKeyMapping `` | `` FEnhancedActionKeyMapping `` | out, reference, const | — |

`` /Script/EnhancedInput.EnhancedInputLibrary:GetMappingName ``

## `` EnhancedInputLibrary:GetPlayerMappableKeySettings ``

Учитывая поведение настроек, возвращает настройки назначаемых клавиш игрока, владельцем которых является назначение клавиш действия или действие ввода, на которое имеется ссылка, либо не возвращает ничего.

Результат — `` UPlayerMappableKeySettings* ``.

Категория — Input.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActionKeyMapping `` | `` FEnhancedActionKeyMapping `` | out, reference, const | — |

`` /Script/EnhancedInput.EnhancedInputLibrary:GetPlayerMappableKeySettings ``

## `` EnhancedInputLibrary:IsActionKeyMappingPlayerMappable ``

Возвращает значение true, если эта схема привязки клавиш содержит настраиваемую пользователем схему или установлен флаг bIsPlayerMappable.

Результат — `` bool ``.

Категория — Input.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActionKeyMapping `` | `` FEnhancedActionKeyMapping `` | out, reference, const | — |

`` /Script/EnhancedInput.EnhancedInputLibrary:IsActionKeyMappingPlayerMappable ``

## `` EnhancedInputLibrary:MakeInputActionValueOfType ``

Сборка ActionValue из компонентов X, Y, Z. Наследует тип от существующего ActionValue. Игнорирует значения осей, неиспользуемые указанным типом значения.
@note Параметр предназначен для использования при перегрузках модификатора ввода при изменении необработанного значения для изменения существующего значения действия ввода.

Результат — `` FInputActionValue ``.

Категория — Input.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` X `` | `` double `` | — | — |
| `` Y `` | `` double `` | — | — |
| `` Z `` | `` double `` | — | — |
| `` ValueType `` | `` EInputActionValueType `` | const | — |

`` /Script/EnhancedInput.EnhancedInputLibrary:MakeInputActionValueOfType ``

## `` EnhancedInputLibrary:RequestRebuildControlMappingsUsingContext ``

Установка флагов для всех подсистем расширенного ввода, позволяющая использовать контекст распределения для повторного применения всех управляющих распределений в конце этого кадра.
@param Context                               Распределения будут пересобраны для всех подсистем, использующих этот контекст.
@param bForceImmediately             Изменения распределения будут применены синхронно, а не в конце кадра, что сделает их доступными для системы ввода в том же кадре.

Результат — `` void ``.

Категория — Input.

Флаги — Final, RequiredAPI, BlueprintCosmetic, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` UInputMappingContext* `` | const | — |
| `` bForceImmediately `` | `` bool `` | — | `` false `` |

`` /Script/EnhancedInput.EnhancedInputLibrary:RequestRebuildControlMappingsUsingContext ``

## `` EnhancedInputLocalPlayerSubsystem:OnControlMappingsRebuilt__DelegateSignature ``

A delegate that will be called when control mappings have been rebuilt this frame.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/EnhancedInput.EnhancedInputLocalPlayerSubsystem:OnControlMappingsRebuilt__DelegateSignature ``

## `` EnhancedInputLocalPlayerSubsystem:OnMappingContextAdded__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MappingContext `` | `` UInputMappingContext* `` | const | — |

`` /Script/EnhancedInput.EnhancedInputLocalPlayerSubsystem:OnMappingContextAdded__DelegateSignature ``

## `` EnhancedInputLocalPlayerSubsystem:OnMappingContextRemoved__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MappingContext `` | `` UInputMappingContext* `` | const | — |

`` /Script/EnhancedInput.EnhancedInputLocalPlayerSubsystem:OnMappingContextRemoved__DelegateSignature ``

## `` EnhancedInputLocalPlayerSubsystem:OnUserSettingsPostInitialized__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Settings `` | `` UEnhancedInputUserSettings* `` | const | — |

`` /Script/EnhancedInput.EnhancedInputLocalPlayerSubsystem:OnUserSettingsPostInitialized__DelegateSignature ``

## `` EnhancedInputPlatformData:GetContextRedirect ``

Возвращает указатель в необходимый контекст назначения перенаправления. Если его нет, возвращает InContext.

Результат — `` UInputMappingContext* ``.

Категория — EnhancedInput.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InContext `` | `` UInputMappingContext* `` | — | — |

`` /Script/EnhancedInput.EnhancedInputPlatformData:GetContextRedirect ``

## `` EnhancedInputSubsystemInterface:AddMappingContext ``

Добавить контекст сопоставления элементов управления.
@param MappingContext                Набор сопоставлений ключей и действий для применения к этому игроку.
@param Priority                              Сопоставления с более высоким приоритетом будут применяться первыми и, если они используют ввод, будут блокировать сопоставления с более низким приоритетом.
@param Options                               Параметры, которые следует учитывать при добавлении этого контекста сопоставления.

Результат — `` void ``.

Категория — Input.

Флаги — RequiredAPI, BlueprintCosmetic, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MappingContext `` | `` UInputMappingContext* `` | const | — |
| `` Priority `` | `` int32 `` | — | — |
| `` Options `` | `` FModifyContextOptions `` | out, reference, const | `` () `` |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:AddMappingContext ``

## `` EnhancedInputSubsystemInterface:AddTagToInputMode ``

Добавляет заданный "TagToAdd" в текущий контейнер тегов режима ввода и запускает пересборку привязок управления.

@param TagToAdd      Тег игрового процесса, добавляемый к контейнеру тегов текущего режима ввода
@param Options       Настройки обработки пересборки привязки управления

Результат — `` void ``.

Категория — Input.

Флаги — RequiredAPI, BlueprintCosmetic, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagToAdd `` | `` FGameplayTag `` | out, reference, const | — |
| `` Options `` | `` FModifyContextOptions `` | out, reference, const | `` () `` |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:AddTagToInputMode ``

## `` EnhancedInputSubsystemInterface:AppendTagsToInputMode ``

Добавляет заданные "TagsToAdd" в текущий контейнер тегов режима ввода и запускает пересборку привязок управления.

@param TagsToAdd      Контейнер тегов игрового процесса, в который добавляется тег
@param Options       Настройки обработки пересборки привязки управления

Результат — `` void ``.

Категория — Input.

Флаги — RequiredAPI, BlueprintCosmetic, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagsToAdd `` | `` FGameplayTagContainer `` | out, reference, const | — |
| `` Options `` | `` FModifyContextOptions `` | out, reference, const | `` () `` |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:AppendTagsToInputMode ``

## `` EnhancedInputSubsystemInterface:ClearAllMappings ``

Удалить все применённые контексты распределения.

Результат — `` void ``.

Категория — Input.

Флаги — RequiredAPI, BlueprintCosmetic, Native, Public, BlueprintCallable.

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:ClearAllMappings ``

## `` EnhancedInputSubsystemInterface:GetAllPlayerMappableActionKeyMappings ``

Получить массив текущих назначений клавиш, отмеченных как составленные пользователем.

Результат — `` TArray<FEnhancedActionKeyMapping> ``.

Категория — Input|Mapping Queries.

Флаги — RequiredAPI, BlueprintCosmetic, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:GetAllPlayerMappableActionKeyMappings ``

## `` EnhancedInputSubsystemInterface:GetInputMode ``

Возвращает текущий режим ввода, установленный для расширенного ввода. Этот режим будет контролировать,
какие привязки в данный момент обрабатываются для игрока. Если InputModeQuery контекста привязки ввода
не пустой и не соответствует контейнеру этого тега, эта привязка не обрабатывается.

Результат — `` FGameplayTagContainer ``.

Категория — Input.

Флаги — RequiredAPI, BlueprintCosmetic, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:GetInputMode ``

## `` EnhancedInputSubsystemInterface:GetUserSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` UEnhancedInputUserSettings* ``.

Категория — Enhanced Input|User Settings.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:GetUserSettings ``

## `` EnhancedInputSubsystemInterface:HasMappingContext ``

Проверьте, применяется ли контекст сопоставления к владельцу этой подсистемы.

@param MappingContext                Контекст сопоставления для поиска владельца подсистемы.
@param OutFoundPriority              Приоритет контекста сопоставления, если он применяется. -1, если контекст не применяется
@return      True, если контекст сопоставления применяется

Результат — `` bool ``.

Категория — Input|Mapping Queries.

Флаги — RequiredAPI, BlueprintCosmetic, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MappingContext `` | `` UInputMappingContext* `` | const | — |
| `` OutFoundPriority `` | `` int32 `` | out | — |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:HasMappingContext ``

## `` EnhancedInputSubsystemInterface:InjectInputForAction ``

Симуляция ввода путём инъекции. Запускает модификаторы и триггеры делегатов, как если бы входные данные поступали через базовую систему ввода в виде FKeys.
Применяет модификаторы действий и триггеры сверху.

@param Action                Действие ввода, для которого задаётся внедрённый ввод
@param RawValue              Значение, устанавливаемое для действия
@param Modifiers             Модификаторы, применяемые к внедрённому вводу.
@param Triggers              Триггеры, которые необходимо применить к вводу посредством инъекции.

Результат — `` void ``.

Категория — Input.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Action `` | `` UInputAction* `` | const | — |
| `` RawValue `` | `` FInputActionValue `` | — | — |
| `` Modifiers `` | `` TArray<UInputModifier*> `` | out, reference, const | — |
| `` Triggers `` | `` TArray<UInputTrigger*> `` | out, reference, const | — |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:InjectInputForAction ``

## `` EnhancedInputSubsystemInterface:InjectInputForPlayerMapping ``

Симуляция ввода путём инъекции. Запускает модификаторы и триггеры делегатов, как если бы входные данные поступали через базовую систему ввода в виде FKeys.
Применяет модификаторы действий и триггеры сверху.

@param MappingName           Имя распределения игрока, которое можно использовать для поиска связанных объектов UInputAction.
param RawValue              Значение, устанавливаемое для действия
@param Modifiers             Модификаторы, применяемые к внедрённому вводу.
@param Triggers              Триггеры, к которым необходимо применить внедрённый ввод.

Результат — `` void ``.

Категория — Input.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MappingName `` | `` FName `` | const | — |
| `` RawValue `` | `` FInputActionValue `` | — | — |
| `` Modifiers `` | `` TArray<UInputModifier*> `` | out, reference, const | — |
| `` Triggers `` | `` TArray<UInputTrigger*> `` | out, reference, const | — |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:InjectInputForPlayerMapping ``

## `` EnhancedInputSubsystemInterface:InjectInputVectorForAction ``

Симуляция ввода путём инъекции. Запускает модификаторы и триггеры делегатов, как если бы входные данные поступали через базовую систему ввода в виде FKeys.
Применяет модификаторы действий и триггеры сверху.

@param Action                Действие ввода, для которого задаётся внедрённый ввод
@param Value                 Значение, устанавливаемое для действия (этот тип будет контролироваться действием)
@param Modifiers             Модификаторы, применяемые к внедрённому вводу.
@param Triggers              Триггеры, которые необходимо применить к вводу посредством инъекции.

Результат — `` void ``.

Категория — Input.

Флаги — RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Action `` | `` UInputAction* `` | const | — |
| `` Value `` | `` FVector `` | — | — |
| `` Modifiers `` | `` TArray<UInputModifier*> `` | out, reference, const | — |
| `` Triggers `` | `` TArray<UInputTrigger*> `` | out, reference, const | — |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:InjectInputVectorForAction ``

## `` EnhancedInputSubsystemInterface:InjectInputVectorForPlayerMapping ``

Симуляция ввода путём инъекции. Запускает модификаторы и триггеры делегатов, как если бы входные данные поступали через базовую систему ввода в виде FKeys.
Применяет модификаторы действий и триггеры сверху.

@param MappingName           Имя распределения игрока, которое можно использовать для поиска связанных объектов UInputAction.
@param Value                 Значение, устанавливаемое для действия (этот тип будет контролироваться действием)
@param Modifiers             Модификаторы, применяемые к внедрённому вводу.
@param Triggers              Триггеры, к которым необходимо применить внедрённый ввод.

Результат — `` void ``.

Категория — Input.

Флаги — RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MappingName `` | `` FName `` | const | — |
| `` Value `` | `` FVector `` | — | — |
| `` Modifiers `` | `` TArray<UInputModifier*> `` | out, reference, const | — |
| `` Triggers `` | `` TArray<UInputTrigger*> `` | out, reference, const | — |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:InjectInputVectorForPlayerMapping ``

## `` EnhancedInputSubsystemInterface:OnUserKeyProfileChanged ``

Обратный вызов предназначен для тех случаев, когда пользователь применил новый профиль назначаемых клавиш.

Результат — `` void ``.

Флаги — RequiredAPI, Native, Protected.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewProfile `` | `` UEnhancedPlayerMappableKeyProfile* `` | const | — |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:OnUserKeyProfileChanged ``

## `` EnhancedInputSubsystemInterface:OnUserSettingsChanged ``

Обратный вызов при изменении пользовательских настроек расширенного ввода (например, новое сопоставление клавиш)

Результат — `` void ``.

Флаги — RequiredAPI, Native, Protected.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Settings `` | `` UEnhancedInputUserSettings* `` | — | — |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:OnUserSettingsChanged ``

## `` EnhancedInputSubsystemInterface:QueryKeysMappedToAction ``

Возвращает клавиши, сопоставленные данному действию в активных контекстах сопоставления ввода.

Результат — `` TArray<FKey> ``.

Категория — Input|Mapping Queries.

Флаги — RequiredAPI, BlueprintCosmetic, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Action `` | `` UInputAction* `` | const | — |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:QueryKeysMappedToAction ``

## `` EnhancedInputSubsystemInterface:QueryMapKeyInActiveContextSet ``

= DefaultMappingIssues::StandardFatal

Результат — `` EMappingQueryResult ``.

Категория — Input|Mapping Queries.

Флаги — RequiredAPI, BlueprintCosmetic, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputContext `` | `` UInputMappingContext* `` | const | — |
| `` Action `` | `` UInputAction* `` | const | — |
| `` Key `` | `` FKey `` | — | — |
| `` OutIssues `` | `` TArray<FMappingQueryIssue> `` | out | — |
| `` BlockingIssues `` | `` EMappingQueryIssue `` | — | — |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:QueryMapKeyInActiveContextSet ``

## `` EnhancedInputSubsystemInterface:QueryMapKeyInContextSet ``

= DefaultMappingIssues::StandardFatal

Результат — `` EMappingQueryResult ``.

Категория — Input|Mapping Queries.

Флаги — RequiredAPI, BlueprintCosmetic, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PrioritizedActiveContexts `` | `` TArray<UInputMappingContext*> `` | out, reference, const | — |
| `` InputContext `` | `` UInputMappingContext* `` | const | — |
| `` Action `` | `` UInputAction* `` | const | — |
| `` Key `` | `` FKey `` | — | — |
| `` OutIssues `` | `` TArray<FMappingQueryIssue> `` | out | — |
| `` BlockingIssues `` | `` EMappingQueryIssue `` | — | — |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:QueryMapKeyInContextSet ``

## `` EnhancedInputSubsystemInterface:RemoveMappingContext ``

Удаление конкретного контекста управления.
Эту функцию можно безопасно вызывать даже если контекст не применён.
@param MappingContext         Контекст для удаления из проигрывателя
@param Options                        Опции, учитываемые при удалении этого контекста входного распределения

Результат — `` void ``.

Категория — Input.

Флаги — RequiredAPI, BlueprintCosmetic, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MappingContext `` | `` UInputMappingContext* `` | const | — |
| `` Options `` | `` FModifyContextOptions `` | out, reference, const | `` () `` |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:RemoveMappingContext ``

## `` EnhancedInputSubsystemInterface:RemoveTagFromInputMode ``

Удаляет заданные теги из текущего ввода и запускает пересборку привязок управления.

@param TagToRemove   Тег игрового процесса, удаляемый из текущего режима ввода
@param Options       Настройки обработки пересборки привязки управления

Результат — `` void ``.

Категория — Input.

Флаги — RequiredAPI, BlueprintCosmetic, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagToRemove `` | `` FGameplayTag `` | out, reference, const | — |
| `` Options `` | `` FModifyContextOptions `` | out, reference, const | `` () `` |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:RemoveTagFromInputMode ``

## `` EnhancedInputSubsystemInterface:RemoveTagsFromInputMode ``

Удаляет теги из текущего ввода и запускает пересборку привязок управления.

@param TagsToRemove Теги игрового процесса, удаляемые из контейнера тегов текущего режима ввода
@param Options       Настройки обработки пересборки привязки управления

Результат — `` void ``.

Категория — Input.

Флаги — RequiredAPI, BlueprintCosmetic, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagsToRemove `` | `` FGameplayTagContainer `` | out, reference, const | — |
| `` Options `` | `` FModifyContextOptions `` | out, reference, const | `` () `` |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:RemoveTagsFromInputMode ``

## `` EnhancedInputSubsystemInterface:RequestRebuildControlMappings ``

Установка флага для игрока для повторного применения всех контекстов распределений в конце этого кадра.
Функция вызывается автоматически при добавлении или удалении контекстов распределений.

@param Options                Опции, учитываемые при удалении этого контекста входного распределения

Результат — `` void ``.

Категория — Input.

Флаги — RequiredAPI, BlueprintCosmetic, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Options `` | `` FModifyContextOptions `` | out, reference, const | `` () `` |
| `` RebuildType `` | `` EInputMappingRebuildType `` | — | `` Rebuild `` |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:RequestRebuildControlMappings ``

## `` EnhancedInputSubsystemInterface:SetInputMode ``

Задаёт текущий режим ввода для игрока и запускает пересборку привязок управления.

@param NewMode Контейнер тегов нового режима ввода, в который добавляется тег
@param Options       Настройки обработки пересборки привязки управления

Результат — `` void ``.

Категория — Input.

Флаги — RequiredAPI, BlueprintCosmetic, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewMode `` | `` FGameplayTagContainer `` | out, reference, const | — |
| `` Options `` | `` FModifyContextOptions `` | out, reference, const | `` () `` |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:SetInputMode ``

## `` EnhancedInputSubsystemInterface:StartContinuousInputInjectionForAction ``

Запускает симуляцию ввода через внедрение. В этом случае внедрение происходит на каждом такте до тех пор, пока не остановится с StopContinuousInputInjectionForAction.

@param Action                Действие ввода, для которого задаётся внедрённый ввод
@param RawValue                 Значение, устанавливаемое для действия (этот тип будет контролироваться действием)
@param Modifiers             Модификаторы, применяемые к внедрённому вводу.
@param Triggers              Триггеры, которые необходимо применить к вводу посредством инъекции.

Результат — `` void ``.

Категория — Input.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Action `` | `` UInputAction* `` | const | — |
| `` RawValue `` | `` FInputActionValue `` | — | — |
| `` Modifiers `` | `` TArray<UInputModifier*> `` | out, reference, const | — |
| `` Triggers `` | `` TArray<UInputTrigger*> `` | out, reference, const | — |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:StartContinuousInputInjectionForAction ``

## `` EnhancedInputSubsystemInterface:StartContinuousInputInjectionForPlayerMapping ``

Запускает симуляцию ввода через внедрение. В этом случае внедрение происходит на каждом такте до тех пор, пока не остановится с StopContinuousInputInjectionForAction.

@param MappingName           Имя распределения игрока, которое можно использовать для поиска связанных объектов UInputAction.
@param RawValue                 Значение, устанавливаемое для действия (этот тип будет контролироваться действием)
@param Modifiers             Модификаторы, применяемые к внедрённому вводу.
@param Triggers              Триггеры, к которым необходимо применить внедрённый ввод.

Результат — `` void ``.

Категория — Input.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MappingName `` | `` FName `` | const | — |
| `` RawValue `` | `` FInputActionValue `` | — | — |
| `` Modifiers `` | `` TArray<UInputModifier*> `` | out, reference, const | — |
| `` Triggers `` | `` TArray<UInputTrigger*> `` | out, reference, const | — |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:StartContinuousInputInjectionForPlayerMapping ``

## `` EnhancedInputSubsystemInterface:StopContinuousInputInjectionForAction ``

Останавливает непрерывное внедрение ввода для заданного действия.

@param Action                Действие, в отношении которого следует остановить внедрение ввода

Результат — `` void ``.

Категория — Input.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Action `` | `` UInputAction* `` | const | — |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:StopContinuousInputInjectionForAction ``

## `` EnhancedInputSubsystemInterface:StopContinuousInputInjectionForPlayerMapping ``

Останавливает непрерывное внедрение ввода для заданного имени распределения игрока.

@param MappingName           Имя распределения игрока, которое можно использовать для поиска связанных объектов UInputAction.

Результат — `` void ``.

Категория — Input.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MappingName `` | `` FName `` | const | — |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:StopContinuousInputInjectionForPlayerMapping ``

## `` EnhancedInputSubsystemInterface:UpdateValueOfContinuousInputInjectionForAction ``

Обновить значение непрерывного внедрения ввода, сохраняя состояние триггеров и модификаторов.

@param Action        Действие ввода, для которого задаётся внедрённый ввод
@param RawValue      Значение, устанавливаемое для действия (этот тип будет контролироваться действием)

Результат — `` void ``.

Категория — Input.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Action `` | `` UInputAction* `` | const | — |
| `` RawValue `` | `` FInputActionValue `` | — | — |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:UpdateValueOfContinuousInputInjectionForAction ``

## `` EnhancedInputSubsystemInterface:UpdateValueOfContinuousInputInjectionForPlayerMapping ``

Обновить значение непрерывного внедрения ввода для заданного имени распределения игрока, сохраняя состояние триггеров и модификаторов.

@param MappingName   Имя распределения игрока, которое можно использовать для поиска связанных объектов UInputAction.
@param RawValue              Значение, устанавливаемое для действия (этот тип будет контролироваться действием)

Результат — `` void ``.

Категория — Input.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MappingName `` | `` FName `` | const | — |
| `` RawValue `` | `` FInputActionValue `` | — | — |

`` /Script/EnhancedInput.EnhancedInputSubsystemInterface:UpdateValueOfContinuousInputInjectionForPlayerMapping ``

## `` EnhancedInputUserSettings:ApplySettings ``

Применить любые настройки пользовательского ввода к своему пользователю. По умолчанию будет транслироваться только делегат OnSettingsApplied
, который представляет собой полезный метод для вероятной перестройки какого-либо пользовательского интерфейса или выполнения других обновлений для пользователя.

Результат — `` void ``.

Категория — Enhanced Input|User Settings.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/EnhancedInput.EnhancedInputUserSettings:ApplySettings ``

## `` EnhancedInputUserSettings:AsyncSaveSettings ``

Асинхронно сохранять настройки в жёстко закодированную ячейку сохранения игры. Это используется для простых игр,
но если вы хотите внедрить это в систему расширенных сохранений, необходимо провести сериализацию этого объекта в файл с остальными данными сохранения.

После завершения операции сохранения вызывается OnAsyncSaveComplete.

Результат — `` void ``.

Категория — Enhanced Input|User Settings.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/EnhancedInput.EnhancedInputUserSettings:AsyncSaveSettings ``

## `` EnhancedInputUserSettings:CreateNewKeyProfile ``

Создаёт новый профиль с этим названием и типом.

Результат — `` UEnhancedPlayerMappableKeyProfile* ``.

Категория — Enhanced Input|User Settings.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InArgs `` | `` FPlayerMappableKeyProfileCreationArgs `` | out, reference, const | — |

`` /Script/EnhancedInput.EnhancedInputUserSettings:CreateNewKeyProfile ``

## `` EnhancedInputUserSettings:EnhancedInputUserSettingsApplied__DelegateSignature ``

Called after the settings have been applied from the ApplySettings call.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/EnhancedInput.EnhancedInputUserSettings:EnhancedInputUserSettingsApplied__DelegateSignature ``

## `` EnhancedInputUserSettings:EnhancedInputUserSettingsChanged__DelegateSignature ``

Fired when the user settings have changed, such as their key mappings.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Settings `` | `` UEnhancedInputUserSettings* `` | — | — |

`` /Script/EnhancedInput.EnhancedInputUserSettings:EnhancedInputUserSettingsChanged__DelegateSignature ``

## `` EnhancedInputUserSettings:FindMappingsInRow ``

Возвращает набор всех назначений клавиш игрока для заданного названия назначения.

Результат — `` TSet<FPlayerKeyMapping> ``.

Категория — Enhanced Input|User Settings.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MappingName `` | `` FName `` | const | — |

`` /Script/EnhancedInput.EnhancedInputUserSettings:FindMappingsInRow ``

## `` EnhancedInputUserSettings:GetActiveKeyProfile ``

Получить текущий активный ключевой профиль, заданный пользователем

Результат — `` UEnhancedPlayerMappableKeyProfile* ``.

Категория — Enhanced Input|User Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/EnhancedInput.EnhancedInputUserSettings:GetActiveKeyProfile ``

## `` EnhancedInputUserSettings:GetActiveKeyProfileId ``

Получает текущий выбранный профиль клавиш

Результат — `` FString ``.

Категория — Enhanced Input|User Settings.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/EnhancedInput.EnhancedInputUserSettings:GetActiveKeyProfileId ``

## `` EnhancedInputUserSettings:GetKeyProfileWithId ``

В метаданных движка назначение этой функции не описано.

Результат — `` UEnhancedPlayerMappableKeyProfile* ``.

Категория — Enhanced Input|User Settings.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ProfileId `` | `` FString `` | — | — |

`` /Script/EnhancedInput.EnhancedInputUserSettings:GetKeyProfileWithId ``

## `` EnhancedInputUserSettings:IsMappingContextRegistered ``

Возвращает значение true, если этот контекст отображения в настоящее время зарегистрирован с настройками

Результат — `` bool ``.

Категория — Enhanced Input|User Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` IMC `` | `` UInputMappingContext* `` | const | — |

`` /Script/EnhancedInput.EnhancedInputUserSettings:IsMappingContextRegistered ``

## `` EnhancedInputUserSettings:MapPlayerKey ``

Задаёт назначенный ключ игрока для текущего профиля ключа.

Результат — `` void ``.

Категория — Enhanced Input|User Settings.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InArgs `` | `` FMapPlayerKeyArgs `` | out, reference, const | — |
| `` FailureReason `` | `` FGameplayTagContainer `` | out | — |

`` /Script/EnhancedInput.EnhancedInputUserSettings:MapPlayerKey ``

## `` EnhancedInputUserSettings:MappableKeyProfileChanged__DelegateSignature ``

Fired when you equip a different key profile

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewProfile `` | `` UEnhancedPlayerMappableKeyProfile* `` | const | — |

`` /Script/EnhancedInput.EnhancedInputUserSettings:MappableKeyProfileChanged__DelegateSignature ``

## `` EnhancedInputUserSettings:MappingContextRegisteredWithSettings__DelegateSignature ``

Fired when a new input mapping context is registered. Useful if you need to update your UI

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` IMC `` | `` UInputMappingContext* `` | const | — |

`` /Script/EnhancedInput.EnhancedInputUserSettings:MappingContextRegisteredWithSettings__DelegateSignature ``

## `` EnhancedInputUserSettings:RegisterInputMappingContext ``

Регистрирует этот контекст сопоставления с настройками пользователя. Тем самым будет выполняться итерация всех сопоставлений клавиш
в контексте и создание сопоставленной игроком клавиши для каждого сопоставления, которое маркируется как сопоставляемое.

Результат — `` bool ``.

Категория — Enhanced Input|User Settings.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` IMC `` | `` UInputMappingContext* `` | const | — |

`` /Script/EnhancedInput.EnhancedInputUserSettings:RegisterInputMappingContext ``

## `` EnhancedInputUserSettings:RegisterInputMappingContexts ``

Регистрирует несколько контекстов сопоставления с настройками

Результат — `` bool ``.

Категория — Enhanced Input|User Settings.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MappingContexts `` | `` TSet<UInputMappingContext*> `` | out, reference, const | — |

`` /Script/EnhancedInput.EnhancedInputUserSettings:RegisterInputMappingContexts ``

## `` EnhancedInputUserSettings:ResetAllPlayerKeysInRow ``

Сбрасывает каждый распределённый игроком ключ до его значения по умолчанию из контекста распределения ввода, в котором он был зарегистрирован.
Если ключ не поступил от IMC (т. е. был добавлен дополнительно игроком), он будет сброшен до значения EKeys::Invalid.

@param InArgs                         Аргументы, которые содержат имя распределения и идентификатор профиля, чтобы найти распределение для сброса.
@param FailureReason          Заполняется причинами сбоя в случае сбоя операции.

Результат — `` void ``.

Категория — Enhanced Input|User Settings.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InArgs `` | `` FMapPlayerKeyArgs `` | out, reference, const | — |
| `` FailureReason `` | `` FGameplayTagContainer `` | out | — |

`` /Script/EnhancedInput.EnhancedInputUserSettings:ResetAllPlayerKeysInRow ``

## `` EnhancedInputUserSettings:ResetKeyProfileIdToDefault ``

Сбрасывает заданный профиль клавиш до сопоставлений клавиш по умолчанию

@param ProfileId             Идентификатор профиля клавиши для сброса
@param FailureReason Заполняется причинами сбоя в случае сбоя операции.

Результат — `` void ``.

Категория — Enhanced Input|User Settings.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ProfileId `` | `` FString `` | — | — |
| `` FailureReason `` | `` FGameplayTagContainer `` | out | — |

`` /Script/EnhancedInput.EnhancedInputUserSettings:ResetKeyProfileIdToDefault ``

## `` EnhancedInputUserSettings:ResetKeyProfileToDefault ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Enhanced Input|User Settings.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ProfileId `` | `` FGameplayTag `` | out, reference, const | — |
| `` FailureReason `` | `` FGameplayTagContainer `` | out | — |

`` /Script/EnhancedInput.EnhancedInputUserSettings:ResetKeyProfileToDefault ``

## `` EnhancedInputUserSettings:SaveSettings ``

Синхронно сохранять настройки в жёстко закодированную ячейку сохранения игры. Это используется для простых игр,
но если вы хотите внедрить это в систему расширенных сохранений, необходимо провести сериализацию объекта в файл с остальными данными сохранения.

Результат — `` void ``.

Категория — Enhanced Input|User Settings.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/EnhancedInput.EnhancedInputUserSettings:SaveSettings ``

## `` EnhancedInputUserSettings:SetActiveKeyProfile ``

Изменяет текущий активный профиль клавиш на профиль с заданным названием. Возвращает значение true, если операция выполнена успешно.

Результат — `` bool ``.

Категория — Enhanced Input|User Settings.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InProfileId `` | `` FString `` | — | — |

`` /Script/EnhancedInput.EnhancedInputUserSettings:SetActiveKeyProfile ``

## `` EnhancedInputUserSettings:SetKeyProfileToDefault ``

Изменяет текущий активный профиль клавиш на профиль по умолчанию. Возвращает значение true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Enhanced Input|User Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/EnhancedInput.EnhancedInputUserSettings:SetKeyProfileToDefault ``

## `` EnhancedInputUserSettings:UnMapPlayerKey ``

Отменяет распределение одиночного игрока, которое соответствует заданному имени распределения, ячейке и аппаратному устройству.

Результат — `` void ``.

Категория — Enhanced Input|User Settings.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InArgs `` | `` FMapPlayerKeyArgs `` | out, reference, const | — |
| `` FailureReason `` | `` FGameplayTagContainer `` | out | — |

`` /Script/EnhancedInput.EnhancedInputUserSettings:UnMapPlayerKey ``

## `` EnhancedInputUserSettings:UnregisterInputMappingContext ``

Удаляет этот контекст распределения из списка зарегистрированных контекстов распределения

Результат — `` bool ``.

Категория — Enhanced Input|User Settings.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` IMC `` | `` UInputMappingContext* `` | const | — |

`` /Script/EnhancedInput.EnhancedInputUserSettings:UnregisterInputMappingContext ``

## `` EnhancedInputUserSettings:UnregisterInputMappingContexts ``

Удаляет несколько контекстов распределения из списка зарегистрированных контекстов распределения.

Результат — `` bool ``.

Категория — Enhanced Input|User Settings.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MappingContexts `` | `` TSet<UInputMappingContext*> `` | out, reference, const | — |

`` /Script/EnhancedInput.EnhancedInputUserSettings:UnregisterInputMappingContexts ``

## `` EnhancedInputWorldSubsystem:AddActorInputComponent ``

Добавляет этот входной компонент актора в стек для обработки с помощью функции отметки флажком для этой подсистемы

Результат — `` void ``.

Категория — Input|World.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |

`` /Script/EnhancedInput.EnhancedInputWorldSubsystem:AddActorInputComponent ``

## `` EnhancedInputWorldSubsystem:RemoveActorInputComponent ``

Удаляет этот входной компонент актора из стека для обработки с помощью функции отметки флажком для этой подсистемы

Результат — `` bool ``.

Категория — Input|World.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |

`` /Script/EnhancedInput.EnhancedInputWorldSubsystem:RemoveActorInputComponent ``

## `` EnhancedPlayerMappableKeyProfile:DoesMappingPassQueryOptions ``

Возвращает true, если назначение клавиш указанного игрока проходит указанный фильтр запроса.

Результат — `` bool ``.

Категория — Enhanced Input|User Settings.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerMapping `` | `` FPlayerKeyMapping `` | out, reference, const | — |
| `` Options `` | `` FPlayerMappableKeyQueryOptions `` | out, reference, const | — |

`` /Script/EnhancedInput.EnhancedPlayerMappableKeyProfile:DoesMappingPassQueryOptions ``

## `` EnhancedPlayerMappableKeyProfile:DumpProfileToLog ``

Функция Помощника для вывода информации обо всех текущих настройках профиля в журнал.

Результат — `` void ``.

Категория — Enhanced Input|User Settings.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, Const.

`` /Script/EnhancedInput.EnhancedPlayerMappableKeyProfile:DumpProfileToLog ``

## `` EnhancedPlayerMappableKeyProfile:GetMappedKeysInRow ``

ВЫВОД

Результат — `` int32 ``.

Категория — Enhanced Input|User Settings.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MappingName `` | `` FName `` | const | — |
| `` OutKeys `` | `` TArray<FKey> `` | out | — |

`` /Script/EnhancedInput.EnhancedPlayerMappableKeyProfile:GetMappedKeysInRow ``

## `` EnhancedPlayerMappableKeyProfile:GetMappingNamesForKey ``

ВЫВОД

Результат — `` int32 ``.

Категория — Enhanced Input|User Settings.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` FKey `` | out, reference, const | — |
| `` OutMappingNames `` | `` TArray<FName> `` | out | — |

`` /Script/EnhancedInput.EnhancedPlayerMappableKeyProfile:GetMappingNamesForKey ``

## `` EnhancedPlayerMappableKeyProfile:GetPlayerMappingRows ``

Получить все известные схемы привязки клавиш для этого профиля.

Возвращает карту "Название назначения" -> Назначения игрока для этого названия

Результат — `` TMap<FName,FKeyMappingRow> ``.

Категория — Enhanced Input|User Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/EnhancedInput.EnhancedPlayerMappableKeyProfile:GetPlayerMappingRows ``

## `` EnhancedPlayerMappableKeyProfile:GetProfileDisplayName ``

Получить локализованное отображаемое название этого профиля

Результат — `` FText ``.

Категория — Enhanced Input|User Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/EnhancedInput.EnhancedPlayerMappableKeyProfile:GetProfileDisplayName ``

## `` EnhancedPlayerMappableKeyProfile:GetProfileIdString ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — Enhanced Input|User Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/EnhancedInput.EnhancedPlayerMappableKeyProfile:GetProfileIdString ``

## `` EnhancedPlayerMappableKeyProfile:K2_FindKeyMapping ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Enhanced Input|User Settings.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutKeyMapping `` | `` FPlayerKeyMapping `` | out | — |
| `` InArgs `` | `` FMapPlayerKeyArgs `` | out, reference, const | — |

`` /Script/EnhancedInput.EnhancedPlayerMappableKeyProfile:K2_FindKeyMapping ``

## `` EnhancedPlayerMappableKeyProfile:QueryPlayerMappedKeys ``

ВЫВОД

Результат — `` int32 ``.

Категория — Enhanced Input|User Settings.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Options `` | `` FPlayerMappableKeyQueryOptions `` | out, reference, const | — |
| `` OutKeys `` | `` TArray<FKey> `` | out | — |

`` /Script/EnhancedInput.EnhancedPlayerMappableKeyProfile:QueryPlayerMappedKeys ``

## `` EnhancedPlayerMappableKeyProfile:ResetMappingToDefault ``

Сбрасывает каждое сопоставление каждого ключа игрока с этим распределением до значений по умолчанию

Результат — `` void ``.

Категория — Enhanced Input|User Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMappingName `` | `` FName `` | const | — |

`` /Script/EnhancedInput.EnhancedPlayerMappableKeyProfile:ResetMappingToDefault ``

## `` EnhancedPlayerMappableKeyProfile:ResetToDefault ``

Сбрасывает все распределения ключей в этом профиле до значений по умолчанию из контекста распределения ввода.

Результат — `` void ``.

Категория — Enhanced Input|User Settings.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/EnhancedInput.EnhancedPlayerMappableKeyProfile:ResetToDefault ``

## `` EnhancedPlayerMappableKeyProfile:SetDisplayName ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Enhanced Input|User Settings.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewDisplayName `` | `` FText `` | out, reference, const | — |

`` /Script/EnhancedInput.EnhancedPlayerMappableKeyProfile:SetDisplayName ``

## `` EnhancedPlayerMappableKeyProfile:ToString ``

Возвращает строку, которую можно использовать для отладки текущих назначений клавиш.

Результат — `` FString ``.

Категория — Enhanced Input|User Settings.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/EnhancedInput.EnhancedPlayerMappableKeyProfile:ToString ``

## `` InputDebugKeyHandlerDynamicSignature__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` FKey `` | — | — |
| `` ActionValue `` | `` FInputActionValue `` | — | — |

`` /Script/EnhancedInput.InputDebugKeyHandlerDynamicSignature__DelegateSignature ``

## `` InputMappingContext:MapKey ``

Привязывает клавишу к действию в контексте привязки.

Результат — `` FEnhancedActionKeyMapping ``.

Категория — Mapping.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Action `` | `` UInputAction* `` | const | — |
| `` ToKey `` | `` FKey `` | — | — |

`` /Script/EnhancedInput.InputMappingContext:MapKey ``

## `` InputMappingContext:ShouldShowInputModeQuery ``

Функция-помощник UFUNCTION, используемая в качестве условия редактирования для отображения свойств, связанных с запросом режима ввода.

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Static, Public.

`` /Script/EnhancedInput.InputMappingContext:ShouldShowInputModeQuery ``

## `` InputMappingContext:UnmapAll ``

Отменить все привязки внутри данного контекста.

Результат — `` void ``.

Категория — Mapping.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/EnhancedInput.InputMappingContext:UnmapAll ``

## `` InputMappingContext:UnmapAllKeysFromAction ``

Снять привязку всех карт клавиш с действием в контексте привязки.

Результат — `` void ``.

Категория — Mapping.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Action `` | `` UInputAction* `` | const | — |

`` /Script/EnhancedInput.InputMappingContext:UnmapAllKeysFromAction ``

## `` InputMappingContext:UnmapKey ``

Отвязывает клавишу от действия в контексте привязки.

Результат — `` void ``.

Категория — Mapping.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Action `` | `` UInputAction* `` | const | — |
| `` Key `` | `` FKey `` | — | — |

`` /Script/EnhancedInput.InputMappingContext:UnmapKey ``

## `` InputModifier:GetVisualizationColor ``

Помощник, включающий отладочную визуализацию модификатора.
@param SampleValue — Базовое значение действия ввода до модификации (в диапазоне от -1 до 1 по всем соответствующим осям).
@param FinalValue — Значение действия ввода после модификации для предоставленного SampleValue.

Результат — `` FLinearColor ``.

Категория — Modifier.

Флаги — RequiredAPI, Native, Event, Public, HasDefaults, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SampleValue `` | `` FInputActionValue `` | — | — |
| `` FinalValue `` | `` FInputActionValue `` | — | — |

`` /Script/EnhancedInput.InputModifier:GetVisualizationColor ``

## `` InputModifier:ModifyRaw ``

ModifyRaw
Будет вызываться каждым модификатором в цепочке модификаторов
@param CurrentValue — изменённое значение, возвращённое предыдущим модификатором в цепочке, или базовое необработанное значение, если это первый модификатор в цепочке.

Результат — `` FInputActionValue ``.

Категория — Modifier.

Флаги — RequiredAPI, Native, Event, Public, BlueprintCallable, BlueprintEvent, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerInput `` | `` UEnhancedPlayerInput* `` | const | — |
| `` CurrentValue `` | `` FInputActionValue `` | — | — |
| `` DeltaTime `` | `` float `` | — | — |

`` /Script/EnhancedInput.InputModifier:ModifyRaw ``

## `` InputModifier:ReceiveModifierReinstanced ``

Переопределить для передачи пользовательского состояния среды выполнения из предыдущего экземпляра модификатора того же класса.
Вызывается при срабатывании события повторного создания экземпляра модификатора.
Подклассы должны вызывать Super для обеспечения передачи родительского состояния.

Результат — `` void ``.

Категория — Modifier.

Флаги — RequiredAPI, Native, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OldModifier `` | `` UInputModifier* `` | const | — |

`` /Script/EnhancedInput.InputModifier:ReceiveModifierReinstanced ``

## `` InputTrigger:GetTriggerType ``

Меняет способ воздействия этого триггера на действие со множеством триггеров:
        Все неявные триггеры должны срабатывать для запуска действия.
        При наличии каких-либо явных триггеров, по крайней мере, один должен срабатывать для запуска действия.

Результат — `` ETriggerType ``.

Категория — Trigger.

Флаги — RequiredAPI, Native, Event, Public, BlueprintCallable, BlueprintEvent, BlueprintPure, Const.

`` /Script/EnhancedInput.InputTrigger:GetTriggerType ``

## `` InputTrigger:IsActuated ``

Переданное значение достаточно большое для активации триггера.
Это вспомогательная функция, реализующая наиболее очевидную интерпретацию предела срабатывания (больше или равно).

Результат — `` bool ``.

Категория — Trigger.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ForValue `` | `` FInputActionValue `` | out, reference, const | — |

`` /Script/EnhancedInput.InputTrigger:IsActuated ``

## `` InputTrigger:ReceiveTriggerReinstanced ``

Переопределить для передачи пользовательского состояния среды выполнения из предыдущего экземпляра триггера того же класса.
Вызывается со стороны события повторного создания триггера OnTriggerReinstanced после того, как последнее значение уже было скопировано.
Подклассы должны вызывать Super для обеспечения передачи родительского состояния.

Результат — `` void ``.

Категория — Trigger.

Флаги — RequiredAPI, Native, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OldTrigger `` | `` UInputTrigger* `` | const | — |

`` /Script/EnhancedInput.InputTrigger:ReceiveTriggerReinstanced ``

## `` InputTrigger:UpdateState ``

Эта функция проверяет выполнение обязательных условий для срабатывания триггера.
 Возвращает состояние триггера "None"              - Условия триггера не выполнены. Триггер неактивен.
                 Состояние триггера "Ongoing"              - Некоторые условия триггера выполнены. Триггер находится в процессе работы, но пока неактивен.
                 Состояние триггера "Triggered"              - Все условия для срабатывания триггера выполнены. Триггер активен.

Результат — `` ETriggerState ``.

Категория — Trigger.

Флаги — RequiredAPI, Native, Event, Public, BlueprintCallable, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerInput `` | `` UEnhancedPlayerInput* `` | const | — |
| `` ModifiedValue `` | `` FInputActionValue `` | — | — |
| `` DeltaTime `` | `` float `` | — | — |

`` /Script/EnhancedInput.InputTrigger:UpdateState ``

## `` PlayerMappableInputConfig:GetConfigName ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — Input|PlayerMappable.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/EnhancedInput.PlayerMappableInputConfig:GetConfigName ``

## `` PlayerMappableInputConfig:GetDisplayName ``

В метаданных движка назначение этой функции не описано.

Результат — `` FText ``.

Категория — Input|PlayerMappable.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/EnhancedInput.PlayerMappableInputConfig:GetDisplayName ``

## `` PlayerMappableInputConfig:GetKeysBoundToAction ``

Возвращает все клавиши, привязанные к определённым действиям ввода в этой конфигурации сопоставления.

Результат — `` TArray<FEnhancedActionKeyMapping> ``.

Категория — Input|PlayerMappable.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAction `` | `` UInputAction* `` | const | — |

`` /Script/EnhancedInput.PlayerMappableInputConfig:GetKeysBoundToAction ``

## `` PlayerMappableInputConfig:GetMappingByName ``

Возвращает сопоставление клавиш действия для сопоставления, соответствующего заданному имени

Результат — `` FEnhancedActionKeyMapping ``.

Категория — Input|PlayerMappable.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MappingName `` | `` FName `` | const | — |

`` /Script/EnhancedInput.PlayerMappableInputConfig:GetMappingByName ``

## `` PlayerMappableInputConfig:GetMappingContexts ``

Вернуть все контексты входного назначения, которые

Результат — `` TMap<TObjectPtr<UInputMappingContext> ,int32> ``.

Категория — Input|PlayerMappable.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/EnhancedInput.PlayerMappableInputConfig:GetMappingContexts ``

## `` PlayerMappableInputConfig:GetMetadata ``

Получить все назначенные игроком клавиши в этой конфигурации.

Результат — `` UObject* ``.

Категория — Input|PlayerMappable.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/EnhancedInput.PlayerMappableInputConfig:GetMetadata ``

## `` PlayerMappableInputConfig:GetPlayerMappableKeys ``

Получить все назначенные игроком клавиши в этой конфигурации.

Результат — `` TArray<FEnhancedActionKeyMapping> ``.

Категория — Input|PlayerMappable.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/EnhancedInput.PlayerMappableInputConfig:GetPlayerMappableKeys ``

## `` PlayerMappableInputConfig:IsDeprecated ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Input|PlayerMappable.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/EnhancedInput.PlayerMappableInputConfig:IsDeprecated ``

## `` PlayerMappableInputConfig:ResetToDefault ``

Сбрасывает эту назначаемую конфигурацию для использования клавиш

Результат — `` void ``.

Категория — Input|PlayerMappable.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/EnhancedInput.PlayerMappableInputConfig:ResetToDefault ``

## `` PlayerMappableKeySettings:GetKnownMappingNames ``

Получить известные имена назначений, которые используются в данный момент. Это вспомогательная функция для работы с метаданными "GetOptions" на UPROPERTY.
В качестве примера ниже будет показано небольшое выпадающее меню для выбора из всех текущих имён назначений:

 UPROPERTY(EditAnywhere, BlueprintReadOnly, meta=(GetOptions="EnhancedInput.PlayerMappableKeySettings.GetKnownMappingNames"))
 FName MappingName;

Результат — `` TArray<FName> ``.

Флаги — Final, RequiredAPI, Native, Static, Public, EditorOnly.

`` /Script/EnhancedInput.PlayerMappableKeySettings:GetKnownMappingNames ``

