# MediaPlate

[Все модули](README.md)

## `` MediaPlate:IsHoldoutCompositeEnabled ``

Получить состояние выборочной композиции.

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaPlate.MediaPlate:IsHoldoutCompositeEnabled ``

## `` MediaPlate:SetHoldoutCompositeEnabled ``

Задать состояние выборочной композиции.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInEnabled `` | `` bool `` | — | — |

`` /Script/MediaPlate.MediaPlate:SetHoldoutCompositeEnabled ``

## `` MediaPlateComponent:Close ``

Выполнить вызов для закрытия медиа.

Результат — `` void ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MediaPlate.MediaPlateComponent:Close ``

## `` MediaPlateComponent:GetIsAspectRatioAuto ``

Получает информацию о том, включено ли автоматическое соотношение сторон.

Результат — `` bool ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaPlate.MediaPlateComponent:GetIsAspectRatioAuto ``

## `` MediaPlateComponent:GetLetterboxAspectRatio ``

Выполнить вызов, чтобы получить соотношение сторон экрана.

Результат — `` float ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/MediaPlate.MediaPlateComponent:GetLetterboxAspectRatio ``

## `` MediaPlateComponent:GetLoop ``

Выполнить вызов, чтобы узнать, требуется или нет зацикливание.

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/MediaPlate.MediaPlateComponent:GetLoop ``

## `` MediaPlateComponent:GetMediaPlayer ``

Выполнить вызов, чтобы получить медиаплеер.

Результат — `` UMediaPlayer* ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MediaPlate.MediaPlateComponent:GetMediaPlayer ``

## `` MediaPlateComponent:GetMediaPlaylist ``

Получить текущий активный медиаплейлист.

Результат — `` UMediaPlaylist* ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaPlate.MediaPlateComponent:GetMediaPlaylist ``

## `` MediaPlateComponent:GetMediaTexture ``

Выполнить вызов, чтобы получить медиатекстуру.

Результат — `` UMediaTexture* ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | — | `` 0 `` |

`` /Script/MediaPlate.MediaPlateComponent:GetMediaTexture ``

## `` MediaPlateComponent:GetMeshRange ``

Возвращает размер дуги в градусах, используемый для расчётов видимых MIP-текстур и плиток, специфических для сферы.

Результат — `` FVector2D ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaPlate.MediaPlateComponent:GetMeshRange ``

## `` MediaPlateComponent:GetSelectedMediaSource ``

Получить текущий активный источник медиа.

Результат — `` UMediaSource* ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaPlate.MediaPlateComponent:GetSelectedMediaSource ``

## `` MediaPlateComponent:IsEventStateChangeAllowed ``

Указывает, разрешён ли в данный момент переход в указанное состояние события (открытие, воспроизведение и т. д.)
на серверной стороне.
@param InRequestEventState Состояние события, на которое запрошен переход (открытие, воспроизведение и т. д.)
@return Возвращает true, если переход разрешён; в противном случае — false.

Результат — `` bool ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRequestEventState `` | `` EMediaPlateEventState `` | — | — |

`` /Script/MediaPlate.MediaPlateComponent:IsEventStateChangeAllowed ``

## `` MediaPlateComponent:IsMediaPlatePlaying ``

Выполнить вызов, чтобы узнать, воспроизводится ли проектор медиа.

Результат — `` bool ``.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaPlate.MediaPlateComponent:IsMediaPlatePlaying ``

## `` MediaPlateComponent:Next ``

Воспроизвести следующий элемент в плейлисте.

возвращает      true, если что-либо воспроизводилось.

Результат — `` bool ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MediaPlate.MediaPlateComponent:Next ``

## `` MediaPlateComponent:OnMediaEnd ``

Вызывается медиаплеером при завершении видео.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Private.

`` /Script/MediaPlate.MediaPlateComponent:OnMediaEnd ``

## `` MediaPlateComponent:OnMediaOpened ``

Вызывается медиаплеером при открытии медиафайла.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Private.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DeviceUrl `` | `` FString `` | — | — |

`` /Script/MediaPlate.MediaPlateComponent:OnMediaOpened ``

## `` MediaPlateComponent:OnMediaResumed ``

Вызывается с помощью Media Player при возобновлении воспроизведения видео.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Private.

`` /Script/MediaPlate.MediaPlateComponent:OnMediaResumed ``

## `` MediaPlateComponent:OnMediaSuspended ``

Вызывается с помощью Media Player при приостановке воспроизведения видео на паузу.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Private.

`` /Script/MediaPlate.MediaPlateComponent:OnMediaSuspended ``

## `` MediaPlateComponent:Open ``

Выполнить вызов для открытия медиа.

Результат — `` void ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MediaPlate.MediaPlateComponent:Open ``

## `` MediaPlateComponent:OpenLatent ``

Открыть медиа с задержкой.

@param InTimeout Время ожидания в секундах
@param bInWaitForTexture Ожидание, пока текстура медиа отрисует образец.
@param bOutSuccess Медиа успешно открыто.

Результат — `` void ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWorldContextObject `` | `` UObject* `` | const | — |
| `` InLatentInfo `` | `` FLatentActionInfo `` | — | — |
| `` InTimeout `` | `` float `` | — | — |
| `` bInWaitForTexture `` | `` bool `` | — | — |
| `` bOutSuccess `` | `` bool `` | out | — |

`` /Script/MediaPlate.MediaPlateComponent:OpenLatent ``

## `` MediaPlateComponent:Pause ``

Вызывается, чтобы приостановить воспроизведение.
Функцию воспроизведения (Play) можно вызвать для возобновления воспроизведения.

Результат — `` void ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MediaPlate.MediaPlateComponent:Pause ``

## `` MediaPlateComponent:Play ``

Вызывает это, чтобы начать воспроизведение со скоростью 1,0 (вперёд с нормальной скоростью)
Перед этим необходимо вызвать функцию открытия (Open).

Результат — `` void ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MediaPlate.MediaPlateComponent:Play ``

## `` MediaPlateComponent:PlayReverse ``

Вызвать эту функцию, чтобы начать воспроизведение со скоростью –1,0 (в обратном направлении с нормальной скоростью)
Перед этим необходимо вызвать функцию открытия (Open).

Результат — `` void ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MediaPlate.MediaPlateComponent:PlayReverse ``

## `` MediaPlateComponent:Previous ``

Воспроизвести предыдущий элемент в плейлисте.

возвращает      true, если что-либо воспроизводилось.

Результат — `` bool ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MediaPlate.MediaPlateComponent:Previous ``

## `` MediaPlateComponent:Rewind ``

Перематывает медиа к началу.

То же самое, что перейти к нулевому времени.

@return                              True при обратной перемотке, в противном случае false.

Результат — `` bool ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MediaPlate.MediaPlateComponent:Rewind ``

## `` MediaPlateComponent:Seek ``

Вызывается, чтобы перейти к указанному времени воспроизведения.

@param Time                  Время для перехода.
@return                              При успехе возвращает true, в противном случае false.

Результат — `` bool ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Time `` | `` FTimespan `` | out, reference, const | — |

`` /Script/MediaPlate.MediaPlateComponent:Seek ``

## `` MediaPlateComponent:SelectExternalMedia ``

@brief Выбрать внешний медиафайл (не являющийся ресурсом UE), который необходимо открыть.
@param InFilePath Путь к медиафайлу, не являющийся путём UFS (абсолютный или относительный путь к исполняемому файлу).

Результат — `` void ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFilePath `` | `` FString `` | — | — |

`` /Script/MediaPlate.MediaPlateComponent:SelectExternalMedia ``

## `` MediaPlateComponent:SelectMediaPlaylistAsset ``

@brief Выбрать ресурс плейлиста медиафайлов, который необходимо открыть.
@param InMediaPlaylist Ресурс плейлиста медиафайлов, который необходимо открыть.

Результат — `` void ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMediaPlaylist `` | `` UMediaPlaylist* `` | const | — |

`` /Script/MediaPlate.MediaPlateComponent:SelectMediaPlaylistAsset ``

## `` MediaPlateComponent:SelectMediaSourceAsset ``

@brief Выбрать ресурс источника медиафайлов, который необходимо открыть.
@param InMediaSource Ресурс источника медиафайлов, который необходимо открыть.

Результат — `` void ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMediaSource `` | `` UMediaSource* `` | const | — |

`` /Script/MediaPlate.MediaPlateComponent:SelectMediaSourceAsset ``

## `` MediaPlateComponent:SetEnableAudio ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInEnableAudio `` | `` bool `` | — | — |

`` /Script/MediaPlate.MediaPlateComponent:SetEnableAudio ``

## `` MediaPlateComponent:SetIsAspectRatioAuto ``

Определяет, включено ли автоматическое соотношение сторон.

Результат — `` void ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInIsAspectRatioAuto `` | `` bool `` | — | — |

`` /Script/MediaPlate.MediaPlateComponent:SetIsAspectRatioAuto ``

## `` MediaPlateComponent:SetLetterboxAspectRatio ``

Выполнить вызов, чтобы задать соотношение сторон экрана.

Результат — `` void ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AspectRatio `` | `` float `` | — | — |

`` /Script/MediaPlate.MediaPlateComponent:SetLetterboxAspectRatio ``

## `` MediaPlateComponent:SetLoop ``

Вызывается, чтобы включить/отключить зацикливание.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInLoop `` | `` bool `` | — | — |

`` /Script/MediaPlate.MediaPlateComponent:SetLoop ``

## `` MediaPlateComponent:SetMeshRange ``

Устанавливает размер дуги в градусах, используемый для расчётов видимых MIP-текстур и плиток, специфических для сферы.

Результат — `` void ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMeshRange `` | `` FVector2D `` | — | — |

`` /Script/MediaPlate.MediaPlateComponent:SetMeshRange ``

## `` MediaPlateComponent:SetPlayOnlyWhenVisible ``

Вызывается, чтобы установить значение bPlayOnlyWhenVisible.

Результат — `` void ``.

Категория — Media|MediaPlateComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInPlayOnlyWhenVisible `` | `` bool `` | — | — |

`` /Script/MediaPlate.MediaPlateComponent:SetPlayOnlyWhenVisible ``

