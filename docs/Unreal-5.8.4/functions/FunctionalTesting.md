# FunctionalTesting

[Все модули](README.md)

## `` AutomationBlueprintFunctionLibrary:AddExpectedLogError ``

Отключить отчёт об ошибке журнала и предупреждение, соответствующие шаблону во время автоматизированного теста. Рассматривать шаблон как регулярное выражение по умолчанию.
@param ExpectedPatternString Ожидает шаблон регулярного выражения.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ExpectedPatternString `` | `` FString `` | — | — |
| `` Occurrences `` | `` int32 `` | — | `` 1 `` |
| `` ExactMatch `` | `` bool `` | — | `` false `` |
| `` IsRegex `` | `` bool `` | — | `` true `` |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:AddExpectedLogError ``

## `` AutomationBlueprintFunctionLibrary:AddExpectedLogMessage ``

Ожидать, что определённое сообщение журнала будет соответствовать шаблону во время автоматизированного теста, независимо от его детализации. Рассматривать шаблон как регулярное выражение по умолчанию.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ExpectedPatternString `` | `` FString `` | — | — |
| `` Occurrences `` | `` int32 `` | — | `` 1 `` |
| `` ExactMatch `` | `` bool `` | — | `` false `` |
| `` IsRegex `` | `` bool `` | — | `` true `` |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:AddExpectedLogMessage ``

## `` AutomationBlueprintFunctionLibrary:AddExpectedPlainLogError ``

Отключить отчёт об ошибке журнала и предупреждение, соответствующие простой строке во время автоматизированного теста.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ExpectedString `` | `` FString `` | — | — |
| `` Occurrences `` | `` int32 `` | — | `` 1 `` |
| `` ExactMatch `` | `` bool `` | — | `` false `` |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:AddExpectedPlainLogError ``

## `` AutomationBlueprintFunctionLibrary:AddExpectedPlainLogMessage ``

Ожидать, что определённое сообщение журнала будет соответствовать простой строке во время автоматизированного теста, независимо от его детализации.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ExpectedString `` | `` FString `` | — | — |
| `` Occurrences `` | `` int32 `` | — | `` 1 `` |
| `` ExactMatch `` | `` bool `` | — | `` false `` |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:AddExpectedPlainLogMessage ``

## `` AutomationBlueprintFunctionLibrary:AddTestError ``

Добавить ошибку в выполняемый автоматизированный тест.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLogItem `` | `` FString `` | — | — |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:AddTestError ``

## `` AutomationBlueprintFunctionLibrary:AddTestInfo ``

Добавить информацию в выполняемый автоматизированный тест.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLogItem `` | `` FString `` | — | — |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:AddTestInfo ``

## `` AutomationBlueprintFunctionLibrary:AddTestTelemetryData ``

Добавить данные телеметрии в выполняемый автоматизированный тест.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataPoint `` | `` FString `` | — | — |
| `` Measurement `` | `` float `` | — | — |
| `` Context `` | `` FString `` | — | — |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:AddTestTelemetryData ``

## `` AutomationBlueprintFunctionLibrary:AddTestWarning ``

Добавить предупреждение в выполняемый автоматизированный тест.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLogItem `` | `` FString `` | — | — |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:AddTestWarning ``

## `` AutomationBlueprintFunctionLibrary:AreAutomatedTestsRunning ``

Сообщает, выполняются ли в настоящий момент автоматизированные тесты либо планируется их запуск и система автоматизации подготавливает тесты.

Результат — `` bool ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:AreAutomatedTestsRunning ``

## `` AutomationBlueprintFunctionLibrary:AutomationWaitForLoading ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` LatentInfo `` | `` FLatentActionInfo `` | — | — |
| `` Options `` | `` FAutomationWaitForLoadingOptions `` | — | — |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:AutomationWaitForLoading ``

## `` AutomationBlueprintFunctionLibrary:CompareImageAgainstReference ``

запрос сравнения изображений.
@param ImageFilePath  Абсолютный путь к каталогу изображений. Движок поддерживает все форматы 8-битных каналов RGBA.
@param ComparisonName Необязательное название для сравнения, по умолчанию используется базовое название ImageFilePath
@return                               True, если сравнение успешно добавлено в очередь

Результат — `` bool ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ImageFilePath `` | `` FString `` | — | — |
| `` ComparisonName `` | `` FString `` | — | — |
| `` ComparisonTolerance `` | `` EComparisonTolerance `` | — | `` Low `` |
| `` ComparisonNotes `` | `` FString `` | — | — |
| `` WorldContextObject `` | `` UObject* `` | — | `` None `` |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:CompareImageAgainstReference ``

## `` AutomationBlueprintFunctionLibrary:DisableStatGroup ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` GroupName `` | `` FName `` | — | — |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:DisableStatGroup ``

## `` AutomationBlueprintFunctionLibrary:EnableStatGroup ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` GroupName `` | `` FName `` | — | — |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:EnableStatGroup ``

## `` AutomationBlueprintFunctionLibrary:FinishLoadingBeforeScreenshot ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:FinishLoadingBeforeScreenshot ``

## `` AutomationBlueprintFunctionLibrary:GetDefaultScreenshotOptionsForGameplay ``

В метаданных движка назначение этой функции не описано.

Результат — `` FAutomationScreenshotOptions ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Tolerance `` | `` EComparisonTolerance `` | — | `` Low `` |
| `` Delay `` | `` float `` | — | `` 0.200000 `` |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:GetDefaultScreenshotOptionsForGameplay ``

## `` AutomationBlueprintFunctionLibrary:GetDefaultScreenshotOptionsForRendering ``

В метаданных движка назначение этой функции не описано.

Результат — `` FAutomationScreenshotOptions ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Tolerance `` | `` EComparisonTolerance `` | — | `` Low `` |
| `` Delay `` | `` float `` | — | `` 0.200000 `` |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:GetDefaultScreenshotOptionsForRendering ``

## `` AutomationBlueprintFunctionLibrary:GetEditorActiveViewportViewMode ``

Получить ViewMode (с освещением, без освещения и т. д.) активного окна просмотра. Возвращает VMI_Unknown, если не удалось получить индекс режима активного окна просмотра. *

Результат — `` TEnumAsByte<EViewModeIndex> ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:GetEditorActiveViewportViewMode ``

## `` AutomationBlueprintFunctionLibrary:GetEditorActiveViewportWireframeOpacity ``

Получает значение непрозрачности режима просмотра в каркасном представлении для активного окна просмотра. *

Результат — `` float ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:GetEditorActiveViewportWireframeOpacity ``

## `` AutomationBlueprintFunctionLibrary:GetStatCallCount ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StatName `` | `` FName `` | — | — |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:GetStatCallCount ``

## `` AutomationBlueprintFunctionLibrary:GetStatExcAverage ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StatName `` | `` FName `` | — | — |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:GetStatExcAverage ``

## `` AutomationBlueprintFunctionLibrary:GetStatExcMax ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StatName `` | `` FName `` | — | — |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:GetStatExcMax ``

## `` AutomationBlueprintFunctionLibrary:GetStatIncAverage ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StatName `` | `` FName `` | — | — |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:GetStatIncAverage ``

## `` AutomationBlueprintFunctionLibrary:GetStatIncMax ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StatName `` | `` FName `` | — | — |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:GetStatIncMax ``

## `` AutomationBlueprintFunctionLibrary:SetEditorActiveViewportViewMode ``

Задаёт ViewMode (с освещением, без освещения и т. д.) первого найденного активного окна просмотра *

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` TEnumAsByte<EViewModeIndex> `` | — | — |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:SetEditorActiveViewportViewMode ``

## `` AutomationBlueprintFunctionLibrary:SetEditorActiveViewportWireframeOpacity ``

Задаёт значение непрозрачности режима просмотра в каркасном представлении для активного окна просмотра. *

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Opacity `` | `` float `` | — | — |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:SetEditorActiveViewportWireframeOpacity ``

## `` AutomationBlueprintFunctionLibrary:SetEditorViewportViewMode ``

Задаёт наличие данного ViewMode (с освещением, без освещения и т. д.) у всех окон просмотра первого найденного редактора уровня. *

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` TEnumAsByte<EViewModeIndex> `` | — | — |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:SetEditorViewportViewMode ``

## `` AutomationBlueprintFunctionLibrary:SetEditorViewportVisualizeBuffer ``

Задаёт наличие данного ViewMode VisualizeBuffer у всех окон просмотра первого найденного редактора уровня, а также отображение этими окнами данного буфера (BaseColor, металлик, шероховатость и т. д.) *

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BufferName `` | `` FName `` | — | — |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:SetEditorViewportVisualizeBuffer ``

## `` AutomationBlueprintFunctionLibrary:SetScalabilityQualityLevelRelativeToMax ``

Задаёт все остальные настройки на основании общего значения
@param Value 0:Cinematic, 1:Epic... и т.д.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` Value `` | `` int32 `` | — | `` 1 `` |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:SetScalabilityQualityLevelRelativeToMax ``

## `` AutomationBlueprintFunctionLibrary:SetScalabilityQualityToEpic ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:SetScalabilityQualityToEpic ``

## `` AutomationBlueprintFunctionLibrary:SetScalabilityQualityToLow ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:SetScalabilityQualityToLow ``

## `` AutomationBlueprintFunctionLibrary:SetTestTelemetryStorage ``

Задать название хранилища данных телеметрии выполняемого автоматизированного теста.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StorageName `` | `` FString `` | — | — |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:SetTestTelemetryStorage ``

## `` AutomationBlueprintFunctionLibrary:TakeAutomationScreenshot ``

Создаёт снимок экрана окна просмотра игры.  Не захватывает интерфейс.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` LatentInfo `` | `` FLatentActionInfo `` | — | — |
| `` Name `` | `` FString `` | — | — |
| `` Notes `` | `` FString `` | — | — |
| `` Options `` | `` FAutomationScreenshotOptions `` | out, reference, const | — |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:TakeAutomationScreenshot ``

## `` AutomationBlueprintFunctionLibrary:TakeAutomationScreenshotAtCamera ``

Создаёт снимок экрана окна просмотра игры с точки зрения конкретного актора камеры.  Не захватывает интерфейс.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` LatentInfo `` | `` FLatentActionInfo `` | — | — |
| `` Camera `` | `` ACameraActor* `` | — | — |
| `` NameOverride `` | `` FString `` | — | — |
| `` Notes `` | `` FString `` | — | — |
| `` Options `` | `` FAutomationScreenshotOptions `` | out, reference, const | — |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:TakeAutomationScreenshotAtCamera ``

## `` AutomationBlueprintFunctionLibrary:TakeAutomationScreenshotOfUI ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` LatentInfo `` | `` FLatentActionInfo `` | — | — |
| `` Name `` | `` FString `` | — | — |
| `` Options `` | `` FAutomationScreenshotOptions `` | out, reference, const | — |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:TakeAutomationScreenshotOfUI ``

## `` AutomationBlueprintFunctionLibrary:TakeHighResScreenshot ``

сделать в редакторе снимок экрана с высоким разрешением.

Результат — `` UAutomationEditorTask* ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ResX `` | `` int32 `` | — | — |
| `` ResY `` | `` int32 `` | — | — |
| `` Filename `` | `` FString `` | — | — |
| `` Camera `` | `` ACameraActor* `` | — | `` None `` |
| `` bMaskEnabled `` | `` bool `` | — | `` false `` |
| `` bCaptureHDR `` | `` bool `` | — | `` false `` |
| `` ComparisonTolerance `` | `` EComparisonTolerance `` | — | `` Low `` |
| `` ComparisonNotes `` | `` FString `` | — | — |
| `` Delay `` | `` float `` | — | `` 0.000000 `` |
| `` bForceGameView `` | `` bool `` | — | `` true `` |

`` /Script/FunctionalTesting.AutomationBlueprintFunctionLibrary:TakeHighResScreenshot ``

## `` AutomationEditorTask:IsTaskDone ``

Запрос о выполнении задачи редактора

Результат — `` bool ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/FunctionalTesting.AutomationEditorTask:IsTaskDone ``

## `` AutomationEditorTask:IsValidTask ``

Запросить информацию о том, настроена или нет задача

Результат — `` bool ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/FunctionalTesting.AutomationEditorTask:IsValidTask ``

## `` AutomationPerformaceHelper:BeginRecording ``

Начинает запись нового набора показателей производительности. Начинаем с записи базовой линии.

Результат — `` void ``.

Категория — Perf.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RecordName `` | `` FString `` | — | — |
| `` InGPUBudget `` | `` float `` | — | — |
| `` InRenderThreadBudget `` | `` float `` | — | — |
| `` InGameThreadBudget `` | `` float `` | — | — |

`` /Script/FunctionalTesting.AutomationPerformaceHelper:BeginRecording ``

## `` AutomationPerformaceHelper:BeginRecordingBaseline ``

Начинает запись нового набора показателей производительности. Начинаем с записи базовой линии

Результат — `` void ``.

Категория — Perf.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RecordName `` | `` FString `` | — | — |

`` /Script/FunctionalTesting.AutomationPerformaceHelper:BeginRecordingBaseline ``

## `` AutomationPerformaceHelper:BeginStatsFile ``

Начинает запись статистики в файл.

Результат — `` void ``.

Категория — Perf.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RecordName `` | `` FString `` | — | — |

`` /Script/FunctionalTesting.AutomationPerformaceHelper:BeginStatsFile ``

## `` AutomationPerformaceHelper:EndRecording ``

Останавливает запись показателей производительности.

Результат — `` void ``.

Категория — Perf.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/FunctionalTesting.AutomationPerformaceHelper:EndRecording ``

## `` AutomationPerformaceHelper:EndRecordingBaseline ``

Прекращает запись базовой линии и переходит к основной записи.

Результат — `` void ``.

Категория — Perf.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/FunctionalTesting.AutomationPerformaceHelper:EndRecordingBaseline ``

## `` AutomationPerformaceHelper:EndStatsFile ``

Прекращает запись показателей в файл.

Результат — `` void ``.

Категория — Perf.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/FunctionalTesting.AutomationPerformaceHelper:EndStatsFile ``

## `` AutomationPerformaceHelper:IsCurrentRecordWithinGPUBudget ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Perf.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/FunctionalTesting.AutomationPerformaceHelper:IsCurrentRecordWithinGPUBudget ``

## `` AutomationPerformaceHelper:IsCurrentRecordWithinGameThreadBudget ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Perf.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/FunctionalTesting.AutomationPerformaceHelper:IsCurrentRecordWithinGameThreadBudget ``

## `` AutomationPerformaceHelper:IsCurrentRecordWithinRenderThreadBudget ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Perf.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/FunctionalTesting.AutomationPerformaceHelper:IsCurrentRecordWithinRenderThreadBudget ``

## `` AutomationPerformaceHelper:IsRecording ``

Возвращает значение true, если этот трекер сейчас записывает показатели производительности.

Результат — `` bool ``.

Категория — Perf.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/FunctionalTesting.AutomationPerformaceHelper:IsRecording ``

## `` AutomationPerformaceHelper:OnAllTestsComplete ``

Выполняет необходимые заключительные действия после завершения всех тестов.

Результат — `` void ``.

Категория — Perf.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/FunctionalTesting.AutomationPerformaceHelper:OnAllTestsComplete ``

## `` AutomationPerformaceHelper:OnBeginTests ``

Выполняет действия по инициализации для всех тестов.

Результат — `` void ``.

Категория — Perf.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/FunctionalTesting.AutomationPerformaceHelper:OnBeginTests ``

## `` AutomationPerformaceHelper:Sample ``

Добавляет образец к счётчикам показателей для текущей записи показателей производительности.

Результат — `` void ``.

Категория — Perf.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DeltaSeconds `` | `` float `` | — | — |

`` /Script/FunctionalTesting.AutomationPerformaceHelper:Sample ``

## `` AutomationPerformaceHelper:StartCPUProfiling ``

Взаимодействует с внешним профилировщиком для начала захвата ЦП.

Результат — `` void ``.

Категория — Perf.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/FunctionalTesting.AutomationPerformaceHelper:StartCPUProfiling ``

## `` AutomationPerformaceHelper:StopCPUProfiling ``

Взаимодействует с внешним профилировщиком для завершения захвата ЦП.

Результат — `` void ``.

Категория — Perf.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/FunctionalTesting.AutomationPerformaceHelper:StopCPUProfiling ``

## `` AutomationPerformaceHelper:Tick ``

Начать запись базовой статистики

Результат — `` void ``.

Категория — Perf.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DeltaSeconds `` | `` float `` | — | — |

`` /Script/FunctionalTesting.AutomationPerformaceHelper:Tick ``

## `` AutomationPerformaceHelper:TriggerGPUTraceIfRecordFallsBelowBudget ``

В следующий раз, когда текущий тест упадёт ниже выделенного объёма графической памяти, сработает триггер трассировки графического процессора.

Результат — `` void ``.

Категория — Perf.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/FunctionalTesting.AutomationPerformaceHelper:TriggerGPUTraceIfRecordFallsBelowBudget ``

## `` AutomationPerformaceHelper:WriteLogFile ``

Записывает текущий набор зарегистрированных показателей производительности в файл csv в каталоге профилирования. Также возможна настройка на запись в другой каталог с другим расширением файла.

Результат — `` void ``.

Категория — Perf.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CaptureDir `` | `` FString `` | — | — |
| `` CaptureExtension `` | `` FString `` | — | — |

`` /Script/FunctionalTesting.AutomationPerformaceHelper:WriteLogFile ``

## `` FunctionalAITestBase:IsOneOfSpawnedPawns ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Development.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |

`` /Script/FunctionalTesting.FunctionalAITestBase:IsOneOfSpawnedPawns ``

## `` FunctionalTest:AddError ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Reporting.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Message `` | `` FString `` | — | — |

`` /Script/FunctionalTesting.FunctionalTest:AddError ``

## `` FunctionalTest:AddInfo ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Reporting.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Message `` | `` FString `` | — | — |

`` /Script/FunctionalTesting.FunctionalTest:AddInfo ``

## `` FunctionalTest:AddRerun ``

Вызывает повторное выполнение теста по определённой указанной причине.

Результат — `` void ``.

Категория — Functional Testing.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Reason `` | `` FName `` | — | — |

`` /Script/FunctionalTesting.FunctionalTest:AddRerun ``

## `` FunctionalTest:AddWarning ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Reporting.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Message `` | `` FString `` | — | — |

`` /Script/FunctionalTesting.FunctionalTest:AddWarning ``

## `` FunctionalTest:AssertEqual_Bool ``

Утверждение, что два логических значения равны
@param What   Название, которое будет использоваться в сообщении в случае ошибки утверждения (What: ожидается, что {Actual} будет равняться {Expected} для контекста\'\')

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` bool `` | — | — |
| `` Expected `` | `` bool `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertEqual_Bool ``

## `` FunctionalTest:AssertEqual_Box2D ``

Утверждение, что две двухкомпонентные рамки (по элементам) равны в пределах небольшого допуска.
@param What  Имя для использования в сообщении в случае ошибки утверждения ("Ожидалось, что \'What\' будет равно{Expected}, но получилось {Actual} для контекста\'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` FBox2D `` | — | — |
| `` Expected `` | `` FBox2D `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` Tolerance `` | `` float `` | — | `` 0.000100 `` |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertEqual_Box2D ``

## `` FunctionalTest:AssertEqual_Double ``

Утверждение, что два двойника равны в пределах допуска между ними.
@param What   Название, которое будет использоваться в сообщении в случае ошибки утверждения (What: ожидается, что {Actual} будет равняться {Expected} с погрешностью для контекста\'\')

Результат — `` bool ``.

Категория — Asserts.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` double `` | — | — |
| `` Expected `` | `` double `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` Tolerance `` | `` double `` | — | `` 0.000100 `` |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertEqual_Double ``

## `` FunctionalTest:AssertEqual_Float ``

Утверждение, что два плавающих значения равны в пределах погрешности между двумя плавающими значениями.
@param What   Название, которое будет использоваться в сообщении в случае ошибки утверждения (What: ожидается, что {Actual} будет равняться {Expected} с погрешностью для контекста\'\')

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` float `` | — | — |
| `` Expected `` | `` float `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` Tolerance `` | `` float `` | — | `` 0.000100 `` |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertEqual_Float ``

## `` FunctionalTest:AssertEqual_Int ``

Утверждение, что два целочисленных значения равны
@param What   Название, которое будет использоваться в сообщении в случае ошибки утверждения (What: ожидается, что {Actual} будет равняться {Expected} для контекста\'\')

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` int32 `` | — | — |
| `` Expected `` | `` int32 `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertEqual_Int ``

## `` FunctionalTest:AssertEqual_Matrix ``

Утверждение, что две матрицы размером 4×4 (по элементам) равны в пределах небольшого допуска.
@param What  Имя для использования в сообщении в случае ошибки утверждения ("Ожидалось, что \'What\' будет равно{Expected}, но получилось {Actual} для контекста\'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` FMatrix `` | — | — |
| `` Expected `` | `` FMatrix `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` Tolerance `` | `` float `` | — | `` 0.000100 `` |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertEqual_Matrix ``

## `` FunctionalTest:AssertEqual_Name ``

Утверждение, что два значения FNames равны
@param What   Название, которое будет использоваться в сообщении в случае ошибки утверждения (What: ожидается, что {Actual} будет равняться {Expected} для контекста\'\')

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` FName `` | — | — |
| `` Expected `` | `` FName `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertEqual_Name ``

## `` FunctionalTest:AssertEqual_Object ``

Утверждение, что два объекта равны
@param What   Название, которое будет использоваться в сообщении в случае ошибки утверждения (What: ожидается, что {Actual} будет равняться {Expected} для контекста\'\')

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` UObject* `` | — | — |
| `` Expected `` | `` UObject* `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertEqual_Object ``

## `` FunctionalTest:AssertEqual_Plane ``

Утверждение, что две плоскости (по элементам) равны в пределах небольшого допуска.
@param What  Имя для использования в сообщении в случае ошибки утверждения ("Ожидалось, что \'What\' будет равно{Expected}, но получилось {Actual} для контекста\'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` FPlane `` | — | — |
| `` Expected `` | `` FPlane `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` Tolerance `` | `` float `` | — | `` 0.000100 `` |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertEqual_Plane ``

## `` FunctionalTest:AssertEqual_Quat ``

Утверждение, что два кватерниона (по элементам) равны в пределах небольшого допуска.
@param What  Имя для использования в сообщении в случае ошибки утверждения ("Ожидалось, что \'What\' будет равно{Expected}, но получилось {Actual} для контекста\'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` FQuat `` | — | — |
| `` Expected `` | `` FQuat `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` Tolerance `` | `` float `` | — | `` 0.000100 `` |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertEqual_Quat ``

## `` FunctionalTest:AssertEqual_Rotator ``

Утверждение, что углы компонентов двух вращателей (по элементам) равны в пределах небольшого допуска.
@param What  Имя для использования в сообщении в случае ошибки утверждения ("Ожидалось, что \'What\' будет равно{Expected}, но получилось {Actual} для контекста\'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` FRotator `` | — | — |
| `` Expected `` | `` FRotator `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` Tolerance `` | `` float `` | — | `` 0.000100 `` |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertEqual_Rotator ``

## `` FunctionalTest:AssertEqual_RotatorOrientation ``

Утверждение, что ориентация двух вращателей одинакова в пределах небольшого допуска. Устойчиво к особенностям кватернионов, когда углы могут отличаться, несмотря на идентичную ориентацию.
@param What  Имя для использования в сообщении в случае ошибки утверждения ("Ожидалось, что \'What\' будет равно {Expected}, но получилось {Actual} для контекста\'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` FRotator `` | — | — |
| `` Expected `` | `` FRotator `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` Tolerance `` | `` float `` | — | `` 0.000100 `` |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertEqual_RotatorOrientation ``

## `` FunctionalTest:AssertEqual_String ``

Утверждение, что две строки равны.
@param What  Имя для использования в сообщении в случае ошибки утверждения ("Ожидалось, что \'What\' будет равно{Expected}, но получилось {Actual} для контекста\'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` FString `` | — | — |
| `` Expected `` | `` FString `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertEqual_String ``

## `` FunctionalTest:AssertEqual_TraceQueryResults ``

Утверждение, что два значения TraceQueryResults равны.
@param What  Имя для использования в сообщении в случае ошибки утверждения ("Ожидалось, что \'What\' будет не равно{Expected}, но получилось {Actual} для контекста\'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` UTraceQueryTestResults* `` | const | — |
| `` Expected `` | `` UTraceQueryTestResults* `` | const | — |
| `` What `` | `` FString `` | — | — |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertEqual_TraceQueryResults ``

## `` FunctionalTest:AssertEqual_Transform ``

Утверждение, что два преобразования (по элементам компонентов — перенос, поворот, масштабирование) равны в пределах небольшого допуска.
@param What  Имя для использования в сообщении в случае ошибки утверждения ("Ожидалось, что \'What\' будет равно{Expected}, но получилось {Actual} для контекста\'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` FTransform `` | out, reference, const | — |
| `` Expected `` | `` FTransform `` | out, reference, const | — |
| `` What `` | `` FString `` | — | — |
| `` Tolerance `` | `` float `` | — | `` 0.000100 `` |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertEqual_Transform ``

## `` FunctionalTest:AssertEqual_Vector ``

Утверждение, что два вектора (по элементам) равны в пределах небольшого допуска.
@param What  Имя для использования в сообщении в случае ошибки утверждения ("Ожидалось, что \'What\' будет равно {Expected}, но получилось {Actual} для контекста\'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` FVector `` | — | — |
| `` Expected `` | `` FVector `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` Tolerance `` | `` float `` | — | `` 0.000100 `` |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertEqual_Vector ``

## `` FunctionalTest:AssertEqual_Vector2D ``

Утверждение, что два двухкомпонентных вектора (по элементам) равны в пределах небольшого допуска.
@param What  Имя для использования в сообщении в случае ошибки утверждения ("Ожидалось, что \'What\' будет равно {Expected}, но получилось {Actual} для контекста\'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` FVector2D `` | — | — |
| `` Expected `` | `` FVector2D `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` Tolerance `` | `` float `` | — | `` 0.000100 `` |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertEqual_Vector2D ``

## `` FunctionalTest:AssertEqual_Vector4 ``

Утверждение, что два четырёхкомпонентных вектора (по элементам) равны в пределах небольшого допуска.
@param What  Имя для использования в сообщении в случае ошибки утверждения ("Ожидалось, что \'What\' будет равно {Expected}, но получилось {Actual} для контекста\'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` FVector4 `` | — | — |
| `` Expected `` | `` FVector4 `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` Tolerance `` | `` float `` | — | `` 0.000100 `` |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertEqual_Vector4 ``

## `` FunctionalTest:AssertFalse ``

Утверждение, что логическое значение имеет значение false.
@param Message       Сообщение, которое отображается, если не удалось выполнить утверждение ("Утверждение не удалось: \'Сообщение\' для контекста \'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Condition `` | `` bool `` | — | — |
| `` Message `` | `` FString `` | — | — |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertFalse ``

## `` FunctionalTest:AssertIsValid ``

Утверждение, что UObject — допустимый.
@param Message       Сообщение, отображаемое, если объект оказался недопустимым ("Недопустимый объект: \'Сообщение\' для контекста\')

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | — | — |
| `` Message `` | `` FString `` | — | — |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertIsValid ``

## `` FunctionalTest:AssertNotEqual_Box2D ``

Утверждение, что две двухкомпонентные рамки (по элементам) не равны в пределах небольшого допуска.
@param What  Имя для использования в сообщении в случае ошибки утверждения ("Ожидалось, что \'What\' будет не равно{Expected}, но получилось {Actual} для контекста\'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` FBox2D `` | — | — |
| `` NotExpected `` | `` FBox2D `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertNotEqual_Box2D ``

## `` FunctionalTest:AssertNotEqual_Matrix ``

Утверждение, что две матрицы размером 4×4 (по элементам) не равны в пределах небольшого допуска.
@param What  Имя для использования в сообщении в случае ошибки утверждения ("Ожидалось, что \'What\' будет не равно{Expected}, но получилось {Actual} для контекста\'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` FMatrix `` | — | — |
| `` NotExpected `` | `` FMatrix `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertNotEqual_Matrix ``

## `` FunctionalTest:AssertNotEqual_Plane ``

Утверждение, что две плоскости (по элементам) не равны в пределах небольшого допуска.
@param What  Имя для использования в сообщении в случае ошибки утверждения ("Ожидалось, что \'What\' будет не равно{Expected}, но получилось {Actual} для контекста\'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` FPlane `` | — | — |
| `` NotExpected `` | `` FPlane `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertNotEqual_Plane ``

## `` FunctionalTest:AssertNotEqual_Quat ``

Утверждение, что два кватерниона (по элементам) не равны в пределах небольшого допуска.
@param What  Имя для использования в сообщении в случае ошибки утверждения ("Ожидалось, что \'What\' будет не равно{Expected}, но получилось {Actual} для контекста\'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` FQuat `` | — | — |
| `` NotExpected `` | `` FQuat `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertNotEqual_Quat ``

## `` FunctionalTest:AssertNotEqual_Rotator ``

Утверждение, что углы компонентов двух вращателей (по элементам) не равны в пределах небольшого допуска.
@param What  Имя для использования в сообщении в случае ошибки утверждения ("Ожидалось, что \'What\' будет не равно{Expected}, но получилось {Actual} для контекста\'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` FRotator `` | — | — |
| `` NotExpected `` | `` FRotator `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertNotEqual_Rotator ``

## `` FunctionalTest:AssertNotEqual_String ``

Утверждение, что две строки не равны.
@param What  Имя для использования в сообщении в случае ошибки утверждения ("Ожидалось, что \'What\' будет не равно{Expected}, но получилось {Actual} для контекста\'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` FString `` | — | — |
| `` NotExpected `` | `` FString `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertNotEqual_String ``

## `` FunctionalTest:AssertNotEqual_Transform ``

Утверждение, что два преобразования (по элементам компонентов — перенос, поворот, масштабирование) не равны в пределах небольшого допуска.
@param What  Имя для использования в сообщении в случае ошибки утверждения ("Ожидалось, что \'What\' будет не равно{Expected}, но получилось {Actual} для контекста\'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` FTransform `` | out, reference, const | — |
| `` NotExpected `` | `` FTransform `` | out, reference, const | — |
| `` What `` | `` FString `` | — | — |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertNotEqual_Transform ``

## `` FunctionalTest:AssertNotEqual_Vector ``

Утверждение, что два вектора (по элементам) не равны в пределах небольшого допуска.
@param What  Имя для использования в сообщении в случае ошибки утверждения ("Ожидалось, что \'What\' будет не равно {Expected}, но получилось {Actual} для контекста\'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` FVector `` | — | — |
| `` NotExpected `` | `` FVector `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertNotEqual_Vector ``

## `` FunctionalTest:AssertNotEqual_Vector2D ``

Утверждение, что два двухкомпонентных вектора (по элементам) не равны в пределах небольшого допуска.
@param What  Имя для использования в сообщении в случае ошибки утверждения ("Ожидалось, что \'What\' будет не равно {Expected}, но получилось {Actual} для контекста\'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` FVector2D `` | — | — |
| `` NotExpected `` | `` FVector2D `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertNotEqual_Vector2D ``

## `` FunctionalTest:AssertNotEqual_Vector4 ``

Утверждение, что два четырёхкомпонентных вектора (по элементам) не равны в пределах небольшого допуска.
@param What  Имя для использования в сообщении в случае ошибки утверждения ("Ожидалось, что \'What\' будет не равно {Expected}, но получилось {Actual} для контекста\'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` FVector4 `` | — | — |
| `` NotExpected `` | `` FVector4 `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertNotEqual_Vector4 ``

## `` FunctionalTest:AssertTrue ``

Утверждение, что логическое значение имеет значение true.
@param Message       Сообщение, которое отображается, если не удалось выполнить утверждение ("Утверждение не удалось: \'Сообщение\' для контекста \'\'")

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Condition `` | `` bool `` | — | — |
| `` Message `` | `` FString `` | — | — |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertTrue ``

## `` FunctionalTest:AssertValue_DateTime ``

Утверждение о связи между двумя значениями DateTimes.
@param What  Название, которое будет использоваться в сообщении в случае ошибки утверждения (What: ожидается, что {Actual} будет равняться <ShouldBe> {Expected} для контекста\'\')

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` FDateTime `` | — | — |
| `` ShouldBe `` | `` EComparisonMethod `` | — | — |
| `` Expected `` | `` FDateTime `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertValue_DateTime ``

## `` FunctionalTest:AssertValue_Double ``

Утверждение о связи между двумя двойными значениями.
@param What  Название, которое будет использоваться в сообщении в случае ошибки утверждения (What: ожидается, что {Actual} будет равняться <ShouldBe> {Expected} для контекста\'\')

Результат — `` bool ``.

Категория — Asserts.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` double `` | — | — |
| `` ShouldBe `` | `` EComparisonMethod `` | — | — |
| `` Expected `` | `` double `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertValue_Double ``

## `` FunctionalTest:AssertValue_Float ``

Утверждение о связи между двумя значениями с плавающей запятой.
@param What  Название, которое будет использоваться в сообщении в случае ошибки утверждения (What: ожидается, что {Actual} будет равняться <ShouldBe> {Expected} для контекста\'\')

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` float `` | — | — |
| `` ShouldBe `` | `` EComparisonMethod `` | — | — |
| `` Expected `` | `` float `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertValue_Float ``

## `` FunctionalTest:AssertValue_Int ``

Утверждение о связи между двумя целочисленными значениями.
@param What  Название, которое будет использоваться в сообщении в случае ошибки утверждения (What: ожидается, что {Actual} будет равняться <ShouldBe> {Expected} для контекста\'\')

Результат — `` bool ``.

Категория — Asserts.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actual `` | `` int32 `` | — | — |
| `` ShouldBe `` | `` EComparisonMethod `` | — | — |
| `` Expected `` | `` int32 `` | — | — |
| `` What `` | `` FString `` | — | — |
| `` ContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/FunctionalTesting.FunctionalTest:AssertValue_Int ``

## `` FunctionalTest:DebugGatherRelevantActors ``

Используется отладкой при рисовании для сбора акторов, используемых этим тестом; указывает их на уровне для упрощения понимания конфигурации теста

Результат — `` TArray<AActor*> ``.

Категория — Functional Testing.

Флаги — RequiredAPI, Event, Public, BlueprintEvent, Const.

`` /Script/FunctionalTesting.FunctionalTest:DebugGatherRelevantActors ``

## `` FunctionalTest:EditTags ``

Кнопка редактирования тегов, открывающая вкладку "Автоматизация" в окне "Клиентская часть сессии" и показывающая редактор тегов для данного теста.

Результат — `` void ``.

Категория — Functional Testing.

Флаги — Final, RequiredAPI, Native, Public, EditorOnly.

`` /Script/FunctionalTesting.FunctionalTest:EditTags ``

## `` FunctionalTest:FinishTest ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Functional Testing.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TestResult `` | `` EFunctionalTestResult `` | — | — |
| `` Message `` | `` FString `` | — | — |

`` /Script/FunctionalTesting.FunctionalTest:FinishTest ``

## `` FunctionalTest:GetCurrentRerunReason ``

Возвращает текущую причину повторного запуска, если мы находимся в именованном повторном запуске.

Результат — `` FName ``.

Категория — Functional Testing.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/FunctionalTesting.FunctionalTest:GetCurrentRerunReason ``

## `` FunctionalTest:IsEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Functional Testing.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/FunctionalTesting.FunctionalTest:IsEnabled ``

## `` FunctionalTest:IsEnabledInWorld ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Functional Testing.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` World `` | `` UWorld* `` | const | — |

`` /Script/FunctionalTesting.FunctionalTest:IsEnabledInWorld ``

## `` FunctionalTest:IsReady ``

IsReady() вызывается один раз за кадр после выполнения теста, пока не вернёт true.  Эту функцию следует использовать для того, чтобы
отложить вызов Start в тесте до выполнения предварительных условий.

Результат — `` bool ``.

Категория — Functional Testing.

Флаги — RequiredAPI, Native, Event, Protected, BlueprintEvent.

`` /Script/FunctionalTesting.FunctionalTest:IsReady ``

## `` FunctionalTest:IsRunning ``

Конец интерфейса AActor

Результат — `` bool ``.

Категория — Functional Testing.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/FunctionalTesting.FunctionalTest:IsRunning ``

## `` FunctionalTest:LogMessage ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Functional Testing.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Message `` | `` FString `` | — | — |

`` /Script/FunctionalTesting.FunctionalTest:LogMessage ``

## `` FunctionalTest:OnAdditionalTestFinishedMessageRequest ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — Functional Testing.

Флаги — RequiredAPI, Event, Public, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TestResult `` | `` EFunctionalTestResult `` | — | — |

`` /Script/FunctionalTesting.FunctionalTest:OnAdditionalTestFinishedMessageRequest ``

## `` FunctionalTest:OnWantsReRunCheck ``

получает информацию о необходимости следующего запуска теста сразу после завершения

Результат — `` bool ``.

Категория — Functional Testing.

Флаги — RequiredAPI, Event, Public, BlueprintEvent, Const.

`` /Script/FunctionalTesting.FunctionalTest:OnWantsReRunCheck ``

## `` FunctionalTest:ReceivePrepareTest ``

Подготовка теста инициируется при запуске теста перед вызовом метода IsReady() теста и, соответственно, перед вызовом метода запуска теста.
Таким образом, если для проверки IsReady() нужны какие-либо начальные условия или настройки,
лучше задать их здесь.

Результат — `` void ``.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

`` /Script/FunctionalTesting.FunctionalTest:ReceivePrepareTest ``

## `` FunctionalTest:ReceiveStartTest ``

Вызывается после того, как проверка теста IsReady() возвращает значение true.  После этого тест считается официально запущенным
и начинает получать тактовые сигналы в схеме.

Результат — `` void ``.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

`` /Script/FunctionalTesting.FunctionalTest:ReceiveStartTest ``

## `` FunctionalTest:ReceiveTestFinished ``

Вызывается во время выполнения FinishTest().  Позволяет сбросить параметры в схеме, чтобы пользователь мог вернуть её после теста
в состояние по умолчанию и подготовить к следующему.

Результат — `` void ``.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

`` /Script/FunctionalTesting.FunctionalTest:ReceiveTestFinished ``

## `` FunctionalTest:RegisterAutoDestroyActor ``

Акторы, зарегистрированные таким образом, будут автоматически уничтожены (путем ограничения их продолжительности жизни)
 по окончании теста.

Результат — `` void ``.

Категория — Development.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorToAutoDestroy `` | `` AActor* `` | — | — |

`` /Script/FunctionalTesting.FunctionalTest:RegisterAutoDestroyActor ``

## `` FunctionalTest:SetConsoleVariable ``

Устанавливает консольную переменную из заданного ввода. Переменная сбрасывается после теста.

Результат — `` void ``.

Категория — Functional Testing.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FString `` | — | — |
| `` InValue `` | `` FString `` | — | — |

`` /Script/FunctionalTesting.FunctionalTest:SetConsoleVariable ``

## `` FunctionalTest:SetConsoleVariableFromBoolean ``

Устанавливает консольную переменную из заданного ввода. Переменная сбрасывается после теста.

Результат — `` void ``.

Категория — Functional Testing.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FString `` | — | — |
| `` InValue `` | `` bool `` | const | — |

`` /Script/FunctionalTesting.FunctionalTest:SetConsoleVariableFromBoolean ``

## `` FunctionalTest:SetConsoleVariableFromFloat ``

Устанавливает консольную переменную из заданного ввода. Переменная сбрасывается после теста.

Результат — `` void ``.

Категория — Functional Testing.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FString `` | — | — |
| `` InValue `` | `` float `` | const | — |

`` /Script/FunctionalTesting.FunctionalTest:SetConsoleVariableFromFloat ``

## `` FunctionalTest:SetConsoleVariableFromInteger ``

Устанавливает консольную переменную из заданного ввода. Переменная сбрасывается после теста.

Результат — `` void ``.

Категория — Functional Testing.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FString `` | — | — |
| `` InValue `` | `` int32 `` | const | — |

`` /Script/FunctionalTesting.FunctionalTest:SetConsoleVariableFromInteger ``

## `` FunctionalTest:SetTimeLimit ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Functional Testing.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewTimeLimit `` | `` float `` | — | — |
| `` ResultWhenTimeRunsOut `` | `` EFunctionalTestResult `` | — | — |

`` /Script/FunctionalTesting.FunctionalTest:SetTimeLimit ``

## `` FunctionalTestAISpawned__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Controller `` | `` AAIController* `` | — | — |
| `` Pawn `` | `` APawn* `` | — | — |

`` /Script/FunctionalTesting.FunctionalTestAISpawned__DelegateSignature ``

## `` FunctionalTestEventSignature__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/FunctionalTesting.FunctionalTestEventSignature__DelegateSignature ``

## `` FunctionalTestUtilityLibrary:TraceChannelTestUtil ``

Вспомогательная функция для одновременной трассировки и перестановки нескольких параметров за раз

Результат — `` UTraceQueryTestResults* ``.

Категория — Utilities|Collision.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` BatchOptions `` | `` FTraceChannelTestBatchOptions `` | out, reference, const | — |
| `` Start `` | `` FVector `` | const | — |
| `` End `` | `` FVector `` | const | — |
| `` SphereCapsuleRadius `` | `` float `` | — | — |
| `` CapsuleHalfHeight `` | `` float `` | — | — |
| `` BoxHalfSize `` | `` FVector `` | — | — |
| `` Orientation `` | `` FRotator `` | const | — |
| `` TraceChannel `` | `` TEnumAsByte<ETraceTypeQuery> `` | — | — |
| `` ObjectTypes `` | `` TArray<TEnumAsByte<EObjectTypeQuery> > `` | — | — |
| `` ProfileName `` | `` FName `` | — | — |
| `` bTraceComplex `` | `` bool `` | — | — |
| `` ActorsToIgnore `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` bIgnoreSelf `` | `` bool `` | — | — |
| `` DrawDebugType `` | `` TEnumAsByte<EDrawDebugTrace::Type> `` | — | — |
| `` TraceColor `` | `` FLinearColor `` | — | `` (R=1.000000,G=0.000000,B=0.000000,A=1.000000) `` |
| `` TraceHitColor `` | `` FLinearColor `` | — | `` (R=0.000000,G=1.000000,B=0.000000,A=1.000000) `` |
| `` DrawTime `` | `` float `` | — | `` 5.000000 `` |

`` /Script/FunctionalTesting.FunctionalTestUtilityLibrary:TraceChannelTestUtil ``

## `` FunctionalTestingManager:RunAllFunctionalTests ``

Последовательно инициирует все функциональные тесты, найденные на уровне.
@return Возвращает true, если какие-либо тесты были запущены

Результат — `` bool ``.

Категория — FunctionalTesting.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` bNewLog `` | `` bool `` | — | `` true `` |
| `` bRunLooped `` | `` bool `` | — | `` false `` |
| `` FailedTestsReproString `` | `` FString `` | — | — |

`` /Script/FunctionalTesting.FunctionalTestingManager:RunAllFunctionalTests ``

## `` GroundTruthData:CanModify ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/FunctionalTesting.GroundTruthData:CanModify ``

## `` GroundTruthData:LoadObject ``

В метаданных движка назначение этой функции не описано.

Результат — `` UObject* ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/FunctionalTesting.GroundTruthData:LoadObject ``

## `` GroundTruthData:ResetObject ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/FunctionalTesting.GroundTruthData:ResetObject ``

## `` GroundTruthData:SaveObject ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GroundTruth `` | `` UObject* `` | — | — |

`` /Script/FunctionalTesting.GroundTruthData:SaveObject ``

## `` PhasedAutomationActorBase:OnFunctionalTestingBegin ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Automation.

Флаги — Event, Public, BlueprintEvent.

`` /Script/FunctionalTesting.PhasedAutomationActorBase:OnFunctionalTestingBegin ``

## `` PhasedAutomationActorBase:OnFunctionalTestingComplete ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Automation.

Флаги — Event, Public, BlueprintEvent.

`` /Script/FunctionalTesting.PhasedAutomationActorBase:OnFunctionalTestingComplete ``

## `` TraceQueryTestResults:ToString ``

Выходное значение строки

Результат — `` FString ``.

Категория — Utility|Collision.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/FunctionalTesting.TraceQueryTestResults:ToString ``

