# AvalancheSequence

[Все модули](README.md)

## `` AvaSequence:GetEndTime ``

Получает конечное время этой последовательности

`` /Script/AvalancheSequence.AvaSequence:GetEndTime ``

## `` AvaSequence:GetStartTime ``

Получает начальное время этой последовательности

`` /Script/AvalancheSequence.AvaSequence:GetStartTime ``

## `` AvaSequenceLibrary:MakeSingleFramePlaySettings ``

Вспомогательная функция для сборки настроек воспроизведения одиночного кадра

`` /Script/AvalancheSequence.AvaSequenceLibrary:MakeSingleFramePlaySettings ``

## `` AvaSequencePlaybackObject:ContinueSequencesByLabel ``

Активирует продолжение воспроизводимых последовательностей, соответствующих заданной метке
@param InSequenceLabel метка последовательностей для запуска продолжения
@return возвращает проигрыватели последовательностей, запустившие продолжение, или пустое значение, если активные проигрыватели отсутствуют

`` /Script/AvalancheSequence.AvaSequencePlaybackObject:ContinueSequencesByLabel ``

## `` AvaSequencePlaybackObject:ContinueSequencesByLabels ``

Активирует продолжение нескольких воспроизводимых последовательностей, заданных массивом меток последовательностей
@param InSequenceLabels массив меток последовательностей для запуска продолжения (должно быть активной воспроизводимой последовательностью)
@return возвращает массив проигрывателей последовательностей, запустивших продолжение. Может содержать недействительные или пустые записи, чтобы индекс каждого проигрывателя соответствовал меткам входных последовательностей

`` /Script/AvalancheSequence.AvaSequencePlaybackObject:ContinueSequencesByLabels ``

## `` AvaSequencePlaybackObject:ContinueSequencesByTag ``

Активирует продолжение всех последовательностей, соответствующих указанному тегу
param InTagHandle Тег для сопоставления
@param bInExactMatch Учитывать только последовательности с точным совпадением тега
@return Массив проигрывателей последовательностей, запустивших продолжение, содержащий только допустимые записи

`` /Script/AvalancheSequence.AvaSequencePlaybackObject:ContinueSequencesByTag ``

## `` AvaSequencePlaybackObject:GetAllSequencePlayers ``

Извлекает все активные проигрыватели последовательности

`` /Script/AvalancheSequence.AvaSequencePlaybackObject:GetAllSequencePlayers ``

## `` AvaSequencePlaybackObject:HasActiveSequencePlayers ``

Возвращает true, если есть активные проигрыватели последовательностей.

`` /Script/AvalancheSequence.AvaSequencePlaybackObject:HasActiveSequencePlayers ``

## `` AvaSequencePlaybackObject:PauseSequencesByLabel ``

Приостанавливает все проигрыватели последовательностей, соответствующих заданной метке
@param InSequenceLabel Метка приостанавливаемых последовательностей

`` /Script/AvalancheSequence.AvaSequencePlaybackObject:PauseSequencesByLabel ``

## `` AvaSequencePlaybackObject:PauseSequencesByLabels ``

Приостанавливает все проигрыватели последовательностей, соответствующих заданным меткам
@param InSequenceLabels Массив меток приостанавливаемых последовательностей (воспроизводимая последовательность должна быть активной)

`` /Script/AvalancheSequence.AvaSequencePlaybackObject:PauseSequencesByLabels ``

## `` AvaSequencePlaybackObject:PauseSequencesByTag ``

Приостанавливает все проигрыватели последовательностей, соответствующих указанному тегу
@param InTagHandle Тег для сопоставления
@param bInExactMatch Учитывать только последовательности с точным совпадением тега

`` /Script/AvalancheSequence.AvaSequencePlaybackObject:PauseSequencesByTag ``

## `` AvaSequencePlaybackObject:PlayScheduledSequences ``

Воспроизводит запланированные последовательности с настройками запланированного воспроизведения
@return массив игроков последовательности с возможными недействительными/null-записями, сохраняемый таким образом, чтобы каждый проигрыватель соответствовал в индексе запланированной последовательности, которую он воспроизводит

`` /Script/AvalancheSequence.AvaSequencePlaybackObject:PlayScheduledSequences ``

## `` AvaSequencePlaybackObject:PlaySequenceBySoftReference ``

Воспроизводит одну последовательность по её мягкой ссылке
@param InSequence Мягкая ссылка на воспроизводимую последовательность
@param InPlaySettings настройки, которые будут использоваться для воспроизведения
@return проигрыватель, созданный для последовательности, или значение null, если последовательность недействительна для воспроизведения

`` /Script/AvalancheSequence.AvaSequencePlaybackObject:PlaySequenceBySoftReference ``

## `` AvaSequencePlaybackObject:PlaySequencesByLabel ``

Воспроизводит все последовательности, имеющие указанную метку
@param InSequenceLabel метка последовательности для воспроизведения
@param InPlaySettings настройки, которые будут использоваться для воспроизведения
@return массив игроков последовательности с возможными недействительными/null-записями, сохраняемый таким образом, чтобы каждый проигрыватель соответствовал в индексе входной последовательности, которую он воспроизводит

`` /Script/AvalancheSequence.AvaSequencePlaybackObject:PlaySequencesByLabel ``

## `` AvaSequencePlaybackObject:PlaySequencesByLabels ``

Воспроизводит несколько последовательностей по массиву меток последовательностей
@param InSequenceLabels массив меток последовательности для воспроизведения
@param InPlaySettings настройки, которые будут использоваться для воспроизведения
@return массив игроков последовательности с возможными недействительными/null-записями, сохраняемый таким образом, чтобы каждый проигрыватель соответствовал в индексе входной последовательности, которую он воспроизводит

`` /Script/AvalancheSequence.AvaSequencePlaybackObject:PlaySequencesByLabels ``

## `` AvaSequencePlaybackObject:PlaySequencesBySoftReference ``

Воспроизводит несколько последовательностей по их мягкой ссылке
@param InSequences массив последовательностей мягких ссылок для воспроизведения
@param InPlaySettings настройки, которые будут использоваться для воспроизведения
@return массив игроков последовательности с возможными недействительными/null-записями, сохраняемый таким образом, чтобы каждый проигрыватель соответствовал в индексе входной последовательности, которую он воспроизводит

`` /Script/AvalancheSequence.AvaSequencePlaybackObject:PlaySequencesBySoftReference ``

## `` AvaSequencePlaybackObject:PlaySequencesByTag ``

Воспроизводит все последовательности, соответствующие заданным тегам игрового процесса.
@param InTagHandle тег для сопоставления
@param bInExactMatch учитывать только последовательности с точным совпадением тега
@param InPlaySettings настройки воспроизведения
@return Возвращает массив проигрывателей последовательности, в котором сохраняются только действительные записи

`` /Script/AvalancheSequence.AvaSequencePlaybackObject:PlaySequencesByTag ``

## `` AvaSequencePlaybackObject:StopSequencesByLabel ``

Останавливает воспроизведение всех последовательностей с заданной меткой
@param InSequenceLabel Метка останавливаемых последовательностей

`` /Script/AvalancheSequence.AvaSequencePlaybackObject:StopSequencesByLabel ``

## `` AvaSequencePlaybackObject:StopSequencesByLabels ``

Останавливает воспроизведение всех последовательностей с заданными метками
@param InSequenceLabels Массив меток останавливаемых последовательностей (должны быть активными воспроизводимыми последовательностями)

`` /Script/AvalancheSequence.AvaSequencePlaybackObject:StopSequencesByLabels ``

## `` AvaSequencePlaybackObject:StopSequencesByTag ``

Останавливает воспроизведение всех последовательностей, соответствующих указанному тегу
@param InTagHandle Тег для сопоставления
@param bInExactMatch Учитывать только последовательности с точным совпадением тега

`` /Script/AvalancheSequence.AvaSequencePlaybackObject:StopSequencesByTag ``

