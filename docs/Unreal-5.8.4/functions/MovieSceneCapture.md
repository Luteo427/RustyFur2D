# MovieSceneCapture

[Все модули](README.md)

## `` MovieSceneCapture:GetAudioCaptureProtocol ``

В метаданных движка назначение этой функции не описано.

Результат — `` UMovieSceneCaptureProtocolBase* ``.

Категория — Capture.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/MovieSceneCapture.MovieSceneCapture:GetAudioCaptureProtocol ``

## `` MovieSceneCapture:GetImageCaptureProtocol ``

Доступ к используемому протоколу записи

Результат — `` UMovieSceneCaptureProtocolBase* ``.

Категория — Capture.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/MovieSceneCapture.MovieSceneCapture:GetImageCaptureProtocol ``

## `` MovieSceneCapture:SetAudioCaptureProtocolType ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Capture.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ProtocolType `` | `` TSubclassOf<UMovieSceneCaptureProtocolBase> `` | — | — |

`` /Script/MovieSceneCapture.MovieSceneCapture:SetAudioCaptureProtocolType ``

## `` MovieSceneCapture:SetImageCaptureProtocolType ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Capture.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ProtocolType `` | `` TSubclassOf<UMovieSceneCaptureProtocolBase> `` | — | — |

`` /Script/MovieSceneCapture.MovieSceneCapture:SetImageCaptureProtocolType ``

## `` MovieSceneCaptureEnvironment:FindAudioCaptureProtocol ``

Попытка найти протокол захвата — может не находиться в состоянии захвата

Результат — `` UMovieSceneAudioCaptureProtocolBase* ``.

Категория — Cinematics|Capture.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/MovieSceneCapture.MovieSceneCaptureEnvironment:FindAudioCaptureProtocol ``

## `` MovieSceneCaptureEnvironment:FindImageCaptureProtocol ``

Попытка найти протокол захвата — может не находиться в состоянии захвата

Результат — `` UMovieSceneImageCaptureProtocolBase* ``.

Категория — Cinematics|Capture.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/MovieSceneCapture.MovieSceneCaptureEnvironment:FindImageCaptureProtocol ``

## `` MovieSceneCaptureEnvironment:GetCaptureElapsedTime ``

Получить общее прошедшее время текущего захвата (в секундах)

Результат — `` float ``.

Категория — Cinematics|Capture.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/MovieSceneCapture.MovieSceneCaptureEnvironment:GetCaptureElapsedTime ``

## `` MovieSceneCaptureEnvironment:GetCaptureFrameNumber ``

Получить номер кадра текущего захвата

Результат — `` int32 ``.

Категория — Cinematics|Capture.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/MovieSceneCapture.MovieSceneCaptureEnvironment:GetCaptureFrameNumber ``

## `` MovieSceneCaptureEnvironment:IsCaptureInProgress ``

Вернуть значение true, если есть активный захват (даже в состоянии подготовки).
Пригодится при проверке необходимости выполнения конкретных операций в BeginPlay

Результат — `` bool ``.

Категория — Cinematics|Capture.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/MovieSceneCapture.MovieSceneCaptureEnvironment:IsCaptureInProgress ``

## `` MovieSceneCaptureProtocolBase:GetState ``

Получить текущее состояние этого протокола захвата

Результат — `` EMovieSceneCaptureProtocolState ``.

Категория — Capture.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieSceneCapture.MovieSceneCaptureProtocolBase:GetState ``

## `` MovieSceneCaptureProtocolBase:IsCapturing ``

Проверяет, можно ли захватить кадр с помощью этого протокола

Результат — `` bool ``.

Категория — Capture.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieSceneCapture.MovieSceneCaptureProtocolBase:IsCapturing ``

## `` UserDefinedCaptureProtocol:GenerateFilename ``

Создать имя файла для текущего кадра

Результат — `` FString ``.

Категория — Capture.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFrameMetrics `` | `` FFrameMetrics `` | out, reference, const | — |

`` /Script/MovieSceneCapture.UserDefinedCaptureProtocol:GenerateFilename ``

## `` UserDefinedCaptureProtocol:GetCurrentFrameMetrics ``

Выполнить доступ к показателям текущего кадра этого протокола

Результат — `` FFrameMetrics ``.

Категория — Capture.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieSceneCapture.UserDefinedCaptureProtocol:GetCurrentFrameMetrics ``

## `` UserDefinedCaptureProtocol:OnBeginFinalize ``

Вызывается, если протокол в ближайшее время будет закрыт — не должен записывать новые кадры

Результат — `` void ``.

Категория — Capture.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

`` /Script/MovieSceneCapture.UserDefinedCaptureProtocol:OnBeginFinalize ``

## `` UserDefinedCaptureProtocol:OnCanFinalize ``

Вызывается, чтобы проверить, завершил ли этот протокол какие-либо задачи в состоянии ожидания и можно ли теперь его закрыть

Результат — `` bool ``.

Категория — Capture.

Флаги — RequiredAPI, Native, Event, Protected, BlueprintEvent, Const.

`` /Script/MovieSceneCapture.UserDefinedCaptureProtocol:OnCanFinalize ``

## `` UserDefinedCaptureProtocol:OnCaptureFrame ``

Вызывается, если этот протокол должен записать текущий кадр

Результат — `` void ``.

Категория — Capture.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

`` /Script/MovieSceneCapture.UserDefinedCaptureProtocol:OnCaptureFrame ``

## `` UserDefinedCaptureProtocol:OnFinalize ``

Вызвано для завершения составления этого протокола

Результат — `` void ``.

Категория — Capture.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

`` /Script/MovieSceneCapture.UserDefinedCaptureProtocol:OnFinalize ``

## `` UserDefinedCaptureProtocol:OnPauseCapture ``

Вызывается, если этот протокол должен временно остановить запись кадров

Результат — `` void ``.

Категория — Capture.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

`` /Script/MovieSceneCapture.UserDefinedCaptureProtocol:OnPauseCapture ``

## `` UserDefinedCaptureProtocol:OnPixelsReceived ``

Вызывается при получении пикселей для указанного названия потока

Результат — `` void ``.

Категория — Capture.

Флаги — RequiredAPI, Event, Protected, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pixels `` | `` FCapturedPixels `` | out, reference, const | — |
| `` ID `` | `` FCapturedPixelsID `` | out, reference, const | — |
| `` FrameMetrics `` | `` FFrameMetrics `` | — | — |

`` /Script/MovieSceneCapture.UserDefinedCaptureProtocol:OnPixelsReceived ``

## `` UserDefinedCaptureProtocol:OnPreTick ``

Вызывается до выполнения такта самого процесса захвата, до момента настройки каждого кадра для захвата
Полезно для настройки какого-либо предварительного кадра или сброса состояния предыдущего кадра

Результат — `` void ``.

Категория — Capture.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

`` /Script/MovieSceneCapture.UserDefinedCaptureProtocol:OnPreTick ``

## `` UserDefinedCaptureProtocol:OnSetup ``

Вызывается однократно в начале процесса записи, но до появления каких-либо подготовительных кадров.
@return Возвращает значение "true", если протокол установлен успешно, в противном случае "false"

Результат — `` bool ``.

Категория — Capture.

Флаги — RequiredAPI, Native, Event, Protected, BlueprintEvent.

`` /Script/MovieSceneCapture.UserDefinedCaptureProtocol:OnSetup ``

## `` UserDefinedCaptureProtocol:OnStartCapture ``

Вызывается, если этот протокол должен начать запись кадров

Результат — `` void ``.

Категория — Capture.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

`` /Script/MovieSceneCapture.UserDefinedCaptureProtocol:OnStartCapture ``

## `` UserDefinedCaptureProtocol:OnTick ``

Вызывается после завершения такта захвата, захват настраивается после кадра, но до завершения такта большинства акторов

Результат — `` void ``.

Категория — Capture.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

`` /Script/MovieSceneCapture.UserDefinedCaptureProtocol:OnTick ``

## `` UserDefinedCaptureProtocol:OnWarmUp ``

Вызывается при подготовке процесса записи. Протоколы могут переходить из инициализированного состояния или состояния записи в подготовительное состояние

Результат — `` void ``.

Категория — Capture.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

`` /Script/MovieSceneCapture.UserDefinedCaptureProtocol:OnWarmUp ``

## `` UserDefinedCaptureProtocol:ResolveBuffer ``

Перерассчитать указанный буфер и передать его напрямую указанному обработчику по готовности (не переходит к каким-либо привязанным потокам)

@param Buffer          Желательный буфер для сохранения
@param BufferID        Идентификатор этого буфера, который передаётся обработчику пикселей (например, название прохода композиции).

Результат — `` void ``.

Категория — Capture.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Buffer `` | `` UTexture* `` | — | — |
| `` BufferID `` | `` FCapturedPixelsID `` | out, reference, const | — |

`` /Script/MovieSceneCapture.UserDefinedCaptureProtocol:ResolveBuffer ``

## `` UserDefinedCaptureProtocol:StartCapturingFinalPixels ``

Дать указание этому протоколу приступить к захвату финальных пикселей LDR (включая виджеты Slate и записи)

@param StreamID        Идентификатор, используемый для буфера финальных пикселей

Результат — `` void ``.

Категория — Capture.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StreamID `` | `` FCapturedPixelsID `` | out, reference, const | — |

`` /Script/MovieSceneCapture.UserDefinedCaptureProtocol:StartCapturingFinalPixels ``

## `` UserDefinedCaptureProtocol:StopCapturingFinalPixels ``

Дать задание этому протоколу перестать регистрировать финальные пиксели LDR

Результат — `` void ``.

Категория — Capture.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MovieSceneCapture.UserDefinedCaptureProtocol:StopCapturingFinalPixels ``

## `` UserDefinedImageCaptureProtocol:GenerateFilenameForBuffer ``

Сгенерировать имя файла для указанного буфера, используя средство форматирования имён файлов этого протокола

@param Buffer          Необходимый буфер, для которого создаётся имя файла
@param StreamID        Идентификатор потока для этого буфера (например, название прохода композиции)
@return Полное название файла

Результат — `` FString ``.

Категория — Capture.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Buffer `` | `` UTexture* `` | — | — |
| `` StreamID `` | `` FCapturedPixelsID `` | out, reference, const | — |

`` /Script/MovieSceneCapture.UserDefinedImageCaptureProtocol:GenerateFilenameForBuffer ``

## `` UserDefinedImageCaptureProtocol:GenerateFilenameForCurrentFrame ``

Создать имя файла для текущего кадра, используя средство форматирования имён файлов этого протокола

@return Полное имя файла для текущего номера кадра

Результат — `` FString ``.

Категория — Capture.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MovieSceneCapture.UserDefinedImageCaptureProtocol:GenerateFilenameForCurrentFrame ``

## `` UserDefinedImageCaptureProtocol:WriteImageToDisk ``

Создать имя файла для текущего кадра, используя средство форматирования имён файлов этого протокола

@return Полное имя файла для текущего номера кадра

Результат — `` void ``.

Категория — Capture.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PixelData `` | `` FCapturedPixels `` | out, reference, const | — |
| `` StreamID `` | `` FCapturedPixelsID `` | out, reference, const | — |
| `` FrameMetrics `` | `` FFrameMetrics `` | out, reference, const | — |
| `` bCopyImageData `` | `` bool `` | — | `` false `` |

`` /Script/MovieSceneCapture.UserDefinedImageCaptureProtocol:WriteImageToDisk ``

