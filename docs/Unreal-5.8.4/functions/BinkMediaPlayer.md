# BinkMediaPlayer

[Все модули](README.md)

## `` BinkMediaPlayer:CanPause ``

Проверяет, можно или нет прямо сейчас приостановить воспроизведение медиа.

Воспроизведение можно приостановить, если для медиаданных поддерживается пауза и они воспроизводятся в данный момент.


@return Возвращает значение true, если воспроизведение можно приостановить, в противном случае false.@see См. CanPlay, Pause

`` /Script/BinkMediaPlayer.BinkMediaPlayer:CanPause ``

## `` BinkMediaPlayer:CanPlay ``

Проверяет, можно или нет прямо сейчас начать воспроизведение медиа.

@return Возвращает значние true, если воспроизведение может быть запущено, в противном случае false.
@see См. CanPause, Play

`` /Script/BinkMediaPlayer.BinkMediaPlayer:CanPlay ``

## `` BinkMediaPlayer:CloseUrl ``

Закрывает указанный URL медиа.

@param NewUrl Открываемый URL.
@return При успехе возвращает true; в противном случае — false.
@see GetUrl

`` /Script/BinkMediaPlayer.BinkMediaPlayer:CloseUrl ``

## `` BinkMediaPlayer:Draw ``

Прорисовывает Bink в указанную текстуру

`` /Script/BinkMediaPlayer.BinkMediaPlayer:Draw ``

## `` BinkMediaPlayer:GetDuration ``

Получает длительность медиа.

@return Интервал времени, представляющий длительность.
@see GetTime, Seek

`` /Script/BinkMediaPlayer.BinkMediaPlayer:GetDuration ``

## `` BinkMediaPlayer:GetRate ``

Получает текущую скорость воспроизведения медиа.

@return Скорость воспроизведения.
@see SetRate, SupportsRate

`` /Script/BinkMediaPlayer.BinkMediaPlayer:GetRate ``

## `` BinkMediaPlayer:GetTime ``

Получает текущее время воспроизведения медиа.

@return Время воспроизведения
@see GetDuration, Seek

`` /Script/BinkMediaPlayer.BinkMediaPlayer:GetTime ``

## `` BinkMediaPlayer:GetUrl ``

Получает URL-адрес загруженных в данный момент медиафайлов, если таковые имеются.

@return Возвращает URL-адрес медиа или пустую строку, если медиафайлы не загружены.
@see См. OpenUrl

`` /Script/BinkMediaPlayer.BinkMediaPlayer:GetUrl ``

## `` BinkMediaPlayer:IsGotoing ``

Проверяет, находится или нет воспроизведение в состоянии перехода ("GoTo").

@return Возвращает true, если выполняется переход, в противном случае — false.
@see См. IsPaused, IsPlaying, Stop

`` /Script/BinkMediaPlayer.BinkMediaPlayer:IsGotoing ``

## `` BinkMediaPlayer:IsInitialized ``

Проверяет, был ли этот проигрыватель инициализирован источником медиа.

@return Возвращает значение true, если с этим проигрывателем связан источник медиа.
@see См. OpenUrl

`` /Script/BinkMediaPlayer.BinkMediaPlayer:IsInitialized ``

## `` BinkMediaPlayer:IsLooping ``

Проверяет, зациклено ли воспроизведение.

@return Возвращает значение true при зацикливании, в противном случае false.
@see См. SetLooping

`` /Script/BinkMediaPlayer.BinkMediaPlayer:IsLooping ``

## `` BinkMediaPlayer:IsPaused ``

Проверяет, приостановлено ли воспроизведение в данный момент.

@return Возвращает значение true, если воспроизведение приостановлено, в противном случае false.
@see См. CanPause, IsPlaying, IsStopped, Pause

`` /Script/BinkMediaPlayer.BinkMediaPlayer:IsPaused ``

## `` BinkMediaPlayer:IsPlaying ``

Проверяет, запущено ли воспроизведение.

@return Возвращает значение true, если воспроизведение запущено, в противном случае false.
@see См. CanPlay, IsPaused, IsStopped, Play

`` /Script/BinkMediaPlayer.BinkMediaPlayer:IsPlaying ``

## `` BinkMediaPlayer:IsStopped ``

Проверяет, остановилось ли воспроизведение.

@return Возвращает значение true, если воспроизведение остановлено, в противном случае false.
@see См. IsPaused, IsPlaying, Stop

`` /Script/BinkMediaPlayer.BinkMediaPlayer:IsStopped ``

## `` BinkMediaPlayer:OpenUrl ``

Открывает указанный URL-адрес медиаданных.

@param NewUrl Открываемый URL.
@return При успехе возвращает true; в противном случае — false.
@see GetUrl

`` /Script/BinkMediaPlayer.BinkMediaPlayer:OpenUrl ``

## `` BinkMediaPlayer:Pause ``

Приостанавливает воспроизведение медиа

Это то же самое, что установить скорость воспроизведения на 0,0.

@return Принимает значение true, если воспроизведение приостанавливается, в противном случае — false.
@see CanPause, Play, Rewind, Seek, SetRate

`` /Script/BinkMediaPlayer.BinkMediaPlayer:Pause ``

## `` BinkMediaPlayer:Play ``

Запускает воспроизведения медиа.

Это то же самое, что установить скорость воспроизведения 1,0.

@return принимает значение true, если воспроизведение начинается, в противном случае — false.
@see CanPlay, Pause, Rewind, Seek, SetRate

`` /Script/BinkMediaPlayer.BinkMediaPlayer:Play ``

## `` BinkMediaPlayer:Rewind ``

Перематывает медиа к началу.

То же самое, что перейти к нулевому времени.

@return Возвращает True при обратной перемотке, в противном случае False.
@see См. GetTime, Pause, Play, Seek

`` /Script/BinkMediaPlayer.BinkMediaPlayer:Rewind ``

## `` BinkMediaPlayer:Seek ``

Переходит к указанному времени воспроизведения.

@param InTime Задаваемое время воспроизведения.
@return При успехе возвращает true; в противном случае — false.
@see GetTime, Rewind

`` /Script/BinkMediaPlayer.BinkMediaPlayer:Seek ``

## `` BinkMediaPlayer:SetLooping ``

Включает или отключает зацикливание.

@param Looping Следует или нет зацикливать воспроизведение.
@return При успехе возвращает true, в противном случае false.
@see IsLooping

`` /Script/BinkMediaPlayer.BinkMediaPlayer:SetLooping ``

## `` BinkMediaPlayer:SetRate ``

Изменяет скорость воспроизведения медиа.

@param Rate Задаваемая скорость воспроизведения.
@return При успехе возвращает true, в противном случае false.
@see GetRate, SupportsRate

`` /Script/BinkMediaPlayer.BinkMediaPlayer:SetRate ``

## `` BinkMediaPlayer:SetVolume ``

Изменяет громкость медиа

@param Rate Устанавливаемая громкость воспроизведения. От 0 до 1

`` /Script/BinkMediaPlayer.BinkMediaPlayer:SetVolume ``

## `` BinkMediaPlayer:Stop ``

Останавливает воспроизведение и выгружает видео из памяти. Чтобы начать воспроизведение видео снова, необходимо вызвать InitializePlayer.
Событие MediaEvent транслирует EMediaEvent::MediaClosed.
@return При успехе возвращает значение true, в противном случае — false.
@see InitializePlayer, IsStopped, Play

`` /Script/BinkMediaPlayer.BinkMediaPlayer:Stop ``

## `` BinkMediaPlayer:SupportsRate ``

Проверяет поддержку указанной скорости воспроизведения.

@param Rate Проверяемая скорость воспроизведения.
@param Unthinned Определяет необходимость отбрасывать кадры с заданной частотой.
@see SupportsScrubbing, SupportsSeeking

`` /Script/BinkMediaPlayer.BinkMediaPlayer:SupportsRate ``

## `` BinkMediaPlayer:SupportsScrubbing ``

Проверяет, поддерживается ли ручная прокрутка для текущих загруженных медиаданных.

@return Возвращает значение true, если ручная прокрутка поддерживается, в противном случае false.
@see См. SupportsRate, SupportsSeeking

`` /Script/BinkMediaPlayer.BinkMediaPlayer:SupportsScrubbing ``

## `` BinkMediaPlayer:SupportsSeeking ``

Проверяет, можно ли в текущих загруженных медиаданных переходить к определённой позиции.

@return Возвращает значение true, если переход поддерживается, в противном случае false.
@see См. SupportsRate, SupportsScrubbing

`` /Script/BinkMediaPlayer.BinkMediaPlayer:SupportsSeeking ``

## `` BinkMediaTexture:Clear ``

Делает эту текстуру прозрачно-чёрной.

`` /Script/BinkMediaPlayer.BinkMediaTexture:Clear ``

## `` BinkMediaTexture:SetMediaPlayer ``

Устанавливает ресурс медиаплеера, используемый для этой текстуры.

@param InMediaPlayer Устанавливаемый ресурс.

`` /Script/BinkMediaPlayer.BinkMediaTexture:SetMediaPlayer ``

