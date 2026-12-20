# HarmonixMetasound

[Все модули](README.md)

## `` MusicClock:GetBarsIncludingCountIn ``

Дробное общее количество тактов от начала, включая вводный счёт.

`` /Script/HarmonixMetasound.MusicClock:GetBarsIncludingCountIn ``

## `` MusicClock:GetBeatsIncludingCountIn ``

Дробное общее количество долей от начала, включая вводный счёт.

`` /Script/HarmonixMetasound.MusicClock:GetBeatsIncludingCountIn ``

## `` MusicClock:GetCurrentBarsPerSecond ``

Текущее количество тактов в секунду с учётом темпа, тактового размера и скорости.

`` /Script/HarmonixMetasound.MusicClock:GetCurrentBarsPerSecond ``

## `` MusicClock:GetCurrentBeatsPerMinute ``

Текущее значение BPM в реальных ударах (не четвертных нотах).

`` /Script/HarmonixMetasound.MusicClock:GetCurrentBeatsPerMinute ``

## `` MusicClock:GetCurrentBeatsPerSecond ``

Текущее количество ударов в секунду с учётом темпа, тактового размера и скорости.

`` /Script/HarmonixMetasound.MusicClock:GetCurrentBeatsPerSecond ``

## `` MusicClock:GetCurrentClockAdvanceRate ``

Текущий множитель скорости воспроизведения из источника.

`` /Script/HarmonixMetasound.MusicClock:GetCurrentClockAdvanceRate ``

## `` MusicClock:GetCurrentSectionIndex ``

Индекс текущего фрагмента на карте фрагментов.

`` /Script/HarmonixMetasound.MusicClock:GetCurrentSectionIndex ``

## `` MusicClock:GetCurrentSectionLengthMs ``

Продолжительность текущего фрагмента в миллисекундах.

`` /Script/HarmonixMetasound.MusicClock:GetCurrentSectionLengthMs ``

## `` MusicClock:GetCurrentSectionName ``

Название текущего фрагмента песни (из маркеров фрагментов MIDI).

`` /Script/HarmonixMetasound.MusicClock:GetCurrentSectionName ``

## `` MusicClock:GetCurrentSectionStartMs ``

Время начала текущего фрагмента в миллисекундах.

`` /Script/HarmonixMetasound.MusicClock:GetCurrentSectionStartMs ``

## `` MusicClock:GetCurrentSongPos ``

Получить текущую музыкальную позицию для данного кадра.

`` /Script/HarmonixMetasound.MusicClock:GetCurrentSongPos ``

## `` MusicClock:GetCurrentTempo ``

Текущий темп в четвертных нотах MIDI в минуту.

`` /Script/HarmonixMetasound.MusicClock:GetCurrentTempo ``

## `` MusicClock:GetCurrentTimeSignature ``

Получить текущий тактовый размер в виде числителя и знаменателя.

`` /Script/HarmonixMetasound.MusicClock:GetCurrentTimeSignature ``

## `` MusicClock:GetCurrentTimestamp ``

Получить текущую музыкальную временную метку (такт + доля).
Такт 1, доля 1,0 является началом песни после вводного счёта.

`` /Script/HarmonixMetasound.MusicClock:GetCurrentTimestamp ``

## `` MusicClock:GetDeltaBar ``

Дробные такты, прошедшие в этом кадре.

`` /Script/HarmonixMetasound.MusicClock:GetDeltaBar ``

## `` MusicClock:GetDeltaBeat ``

Дробные доли, прошедшие в этом кадре.

`` /Script/HarmonixMetasound.MusicClock:GetDeltaBeat ``

## `` MusicClock:GetDistanceFromCurrentBar ``

Дробное расстояние после последнего такта (0,0 = точно на такте).

`` /Script/HarmonixMetasound.MusicClock:GetDistanceFromCurrentBar ``

## `` MusicClock:GetDistanceFromCurrentBeat ``

Дробное расстояние после последней доли (0,0 = точно на доле).

`` /Script/HarmonixMetasound.MusicClock:GetDistanceFromCurrentBeat ``

## `` MusicClock:GetDistanceToClosestBar ``

Дробное расстояние до ближайшего такта (прошедшего или наступающего), всегда <= 0,5.

`` /Script/HarmonixMetasound.MusicClock:GetDistanceToClosestBar ``

## `` MusicClock:GetDistanceToClosestBeat ``

Дробное расстояние до ближайшей доли (прошедшей или наступающей), всегда <= 0,5.

`` /Script/HarmonixMetasound.MusicClock:GetDistanceToClosestBeat ``

## `` MusicClock:GetDistanceToNextBar ``

Дробное расстояние до следующего такта.

`` /Script/HarmonixMetasound.MusicClock:GetDistanceToNextBar ``

## `` MusicClock:GetDistanceToNextBeat ``

Дробное расстояние до следующей доли (0,0 = точно на следующей доле).

`` /Script/HarmonixMetasound.MusicClock:GetDistanceToNextBeat ``

## `` MusicClock:GetLoopLengthMs ``

Длина области цикла (в мс). Имеет смысл только при IsLooping().

`` /Script/HarmonixMetasound.MusicClock:GetLoopLengthMs ``

## `` MusicClock:GetLoopStartMs ``

Начало области цикла в мс. Имеет смысл только при IsLooping().

`` /Script/HarmonixMetasound.MusicClock:GetLoopStartMs ``

## `` MusicClock:GetPreviousSongPos ``

Получить музыкальную позицию предыдущего кадра.

`` /Script/HarmonixMetasound.MusicClock:GetPreviousSongPos ``

## `` MusicClock:GetSecondsFromBarOne ``

Время от такта 1 доли 1 (классическое "начало песни"), исключая вводный счёт/затакт.

`` /Script/HarmonixMetasound.MusicClock:GetSecondsFromBarOne ``

## `` MusicClock:GetSecondsIncludingCountIn ``

Время от начала созданного музыкального контента, включая такты с вводным счётом/затакты.

`` /Script/HarmonixMetasound.MusicClock:GetSecondsIncludingCountIn ``

## `` MusicClock:GetSongLengthMs ``

Общая продолжительность песни в миллисекундах.

`` /Script/HarmonixMetasound.MusicClock:GetSongLengthMs ``

## `` MusicClock:GetSongRemainingMs ``

Оставшееся время до конца песни в миллисекундах.

`` /Script/HarmonixMetasound.MusicClock:GetSongRemainingMs ``

## `` MusicClock:GetSource ``

Получить источник, к которому привязан этот метроном.

`` /Script/HarmonixMetasound.MusicClock:GetSource ``

## `` MusicClock:GetState ``

Получить текущее состояние метронома (остановлен, приостановлен, работает).

`` /Script/HarmonixMetasound.MusicClock:GetState ``

## `` MusicClock:IsLooping ``

Определяет зацикливание источника.

`` /Script/HarmonixMetasound.MusicClock:IsLooping ``

## `` MusicClock:LoopedThisFrame ``

Пересёк ли источник границу цикла в этом кадре.

`` /Script/HarmonixMetasound.MusicClock:LoopedThisFrame ``

## `` MusicClock:SeekedThisFrame ``

Выполнил или нет источник несмежный скачок во времени в этом кадре.

`` /Script/HarmonixMetasound.MusicClock:SeekedThisFrame ``

## `` MusicClock:SetSource ``

Привязать этот метроном к источнику музыки. Часы становятся представлением этого источника в режиме "только для чтения".

`` /Script/HarmonixMetasound.MusicClock:SetSource ``

## `` MusicClock:TryGetAudioSourceLocation ``

Получить местоположение источника звука в пространстве мира (если доступно)

`` /Script/HarmonixMetasound.MusicClock:TryGetAudioSourceLocation ``

## `` MusicClockComponent:BP_AddTimer ``

Добавляет метроном.

@param TimerInterval  Конфигурация интервала таймера.
@param StartTime      Выбираемое время запуска. Если не задано, текущее музыкальное
                      время (округлённое вниз), если используется.
@param Timebase       Временная база, используемая для расчёта таймера.
@param bLooping       Зацикливать таймер или нет.
@param TimerDelegate  Делегат, выполняемый при срабатывании таймера.

`` /Script/HarmonixMetasound.MusicClockComponent:BP_AddTimer ``

## `` MusicClockComponent:BeatToMs ``

Преобразовать такт с указанием значений с плавающей запятой, с нулевым индексом, в мс

`` /Script/HarmonixMetasound.MusicClockComponent:BeatToMs ``

## `` MusicClockComponent:Continue ``

Запустить часы снова после паузы

`` /Script/HarmonixMetasound.MusicClockComponent:Continue ``

## `` MusicClockComponent:GetBarsIncludingCountIn ``

Возвращает дробное общее количество тактов от начала созданного музыкального контента.
ПРИМЕЧАНИЕ: ВКЛЮЧАЕТ в себя время для тактов с вводным счётом и затактов.

`` /Script/HarmonixMetasound.MusicClockComponent:GetBarsIncludingCountIn ``

## `` MusicClockComponent:GetBeatsIncludingCountIn ``

Возвращает дробное общее количество долей от начала созданного музыкального контента.
ПРИМЕЧАНИЕ: ВКЛЮЧАЕТ в себя время для тактов с вводным счётом и затактов.

`` /Script/HarmonixMetasound.MusicClockComponent:GetBeatsIncludingCountIn ``

## `` MusicClockComponent:GetCurrentBarsPerSecond ``

Получить длительность текущей доли в секундах.
На основе текущего темпа, шага воспроизведения и тактового размера

0, если тактовый сигнал остановлен.

`` /Script/HarmonixMetasound.MusicClockComponent:GetCurrentBarsPerSecond ``

## `` MusicClockComponent:GetCurrentBeatsPerMinute ``

Получить текущее значение BPM тактового сигнала
0, если тактовый сигнал остановлен
Это единицы измерения битов, а не четвертных нот.
Здесь не учитывается шаг воспроизведения;
если это необходимо, следует использовать GetBeats|BarsPerSecond.

`` /Script/HarmonixMetasound.MusicClockComponent:GetCurrentBeatsPerMinute ``

## `` MusicClockComponent:GetCurrentBeatsPerSecond ``

Получить текущее значение битов в секунду.
На основе текущего темпа, шага воспроизведения и тактового размера

0, если тактовый сигнал остановлен.

`` /Script/HarmonixMetasound.MusicClockComponent:GetCurrentBeatsPerSecond ``

## `` MusicClockComponent:GetCurrentClockAdvanceRate ``

Получить текущий шаг воспроизведения

0, если тактовый сигнал остановлен

`` /Script/HarmonixMetasound.MusicClockComponent:GetCurrentClockAdvanceRate ``

## `` MusicClockComponent:GetCurrentSecondsPerBar ``

Получить текущее значение секунд на такт
С учётом текущего темпа, шага воспроизведения и тактового размера

0, если тактовый сигнал остановлен
Не используйте этот метод: по возможности используйте GetCurrentBarsPerSecond, поскольку этот метод
возвращает ноль, если время остановлено, вместо бесконечности, которая здесь и должна быть.

`` /Script/HarmonixMetasound.MusicClockComponent:GetCurrentSecondsPerBar ``

## `` MusicClockComponent:GetCurrentSecondsPerBeat ``

На основе текущего темпа
, шага воспроизведения и тактового размера

0, если тактовый сигнал остановлен.
Не используйте этот метод: по возможности используйте GetCurrentBarsPerSecond, поскольку этот метод
возвращает ноль, если время остановлено, вместо бесконечности, которая здесь и должна быть.

`` /Script/HarmonixMetasound.MusicClockComponent:GetCurrentSecondsPerBeat ``

## `` MusicClockComponent:GetCurrentSectionIndex ``

Возвращает индекс текущего фрагмента для заданной временной базы. [0, Num-1]

`` /Script/HarmonixMetasound.MusicClockComponent:GetCurrentSectionIndex ``

## `` MusicClockComponent:GetCurrentSectionLengthMs ``

Возвращает продолжительность текущего фрагмента в миллисекундах.

`` /Script/HarmonixMetasound.MusicClockComponent:GetCurrentSectionLengthMs ``

## `` MusicClockComponent:GetCurrentSectionName ``

Возвращает название текущего фрагмента композиции (вступление, припев, концовка)

`` /Script/HarmonixMetasound.MusicClockComponent:GetCurrentSectionName ``

## `` MusicClockComponent:GetCurrentSectionStartMs ``

Возвращает время начала текущего фрагмента в миллисекундах

`` /Script/HarmonixMetasound.MusicClockComponent:GetCurrentSectionStartMs ``

## `` MusicClockComponent:GetCurrentSmoothedAudioRenderSongPos ``

Функции метода получения для открытых выше свойств схемы…

`` /Script/HarmonixMetasound.MusicClockComponent:GetCurrentSmoothedAudioRenderSongPos ``

## `` MusicClockComponent:GetCurrentTempo ``

Получить текущее значение темпа тактового сигнала
0, если тактовый сигнал остановлен
Это темп MIDI (QuarterNotesPerMinute).
Здесь не учитывается шаг воспроизведения;
если это необходимо, следует использовать GetBeats|BarsPerSecond.

`` /Script/HarmonixMetasound.MusicClockComponent:GetCurrentTempo ``

## `` MusicClockComponent:GetCurrentTimeSignature ``

Получить текущий тактовый размер

0, если тактовый сигнал остановлен

`` /Script/HarmonixMetasound.MusicClockComponent:GetCurrentTimeSignature ``

## `` MusicClockComponent:GetCurrentTimeSignatureStruct ``

Получить текущий тактовый размер

0, если тактовый сигнал остановлен

`` /Script/HarmonixMetasound.MusicClockComponent:GetCurrentTimeSignatureStruct ``

## `` MusicClockComponent:GetCurrentTimestamp ``

Возвращает "классическую" музыкальную временную метку в форме такта (целое число) и доли (число с плавающей запятой). В этой форме…
   - Такт 1, доля 1,0 — это "начало песни" ПОСЛЕ вводного счёта/затакта
   - Такт 0, доля 1,0 будет одним тактом ДО "начала песни"… например, тактом с вводным счётом или затактом.
   - Такт может быть положительным или отрицательным, а доля всегда должна быть больше или равна 1 и читается как "доля такта". И снова… на базе "1"!

`` /Script/HarmonixMetasound.MusicClockComponent:GetCurrentTimestamp ``

## `` MusicClockComponent:GetDistanceFromCurrentBar ``

Получает значение, выраженное в тактах от 0 до 1, которое показывает, насколько мы продвинулись от текущего такта к следующему.

`` /Script/HarmonixMetasound.MusicClockComponent:GetDistanceFromCurrentBar ``

## `` MusicClockComponent:GetDistanceFromCurrentBeat ``

Получает значение, выраженное в тактах от 0 до 1, которое показывает, насколько мы продвинулись в текущем такте

`` /Script/HarmonixMetasound.MusicClockComponent:GetDistanceFromCurrentBeat ``

## `` MusicClockComponent:GetDistanceToClosestBar ``

Получает значение, выраженное в тактах от 0 до 1, которое показывает, насколько мы близки к ближайшему такту (текущему или следующему).

`` /Script/HarmonixMetasound.MusicClockComponent:GetDistanceToClosestBar ``

## `` MusicClockComponent:GetDistanceToClosestBeat ``

Получает значение, выраженное в долях от 0 до 1, которое показывает, насколько мы близки к ближайшей доле (текущей или следующей).

`` /Script/HarmonixMetasound.MusicClockComponent:GetDistanceToClosestBeat ``

## `` MusicClockComponent:GetDistanceToNextBar ``

Получает значение, выраженное в тактах от 0 до 1, которое показывает, насколько мы близки к следующему такту.

`` /Script/HarmonixMetasound.MusicClockComponent:GetDistanceToNextBar ``

## `` MusicClockComponent:GetDistanceToNextBeat ``

Получает значение, выраженное в долях от 0 до 1, которое показывает, насколько мы близки к следующей доле.

`` /Script/HarmonixMetasound.MusicClockComponent:GetDistanceToNextBeat ``

## `` MusicClockComponent:GetSecondsFromBarOne ``

Время от такта 1 доли 1. Классическое "начало песни".
ПРИМЕЧАНИЕ: НЕ ВКЛЮЧАЕТ в себя время для тактов с вводным счётом и затактов.

`` /Script/HarmonixMetasound.MusicClockComponent:GetSecondsFromBarOne ``

## `` MusicClockComponent:GetSecondsIncludingCountIn ``

Время от начала созданного музыкального контента.
ПРИМЕЧАНИЕ: ВКЛЮЧАЕТ в себя время для тактов с вводным счётом и затактов.

`` /Script/HarmonixMetasound.MusicClockComponent:GetSecondsIncludingCountIn ``

## `` MusicClockComponent:GetSongRemainingMs ``

Возвращает оставшееся время до конца MIDI в миллисекундах на основе временной метки, соответствующей переданному эталонному времени

`` /Script/HarmonixMetasound.MusicClockComponent:GetSongRemainingMs ``

## `` MusicClockComponent:LoopedThisFrame ``

Возвращает true, если выполнялся поиск в заданной временной базе

`` /Script/HarmonixMetasound.MusicClockComponent:LoopedThisFrame ``

## `` MusicClockComponent:MsToBeat ``

Преобразовать мс в такт с указанием значений с плавающей запятой, с нулевым индексом

`` /Script/HarmonixMetasound.MusicClockComponent:MsToBeat ``

## `` MusicClockComponent:Pause ``

Приостановить часы на текущем времени

`` /Script/HarmonixMetasound.MusicClockComponent:Pause ``

## `` MusicClockComponent:SeekedThisFrame ``

Возвращает true, если выполнялся поиск в заданной временной базе

`` /Script/HarmonixMetasound.MusicClockComponent:SeekedThisFrame ``

## `` MusicClockComponent:SetTempoMapForWallClock ``

Задать карту темпа при работе без использования системных часов

`` /Script/HarmonixMetasound.MusicClockComponent:SetTempoMapForWallClock ``

## `` MusicClockComponent:Start ``

Запустить часы и начать отслеживать время воспроизведения музыки
То же самое, что и "Активировать"

`` /Script/HarmonixMetasound.MusicClockComponent:Start ``

## `` MusicClockComponent:Stop ``

Остановить часы и прекратить отслеживать время воспроизведения музыки
То же самое, что и "Деактивировать"

`` /Script/HarmonixMetasound.MusicClockComponent:Stop ``

## `` MusicParameterBlueprintLibrary:SetMusicLoopConfiguration ``

/ FMusicLoopConfiguration

`` /Script/HarmonixMetasound.MusicParameterBlueprintLibrary:SetMusicLoopConfiguration ``

## `` MusicParameterBlueprintLibrary:SetMusicSeekRequest ``

/ FMusicSeekRequest

`` /Script/HarmonixMetasound.MusicParameterBlueprintLibrary:SetMusicSeekRequest ``

## `` MusicParameterBlueprintLibrary:SetMusicTimestamp ``

/ FMusicTimestamp

`` /Script/HarmonixMetasound.MusicParameterBlueprintLibrary:SetMusicTimestamp ``

## `` MusicSource:IsPlaying ``

Производит источник в настоящее время музыкальное время или нет.

`` /Script/HarmonixMetasound.MusicSource:IsPlaying ``

## `` MusicSource:IsPreparing ``

Намерение источника запуститься в ожидании данных (к примеру, когда система MetaSound ещё не подключена).

`` /Script/HarmonixMetasound.MusicSource:IsPreparing ``

## `` MusicSource:IsStopped ``

Остановлен источник или нет (не производит время, положение равно нулю).

`` /Script/HarmonixMetasound.MusicSource:IsStopped ``

## `` MusicSource:Seek ``

Перейти к музыкальной позиции.
Для источника музыки в среде выполнения: преобразует временную метку в секунды с помощью карт песен и ищет источник времени.
Для источника музыки MetaSound: требуется поддержка интерфейса MetaSound (будет реализовано позже).

`` /Script/HarmonixMetasound.MusicSource:Seek ``

## `` MusicSource:SetSpeed ``

Задать множитель скорости воспроизведения (1,0 = нормальная скорость).
Для источника музыки в среде выполнения: устанавливает скорость на базовом ITimeSource.
Для источника музыки MetaSound: требуется поддержка интерфейса MetaSound (будет реализовано позже).

`` /Script/HarmonixMetasound.MusicSource:SetSpeed ``

## `` MusicSource:SetTempo ``

Установить темп в BPM.
Для сточника музыки в среде выполнения: напрямую изменяет базовые карты песен.
Для источника музыки MetaSound: требуется поддержка интерфейса MetaSound (будет реализовано позже).

`` /Script/HarmonixMetasound.MusicSource:SetTempo ``

## `` MusicSource:SetTimeSignature ``

Установить тактовый размер.
Для сточника музыки в среде выполнения: напрямую изменяет базовые карты песен.
Для источника музыки MetaSound: требуется поддержка интерфейса MetaSound (будет реализовано позже).

`` /Script/HarmonixMetasound.MusicSource:SetTimeSignature ``

## `` MusicSource:Start ``

---- Элементы управления транспортом ----
Воспроизведение принадлежит источнику. Потребители (UMusicClock) являются представлениями только для чтения.

`` /Script/HarmonixMetasound.MusicSource:Start ``

## `` MusicSourceBlueprintLibrary:CreateMusicClock ``

Создать метроном только для чтения, привязанный к источнику.

Метроном содержит слабую ссылку на источник: если источник
уничтожен, метроном будет корректно сообщать о состоянии остановки.
Метроном автоматически регистрируется в подсистеме обновления.

@param Source            Внешний объект для нового метронома (определяет время существования сборщика мусора).
@param Source            Источник музыки для наблюдения.
@return Созданный метроном или null, если источник недопустим.

`` /Script/HarmonixMetasound.MusicSourceBlueprintLibrary:CreateMusicClock ``

## `` MusicSourceBlueprintLibrary:CreateMusicSource ``

Создать источник музыки из настроек.

Тип структуры настроек определяет тип создаваемого источника.
Источник автоматически регистрируется в подсистеме обновления.

@param Outer             Внешний объект для нового источника (определяет время жизни системы очистки памяти).
@param Settings          Конфигурация, определяющая параметры и тип источника.
@return Созданный источник музыки или недопустимо, если создание выполнить не удалось.

`` /Script/HarmonixMetasound.MusicSourceBlueprintLibrary:CreateMusicSource ``

## `` MusicTempometerComponent:GetBarProgress ``

Ход выполнения текущего такта [0, 1).

`` /Script/HarmonixMetasound.MusicTempometerComponent:GetBarProgress ``

## `` MusicTempometerComponent:GetBarsIncludingCountIn ``

Такты с начала воспроизведения музыки. Включает в себя все
такты с вводным счётом и затакты (т. е. не может быть отрицательным в момент начала музыки,
а такт 1 доля 1 не могут быть равны пройдённому такту 0.0!

`` /Script/HarmonixMetasound.MusicTempometerComponent:GetBarsIncludingCountIn ``

## `` MusicTempometerComponent:GetBeatProgress ``

Проигрывание текущей доли [0, 1].

`` /Script/HarmonixMetasound.MusicTempometerComponent:GetBeatProgress ``

## `` MusicTempometerComponent:GetBeatsIncludingCountIn ``

Доли с начала воспроизведения музыки. Включает в себя все
такты с вводным счётом и затакты/доли (т. е. не может быть отрицательным в момент начала музыки,
а пройдённая доля 0.0 не может равняться временной метке такта 1 доли 1!

`` /Script/HarmonixMetasound.MusicTempometerComponent:GetBeatsIncludingCountIn ``

## `` MusicTempometerComponent:GetPreviousFrameSongPos ``

FSongPos, для которого поток игры ранее выдавал команды графической отрисовки.

`` /Script/HarmonixMetasound.MusicTempometerComponent:GetPreviousFrameSongPos ``

## `` MusicTempometerComponent:GetSecondsFromBarOne ``

Время в секундах с отметки 1 такта 1 музыки. Если в музыке есть такты с вводным счётом
или затакты, то при запуске музыки это число может быть отрицательным!

`` /Script/HarmonixMetasound.MusicTempometerComponent:GetSecondsFromBarOne ``

## `` MusicTempometerComponent:GetSecondsIncludingCountIn ``

Время в секундах с начала создания музыки в целом.
Включает в себя такты с вводным счётом и затакты (т. е. не может быть отрицательным
в момент начала музыки, а доля 1 такт 1 не могут иметь значение 0,0 секунды!

`` /Script/HarmonixMetasound.MusicTempometerComponent:GetSecondsIncludingCountIn ``

## `` MusicTempometerComponent:GetSongPos ``

FSongPos, для которого игровой поток в данный момент выдаёт команды графической отрисовки в соответствии с калибровочными данными.

`` /Script/HarmonixMetasound.MusicTempometerComponent:GetSongPos ``

## `` MusicTempometerComponent:GetTempo ``

Текущий темп (ударов в минуту).

`` /Script/HarmonixMetasound.MusicTempometerComponent:GetTempo ``

## `` MusicTempometerComponent:GetTimeSignatureDenominator ``

Знаменатель текущего тактового размера (соотношение длительности ноты и доли бита для простого индикатора).

`` /Script/HarmonixMetasound.MusicTempometerComponent:GetTimeSignatureDenominator ``

## `` MusicTempometerComponent:GetTimeSignatureNumerator ``

Числитель текущего тактового размера (биты на такт для простого индикатора).

`` /Script/HarmonixMetasound.MusicTempometerComponent:GetTimeSignatureNumerator ``

## `` MusicTempometerComponent:GetTimestamp ``

Текущий такт и доля в традиционном формате, где…
    - такт 1 доля 1 — начало песни.
    - такты ПЕРЕД тактом 1 являются тактами с вводным счётом или затактами.
    - доля всегда равна 1 или больше.

`` /Script/HarmonixMetasound.MusicTempometerComponent:GetTimestamp ``

## `` MusicTempometerComponent:SetClock ``

SetSongPosInterface позволяет задавать любой UObject с реализацией ISongPosInterface в качестве источника атрибута.

`` /Script/HarmonixMetasound.MusicTempometerComponent:SetClock ``

## `` MusicTempometerComponent:SetClockFromActor ``

SetSongPosInterfaceFromActor задаёт актора или первый из принадлежащих ему компонентов с реализацией ISongPosInterface в качестве источника атрибута.
BeginPlay вызывает это для актора-владельца, если источник ISongPosInterface не задан.

`` /Script/HarmonixMetasound.MusicTempometerComponent:SetClockFromActor ``

## `` MusicTempometerComponent:SetMaterialParameterCollection ``

Задать MaterialParameterCollection, параметры которого будут изменены.
Отсутствующие именованные параметры будут игнорироваться.

`` /Script/HarmonixMetasound.MusicTempometerComponent:SetMaterialParameterCollection ``

## `` MusicTimerManager:BP_AddTimer ``

Добавляет метроном.

@param TimerInterval  Конфигурация интервала таймера.
@param StartTime      Время начала. Для привязки к границам интервалов можно использовать функцию квантизации, расположенную ниже.
@param Timebase       Временная база, используемая для расчёта таймера.
@param bLooping       Зацикливать таймер или нет.
@param TimerDelegate  Делегат, выполняемый при срабатывании таймера.

`` /Script/HarmonixMetasound.MusicTimerManager:BP_AddTimer ``

## `` OffsetMusicSource:GetOffsetMs ``

Получить текущее смещение.

`` /Script/HarmonixMetasound.OffsetMusicSource:GetOffsetMs ``

## `` OffsetMusicSource:GetParentSource ``

Получить родительский источник.

`` /Script/HarmonixMetasound.OffsetMusicSource:GetParentSource ``

## `` OffsetMusicSource:SetOffsetMs ``

Задать смещение в миллисекундах. Положительное значение = впереди, отрицательное значение = позади.

`` /Script/HarmonixMetasound.OffsetMusicSource:SetOffsetMs ``

## `` OffsetMusicSource:SetParentSource ``

Установить родительский источник, из которого будет считываться это смещение.

`` /Script/HarmonixMetasound.OffsetMusicSource:SetParentSource ``

## `` RuntimeMusicSource:ClearLoopRegion ``

Очистить область цикла, отключив зацикливание.

`` /Script/HarmonixMetasound.RuntimeMusicSource:ClearLoopRegion ``

## `` RuntimeMusicSource:SetLoopRegionByBars ``

Задать область цикла по музыкальному времени.
@param StartBar   Такт, с которого начинается цикл (на основе 1, где такт 1 = начало песни).
@param NumBars    Количество тактов в цикле. Передать 0, чтобы отключить зацикливание.

`` /Script/HarmonixMetasound.RuntimeMusicSource:SetLoopRegionByBars ``

