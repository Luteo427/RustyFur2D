# MediaAssets

[Все модули](README.md)

## `` FileMediaSource:SetFilePath ``

Задать путь к медиафайлу, представляемому этим источником.

Автоматически конвертирует полные пути к источникам медиа, находящимся в каталоге
/Content/Movies движка или проекта, в относительные пути.

@param Path Путь для установки.
@see См. FilePath, GetFilePath

Результат — `` void ``.

Категория — Media|FileMediaSource.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Path `` | `` FString `` | — | — |

`` /Script/MediaAssets.FileMediaSource:SetFilePath ``

## `` MediaBlueprintFunctionLibrary:EnumerateAudioCaptureDevices ``

Создать перечисление доступных устройств записи звука.

Чтобы отфильтровать определённое подмножество устройств, необходимо использовать узел MakeBitmask
с EMediaAudioCaptureDeviceFilter как Bitmask Enum.

@param OutDevices Будет содержать доступные устройства захвата.
@param Filter Возвращаемые типы устройств захвата (–1 = все).

Результат — `` void ``.

Категория — Media|Capture.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutDevices `` | `` TArray<FMediaCaptureDevice> `` | out | — |
| `` Filter `` | `` int32 `` | — | `` -1 `` |

`` /Script/MediaAssets.MediaBlueprintFunctionLibrary:EnumerateAudioCaptureDevices ``

## `` MediaBlueprintFunctionLibrary:EnumerateVideoCaptureDevices ``

Создать перечисление доступных устройств записи звука.

Чтобы отфильтровать определённое подмножество устройств, необходимо использовать узел MakeBitmask
с EMediaVideoCaptureDeviceFilter как Bitmask Enum.

@param OutDevices Будет содержать доступные устройства захвата.
@param Filter Возвращаемые типы устройств захвата (–1 = все).

Результат — `` void ``.

Категория — Media|Capture.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutDevices `` | `` TArray<FMediaCaptureDevice> `` | out | — |
| `` Filter `` | `` int32 `` | — | `` -1 `` |

`` /Script/MediaAssets.MediaBlueprintFunctionLibrary:EnumerateVideoCaptureDevices ``

## `` MediaBlueprintFunctionLibrary:EnumerateWebcamCaptureDevices ``

Создать перечисление доступных устройств записи звука.

Чтобы отфильтровать определённое подмножество устройств, необходимо использовать узел MakeBitmask
с EMediaWebcamCaptureDeviceFilter как Bitmask Enum.

@param OutDevices Будет содержать доступные устройства захвата.
@param Filter Возвращаемые типы устройств захвата (–1 = все).

Результат — `` void ``.

Категория — Media|Capture.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutDevices `` | `` TArray<FMediaCaptureDevice> `` | out | — |
| `` Filter `` | `` int32 `` | — | `` -1 `` |

`` /Script/MediaAssets.MediaBlueprintFunctionLibrary:EnumerateWebcamCaptureDevices ``

## `` MediaComponent:GetMediaPlayer ``

Получить медиаплеер, которым владеет этот компонент

Результат — `` UMediaPlayer* ``.

Категория — Media.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaComponent:GetMediaPlayer ``

## `` MediaComponent:GetMediaTexture ``

Получить текстуру медиа, которой владеет этот компонент, с привязкой к его медиаплееру.

Результат — `` UMediaTexture* ``.

Категория — Media.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaComponent:GetMediaTexture ``

## `` MediaPlayer:CanPause ``

Проверяет, можно или нет прямо сейчас приостановить воспроизведение медиа.

Воспроизведение можно приостановить, если для медиаданных поддерживается пауза и они воспроизводятся в данный момент.


@return True, если воспроизведение можно приостановить, в противном случае false.@see CanPlay, Pause

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:CanPause ``

## `` MediaPlayer:CanPlaySource ``

Проверяет, может ли указанный источник медиа воспроизводиться в этом плеере.

Если для этого плеера задано требуемое имя, то функция проверяет только то,
может ли этот конкретный тип плеера воспроизводить указанный источник.

@param MediaSource Проверяемый источник медиа.
@return True, если источник медиа можно открыть, в противном случае false.
@see CanPlayUrl, SetDesiredPlayerName

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MediaSource `` | `` UMediaSource* `` | — | — |

`` /Script/MediaAssets.MediaPlayer:CanPlaySource ``

## `` MediaPlayer:CanPlayUrl ``

Проверяет, может ли указанный URL-адрес воспроизводиться в этом плеере.

Если для этого плеера задано требуемое имя, то функция проверяет только то,
может ли этот конкретный тип плеера воспроизводить указанный URL-адрес.

@param Url Проверяемый URL-адрес.
@see CanPlaySource, SetDesiredPlayerName

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Url `` | `` FString `` | — | — |

`` /Script/MediaAssets.MediaPlayer:CanPlayUrl ``

## `` MediaPlayer:Close ``

Закрыть текущие открытые медиаданные (если они есть).

@see OnMediaClosed, OpenPlaylist, OpenPlaylistIndex, OpenSource, OpenUrl, Pause, Play

Результат — `` void ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MediaAssets.MediaPlayer:Close ``

## `` MediaPlayer:GetAudioTrackChannels ``

Получить количество каналов в указанной звуковой дорожке.

@param TrackIndex Индекс звуковой дорожки или INDEX_NONE для выбранной дорожки.
@param FormatIndex Индекс формата дорожки или INDEX_NONE для выбранной дорожки.
@return Количество каналов.
@see GetAudioTrackSampleRate, GetAudioTrackType

Результат — `` int32 ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TrackIndex `` | `` int32 `` | — | — |
| `` FormatIndex `` | `` int32 `` | — | — |

`` /Script/MediaAssets.MediaPlayer:GetAudioTrackChannels ``

## `` MediaPlayer:GetAudioTrackSampleRate ``

Получить частоту дискретизации указанной звуковой дорожки.

@param TrackIndex Индекс звуковой дорожки или INDEX_NONE для выбранной дорожки.
@param FormatIndex Индекс формата дорожки или INDEX_NONE для выбранной дорожки.
@return Кол-во образцов в секунду.
@see GetAudioTrackChannels, GetAudioTrackType

Результат — `` int32 ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TrackIndex `` | `` int32 `` | — | — |
| `` FormatIndex `` | `` int32 `` | — | — |

`` /Script/MediaAssets.MediaPlayer:GetAudioTrackSampleRate ``

## `` MediaPlayer:GetAudioTrackType ``

Получить тип формата указанной звуковой дорожки.

@param TrackIndex Индекс дорожки или INDEX_NONE для выбранной дорожки.
@param FormatIndex Индекс формата дорожки или INDEX_NONE для выбранной дорожки.
@return Строка типа аудиоформата.
@see GetAudioTrackSampleRate, GetAudioTrackSampleRate

Результат — `` FString ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TrackIndex `` | `` int32 `` | — | — |
| `` FormatIndex `` | `` int32 `` | — | — |

`` /Script/MediaAssets.MediaPlayer:GetAudioTrackType ``

## `` MediaPlayer:GetDesiredPlayerName ``

Получить название текущего требуемого исходного проигрывателя.

@return Возвращает название требуемого проигрывателя, либо NAME_None, если не установлен.
@see См. SetDesiredPlayerName

Результат — `` FName ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:GetDesiredPlayerName ``

## `` MediaPlayer:GetDisplayTime ``

Получить текущее время воспроизведения медиа в качестве подходящего для отображения.

@return Время воспроизведения
@see GetDuration, Seek

Результат — `` FTimespan ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:GetDisplayTime ``

## `` MediaPlayer:GetDisplayTimeStamp ``

Получить текущую временную метку воспроизведения медиа в качестве подходящей для отображения.

@return Временная метка воспроизведения
@see GetDuration, Seek

Результат — `` UMediaTimeStampInfo* ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:GetDisplayTimeStamp ``

## `` MediaPlayer:GetDuration ``

Получить длительность медиа.

@return Интервал времени, представляющий длительность.
@see GetTime, Seek

Результат — `` FTimespan ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:GetDuration ``

## `` MediaPlayer:GetHorizontalFieldOfView ``

Получить текущее горизонтальное поле зрения (только для видео в формате виртуальной реальности).

@return Горизонтальное поле зрения (в градусах Эйлера).
@see GetVerticalFieldOfView, GetViewRotation, SetHorizontalFieldOfView

Результат — `` float ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:GetHorizontalFieldOfView ``

## `` MediaPlayer:GetMediaMetadataItems ``

Это версия GetMediaMetadata, доступная для схемы.
@return Возвращает карту с массивами записей FMediaMetaDataItem, описывающих любые метаданные, обнаруживаемые в текущем потоке
@note Слушать EMediaEvent::MetadataChanged для обнаружения обновлений этих данных

Результат — `` TMap<FString,FMediaMetadataItemsBPT> ``.

Категория — Media|Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:GetMediaMetadataItems ``

## `` MediaPlayer:GetMediaName ``

Получить удобочитаемое название загруженных в данный момент медиафайлов.

@return Название источника медиа или пустой текст, если медиафайл не открыт
@see GetPlayerName, GetUrl

Результат — `` FText ``.

Категория — Media|MediaPlayer.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:GetMediaName ``

## `` MediaPlayer:GetNumTrackFormats ``

Получить количество форматов указанной дорожки.

@param TrackType Тип дорожек в медиа.
@param TrackIndex Индекс дорожки.
@return Количество форматов.
@see GetNumTracks, GetSelectedTrack, SelectTrack

Результат — `` int32 ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TrackType `` | `` EMediaPlayerTrack `` | — | — |
| `` TrackIndex `` | `` int32 `` | — | — |

`` /Script/MediaAssets.MediaPlayer:GetNumTrackFormats ``

## `` MediaPlayer:GetNumTracks ``

Получить количество дорожек указанного типа.

@param TrackType Тип дорожек в медиа.
@return Возвращает количество дорожек.
@see См. GetNumTrackFormats, GetSelectedTrack, SelectTrack

Результат — `` int32 ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TrackType `` | `` EMediaPlayerTrack `` | — | — |

`` /Script/MediaAssets.MediaPlayer:GetNumTracks ``

## `` MediaPlayer:GetPlaybackTimeRange ``

Доступная схеме версия GetPlaybackTimeRange.
Возвращает диапазон, сокращённый до доступного для схемы интервала чисел с плавающей запятой.
Его не следует использовать при трансляции, поскольку 32-битные числа с плавающей запятой не могут хранить внешнее время с достаточной точностью.

Результат — `` FFloatInterval ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRangeToGet `` | `` EMediaTimeRangeBPType `` | — | — |

`` /Script/MediaAssets.MediaPlayer:GetPlaybackTimeRange ``

## `` MediaPlayer:GetPlayerName ``

Получить название текущего исходного проигрывателя.

@return Возвращает название проигрывателя, либо NAME_None, если проигрыватель недоступен.
@see См. GetMediaName

Результат — `` FName ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:GetPlayerName ``

## `` MediaPlayer:GetPlaylist ``

Получить текущий список воспроизведения.

В Media Player всегда имеется действительный список воспроизведения. В коде C++ можно использовать
GetPlaylistRef, чтобы получить ссылку вместо указателя на него.

@return Список воспроизведения.
@see GetPlaylistIndex, GetPlaylistRef

Результат — `` UMediaPlaylist* ``.

Категория — Media|MediaPlayer.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:GetPlaylist ``

## `` MediaPlayer:GetPlaylistIndex ``

Получить индекс текущего списка воспроизведения.

@return Индекс списка воспроизведения.
@see GetPlaylist

Результат — `` int32 ``.

Категория — Media|MediaPlayer.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:GetPlaylistIndex ``

## `` MediaPlayer:GetRate ``

Получить текущую скорость воспроизведения медиа.

@return Скорость воспроизведения.
@see SetRate, SupportsRate

Результат — `` float ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:GetRate ``

## `` MediaPlayer:GetSelectedTrack ``

Получить индекс выбранной в данный момент дорожки указанного типа.

@param TrackType Получаемый тип дорожки.
@return Возвращает индекс выбранной дорожки, или INDEX_NONE при отсутствии активных дорожек.
@see См. GetNumTracks, GetTrackFormat, SelectTrack

Результат — `` int32 ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TrackType `` | `` EMediaPlayerTrack `` | — | — |

`` /Script/MediaAssets.MediaPlayer:GetSelectedTrack ``

## `` MediaPlayer:GetSupportedRates ``

Получить поддерживаемые скорости воспроизведения.

@param Unthinned Скорости указываются для фильтрованного воспроизведения или нет.
@param OutRates Будет содержать диапазоны поддерживаемых скоростей.
@see SetRate, SupportsRate

Результат — `` void ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutRates `` | `` TArray<FFloatRange> `` | out | — |
| `` Unthinned `` | `` bool `` | — | — |

`` /Script/MediaAssets.MediaPlayer:GetSupportedRates ``

## `` MediaPlayer:GetTime ``

Получить текущее время воспроизведения медиа.

@return Время воспроизведения.
@see GetDuration, Seek

Результат — `` FTimespan ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:GetTime ``

## `` MediaPlayer:GetTimeDelay ``

Задержка времени плеера.

@return Задержка, добавленная ко времени плеера, которое используется для ручной синхронизации нескольких источников.
@see SetTimeDelay

Результат — `` FTimespan ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:GetTimeDelay ``

## `` MediaPlayer:GetTimeStamp ``

Получить текущую временную метку воспроизведения медиа.

@return Временная метка воспроизведения.
@see GetDuration, Seek

Результат — `` UMediaTimeStampInfo* ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:GetTimeStamp ``

## `` MediaPlayer:GetTrackDisplayName ``

Получить удобочитаемое название указанной дорожки.

@param TrackType Тип дорожки.
@param TrackIndex Индекс дорожки или INDEX_NONE для выбранной дорожки.
@return Отображаемое название.
@see GetNumTracks, GetTrackLanguage

Результат — `` FText ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TrackType `` | `` EMediaPlayerTrack `` | — | — |
| `` TrackIndex `` | `` int32 `` | — | — |

`` /Script/MediaAssets.MediaPlayer:GetTrackDisplayName ``

## `` MediaPlayer:GetTrackFormat ``

Получить индекс активного формата для указанного типа дорожки.

@param TrackType Тип дорожки.
@param TrackIndex Индекс дорожки или INDEX_NONE для выбранной дорожки.
@return Возвращает индекс выбранного формата.
@see См. GetNumTrackFormats, GetSelectedTrack, SetTrackFormat

Результат — `` int32 ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TrackType `` | `` EMediaPlayerTrack `` | — | — |
| `` TrackIndex `` | `` int32 `` | — | — |

`` /Script/MediaAssets.MediaPlayer:GetTrackFormat ``

## `` MediaPlayer:GetTrackLanguage ``

Получить тег языка для указанной дорожки.

@param TrackType Тип дорожки.
@param TrackIndex Индекс дорожки или INDEX_NONE для выбранной дорожки.
@return Тег языка, например, "en-US" для английского или "und", если язык не определён.
@see GetNumTracks, GetTrackDisplayName

Результат — `` FString ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TrackType `` | `` EMediaPlayerTrack `` | — | — |
| `` TrackIndex `` | `` int32 `` | — | — |

`` /Script/MediaAssets.MediaPlayer:GetTrackLanguage ``

## `` MediaPlayer:GetUrl ``

Получить URL-адрес загруженных в данный момент медиафайлов, если таковые имеются.

@return URL-адрес медиа или пустая строка, если медиафайлы не загружены.
@see OpenUrl

Результат — `` FString ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:GetUrl ``

## `` MediaPlayer:GetVerticalFieldOfView ``

Получить текущее вертикальное поле зрения (только для видео в формате виртуальной реальности).

@return Вертикальное поле зрения (в градусах Эйлера) или 0,0, если недоступно.
@see GetHorizontalFieldOfView, GetViewRotation, SetVerticalFieldOfView

Результат — `` float ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:GetVerticalFieldOfView ``

## `` MediaPlayer:GetVideoTrackAspectRatio ``

Получить соотношение сторон для указанной дорожки видео.

@param TrackIndex Индекс дорожки видео или INDEX_NONE для выбранной дорожки.
@param FormatIndex Индекс формата дорожки или INDEX_NONE для выбранной дорожки.
@return Возвращает соотношение сторон.
@see См. GetVideoTrackDimensions, GetVideoTrackFrameRate, GetVideoTrackFrameRates, GetVideoTrackType

Результат — `` float ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TrackIndex `` | `` int32 `` | — | — |
| `` FormatIndex `` | `` int32 `` | — | — |

`` /Script/MediaAssets.MediaPlayer:GetVideoTrackAspectRatio ``

## `` MediaPlayer:GetVideoTrackDimensions ``

Получить текущие размеры указанной дорожки видео.

@param TrackIndex Индекс дорожки или INDEX_NONE для выбранной дорожки.
@param FormatIndex Индекс формата дорожки или INDEX_NONE для выбранной дорожки.
@return Возвращает размеры видео (в пикселях).
@see См. GetVideoTrackAspectRatio, GetVideoTrackFrameRate, GetVideoTrackFrameRates, GetVideoTrackType

Результат — `` FIntPoint ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TrackIndex `` | `` int32 `` | — | — |
| `` FormatIndex `` | `` int32 `` | — | — |

`` /Script/MediaAssets.MediaPlayer:GetVideoTrackDimensions ``

## `` MediaPlayer:GetVideoTrackFrameRate ``

Получить частоту кадров для указанной дорожки видео.

@param TrackIndex Индекс дорожки или INDEX_NONE для выбранной дорожки.
@param FormatIndex Индекс формата дорожки или INDEX_NONE для выбранной дорожки.
@return Возвращает частоту кадров (в кадрах в секунду).
@see См. GetVideoTrackAspectRatio, GetVideoTrackDimensions, GetVideoTrackFrameRates, GetVideoTrackType, SetVideoTrackFrameRate

Результат — `` float ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TrackIndex `` | `` int32 `` | — | — |
| `` FormatIndex `` | `` int32 `` | — | — |

`` /Script/MediaAssets.MediaPlayer:GetVideoTrackFrameRate ``

## `` MediaPlayer:GetVideoTrackFrameRates ``

Получить поддерживаемый диапазон значений частоты кадров для указанной дорожки видео.

@param TrackIndex Индекс дорожки или INDEX_NONE для выбранной дорожки.
@param FormatIndex Индекс формата дорожки или INDEX_NONE для выбранной дорожки.
@return Возвращает диапазон частоты кадров (в кадрах в секунду).
@see См. GetVideoTrackAspectRatio, GetVideoTrackDimensions, GetVideoTrackFrameRate, GetVideoTrackType

Результат — `` FFloatRange ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TrackIndex `` | `` int32 `` | — | — |
| `` FormatIndex `` | `` int32 `` | — | — |

`` /Script/MediaAssets.MediaPlayer:GetVideoTrackFrameRates ``

## `` MediaPlayer:GetVideoTrackType ``

Получить тип формата указанной дорожки видео.

@param TrackIndex Индекс дорожки или INDEX_NONE для выбранной дорожки.
@param FormatIndex Индекс формата дорожки или INDEX_NONE для выбранной дорожки.
@return Возвращает строку типа формата видео.
@see См. GetVideoTrackAspectRatio, GetVideoTrackDimensions, GetVideoTrackFrameRate, GetVideoTrackFrameRates

Результат — `` FString ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TrackIndex `` | `` int32 `` | — | — |
| `` FormatIndex `` | `` int32 `` | — | — |

`` /Script/MediaAssets.MediaPlayer:GetVideoTrackType ``

## `` MediaPlayer:GetViewRotation ``

Получить текущий поворот вида (только для видео в формате виртуальной реальности).

@return Поворот вида или нулевой вращатель.
@see GetHorizontalFieldOfView, GetVerticalFieldOfView, SetViewRotation

Результат — `` FRotator ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:GetViewRotation ``

## `` MediaPlayer:HasError ``

Проверяет, находится ли плеер в состоянии ошибки.

Когда плеер находится в состоянии ошибки, дальнейшие операции невозможны.
Прежде чем плеер можно будет использовать снова, текущий источник медиа должен быть закрыт,
а новый — открыт. Ошибки обычно связаны с повреждёнными
медиафайлами или прерванными подключениями к сети.

@see IsReady

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:HasError ``

## `` MediaPlayer:IsBuffering ``

Проверяет, выполняется ли буферизация данных при воспроизведении.

@return True при зацикливании, в противном случае false.
@see IsConnecting, IsLooping, IsPaused, IsPlaying, IsPreparing, IsReady

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:IsBuffering ``

## `` MediaPlayer:IsClosed ``

Закрыт или нет в данный момент медиафайл.

@return "true", если медиафайл закрыт, в противном случае "false".

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:IsClosed ``

## `` MediaPlayer:IsConnecting ``

Проверяет, подключён ли плеер в данный момент к источнику медиа.

@return True, если подключён, в противном случае false.
@see IsBuffering, IsLooping, IsPaused, IsPlaying, IsPreparing, IsReady

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:IsConnecting ``

## `` MediaPlayer:IsLooping ``

Проверяет, зациклено ли воспроизведение.

@return True при зацикливании, в противном случае false.
@see IsBuffering, IsConnecting, IsPaused, IsPlaying, IsPreparing, IsReady, SetLooping

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:IsLooping ``

## `` MediaPlayer:IsPaused ``

Проверяет, приостановлено ли воспроизведение в данный момент.

@return True, если воспроизведение приостановлено, в противном случае false.
@see CanPause, IsBuffering, IsConnecting, IsLooping, IsPaused, IsPlaying, IsPreparing, IsReady, Pause

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:IsPaused ``

## `` MediaPlayer:IsPlaying ``

Проверяет, запущено ли воспроизведение.

@return True, если воспроизведение запущено, в противном случае false.
@see CanPlay, IsBuffering, IsConnecting, IsLooping, IsPaused, IsPlaying, IsPreparing, IsReady, Play

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:IsPlaying ``

## `` MediaPlayer:IsPreparing ``

Проверяет, открывается или буферизуется медиа в данный момент.

@return True, если воспроизведение подготавливается, в противном случае false.
@see CanPlay, IsBuffering, IsConnecting, IsLooping, IsPaused, IsPlaying, IsReady, Play

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:IsPreparing ``

## `` MediaPlayer:IsReady ``

Проверяет, готовы ли медиаданные для воспроизведения.

Плеер готов к воспроизведению, если для него открыт источник медиа,
который завершил подготовку, и плеер не находится в состоянии ошибки.

@return True, если медиаданные готовы, в противном случае false.
@see HasError, IsBuffering, IsConnecting, IsLooping, IsPaused, IsPlaying, IsPreparing

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:IsReady ``

## `` MediaPlayer:Next ``

Открыть следующий элемент в текущем списке воспроизведения.

Проигрыватель начнёт воспроизведение нового источника медиа,
если он воспроизводил что-то ранее. В противном случае он просто откроет новый источник медиа.

@return "true" при успешном выполнении, иначе — "false".
@see Close, OpenUrl, OpenSource, Play, Previous, SetPlaylist

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MediaAssets.MediaPlayer:Next ``

## `` MediaPlayer:OpenFile ``

Открывает указанный путь к медиафайлу.

Если возвращается значение true, это означает, что игрок попытается открыть
медиафайл. Однако это действие может оказаться неудачным по другим причинам,
например, в случае прерывания соединения с медиасервером и т. д. Используйте делегаты OnMediaOpened
и OnMediaOpenFailed, чтобы определить, когда медиафайл будет готов.

@param FilePath Путь к открываемому файлу.
@return true, если путь будет открыт, false — в ином случае.
@see GetUrl, Close, OpenPlaylist, OpenPlaylistIndex, OpenSource, OpenUrl, Reopen

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FilePath `` | `` FString `` | — | — |

`` /Script/MediaAssets.MediaPlayer:OpenFile ``

## `` MediaPlayer:OpenPlaylist ``

Открыть первый источник медиа в указанном плейлисте.

@param InPlaylist Плейлист для открытия.
@return true, если источник будет открыт, false — в ином случае.
@see Close, OpenFile, OpenPlaylistIndex, OpenSource, OpenUrl, Reopen

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPlaylist `` | `` UMediaPlaylist* `` | — | — |

`` /Script/MediaAssets.MediaPlayer:OpenPlaylist ``

## `` MediaPlayer:OpenPlaylistIndex ``

Открыть определённый источник медиа в указанном плейлисте.

@param InPlaylist Плейлист для открытия.
@param Index Индекс источника для открытия.
@return true, если источник будет открыт, false — в ином случае.
@see Close, OpenFile, OpenPlaylist, OpenSource, OpenUrl, Reopen

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPlaylist `` | `` UMediaPlaylist* `` | — | — |
| `` Index `` | `` int32 `` | — | — |

`` /Script/MediaAssets.MediaPlayer:OpenPlaylistIndex ``

## `` MediaPlayer:OpenSource ``

Открыть указанный источник медиа.

Если возвращается значение true, это означает, что игрок попытается открыть
медиафайл. Однако это действие может оказаться неудачным по другим причинам,
например, в случае прерывания соединения с медиасервером и т. д. Используйте делегаты OnMediaOpened
и OnMediaOpenFailed, чтобы определить, когда медиафайл будет готов.

@param MediaSource Открываемый источник медиафайлов.
@return true, если источник будет открыт, false — в ином случае.
@see Close, OpenFile, OpenPlaylist, OpenPlaylistIndex, OpenUrl, Reopen

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MediaSource `` | `` UMediaSource* `` | — | — |

`` /Script/MediaAssets.MediaPlayer:OpenSource ``

## `` MediaPlayer:OpenSourceLatent ``

Открыть указанный источник медиафайлов с заданными настройками задержки.

Результат "true" указывает на то, что плеер успешно завершил все запрошенные операции.

@param MediaSource Открываемый источник медиафайлов.
@param Options Применяемые настройки медиаплеера.
@param bSuccess Все запрошенные операции были успешно завершены.
@see Close, OpenFile, OpenPlaylist, OpenPlaylistIndex, OpenUrl, Reopen

Результат — `` void ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` LatentInfo `` | `` FLatentActionInfo `` | — | — |
| `` MediaSource `` | `` UMediaSource* `` | — | — |
| `` Options `` | `` FMediaPlayerOptions `` | out, reference, const | — |
| `` bSuccess `` | `` bool `` | out | — |

`` /Script/MediaAssets.MediaPlayer:OpenSourceLatent ``

## `` MediaPlayer:OpenSourceWithOptions ``

Открыть указанный источник медиа с применением заданных опций.

Если возвращается значение true, это означает, что игрок попытается открыть
медиафайл. Однако это действие может оказаться неудачным по другим причинам,
например, в случае прерывания соединения с медиасервером и т. д. Используйте делегаты OnMediaOpened
и OnMediaOpenFailed, чтобы определить, когда медиафайл будет готов.

@param MediaSource Открываемый источник медиафайлов.
@param Options Применяемые настройки медиаплеера.
@return true, если источник будет открыт, false — в ином случае.
@see Close, OpenFile, OpenPlaylist, OpenPlaylistIndex, OpenUrl, Reopen

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MediaSource `` | `` UMediaSource* `` | — | — |
| `` Options `` | `` FMediaPlayerOptions `` | out, reference, const | — |

`` /Script/MediaAssets.MediaPlayer:OpenSourceWithOptions ``

## `` MediaPlayer:OpenUrl ``

Открывает указанный URL медиа.

Если возвращается значение true, это означает, что игрок попытается открыть
медиафайл. Однако это действие может оказаться неудачным по другим причинам,
например, в случае прерывания соединения с медиасервером и т. д. Используйте делегаты OnMediaOpened
и OnMediaOpenFailed, чтобы определить, когда медиафайл будет готов.

@param Url Открываемый URL.
@return true, если URL будет открыт, false — в ином случае.
@see GetUrl, Close, OpenFile, OpenPlaylist, OpenPlaylistIndex, OpenSource, Reopen

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Url `` | `` FString `` | — | — |

`` /Script/MediaAssets.MediaPlayer:OpenUrl ``

## `` MediaPlayer:Pause ``

Приостанавливает воспроизведение медиа.

Это то же самое, что установить скорость воспроизведения 0,0.

@return "true", если воспроизведение приостанавливается, в противном случае — "false".
@see CanPause, Close, Next, Play, Previous, Rewind, Seek

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MediaAssets.MediaPlayer:Pause ``

## `` MediaPlayer:Play ``

Запускает воспроизведения медиа.

Это то же самое, что установить скорость воспроизведения 1,0.

@return "true", если воспроизведение начинается, в противном случае — "false".
@see CanPlay, GetRate, Next, Pause, Previous, SetRate

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MediaAssets.MediaPlayer:Play ``

## `` MediaPlayer:PlayAndSeek ``

Начинает воспроизведение с события открытия медиа, но может использоваться и в других местах.

Результат — `` void ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MediaAssets.MediaPlayer:PlayAndSeek ``

## `` MediaPlayer:Previous ``

Открыть предыдущий элемент в текущем списке воспроизведения.

Проигрыватель начнёт воспроизведение нового источника медиа,
если он воспроизводил что-то ранее. В противном случае он просто откроет новый источник медиа.

@return "true" при успешном выполнении, иначе — "false".
@see Close, Next, OpenUrl, OpenSource, Play, SetPlaylist

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MediaAssets.MediaPlayer:Previous ``

## `` MediaPlayer:Reopen ``

Повторно открывает открытые в настоящее время медиа или плейлист.

@return true, если медиа будут открыты, false — в ином случае.
@see Close, Open, OpenFile, OpenPlaylist, OpenPlaylistIndex, OpenSource, OpenUrl

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MediaAssets.MediaPlayer:Reopen ``

## `` MediaPlayer:Rewind ``

Перематывает медиа к началу.

То же самое, что перейти к нулевому времени.

@return True при обратной перемотке, в противном случае false.
@see GetTime, Seek

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MediaAssets.MediaPlayer:Rewind ``

## `` MediaPlayer:Scrub ``

Как можно быстрее переходит к указанному времени воспроизведения.

Если проигрыватель в данный момент выполняет переход,
новый запрос на переход ставится в очередь и выполняется после завершения текущего. Это гарантирует,
что хотя бы один семпл из предыдущего перехода попадёт в очередь семплов.
Если новые запросы на переход выполняются в быстрой последовательности (как при перемотке),
запросы объединяются и выполняется только последний запрос.
В результате событие OnSeekCompleted отправляется только для выполненного запроса.

Если проигрыватель в данный момент не выполняет переход, функция перехода вызывается немедленно.

@param Time Задаваемое время воспроизведения.
@return При успехе возвращает true, иначе false.
@see Переход

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Time `` | `` FTimespan `` | out, reference, const | — |

`` /Script/MediaAssets.MediaPlayer:Scrub ``

## `` MediaPlayer:Seek ``

Переходит к указанному времени воспроизведения.

@param Time Задаваемое время воспроизведения.
@return При успехе возвращает true, в противном случае false.
@see GetTime, Rewind

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Time `` | `` FTimespan `` | out, reference, const | — |

`` /Script/MediaAssets.MediaPlayer:Seek ``

## `` MediaPlayer:SelectTrack ``

Выбрать активную дорожку заданного типа.

Выбранная дорожка будет использовать текущий активный формат. Активные форматы
запоминаются отдельно для каждой дорожки. Первый доступный формат активен
по умолчанию. Для переключения формата дорожки вместо этого следует использовать SetTrackFormat.

@param TrackType Тип выбираемой дорожки.
@param TrackIndex Индекс выбираемой дорожки или INDEX_NONE для отмены выбора.
@return true если дорожка была выбрана, иначе — false.
@see GetNumTracks, GetSelectedTrack, SetTrackFormat

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TrackType `` | `` EMediaPlayerTrack `` | — | — |
| `` TrackIndex `` | `` int32 `` | — | — |

`` /Script/MediaAssets.MediaPlayer:SelectTrack ``

## `` MediaPlayer:SetBlockOnTime ``

Задать время блокировки.

Если задано, игрок блокируется в TickInput или TickFetch, пока фактически не станет
доступен образец видео для заданного времени.

@param Time Время блокировки или FTimespan::MinValue для отключения.

Результат — `` void ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Time `` | `` FTimespan `` | out, reference, const | — |

`` /Script/MediaAssets.MediaPlayer:SetBlockOnTime ``

## `` MediaPlayer:SetDesiredPlayerName ``

Установить название требуемого исходного проигрывателя.

@param PlayerName Название проигрывателя для установки.
@see См. GetDesiredPlayerName

Результат — `` void ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerName `` | `` FName `` | — | — |

`` /Script/MediaAssets.MediaPlayer:SetDesiredPlayerName ``

## `` MediaPlayer:SetLooping ``

Включает или отключает зацикливание.

@param Looping Следует или нет зацикливать воспроизведение.
@return При успехе возвращает true, в противном случае false.
@see IsLooping

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Looping `` | `` bool `` | — | — |

`` /Script/MediaAssets.MediaPlayer:SetLooping ``

## `` MediaPlayer:SetMediaOptions ``

Устанавливает параметры медиа, используемые проигрывателем.

@param Options Опции для передачи проигрывателю.

Результат — `` void ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Options `` | `` UMediaSource* `` | const | — |

`` /Script/MediaAssets.MediaPlayer:SetMediaOptions ``

## `` MediaPlayer:SetNativeVolume ``

Установить громкость на исходном проигрывателе, если не выполняется микширование с ресурсом Sound Wave.

Функция SetNativeVolume может быть использована для изменения громкости аудиовыхода в среде выполнения. Обратите внимание:
не все плагины Media Player могут поддерживать исходный аудиовыход на всех платформах.

@param Volume Уровень громкости, который требуется задать.
@return "true" при успешном выполнении, иначе — "false".
@see NativeAudioOut

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Volume `` | `` float `` | — | — |

`` /Script/MediaAssets.MediaPlayer:SetNativeVolume ``

## `` MediaPlayer:SetPlaybackTimeRange ``

Доступная схеме версия SetPlaybackTimeRange().
Диапазон устанавливается посредством интервала чисел с плавающей запятой, доступного для использования схемой. Этот интервал может не обеспечивать
достаточной точности представления диапазона.

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTimeRange `` | `` FFloatInterval `` | — | — |

`` /Script/MediaAssets.MediaPlayer:SetPlaybackTimeRange ``

## `` MediaPlayer:SetRate ``

Изменяет скорость воспроизведения медиа.

@param Rate Задаваемая скорость воспроизведения.
@return При успехе возвращает true, в противном случае false.
@see GetRate, SupportsRate

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Rate `` | `` float `` | — | — |

`` /Script/MediaAssets.MediaPlayer:SetRate ``

## `` MediaPlayer:SetTimeDelay ``

Задержка времени плеера.

Эту настройку можно использовать для ручной синхронизации нескольких источников.
Задать значение 1 секунда, чтобы воспроизведение этого проигрывателя отставало на 1 секунду от его текущего времени.
Если значение слишком большое, проигрыватель может не хранить этот кадр так долго.
@return При успехе возвращает значение true, в противном случае — false.
@see GetTimeDelay

Результат — `` void ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TimeDelay `` | `` FTimespan `` | — | — |

`` /Script/MediaAssets.MediaPlayer:SetTimeDelay ``

## `` MediaPlayer:SetTrackFormat ``

Задать формат указанной дорожки.

При выборе формата не происходит переключение на указанную дорожку. Для переключения
дорожек следует вместо этого использовать SelectTrack. Если дорожка уже выбрана, изменение
формата применяется немедленно.

@param TrackType Тип обновляемой дорожки.
@param TrackIndex Индекс обновляемой дорожки.
@param FormatIndex Индекс выбираемого формата (должен быть допустимым).
@return true если дорожка была выбрана, иначе — false.
@see GetNumTrackFormats, GetNumTracks, GetTrackFormat, SelectTrack

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TrackType `` | `` EMediaPlayerTrack `` | — | — |
| `` TrackIndex `` | `` int32 `` | — | — |
| `` FormatIndex `` | `` int32 `` | — | — |

`` /Script/MediaAssets.MediaPlayer:SetTrackFormat ``

## `` MediaPlayer:SetVideoTrackFrameRate ``

Установить частоту кадров для указанной дорожки видео.

@param TrackIndex Индекс дорожки или INDEX_NONE для выбранной дорожки.
@param FormatIndex Индекс формата дорожки или INDEX_NONE для выбранной дорожки.
@param FrameRate Устанавливаемая частота кадров (должна находиться в диапазоне частот кадров, поддерживаемых форматом).
@return При успехе возвращает true, иначе false.
@see См. GetVideoTrackAspectRatio, GetVideoTrackDimensions, GetVideoTrackFrameRate, GetVideoTrackFrameRates, GetVideoTrackType

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TrackIndex `` | `` int32 `` | — | — |
| `` FormatIndex `` | `` int32 `` | — | — |
| `` FrameRate `` | `` float `` | — | — |

`` /Script/MediaAssets.MediaPlayer:SetVideoTrackFrameRate ``

## `` MediaPlayer:SetViewField ``

Установить поле зрения (только для видео в формате виртуальной реальности).

@param Horizontal Горизонтальное поле зрения (в градусах Эйлера).
@param Vertical Вертикальное поле зрения (в градусах Эйлера).
@param Указывает, что изменение поля обзора должно быть абсолютным (true) или относительным (false).
@return При успехе возвращает true, в противном случае false.
@see GetHorizontalFieldOfView, GetVerticalFieldOfView, SetViewRotation

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Horizontal `` | `` float `` | — | — |
| `` Vertical `` | `` float `` | — | — |
| `` Absolute `` | `` bool `` | — | — |

`` /Script/MediaAssets.MediaPlayer:SetViewField ``

## `` MediaPlayer:SetViewRotation ``

Установить поворот вида (только для видео в формате виртуальной реальности).

@param Rotation Желаемый поворот вида.
@param Указывает, что поворот вида должен быть абсолютным (true) или относительным (false).
@return При успехе возвращает true, в противном случае false.
@see GetViewRotation, SetViewField

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Rotation `` | `` FRotator `` | out, reference, const | — |
| `` Absolute `` | `` bool `` | — | — |

`` /Script/MediaAssets.MediaPlayer:SetViewRotation ``

## `` MediaPlayer:SupportsPlaybackTimeRange ``

Проверить поддержку проигрывателем воспроизведения диапазона внутри медиа.

@return Принимает значение true, если поддерживается воспроизведение диапазона, в противном случае — false.
@see GetPlaybackTimeRange, SetPlaybackTimeRange

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:SupportsPlaybackTimeRange ``

## `` MediaPlayer:SupportsRate ``

Проверить поддержку заданной скорости воспроизведения.

@param Rate Проверяемая скорость воспроизведения.
@param Unthinned Определяет необходимость отбрасывать кадры с заданной частотой.
@see SupportsScrubbing, SupportsSeeking

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Rate `` | `` float `` | — | — |
| `` Unthinned `` | `` bool `` | — | — |

`` /Script/MediaAssets.MediaPlayer:SupportsRate ``

## `` MediaPlayer:SupportsScrubbing ``

Проверяет поддержку перемотки для текущих загруженных медиафайлов.

@return Если перемотка поддерживается, значение соответствует true; в противном случае — false.
@see SupportsRate, SupportsSeeking

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:SupportsScrubbing ``

## `` MediaPlayer:SupportsSeeking ``

Проверяет поддержку перехода к определённой позиции в текущих загруженных медиафайлах.

@return Если переход поддерживается, значение соответствует true; в противном случае — false.
@see SupportsRate, SupportsScrubbing

Результат — `` bool ``.

Категория — Media|MediaPlayer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaPlayer:SupportsSeeking ``

## `` MediaPlaylist:Add ``

Добавить источник медиа в список воспроизведения.

@param MediaSource Добавляемый источник медиа.
@return true, если источник медиа добавлен, в противном случае false.
@see AddFile, AddUrl, Insert, RemoveAll, Remove, Replace

Результат — `` bool ``.

Категория — Media|MediaPlaylist.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MediaSource `` | `` UMediaSource* `` | — | — |

`` /Script/MediaAssets.MediaPlaylist:Add ``

## `` MediaPlaylist:AddFile ``

Добавить путь к медиафайлу в список воспроизведения.

@param FilePath Добавляемый путь к файлу.
@return true, если файл добавлен, в противном случае false.
@see Add, AddUrl, Insert, RemoveAll, Remove, Replace

Результат — `` bool ``.

Категория — Media|MediaPlaylist.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FilePath `` | `` FString `` | — | — |

`` /Script/MediaAssets.MediaPlaylist:AddFile ``

## `` MediaPlaylist:AddUrl ``

Добавить URL медиа в список воспроизведения.

@param Url Добавляемый URL.
@return true, если URL добавлен, в противном случае false.
@see Add, AddFile, Insert, RemoveAll, Remove, Replace

Результат — `` bool ``.

Категория — Media|MediaPlaylist.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Url `` | `` FString `` | — | — |

`` /Script/MediaAssets.MediaPlaylist:AddUrl ``

## `` MediaPlaylist:Get ``

Получить источник медиа по указанному индексу.

@param Index Индекс источника медиа, который нужно получить.
@return Источник медиа или nullptr, если индекс не существует.
@see GetNext, GetRandom

Результат — `` UMediaSource* ``.

Категория — Media|MediaPlaylist.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | — | — |

`` /Script/MediaAssets.MediaPlaylist:Get ``

## `` MediaPlaylist:GetNext ``

Получить следующий источник медиа в списке воспроизведения.

@param InOutIndex Индекс текущего источника медиа (будет содержать новый индекс).
@return Источник медиа, следующий за текущим, или nullptr, если список пуст.
@see , GetPrevious, GetRandom

Результат — `` UMediaSource* ``.

Категория — Media|MediaPlaylist.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOutIndex `` | `` int32 `` | out | — |

`` /Script/MediaAssets.MediaPlaylist:GetNext ``

## `` MediaPlaylist:GetPrevious ``

Получить предыдущий источник медиа в списке воспроизведения.

@param InOutIndex Индекс текущего источника медиа (будет содержать новый индекс).
@return Источник медиа, следующий до текущего, или nullptr, если список пуст.
@see , GetNext, GetRandom

Результат — `` UMediaSource* ``.

Категория — Media|MediaPlaylist.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOutIndex `` | `` int32 `` | out | — |

`` /Script/MediaAssets.MediaPlaylist:GetPrevious ``

## `` MediaPlaylist:GetRandom ``

Получить случайный источник медиа в списке воспроизведения.

@param OutIndex Будет содержать индекс возвращаемого источника медиа.
@return Случайный источник медиа или nullptr, если список пуст.
@see Get, GetNext, GetPrevious

Результат — `` UMediaSource* ``.

Категория — Media|MediaPlaylist.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutIndex `` | `` int32 `` | out | — |

`` /Script/MediaAssets.MediaPlaylist:GetRandom ``

## `` MediaPlaylist:Insert ``

Вставить источник медиа в список воспроизведения в указанном месте.

@param MediaSource Источник медиа для вставки.
@param Index Индекс, для которого выполняется вставка.
@see См. Add, Remove, RemoveAll, Replace

Результат — `` void ``.

Категория — Media|MediaPlaylist.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MediaSource `` | `` UMediaSource* `` | — | — |
| `` Index `` | `` int32 `` | — | — |

`` /Script/MediaAssets.MediaPlaylist:Insert ``

## `` MediaPlaylist:Num ``

Получить количество медиаисточников в плейлисте.

@return Количество медиаисточников

Результат — `` int32 ``.

Категория — Media|MediaPlaylist.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/MediaAssets.MediaPlaylist:Num ``

## `` MediaPlaylist:Remove ``

Удалить все элементы данного источника медиа из списка воспроизведения.

@param MediaSource Удаляемый источник медиа.
@return true, если источник медиа удалён, в противном случае false.
@see Add, Insert, Remove, Replace

Результат — `` bool ``.

Категория — Media|MediaPlaylist.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MediaSource `` | `` UMediaSource* `` | — | — |

`` /Script/MediaAssets.MediaPlaylist:Remove ``

## `` MediaPlaylist:RemoveAt ``

Удалить источник медиа в указанной позиции.

@param Index Индекс источника медиа, который нужно удалить.
@return "true", если источник медиа удалён, в противном случае — "false".
@see Add, Insert, RemoveAll, Replace

Результат — `` bool ``.

Категория — Media|MediaPlaylist.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | — | — |

`` /Script/MediaAssets.MediaPlaylist:RemoveAt ``

## `` MediaPlaylist:Replace ``

Заменить источник медиа в указанной позиции.

@param Index Индекс источника медиа, который нужно заменить.
@param Replacement Источник медиа на замену.
@return "true", если источник медиа заменён, в противном случае — "false".
@see Add, Insert, RemoveAll, RemoveAt

Результат — `` bool ``.

Категория — Media|MediaPlaylist.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | — | — |
| `` Replacement `` | `` UMediaSource* `` | — | — |

`` /Script/MediaAssets.MediaPlaylist:Replace ``

## `` MediaSoundComponent:BP_GetAttenuationSettingsToApply ``

Получить настройки затухания на основе текущих настроек компонента.

@param OutAttenuationSettings Будет содержать настройки затухания, если таковые имеются.
@return true если были возвращены настройки затухания, false — если затухание отключено.

Результат — `` bool ``.

Категория — Media|MediaSoundComponent.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutAttenuationSettings `` | `` FSoundAttenuationSettings `` | out | — |

`` /Script/MediaAssets.MediaSoundComponent:BP_GetAttenuationSettingsToApply ``

## `` MediaSoundComponent:GetEnvelopeValue ``

Получает текущую огибающую амплитуды.

Результат — `` float ``.

Категория — TimeSynth.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaSoundComponent:GetEnvelopeValue ``

## `` MediaSoundComponent:GetMediaPlayer ``

Получить проигрыватель медиа, предоставляющий образцы звука.

@return Возвращает проигрыватель медиа компонента, либо nullptr, если он не установлен.
@see См. SetMediaPlayer

Результат — `` UMediaPlayer* ``.

Категория — Media|MediaSoundComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaSoundComponent:GetMediaPlayer ``

## `` MediaSoundComponent:GetNormalizedSpectralData ``

Получает и нормализует спектральные данные, если спектральный анализ включен.

Результат — `` TArray<FMediaSoundComponentSpectralData> ``.

Категория — TimeSynth.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MediaAssets.MediaSoundComponent:GetNormalizedSpectralData ``

## `` MediaSoundComponent:GetSpectralData ``

Получает спектральные данные, если спектральный анализ включен.

Результат — `` TArray<FMediaSoundComponentSpectralData> ``.

Категория — TimeSynth.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MediaAssets.MediaSoundComponent:GetSpectralData ``

## `` MediaSoundComponent:SetEnableEnvelopeFollowing ``

Включает огибающую амплитуды по аудио в компоненте звуковых медиа.

Результат — `` void ``.

Категория — Media|MediaSoundComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInEnvelopeFollowing `` | `` bool `` | — | — |

`` /Script/MediaAssets.MediaSoundComponent:SetEnableEnvelopeFollowing ``

## `` MediaSoundComponent:SetEnableSpectralAnalysis ``

Включает спектральный анализ звука, создаваемого в компоненте звукового медиа.

Результат — `` void ``.

Категория — Media|MediaSoundComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInSpectralAnalysisEnabled `` | `` bool `` | — | — |

`` /Script/MediaAssets.MediaSoundComponent:SetEnableSpectralAnalysis ``

## `` MediaSoundComponent:SetEnvelopeFollowingsettings ``

Задаёт время нарастания и затухания сигнала огибающей (мс).

Результат — `` void ``.

Категория — Media|MediaSoundComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttackTimeMsec `` | `` int32 `` | — | — |
| `` ReleaseTimeMsec `` | `` int32 `` | — | — |

`` /Script/MediaAssets.MediaSoundComponent:SetEnvelopeFollowingsettings ``

## `` MediaSoundComponent:SetMediaPlayer ``

Установить Media Player, предоставляющий образцы звука.

@param NewMediaPlayer Устанавливаемый Media Player.
@see GetMediaPlayer

Результат — `` void ``.

Категория — Media|MediaSoundComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewMediaPlayer `` | `` UMediaPlayer* `` | — | — |

`` /Script/MediaAssets.MediaSoundComponent:SetMediaPlayer ``

## `` MediaSoundComponent:SetSpectralAnalysisSettings ``

Задаёт настройки для спектрального анализа.

Результат — `` void ``.

Категория — Media|MediaSoundComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFrequenciesToAnalyze `` | `` TArray<float> `` | — | — |
| `` InFFTSize `` | `` EMediaSoundComponentFFTSize `` | — | `` Medium_512 `` |

`` /Script/MediaAssets.MediaSoundComponent:SetSpectralAnalysisSettings ``

## `` MediaSource:GetUrl ``

Получить строку URL медиаисточника (необходимо реализовать в дочерних классах).

@return URL-адрес медиаданных
@see GetProxies

Результат — `` FString ``.

Категория — Media|MediaSource.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaSource:GetUrl ``

## `` MediaSource:SetMediaOptionBool ``

Задать логический параметр для передачи проигрывателю.

Результат — `` void ``.

Категория — Media|MediaSource.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` FName `` | out, reference, const | — |
| `` Value `` | `` bool `` | — | — |

`` /Script/MediaAssets.MediaSource:SetMediaOptionBool ``

## `` MediaSource:SetMediaOptionFloat ``

Задать параметр с плавающей запятой для передачи в плеер.

Результат — `` void ``.

Категория — Media|MediaSource.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` FName `` | out, reference, const | — |
| `` Value `` | `` float `` | — | — |

`` /Script/MediaAssets.MediaSource:SetMediaOptionFloat ``

## `` MediaSource:SetMediaOptionInt64 ``

Задать параметр integer64 для передачи в плеер.

Результат — `` void ``.

Категория — Media|MediaSource.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` FName `` | out, reference, const | — |
| `` Value `` | `` int64 `` | — | — |

`` /Script/MediaAssets.MediaSource:SetMediaOptionInt64 ``

## `` MediaSource:SetMediaOptionString ``

Задать строковый параметр для передачи в плеер.

Результат — `` void ``.

Категория — Media|MediaSource.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` FName `` | out, reference, const | — |
| `` Value `` | `` FString `` | — | — |

`` /Script/MediaAssets.MediaSource:SetMediaOptionString ``

## `` MediaSource:Validate ``

Проверить настройки источника медиа (необходимо реализовать в дочерних классах).

@return true, если проверка прошла успешно, иначе false.

Результат — `` bool ``.

Категория — Media|MediaSource.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaSource:Validate ``

## `` MediaTexture:GetAspectRatio ``

Получает текущее соотношение сторон текстуры.

@return Соотношение сторон текстуры.
@see GetHeight, GetWidth

Результат — `` float ``.

Категория — Media|MediaTexture.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaTexture:GetAspectRatio ``

## `` MediaTexture:GetHeight ``

Получает текущую высоту текстуры.

@return Высота текстуры (в пикселях).
@see GetAspectRatio, GetWidth

Результат — `` int32 ``.

Категория — Media|MediaTexture.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaTexture:GetHeight ``

## `` MediaTexture:GetMediaPlayer ``

Получить проигрыватель медиа, предоставляющий образцы видео.

@return Возвращает проигрыватель медиа текстуры, либо nullptr, если не установлен.
@see См. SetMediaPlayer

Результат — `` UMediaPlayer* ``.

Категория — Media|MediaTexture.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaTexture:GetMediaPlayer ``

## `` MediaTexture:GetTextureNumMips ``

Получает текущее количество MIP в текстуре.

@return Количество MIP-текстур.

Результат — `` int32 ``.

Категория — Media|MediaTexture.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaTexture:GetTextureNumMips ``

## `` MediaTexture:GetWidth ``

Получает текущую ширину текстуры.

@return Ширина текстуры (в пикселях).
@see GetAspectRatio, GetHeight

Результат — `` int32 ``.

Категория — Media|MediaTexture.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MediaAssets.MediaTexture:GetWidth ``

## `` MediaTexture:SetMediaPlayer ``

Установить Media Player, предоставляющий образцы видео.

@param NewMediaPlayer Устанавливаемый плеер.
@see GetMediaPlayer

Результат — `` void ``.

Категория — Media|MediaTexture.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewMediaPlayer `` | `` UMediaPlayer* `` | — | — |

`` /Script/MediaAssets.MediaTexture:SetMediaPlayer ``

## `` MediaTexture:UpdateResource ``

Создаёт новый ресурс для текстуры и обновляет все кэшированные ссылки на этот ресурс.
Очевидно, что это просто переопределение, позволяющее работать со схемами Blueprint. Поскольку база устарела и заменена
новой версией параметров, мы удалили виртуальное переопределение и переместили нужные флаги сюда.

Результат — `` void ``.

Категория — Media|MediaTexture.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/MediaAssets.MediaTexture:UpdateResource ``

## `` OnMediaPlayerMediaEvent__DelegateSignature ``

Multicast delegate that is invoked when a media event occurred in the player.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/MediaAssets.OnMediaPlayerMediaEvent__DelegateSignature ``

## `` OnMediaPlayerMediaOpenFailed__DelegateSignature ``

Multicast delegate that is invoked when a media player's media has failed to open.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FailedUrl `` | `` FString `` | — | — |

`` /Script/MediaAssets.OnMediaPlayerMediaOpenFailed__DelegateSignature ``

## `` OnMediaPlayerMediaOpened__DelegateSignature ``

Multicast delegate that is invoked when a media player's media has been opened.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OpenedUrl `` | `` FString `` | — | — |

`` /Script/MediaAssets.OnMediaPlayerMediaOpened__DelegateSignature ``

