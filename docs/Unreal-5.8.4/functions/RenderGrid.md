# RenderGrid

[Все модули](README.md)

## `` RenderGrid:CreateAndAddNewRenderGridJob ``

Создаёт новое задание и добавляет его в эту решётку. *

`` /Script/RenderGrid.RenderGrid:CreateAndAddNewRenderGridJob ``

## `` RenderGrid:CreateTempRenderGridJob ``

Создаёт новое задание. Это задание не будет добавлено в решётку, поэтому оно в конечном итоге будет очищено. *

`` /Script/RenderGrid.RenderGrid:CreateTempRenderGridJob ``

## `` RenderGrid:DoesJobIdExist ``

Определяет, существует ли задание с данным идентификатором уже в этой решётке. *

`` /Script/RenderGrid.RenderGrid:DoesJobIdExist ``

## `` RenderGrid:DuplicateAndAddRenderGridJob ``

Копировать указанную задачу в решётку. *

`` /Script/RenderGrid.RenderGrid:DuplicateAndAddRenderGridJob ``

## `` RenderGrid:GenerateNewGuid ``

Случайным образом создаёт новый ГУИД.

`` /Script/RenderGrid.RenderGrid:GenerateNewGuid ``

## `` RenderGrid:GenerateNextJobId ``

Генерирует уникальный идентификатор задания, находя наибольший в данный момент идентификатор задания и увеличивая его на единицу. *

`` /Script/RenderGrid.RenderGrid:GenerateNextJobId ``

## `` RenderGrid:GenerateUniqueRandomJobId ``

Генерирует уникальный идентификатор задания за счёт регистрации текущего времени, а также 16 случайных байтов и их преобразования в строку base64. *

`` /Script/RenderGrid.RenderGrid:GenerateUniqueRandomJobId ``

## `` RenderGrid:GetGuid ``

Возвращает ГУИД, генерируемый случайным образом при создании.

`` /Script/RenderGrid.RenderGrid:GetGuid ``

## `` RenderGrid:ReceiveBeginBatchRender ``

Событие начала пакетной отрисовки.

Здесь, например, можно получить задания из внешнего источника и добавить их в очередь.

`` /Script/RenderGrid.RenderGrid:ReceiveBeginBatchRender ``

## `` RenderGrid:ReceiveBeginEditor ``

Событие для ситуации открытия этого ресурса в редакторе. Ресурс также будет закрыт и заново открыт в ходе компиляции схемы.

Здесь можно, например, получить задания из внешнего источника и заменить ими текущие задания этого ресурса решётки отрисовки.

`` /Script/RenderGrid.RenderGrid:ReceiveBeginEditor ``

## `` RenderGrid:ReceiveBeginJobRender ``

Событие начала отрисовки задания.

Здесь, например, можно изменить элементы изменения примера в мире в соответствии с содержанием задачи.

`` /Script/RenderGrid.RenderGrid:ReceiveBeginJobRender ``

## `` RenderGrid:ReceiveBeginViewportRender ``

Событие, наступающее при начале отрисовки задания для режима просмотра окна просмотра.

Это событие будет активироваться в каждом кадре, пока открыт режим просмотра окна просмотра.

Здесь, например, можно изменить элементы изменения примера в мире в соответствии с содержанием задачи.

`` /Script/RenderGrid.RenderGrid:ReceiveBeginViewportRender ``

## `` RenderGrid:ReceiveEndBatchRender ``

Событие завершения пакетной отрисовки.

Здесь можно выполнить необходимую очистку в конце пакетной отрисовки.

`` /Script/RenderGrid.RenderGrid:ReceiveEndBatchRender ``

## `` RenderGrid:ReceiveEndEditor ``

Событие для ситуации закрытия этого ресурса в редакторе. Ресурс также будет закрыт и заново открыт в ходе компиляции схемы.

Здесь можно выполнить необходимую очистку в конце редактирования этого ресурса решётки отрисовки.

`` /Script/RenderGrid.RenderGrid:ReceiveEndEditor ``

## `` RenderGrid:ReceiveEndJobRender ``

Событие, наступающее по завершении отрисовки задания.

Здесь вы можете выполнить очистку после отрисовки задания,
например, отменить изменения, внесённые в мир для этого задания.

`` /Script/RenderGrid.RenderGrid:ReceiveEndJobRender ``

## `` RenderGrid:ReceiveEndViewportRender ``

Событие, наступающее по завершении отрисовки задания для режима просмотра окна просмотра.

Это событие будет активироваться в каждом кадре, пока открыт режим просмотра окна просмотра.

Здесь вы можете выполнить очистку после отрисовки задания,
например, отменить изменения, внесённые в мир для этого задания.

`` /Script/RenderGrid.RenderGrid:ReceiveEndViewportRender ``

## `` RenderGrid:ReceiveTick ``

Событие такта. Будет выполняться только когда ресурс открыт в редакторе.

`` /Script/RenderGrid.RenderGrid:ReceiveTick ``

## `` RenderGrid:Render ``

Выполняет отрисовку всех активных заданий в этой решётке отрисовки.

`` /Script/RenderGrid.RenderGrid:Render ``

## `` RenderGrid:RenderJob ``

Выполняет отрисовку указанного задания в этой решётке отрисовки.

`` /Script/RenderGrid.RenderGrid:RenderJob ``

## `` RenderGrid:RenderJobSingleFrame ``

Выполняет отрисовку указанного задания в этой решётке отрисовки. Отрисовывает только один кадр.

`` /Script/RenderGrid.RenderGrid:RenderJobSingleFrame ``

## `` RenderGrid:RenderJobSingleFramePosition ``

Выполняет отрисовку указанного задания в этой решётке отрисовки. Отрисовывает только один кадр. Номер отрисовываемого кадра определяется положением FramePosition (0,0 — первый кадр, 1,0 — последний кадр, 0,5 — кадр посередине и т. д.).

`` /Script/RenderGrid.RenderGrid:RenderJobSingleFramePosition ``

## `` RenderGrid:RenderJobs ``

Выполняет отрисовку всех заданий в этой решётке отрисовки.

`` /Script/RenderGrid.RenderGrid:RenderJobs ``

## `` RenderGrid:RenderJobsSingleFrame ``

Выполняет отрисовку всех заданий в этой решётке отрисовки. Отрисовывает только один кадр каждого задания.

`` /Script/RenderGrid.RenderGrid:RenderJobsSingleFrame ``

## `` RenderGrid:RenderJobsSingleFramePosition ``

Выполняет отрисовку всех заданий в этой решётке отрисовки. Отрисовывает только один кадр каждого задания. Номер отрисовываемого кадра определяется положением FramePosition (0,0 — первый кадр, 1,0 — последний кадр, 0,5 — кадр посередине и т. д.).

`` /Script/RenderGrid.RenderGrid:RenderJobsSingleFramePosition ``

## `` RenderGrid:RenderSingleFrame ``

Выполняет отрисовку всех активных заданий в этой решётке отрисовки. Отрисовывает только один кадр каждого задания.

`` /Script/RenderGrid.RenderGrid:RenderSingleFrame ``

## `` RenderGrid:RenderSingleFramePosition ``

Выполняет отрисовку всех активных заданий в этой решётке отрисовки. Отрисовывает только один кадр каждого задания. Номер отрисовываемого кадра определяется положением FramePosition (0,0 — первый кадр, 1,0 — последний кадр, 0,5 — кадр посередине и т. д.).

`` /Script/RenderGrid.RenderGrid:RenderSingleFramePosition ``

## `` RenderGrid:ReorderRenderGridJob ``

Перемещает указанную задачу в данной решётке в положение указанной размещённой задачи. *

`` /Script/RenderGrid.RenderGrid:ReorderRenderGridJob ``

## `` RenderGrid:ToDebugString ``

Получает представление строки для этого объекта. Функция должна использоваться только для записи в журнал/отладки.

`` /Script/RenderGrid.RenderGrid:ToDebugString ``

## `` RenderGridJob:GenerateNewGuid ``

Случайным образом создаёт новый ГУИД.

`` /Script/RenderGrid.RenderGridJob:GenerateNewGuid ``

## `` RenderGridJob:GetDuration ``

Получает рассчитанную продолжительность в секундах, если это возможно.

`` /Script/RenderGrid.RenderGridJob:GetDuration ``

## `` RenderGridJob:GetEndFrame ``

Получает рассчитанный конечный кадр, если это возможно.

`` /Script/RenderGrid.RenderGridJob:GetEndFrame ``

## `` RenderGridJob:GetEndTime ``

Получает рассчитанное конечное время, если это возможно.

`` /Script/RenderGrid.RenderGridJob:GetEndTime ``

## `` RenderGridJob:GetGuid ``

Возвращает ГУИД, генерируемый случайным образом при создании.

`` /Script/RenderGrid.RenderGridJob:GetGuid ``

## `` RenderGridJob:GetOutputAspectRatio ``

Получает соотношение сторон, с которым будет отрисовываться это задание.

`` /Script/RenderGrid.RenderGridJob:GetOutputAspectRatio ``

## `` RenderGridJob:GetOutputResolution ``

Получает разрешение, с которым будет отрисовываться это задание.

`` /Script/RenderGrid.RenderGridJob:GetOutputResolution ``

## `` RenderGridJob:GetStartFrame ``

Получает рассчитанный начальный кадр, если это возможно.

`` /Script/RenderGrid.RenderGridJob:GetStartFrame ``

## `` RenderGridJob:GetStartTime ``

Получает рассчитанное начальное время, если это возможно.

`` /Script/RenderGrid.RenderGridJob:GetStartTime ``

## `` RenderGridJob:MatchesSearchTerm ``

Проверяет, содержит ли задание данные, соответствующие критериям поиска.

`` /Script/RenderGrid.RenderGridJob:MatchesSearchTerm ``

## `` RenderGridJob:ToDebugString ``

Получает представление строки для этого объекта. Функция должна использоваться только для записи в журнал/отладки.

`` /Script/RenderGrid.RenderGridJob:ToDebugString ``

## `` RenderGridQueue:AddJob ``

Помещает указанную задачу в очередь.

`` /Script/RenderGrid.RenderGridQueue:AddJob ``

## `` RenderGridQueue:Cancel ``

Отменяет текущее и оставшиеся в очереди задания. Основывается на внутренней реализации конвейера видеоролика относительно отмены задания: повлияет ли это на остановку отрисовки текущего задания решётки отрисовки. Всегда предотвращает отрисовку новых заданий решётки отрисовки.

`` /Script/RenderGrid.RenderGridQueue:Cancel ``

## `` RenderGridQueue:CloseEditorOnCompletion ``

Вызвать эту функцию, чтобы закрыть редактор по завершении всех очередей отрисовки. Эта функция должна быть вызвана только один раз.

`` /Script/RenderGrid.RenderGridQueue:CloseEditorOnCompletion ``

## `` RenderGridQueue:GenerateNewGuid ``

Случайным образом создаёт новый ГУИД.

`` /Script/RenderGrid.RenderGridQueue:GenerateNewGuid ``

## `` RenderGridQueue:GetCurrentlyRenderingJob ``

Извлекает задание решётки текущей отрисовки, может возвращать значение NULL.

`` /Script/RenderGrid.RenderGridQueue:GetCurrentlyRenderingJob ``

## `` RenderGridQueue:GetCurrentlyRenderingQueue ``

Возвращает очередь текущей отрисовки или значение NULL, если в данный момент отрисовка не выполняется.

`` /Script/RenderGrid.RenderGridQueue:GetCurrentlyRenderingQueue ``

## `` RenderGridQueue:GetGuid ``

Возвращает ГУИД, генерируемый случайным образом при создании.

`` /Script/RenderGrid.RenderGridQueue:GetGuid ``

## `` RenderGridQueue:GetJobStatus ``

Получает статус отрисовки указанного задания решётки отрисовки. Вернёт пустую строку, если это задание не будет найдено в указанной очереди.

`` /Script/RenderGrid.RenderGridQueue:GetJobStatus ``

## `` RenderGridQueue:GetJobStatusPercentage ``

Возвращает процент от статуса отрисовки данного задания решётки отрисовки. Вернёт значение 0, если это задание не будет найдено в указанной очереди.

`` /Script/RenderGrid.RenderGridQueue:GetJobStatusPercentage ``

## `` RenderGridQueue:GetJobs ``

Возвращает все задания, которые были и будут отрисовываться.

`` /Script/RenderGrid.RenderGridQueue:GetJobs ``

## `` RenderGridQueue:GetJobsCompletedCount ``

Возвращает количество заданий с завершённой отрисовкой. По сути, просто возвращает значение параметра [Получить количество заданий] за вычетом значения параметра [Получить оставшееся количество заданий].

`` /Script/RenderGrid.RenderGridQueue:GetJobsCompletedCount ``

## `` RenderGridQueue:GetJobsCount ``

Возвращает количество заданий, которые были и будут отрисовываться.

`` /Script/RenderGrid.RenderGridQueue:GetJobsCount ``

## `` RenderGridQueue:GetJobsRemainingCount ``

Возвращает количество заданий, которые ещё предстоит отрисовать, включая задание, отрисовка которого выполняется в данный момент.

`` /Script/RenderGrid.RenderGridQueue:GetJobsRemainingCount ``

## `` RenderGridQueue:GetRemainingRenderingQueuesCount ``

Возвращает количество очередей отрисовки, которые в данный момент находятся в ожидании. Сюда также входит текущая очередь отрисовки.

`` /Script/RenderGrid.RenderGridQueue:GetRemainingRenderingQueuesCount ``

## `` RenderGridQueue:GetRenderGrid ``

Получает состояние отрисовки указанного задания решётки отрисовки.

`` /Script/RenderGrid.RenderGridQueue:GetRenderGrid ``

## `` RenderGridQueue:GetStatus ``

Возвращает статус процесса отрисовки.

`` /Script/RenderGrid.RenderGridQueue:GetStatus ``

## `` RenderGridQueue:GetStatusPercentage ``

Возвращает процент завершённых заданий, включая ход выполнения задания, которое в данный момент отрисовывается.

`` /Script/RenderGrid.RenderGridQueue:GetStatusPercentage ``

## `` RenderGridQueue:IsCanceled ``

Возвращает значение true, если эта очередь была отменена.

`` /Script/RenderGrid.RenderGridQueue:IsCanceled ``

## `` RenderGridQueue:IsCurrentlyRendering ``

Возвращает значение true, если эта очередь отрисовывается в данный момент, и false, если её отрисовка не началась, она ожидает в очереди или её отрисовка завершилась.

`` /Script/RenderGrid.RenderGridQueue:IsCurrentlyRendering ``

## `` RenderGridQueue:IsFinished ``

Возвращает значение true, если эта очередь была отменена.

`` /Script/RenderGrid.RenderGridQueue:IsFinished ``

## `` RenderGridQueue:IsPaused ``

Возвращает значение true, если эта очередь была приостановлена в данный момент.

`` /Script/RenderGrid.RenderGridQueue:IsPaused ``

## `` RenderGridQueue:IsStarted ``

Возвращает значение true, если эта очередь была начата.

`` /Script/RenderGrid.RenderGridQueue:IsStarted ``

## `` RenderGridQueue:Pause ``

Приостанавливает очередь.

`` /Script/RenderGrid.RenderGridQueue:Pause ``

## `` RenderGridQueue:Resume ``

Возобновляет очередь.

`` /Script/RenderGrid.RenderGridQueue:Resume ``

## `` RenderGridQueue:ToDebugString ``

Получает представление строки для этого объекта. Функция должна использоваться только для записи в журнал/отладки.

`` /Script/RenderGrid.RenderGridQueue:ToDebugString ``

