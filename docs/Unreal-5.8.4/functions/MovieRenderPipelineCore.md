# MovieRenderPipelineCore

[Все модули](README.md)

## `` MovieGraphBlueprintLibrary:GetBackbufferResolution ``

Получает разрешение, с которым кадры будут фактически отображаться в MRG, которое включает такие факторы, как переполнение и замощение
@param       IInEvaluatedGraph        — Граф, который оценивается и обеспечивает контекст для определения разрешения
@param       DefaultOverscan         — Переполнение по умолчанию, которое будет использоваться, если в настройках камеры нет значения переопределения переполнения, от 0,0 до 1,0
@param       CameraAspectRatio       — Соотношение сторон камеры. Установите значение ноль, чтобы адаптировать разрешение под соотношение сторон
                                                               выходного разрешения (в противном случае оно будет подстраиваться под соотношение сторон в настройках конфигурации).
@return                                              — Возвращает разрешение отрисованного кадра

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetBackbufferResolution ``

## `` MovieGraphBlueprintLibrary:GetCompletionPercentage ``

Получает процент завершения конвейера в диапазоне 0–1

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetCompletionPercentage ``

## `` MovieGraphBlueprintLibrary:GetCurrentAperture ``

Получает диафрагму используемой в данный момент камеры.
@param        InMovieGraphPipeline    - Конвейер, из которого можно получить информацию о камере.

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetCurrentAperture ``

## `` MovieGraphBlueprintLibrary:GetCurrentCineCamera ``

Получает активную в данный момент кинокамеру или nullptr, если она не найдена.
@param        InMovieGraphPipeline    - Конвейер, из которого можно получить данные о камере.

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetCurrentCineCamera ``

## `` MovieGraphBlueprintLibrary:GetCurrentExecutorShot ``

Получает снимок, отрисовку которого выполняет граф (если отрисовка не началась или перешла в финальную стадию, выводится nullptr!)

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetCurrentExecutorShot ``

## `` MovieGraphBlueprintLibrary:GetCurrentFocalLength ``

Получает фокусное расстояние используемой в данный момент камеры.
@param        InMovieGraphPipeline    - Конвейер, из которого можно получить информацию о камере.

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetCurrentFocalLength ``

## `` MovieGraphBlueprintLibrary:GetCurrentFocusDistance ``

Получает расстояние фокусировки используемой в данный момент камеры.
@param        InMovieGraphPipeline    - Конвейер, из которого можно получить информацию о камере.

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetCurrentFocusDistance ``

## `` MovieGraphBlueprintLibrary:GetCurrentPlayWorld ``

Возвращает текущий игровой мир (PIE или игра). Полезно, когда Blueprint не имеет объекта контекста мира,
например в обратных вызовах MovieGraphScriptBase. Возвращает nullptr, если игровой мир не активен.

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetCurrentPlayWorld ``

## `` MovieGraphBlueprintLibrary:GetCurrentSegmentName ``

Получает название фрагмента (эпизода), отрисовываемого в данный момент.
@param        InMovieGraphPipeline    - Конвейер, из которого можно получить информацию о фрагменте.

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetCurrentSegmentName ``

## `` MovieGraphBlueprintLibrary:GetCurrentSegmentState ``

Получает состояние фрагмента (эпизода), отрисовываемого в данный момент.
@param        InMovieGraphPipeline    - Конвейер, из которого можно получить информацию о фрагменте.

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetCurrentSegmentState ``

## `` MovieGraphBlueprintLibrary:GetCurrentSegmentWorkMetrics ``

Получает рабочие показатели для фрагмента (эпизода), отрисовываемого в данный момент.
@param        InMovieGraphPipeline    - Конвейер, из которого можно получить информацию о фрагменте.

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetCurrentSegmentWorkMetrics ``

## `` MovieGraphBlueprintLibrary:GetCurrentShotFrameNumber ``

Получает количество кадров текущей отрисовки на уровне эпизода.
@param        InMovieGraphPipeline    - Конвейер, из которого можно получить информацию о количестве кадров.

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetCurrentShotFrameNumber ``

## `` MovieGraphBlueprintLibrary:GetCurrentShotTimecode ``

Получает временной код текущей отрисовки на уровне эпизода.
@param        InMovieGraphPipeline    - Конвейер, из которого можно получить информацию о временном коде.

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetCurrentShotTimecode ``

## `` MovieGraphBlueprintLibrary:GetCurrentVersionNumber ``

Получает номер кэшированной версии, рассчитанный для текущего снимка. Он зависит от того, где именно использовался токен версии в выводе имени файла.
Так, если {version} идёт до {shot_name}, то для всех снимков будет использоваться один номер версии, а если после — для каждого снимка может
использоваться свой номер версии (наибольший найденный номер для этого конкретного снимка). Эта функция должна получить номер, использованный на
шаге записи имени файла.

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetCurrentVersionNumber ``

## `` MovieGraphBlueprintLibrary:GetDesiredOutputResolution ``

Получает необходимое выходное разрешение для графа отрисовки фильма, указанное пользователем. Не включает ограничения на переполнение, замощение или соотношение сторон
и является целевым разрешением, которое конвейер обычно выводит (например, при обрезке переполнения в форматах, отличающихся от EXR). Использовать GetOverscannedResolution или
GetBackbufferResolution для получения разрешений, учитывающих переполнение и замощение соответственно
@param       InEvaluatedGraph        - Оцениваемый граф, который будет обеспечивать контекст для преобразования разрешения
@param       CameraAspectRatio       — Соотношение сторон камеры. Установите значение ноль, чтобы адаптировать разрешение под соотношение сторон
                                                               выходного разрешения (в противном случае оно будет подстраиваться под соотношение сторон в настройках конфигурации).
@return                                              — Желаемое выходное разрешение

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetDesiredOutputResolution ``

## `` MovieGraphBlueprintLibrary:GetEffectiveFrameRate ``

Если InNode является допустимым, проверяет предоставленный OutputsettingNode, чтобы определить, намеревается ли он переопределить
частоту кадров, и если да, возвращает переопределённую частоту кадров. Если nullptr или флажок
bOverride_bUseCustomFrameRate не установлен, возвращается InDefaultrate.
@param        InNode                  — Настройка для проверки при пользовательской частоте кадров (необязательно).
@param        InDefaultRate   — Частота кадров, используемая при значении узла nullptr или отсутствии намерения переопределить частоту.
@return                                       — Действительная частота кадров (с учётом намерения узла переопределить её).

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetEffectiveFrameRate ``

## `` MovieGraphBlueprintLibrary:GetEffectiveOutputResolution ``

Если процент нерабочей области больше 0, отрисовываются дополнительные пиксели. Эта функция возвращает разрешение с учётом переполнения.
@param        InEvaluatedGraph        - Граф, для которого выполняется расчёт, обеспечивающий контекст для преобразования разрешения
@param        DefaultOverscan         - Переполнение по умолчанию, используемое при отсутствии настроек камеры, которые обеспечивают значением переопределения при переполнении от 0,0 до 1,0
@return                                               - Выходное разрешение с учётом переполнения

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetEffectiveOutputResolution ``

## `` MovieGraphBlueprintLibrary:GetEstimatedTimeRemaining ``

Получить приблизительное количество времени, остающегося для текущего конвейера. Определяется на основе отношения
общего количества образцов для отрисовки к уже отрисованным образцам. Выдаёт неточное значение при использовании замедления времени
и повышает точность в ходе отрисовки.
@param        InMovieGraphPipeline    - Конвейер для получения оценки времени.
@param        OutEstimate                             - Полученная оценка или FTimespan(), если значение оценки недопустимое.
@return                                                       - Имеет значение true, если можно рассчитать правильную оценку, или false, если для расчёта ещё не всё готово (т. е. не выполнена отрисовка достаточного количества образцов)

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetEstimatedTimeRemaining ``

## `` MovieGraphBlueprintLibrary:GetJobAuthor ``

Получает автора текущего задания или имя пользователя, вошедшего в систему, если у задания не указан автор.
@param        InMovieGraphPipeline    - Конвейер, из которого можно получить автора задания.

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetJobAuthor ``

## `` MovieGraphBlueprintLibrary:GetJobInitializationTime ``

Получает время инициализации задания.
@param        InMovieGraphPipeline    - Конвейер, из которого можно получить время инициализации задания.

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetJobInitializationTime ``

## `` MovieGraphBlueprintLibrary:GetJobName ``

Получает название текущего задания.
@param        InMovieGraphPipeline    - Конвейер, из которого можно получить название задания.

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetJobName ``

## `` MovieGraphBlueprintLibrary:GetOverallOutputFrames ``

Определяет общее текущее количество кадров и общее количество кадров.
@param        InMovieGraphPipeline    - Конвейер, из которого можно получить информацию о кадре.@param        OutCurrentIndex                 - Текущее количество кадров.
@param        OutTotalCount                   - Общее количество кадров.

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetOverallOutputFrames ``

## `` MovieGraphBlueprintLibrary:GetOverallSegmentCounts ``

Получает количество фрагментов (эпизодов), которые будут отрисованы.
@param        InMovieGraphPipeline    - Конвейер, из которого можно получить информацию о фрагменте.

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetOverallSegmentCounts ``

## `` MovieGraphBlueprintLibrary:GetOverscanCropRectangle ``

Получает прямоугольник, который обрезает все переполнения, применённые к сцене. Если переполнение отсутствует, возвращаемый прямоугольник будет соответствовать прямоугольнику резервного буфера
@param InEvaluatedGraph              — Граф, который оценивается и обеспечивает контекст для определения разрешения
@param DefaultOverscan               — Переполнение по умолчанию, которое будет использоваться, если в настройках камеры нет значения переопределения переполнения, от 0,0 до 1,0
@param       CameraAspectRatio       — Соотношение сторон камеры. Установите значение ноль, чтобы адаптировать разрешение под соотношение сторон
                                                               выходного разрешения (в противном случае оно будет подстраиваться под соотношение сторон в настройках конфигурации).
@return                                              — Возвращает прямоугольник обрезки, разрешение которого соответствует запрошенному выходному разрешению

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetOverscanCropRectangle ``

## `` MovieGraphBlueprintLibrary:GetOverscannedResolution ``

Получает требуемое выходное разрешение, масштабированное по любому сконфигурированному переполнению для графа отрисовки фильма
@param        InEvaluatedGraph        — Граф, который оценивается и обеспечивает контекст для определения разрешения
@param        DefaultOverscan         — Переполнение по умолчанию, которое будет использоваться, если в настройках камеры нет значения переопределения переполнения, от 0,0 до 1,0
@param        CameraAspectRatio       — Соотношение сторон камеры. Установите значение ноль, чтобы адаптировать разрешение под соотношение сторон
                                                                выходного разрешения (в противном случае оно будет подстраиваться под соотношение сторон в настройках конфигурации).
@return                                               — Возвращает разрешение, масштабированное по переполнению

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetOverscannedResolution ``

## `` MovieGraphBlueprintLibrary:GetPipelineState ``

Получить текущее состояние указанного конвейера. Для получения подробной информации о каждом состоянии см. EMovieRenderPipelineState.
@param        InMovieGraphPipeline    - Конвейер, для которого можно получить состояние.
@return                                                       - Текущее состояние.

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetPipelineState ``

## `` MovieGraphBlueprintLibrary:GetRootFrameNumber ``

Получает количество кадров текущей отрисовки на уровне корня (последовательности).
@param        InMovieGraphPipeline    - Конвейер, из которого можно получить информацию о количестве кадров.

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetRootFrameNumber ``

## `` MovieGraphBlueprintLibrary:GetRootTimecode ``

Получает временной код текущей отрисовки на уровне корня (последовательности).
@param        InMovieGraphPipeline    - Конвейер, из которого можно получить информацию о временном коде.

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:GetRootTimecode ``

## `` MovieGraphBlueprintLibrary:IsNamedResolutionValid ``

Служебная функция для проверки допустимости заданного названия профиля разрешения, поскольку NamedResolutionFromProfile
выдаст исключение kismet, но схемы на самом деле не смогут пытаться перехватить его.

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:IsNamedResolutionValid ``

## `` MovieGraphBlueprintLibrary:NamedResolutionFromProfile ``

Создать именованное разрешение на основе имени профиля. Выдаёт исключение Kismet, если имя профиля не найдено.
Известные профили можно найти в CDO UMovieGraphProjectSettings.

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:NamedResolutionFromProfile ``

## `` MovieGraphBlueprintLibrary:NamedResolutionFromSize ``

Создать именованное разрешение на основе данного разрешения. Данное именованное разрешение будет называться "Custom".

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:NamedResolutionFromSize ``

## `` MovieGraphBlueprintLibrary:ResolveFilenameFormatArguments ``

Принимает строку формата графа видеоролика (в виде {token}), а также список параметров (обычно получаемых из запущенного UMovieGraphPipeline) и
преобразует их в путь к файлу. Неизвестные токены игнорируются. Выбор токенов, которые можно разрешить, зависит от содержимого InParams; токены из настроек
требуют предоставления рассчитанной конфигурации и т. д.
@param        InFormatString — форматная строка для попытки разрешения. Оставить пустым, если необходимо заполнить только аргументы формата.
@param        InParams — список параметров для использования в качестве исходных данных на этапе разрешения. Обычно берётся из экземпляра UMovieGraphPipeline,
но здесь принимает (в основном) POD, чтобы эту функцию можно было использовать за пределами среды выполнения отрисовки.
@param        OutMergedFormatArgs — набор пар ключ-значение (KVP), включающий как формат имени файла, так и метаданные файла, сгенерированные в результате выполнения. Эта функция предусмотрена на случай, если вам
потребуется разрешить строку самостоятельно с использованием конечного набора данных.
@return — разрешённая строка пути к файлу. Если InFormatString пуста, возвращает пустую строку.

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:ResolveFilenameFormatArguments ``

## `` MovieGraphBlueprintLibrary:ResolveFormatArguments ``

Работает так же, как ResolveFilenameFormatArguments(): единственным исключением является то, что эта версия не преобразует форматную строку в
путь к файлу (можно передать любую форматную строку, не обязательно путь).

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:ResolveFormatArguments ``

## `` MovieGraphBlueprintLibrary:ResolveVersionNumber ``

Если номер версии явно указан в узле настройки вывода, возвращает его. В противном случае просматривает
выходной каталог для определения наивысшей существующей версии (и увеличивает её на один, если для bGetNextVersion установлено значение
true). Возвращает значение –1, если не удалось определить версию.

`` /Script/MovieRenderPipelineCore.MovieGraphBlueprintLibrary:ResolveVersionNumber ``

## `` MovieGraphBurnInWidget:UpdateForGraph ``

Вызывается для первого временного и первого пространственного образца для каждого выходного кадра.
@param        InGraphPipeline         Конвейер графа, для которого предусмотрено встраивание. Он будет оставаться неизменным в течение всего времени действия встроенного виджета.
@param        InEvaluatedConfig       Граф, для которого выполнялся расчёт и который использовался для создания выходного кадра.

`` /Script/MovieRenderPipelineCore.MovieGraphBurnInWidget:UpdateForGraph ``

## `` MovieGraphCollection:AddConditionGroup ``

Добавляет новую группу условий в коллекцию и возвращает указатель на неё. Коллекция содержит созданную
группу условий.

`` /Script/MovieRenderPipelineCore.MovieGraphCollection:AddConditionGroup ``

## `` MovieGraphCollection:EvaluateActorsAndComponents ``

Получает совпадающие акторы и компоненты путём самостоятельного расчёта групп условий и выполнения операций над
результатами групп условий (например, объединение групп условий A и B).

`` /Script/MovieRenderPipelineCore.MovieGraphCollection:EvaluateActorsAndComponents ``

## `` MovieGraphCollection:GetCollectionName ``

Получает название коллекции, отображаемое в интерфейсе.

`` /Script/MovieRenderPipelineCore.MovieGraphCollection:GetCollectionName ``

## `` MovieGraphCollection:GetConditionGroups ``

Получает все группы условий, содержащиеся в коллекции.

`` /Script/MovieRenderPipelineCore.MovieGraphCollection:GetConditionGroups ``

## `` MovieGraphCollection:MoveConditionGroupToIndex ``

Переместить указанную группу условий в новый индекс в коллекции. Возвращает значение false, если группа условий не найдена или указанный
индекс недействителен, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphCollection:MoveConditionGroupToIndex ``

## `` MovieGraphCollection:RemoveConditionGroup ``

Удаляет указанную группу условий из коллекции (если она существует). При ошибке возвращает значение false, в противном случае — true.
Одновременно удаляет все дочерние запросы, принадлежащие к этой группе.

`` /Script/MovieRenderPipelineCore.MovieGraphCollection:RemoveConditionGroup ``

## `` MovieGraphCollection:SetCollectionName ``

Задаёт название коллекции, отображаемое в интерфейсе.

`` /Script/MovieRenderPipelineCore.MovieGraphCollection:SetCollectionName ``

## `` MovieGraphCollectionModifier:AddCollection ``

Добавить коллекцию в существующий набор коллекций в данном модификаторе.

`` /Script/MovieRenderPipelineCore.MovieGraphCollectionModifier:AddCollection ``

## `` MovieGraphCollectionModifier:GetCollections ``

Получает все коллекции, которые используют данный модификатор.

`` /Script/MovieRenderPipelineCore.MovieGraphCollectionModifier:GetCollections ``

## `` MovieGraphCollectionModifier:SetCollections ``

Перезаписывает существующие коллекции на предоставленный массив коллекций.

`` /Script/MovieRenderPipelineCore.MovieGraphCollectionModifier:SetCollections ``

## `` MovieGraphConditionGroup:AddQuery ``

Добавляет новый запрос группы условий в эту группу условий и возвращает указатель на неё. Группа условий владеет
созданным запросом. По умолчанию запрос добавляется в конец, но можно указать индекс, чтобы
разместить его в определённом месте среди существующих запросов.

`` /Script/MovieRenderPipelineCore.MovieGraphConditionGroup:AddQuery ``

## `` MovieGraphConditionGroup:DuplicateQuery ``

Дублирует запрос группы условий по указанному индексу. Дубликат помещается в конце списка запросов. В случае успешного
выполнения возвращает дубликат запроса, в противном случае — nullptr.

`` /Script/MovieRenderPipelineCore.MovieGraphConditionGroup:DuplicateQuery ``

## `` MovieGraphConditionGroup:EvaluateActorsAndComponents ``

Определяет акторы и компоненты, соответствующие группе условий, выполняя содержащиеся в ней запросы.

`` /Script/MovieRenderPipelineCore.MovieGraphConditionGroup:EvaluateActorsAndComponents ``

## `` MovieGraphConditionGroup:GetOperationType ``

Получает тип операции группы условий.

`` /Script/MovieRenderPipelineCore.MovieGraphConditionGroup:GetOperationType ``

## `` MovieGraphConditionGroup:GetQueries ``

Получает все запросы, содержащиеся в данный момент в группе условий.

`` /Script/MovieRenderPipelineCore.MovieGraphConditionGroup:GetQueries ``

## `` MovieGraphConditionGroup:IsFirstConditionGroup ``

Определяет, является ли первой группой условий в родительской коллекции.

`` /Script/MovieRenderPipelineCore.MovieGraphConditionGroup:IsFirstConditionGroup ``

## `` MovieGraphConditionGroup:MoveQueryToIndex ``

Переместить указанный запрос в новый индекс в группе условий. Возвращает false, если запрос не найден или указанный
индекс недействителен, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphConditionGroup:MoveQueryToIndex ``

## `` MovieGraphConditionGroup:RemoveQuery ``

Удаляет указанный запрос из группы условий (если существует). При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphConditionGroup:RemoveQuery ``

## `` MovieGraphConditionGroup:SetOperationType ``

Устанавливает, как группа условий будет взаимодействовать с коллекцией. Этот вызов игнорируется для первой группы условий
в коллекции (первым всегда будет объединение).

`` /Script/MovieRenderPipelineCore.MovieGraphConditionGroup:SetOperationType ``

## `` MovieGraphConditionGroupQueryBase:Evaluate ``

Определяет, какие из предоставленных акторов (в данном мире) соответствуют запросу. Совпадения добавляются в OutMatchingActors.
Учтите, что этот метод не вызывается, если ShouldEvaluateComponents() возвращает true;
вместо этого вызывается EvaluateActorsAndComponents().

`` /Script/MovieRenderPipelineCore.MovieGraphConditionGroupQueryBase:Evaluate ``

## `` MovieGraphConditionGroupQueryBase:EvaluateActorsAndComponents ``

Функция аналогична Evaluate(), но возвращает и акторы, и компоненты, если и те, и другие отвечают условиям запроса.
Учтите, что этот метод вызывается, только если ShouldEvaluateComponents() возвращает true.

`` /Script/MovieRenderPipelineCore.MovieGraphConditionGroupQueryBase:EvaluateActorsAndComponents ``

## `` MovieGraphConditionGroupQueryBase:GetOperationType ``

Получает тип операции запроса группы условий.

`` /Script/MovieRenderPipelineCore.MovieGraphConditionGroupQueryBase:GetOperationType ``

## `` MovieGraphConditionGroupQueryBase:IsEditorOnlyQuery ``

Определяет, будет ли этот запрос соблюдаться только при запуске в редакторе. Используется для предоставления подсказки в интерфейсе.

`` /Script/MovieRenderPipelineCore.MovieGraphConditionGroupQueryBase:IsEditorOnlyQuery ``

## `` MovieGraphConditionGroupQueryBase:IsEnabled ``

Определяет, включён ли этот запрос.

`` /Script/MovieRenderPipelineCore.MovieGraphConditionGroupQueryBase:IsEnabled ``

## `` MovieGraphConditionGroupQueryBase:IsFirstConditionGroupQuery ``

Определяет, является ли первым запросом группы условий в родительской группе условий.

`` /Script/MovieRenderPipelineCore.MovieGraphConditionGroupQueryBase:IsFirstConditionGroupQuery ``

## `` MovieGraphConditionGroupQueryBase:SetEnabled ``

Устанавливает, включён ли этот запрос.

`` /Script/MovieRenderPipelineCore.MovieGraphConditionGroupQueryBase:SetEnabled ``

## `` MovieGraphConditionGroupQueryBase:SetOperationType ``

Устанавливает, как запрос группы условий взаимодействует с группой условий. Этот вызов игнорируется для первого запроса
в группе условий (первым всегда будет объединение).

`` /Script/MovieRenderPipelineCore.MovieGraphConditionGroupQueryBase:SetOperationType ``

## `` MovieGraphConditionGroupQueryBase:ShouldEvaluateComponents ``

Определяет, должен ли этот запрос дополнительно соответствовать компонентам, а не просто соответствовать акторам. Отключено по умолчанию. Если возвращается true, то
EvaluateActorsAndComponents() будет вызваться во время оценки вместо Evaluate().

`` /Script/MovieRenderPipelineCore.MovieGraphConditionGroupQueryBase:ShouldEvaluateComponents ``

## `` MovieGraphConditionGroupQueryBase:ShouldHidePropertyNames ``

Определяет, будут ли названия публичных свойств класса запроса скрыты на панели "Сведения". По умолчанию возвращает
значение false. Большинство подклассов запросов имеют только одно свойство и не требуют дополнительного отображения
названия свойства в интерфейсе (например, запрос "Название актора" показывает только одно текстовое поле для ввода названий акторов, без необходимости
показывать название свойства).

`` /Script/MovieRenderPipelineCore.MovieGraphConditionGroupQueryBase:ShouldHidePropertyNames ``

## `` MovieGraphConditionGroupQuery_LightActorType:GetEnableStateForLightType ``

Получает состояние включения для указанного типа актора освещения. Если предоставленный тип не является поддерживаемым типом освещения, возвращает значение false.

`` /Script/MovieRenderPipelineCore.MovieGraphConditionGroupQuery_LightActorType:GetEnableStateForLightType ``

## `` MovieGraphConditionGroupQuery_LightActorType:SetEnableStateForLightType ``

Задаёт состояние включения для указанного типа актора освещения. Все включённые типы освещения будут подбираться запросами. Если указанный тип актора
неподдерживаемого типа освещения, ничего не будет делать.

`` /Script/MovieRenderPipelineCore.MovieGraphConditionGroupQuery_LightActorType:SetEnableStateForLightType ``

## `` MovieGraphConfig:AddInput ``

Добавляет новую составляющую ввода в граф. В случае успешного выполнения возвращает новый ввод, в противном случае — nullptr.

Название входа по умолчанию — Input. Дополнительно можно указать InBaseName для добавления ввода с указанным названием. При отсутствии названия Input
(или пользовательского InBaseName) добавляется числовой суффикс.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:AddInput ``

## `` MovieGraphConfig:AddLabeledEdge ``

Создать связь в графе между указанными узлами и названиями контактов. У базовых узлов название контакта может быть
пустым, если оно не указано в интерфейсе. Может использоваться для входных и выходных контактов.
Возвращает False, если контакт не был найден или не удалось создать связь (из-за несоответствия типов).

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:AddLabeledEdge ``

## `` MovieGraphConfig:AddOutput ``

Добавляет новую составляющую вывода в граф. В случае успешного выполнения возвращает новый вывод, в противном случае — nullptr.

Название вывода по умолчанию — Output. Дополнительно можно указать InBaseName для добавления вывода с указанным названием. При отсутствии названия Output
(или пользовательского InBaseName) добавляется числовой суффикс.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:AddOutput ``

## `` MovieGraphConfig:AddVariable ``

Добавляет в граф новую переменную-член со значениями по умолчанию. Новая переменная будет иметь базовое название
"Переменная", если иное не задано параметром InCustomBaseName. В случае успешного выполнения возвращает новую переменную, в противном случае — nullptr.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:AddVariable ``

## `` MovieGraphConfig:CreateFlattenedGraph ``

Учитывая заданный пользователем контекст оценки, вычислять граф и создавать "сглаженный" список настроек для каждой найденной ветки.
Если при оценке графа произошла ошибка, будет возвращен nullptr, и OutError будет содержать описание проблемы.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:CreateFlattenedGraph ``

## `` MovieGraphConfig:CreateNodeByClass ``

Создаёт заданный тип узла в этом графе. Не создаёт соединений, и узел не будет
учитываться при расчётах, пока не будет подключён к другим узлам графа.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:CreateNodeByClass ``

## `` MovieGraphConfig:DeleteMember ``

Удалить указанную составляющую (ввод, вывод, переменную) из графа.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:DeleteMember ``

## `` MovieGraphConfig:DuplicateVariable ``

Дублирует предоставленную переменную. В случае успешного выполнения возвращает новую переменную, в противном случае — nullptr.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:DuplicateVariable ``

## `` MovieGraphConfig:GetAllContainedSubgraphs ``

Рекурсивно получить все подграфы, которые содержит этот граф (включая вложенные подграфы подграфов и т. д.).

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:GetAllContainedSubgraphs ``

## `` MovieGraphConfig:GetBranchNames ``

Возвращает массив названий веток узла OutputNode в этом графе.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:GetBranchNames ``

## `` MovieGraphConfig:GetDownstreamBranchNames ``

Определяет названия ветвей, следующих вниз по графу от узла FromNode, начиная с FromPin. При необходимости узлы подграфа могут остановить обход графа,
если bStopAtSubgraph имеет значение true.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:GetDownstreamBranchNames ``

## `` MovieGraphConfig:GetInputNode ``

Получает автоматически сгенерированный узел "Inputs" в графе.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:GetInputNode ``

## `` MovieGraphConfig:GetInputs ``

Получает все входные данные, которые были определены в графе.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:GetInputs ``

## `` MovieGraphConfig:GetNodeForBranch ``

Находит узел (по типу) для указанного названия ветки (см. GetBranchNames()). Возвращает первый найденный узел
этого типа, даже если их несколько, в порядке обхода (справа налево).
Чтобы избежать случайного редактирования несвязанных ресурсов, не переходит в подграфы (но может продолжать
обход после них), поэтому возвращаемые результаты должны существовать только в текущем ресурсе.
Не содержит входных или выходных узлов, см. GetInputNode() и GetOutputNode().

@param InClass — Тип класса узла, который нужно найти Используйте UMovieGraphSettingNode, чтобы включать только те узлы, которые отображаются в окончательном рассчитанном графе (исключая, например, узел ветки).
@param InBranchName — Название ветки, в которой будет производиться поиск узлов.
@param bExactMatch — По умолчанию — false. Если значение true, производные классы InClass не учитываются.
                                         (например, если указан базовый класс, а существуют только его дочерние классы, они не будут учитываться при поиске точного совпадения).
@return Возвращает первый найденный узел (если таковой имеется) указанного типа InClass на заданной ветке.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:GetNodeForBranch ``

## `` MovieGraphConfig:GetNodeForTag ``

Находит узел по полю ScriptTag. ПОИСК ЧУВСТВИТЕЛЕН К РЕГИСТРУ. Возвращает все узлы
с этим тегом, даже если их несколько, в порядке обхода (справа налево).
Если указан OptionalClassFilter, поиск совпадений выполняется только среди узлов нужного типа класса
с соответствующим тегом.
Чтобы избежать случайного редактирования несвязанных ресурсов, не переходит в подграфы (но может продолжать
обход после них), поэтому возвращаемые результаты должны существовать только в текущем ресурсе.
Не содержит входных или выходных узлов, см. GetInputNode() и GetOutputNode().

@param ScriptTag — Чувствительное к регистру название из свойства "Script Tags" на узлах
@param OptionalClassFilter — По умолчанию — "Нет". Если фильтр задан, будет возвращён только узел этого класса, соответствующий тегу. Используйте UMovieGraphSettingNode, чтобы включать только те узлы,
                                                         которые отображаются в окончательном рассчитанном графе (исключая, например, узел ветки).
@param OptionalBranchFilter — По умолчанию — "Нет". Если фильтр задан, поиск выполняется только в указанной ветке; в противном случае — во всех ветках.
@param bExactMatch — По умолчанию — false. Если значение true, производные классы не учитываются при применении OptionalClassFilter.
                                         (например, если указан базовый класс, а существуют только его дочерние классы, они не будут учитываться при поиске точного совпадения).
@return Возвращает первый найденный узел (если таковой имеется), содержащий чувствительный к регистру тег и соответствующий нужному типу класса (если используется OptionalClassFilter)

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:GetNodeForTag ``

## `` MovieGraphConfig:GetNodesForBranch ``

Находит все узлы (по типу) для указанного названия ветки (см. GetBranchNames()). Возвращает все найденные узлы этого типа
в порядке обхода (справа налево).
Чтобы избежать случайного редактирования несвязанных ресурсов, не переходит в подграфы (но может продолжать
обход после них), поэтому возвращаемые результаты должны существовать только в текущем ресурсе.
Не содержит входных или выходных узлов, см. GetInputNode() и GetOutputNode().

@param InClass — Тип класса узла, который нужно найти Используйте UMovieGraphSettingNode, чтобы включать только те узлы, которые отображаются в окончательном рассчитанном графе (исключая, например, узел ветки).
@param InBranchName — Название ветки, в которой будет производиться поиск узлов.
@param bExactMatch — По умолчанию — false. Если значение true, производные классы InClass не учитываются.
                                         (например, если указан базовый класс, а существуют только его дочерние классы, они не будут учитываться при поиске точного совпадения).
@return Возвращает все найденные узлы (если таковые имеются) указанного типа InClass на заданной ветке.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:GetNodesForBranch ``

## `` MovieGraphConfig:GetNodesForTag ``

Находит узлы по полю ScriptTag. ПОИСК ЧУВСТВИТЕЛЕН К РЕГИСТРУ. Возвращает все узлы
с этим тегом в порядке обхода (справа налево).
Если указан OptionalClassFilter, поиск совпадений выполняется только среди узлов нужного типа класса
с соответствующим тегом.
Чтобы избежать случайного редактирования несвязанных ресурсов, не переходит в подграфы (но может продолжать
обход после них), поэтому возвращаемые результаты должны существовать только в текущем ресурсе.
Не содержит входных или выходных узлов, см. GetInputNode() и GetOutputNode())

@param ScriptTag — Чувствительное к регистру название из свойства "Script Tags" на узлах
@param OptionalClassFilter — По умолчанию — "Нет". Если фильтр задан, будет возвращён только узел этого класса, соответствующий тегу. Используйте UMovieGraphSettingNode, чтобы включать только те узлы,
                                                         которые отображаются в окончательном рассчитанном графе (исключая, например, узел ветки).
@param OptionalBranchFilter — По умолчанию — "Нет". Если фильтр задан, поиск выполняется только в указанной ветке; в противном случае — во всех ветках.
@param bExactMatch — По умолчанию — false. Если значение true, производные классы не учитываются при применении OptionalClassFilter.
                                         (например, если указан базовый класс, а существуют только его дочерние классы, они не будут учитываться при поиске точного совпадения).
@return Возвращает все найденные узлы (если таковые имеются), содержащие чувствительный к регистру тег и соответствующие нужному типу класса (если используется OptionalClassFilter)

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:GetNodesForTag ``

## `` MovieGraphConfig:GetOutputDirectory ``

Рекурсивно обходит граф в обратном направлении, начиная с выходного узла, в поиске узла UMovieGraphOutputSettings. Также обходит подграфы.
Если узел с переопределённым значением не найден, используется значение из CDO UMovieGraphOutputSettings.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:GetOutputDirectory ``

## `` MovieGraphConfig:GetOutputNode ``

Получает автоматически сгенерированный узел "Выходные данные" в графе.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:GetOutputNode ``

## `` MovieGraphConfig:GetOutputs ``

Получает все выходные данные, которые были определены в графе.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:GetOutputs ``

## `` MovieGraphConfig:GetUpstreamBranchNames ``

Определяет названия ветвей, следующих вверх по графу от узла FromNode, начиная с FromPin. При необходимости узлы подграфа могут остановить обход графа,
если bStopAtSubgraph имеет значение true.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:GetUpstreamBranchNames ``

## `` MovieGraphConfig:GetVariableByGuid ``

Получает переменную в графе с указанным ГУИД, в противном случае возвращает nullptr, если она не найдена.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:GetVariableByGuid ``

## `` MovieGraphConfig:GetVariableByName ``

Получает переменную в графе с указанным названием (включая глобальные переменные); если переменная не найдена, возвращает nullptr.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:GetVariableByName ``

## `` MovieGraphConfig:GetVariables ``

Получает все переменные, которые можно использовать в графе. Можно также добавить глобальные переменные, если
для параметра bIncludeGlobal установлено значение true.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:GetVariables ``

## `` MovieGraphConfig:InsertAfter ``

Создаёт новый узел заданного класса и вставляет его непосредственно ниже по потоку (справа) от InTargetNode
на указанный выходной контакт (по умолчанию используется безымянный контакт). Первое нижестоящее соединение на этом контакте
переподключается ниже по потоку от нового узла; если у контакта несколько соединений, вызывающая сторона должна вручную обработать
дополнительные переподключения. Возвращает только что созданный узел или nullptr в случае ошибки.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:InsertAfter ``

## `` MovieGraphConfig:InsertBefore ``

Создаёт новый узел заданного класса и вставляет его непосредственно выше по потоку (слева) от InTargetNode
на указанный входной контакт (по умолчанию используется безымянный контакт). Любой узел, ранее подключённый к этому входу,
переподключается выше по потоку от нового узла. Возвращает только что созданный узел или nullptr в случае ошибки.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:InsertBefore ``

## `` MovieGraphConfig:MoveCategoryBefore ``

Перемещает одну категорию (InCategoryToMove) и её переменные перед другой категорией (InCategoryBefore).

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:MoveCategoryBefore ``

## `` MovieGraphConfig:MoveVariableBefore ``

Перемещает одну переменную (InTargetVariable) перед другой переменной (InBeforeVariable). Обеспечивает правильную установку категории
переменной после перемещения.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:MoveVariableBefore ``

## `` MovieGraphConfig:MoveVariableToIndex ``

Перемещает одну переменную (InTargetVariable) на указанный индекс среди всех пользовательских переменных графа.

Обратите внимание, что в большинстве случаев рекомендуется использовать MoveVariableBefore() за исключением особых ситуаций. Этот метод не устанавливает
категорию после перемещения, в отличие от MoveVariableBefore().

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:MoveVariableToIndex ``

## `` MovieGraphConfig:RemoveAllInboundEdges ``

Вспомогательная функция, которая удаляет все входящие (контакты на левой стороне узла) рёбра для данного узла.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:RemoveAllInboundEdges ``

## `` MovieGraphConfig:RemoveAllOutboundEdges ``

Вспомогательная функция, которая удаляет все исходящие (контакты на правой стороне узла) рёбра для данного узла.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:RemoveAllOutboundEdges ``

## `` MovieGraphConfig:RemoveInboundEdges ``

Вспомогательная функция, которая удаляет все входящие (контакты на левой стороне узла) рёбра, подключённые к данному входящему контакту по имени, для данного узла.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:RemoveInboundEdges ``

## `` MovieGraphConfig:RemoveLabeledEdge ``

Как и AddLabeledEdge, удаляет заданное соединение между узлом A и узлом B (для указанных контактов по имени).

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:RemoveLabeledEdge ``

## `` MovieGraphConfig:RemoveNode ``

Удаляет указанный узел из графа, параллельно разъединяя соединённые рёбра.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:RemoveNode ``

## `` MovieGraphConfig:RemoveNodes ``

Аналогична RemoveNode, но для удобства обрабатывает весь массив.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:RemoveNodes ``

## `` MovieGraphConfig:RemoveOutboundEdges ``

Вспомогательная функция, которая удаляет все исходящие (контакты на правой стороне узла) рёбра, подключённые к данному исходящему контакту по имени, для данного узла.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:RemoveOutboundEdges ``

## `` MovieGraphConfig:UpdateGlobalVariableValues ``

Обновляет значения всех глобальных переменных.

`` /Script/MovieRenderPipelineCore.MovieGraphConfig:UpdateGlobalVariableValues ``

## `` MovieGraphEvaluatedConfig:GetEvaluatedGraphs ``

Получает все графы, включённые в процесс расчёта.

`` /Script/MovieRenderPipelineCore.MovieGraphEvaluatedConfig:GetEvaluatedGraphs ``

## `` MovieGraphEvaluatedConfig:GetVariableStringValueByName ``

Удобная функция для получения значения строки переменной, вместо её контейнера значений (см. GetVariableValueByName()). Использует предоставленное
значение по умолчанию, если переменная под указанным именем не существует. Для переменных не строкового типа предоставляет сериализованное
представление значения переменной. Возвращает значение true, если переменная с предоставленным именем существует, в противном случае — false.

`` /Script/MovieRenderPipelineCore.MovieGraphEvaluatedConfig:GetVariableStringValueByName ``

## `` MovieGraphEvaluatedConfig:GetVariableValueByName ``

Получает значение переменной через "контейнер значений". Этот контейнер позволяет получить значение переменной в исходной форме вместо
её применения в строке (см. GetVariableStringValueByName()). Значение переменной возвращается из контейнера любым
из имеющихся методов GetValue*(), например GetValueFloat().

Возвращает значение true, если переменная с предоставленным именем существует, в противном случае — false. Если переменная не существует, контейнер переменных будет
инициализирован в пустой контейнер, в котором по умолчанию будет содержаться значение с плавающей запятой 0. Рассчитываемый граф не хранит ссылку на этот контейнер значений,
поэтому при его использовании за пределами схем обязательно сохраняйте ссылку на него, чтобы не допустить его автоматической вычистки из памяти.

`` /Script/MovieRenderPipelineCore.MovieGraphEvaluatedConfig:GetVariableValueByName ``

## `` MovieGraphEvaluationNodeInjector:InjectNodesPostEvaluation ``

Внедряет узлы в РАССЧИТАННЫЙ граф. Вызывается для полностью рассчитанного узла. Все новые узлы должны быть вынесены в InEvaluatedConfig. Так как эти
узлы внедряются после того, как расчёт уже выполнен, конвейер видеороликов будет немедленно остановлен, если любой из возвращенных узлов уже существует в ветке
(наличие двух узлов одного типа в одной ветке после расчёта не допускается). Обратите внимание: изменение ветки Globals не является типичной операцией
, так как на данном этапе она уже была объединена с остальными ветками.

`` /Script/MovieRenderPipelineCore.MovieGraphEvaluationNodeInjector:InjectNodesPostEvaluation ``

## `` MovieGraphLightModifierNode:AddCustomLightProperty ``

Добавляет свойство из указанного класса в "Пользовательские" свойства освещения. Ничего не делает, если пользовательские свойства уже его содержат.
При успешном выполнении возвращает значение true, в противном случае — false.

Добавление пользовательского свойства не вызывает мгновенного действия. Для его состояние переопределения необходимо выбрать "true" с помощью
UpdateCustomLightPropertyOverrideState().

`` /Script/MovieRenderPipelineCore.MovieGraphLightModifierNode:AddCustomLightProperty ``

## `` MovieGraphLightModifierNode:GetNumCustomLightProperties ``

Получает количество добавленных "пользовательских" свойства освещения.

`` /Script/MovieRenderPipelineCore.MovieGraphLightModifierNode:GetNumCustomLightProperties ``

## `` MovieGraphLightModifierNode:HasCustomLightProperty ``

Определяет, существует ли указанное свойство среди свойств освещения "Пользовательские".

`` /Script/MovieRenderPipelineCore.MovieGraphLightModifierNode:HasCustomLightProperty ``

## `` MovieGraphLightModifierNode:IsCustomLightPropertyOverridden ``

Определяет, отмечено свойство источника света "Пользовательское" как переопределенное, или нет. Пользовательское свойство ДОЛЖНО быть помечено как переопределённое,
чтобы это подействовало. Состояние переопределения визуализируется в виде флажка перед названием свойства в интерфейсе.

`` /Script/MovieRenderPipelineCore.MovieGraphLightModifierNode:IsCustomLightPropertyOverridden ``

## `` MovieGraphLightModifierNode:RemoveCustomLightProperty ``

Удаляет свойство в указанном классе из свойств освещения "Пользовательские". Ничего не делает, если пользовательские свойства не содержат
такое свойство. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphLightModifierNode:RemoveCustomLightProperty ``

## `` MovieGraphLightModifierNode:UpdateCustomLightPropertyOverrideState ``

Обновляет состояние переопределения для "пользовательского" свойства света. Пользовательское свойство ДОЛЖНЫ быть помечено как переопределённое, чтобы это подействовало. При успешном выполнении возвращает значение true,
в противном случае — false.

`` /Script/MovieRenderPipelineCore.MovieGraphLightModifierNode:UpdateCustomLightPropertyOverrideState ``

## `` MovieGraphMaterialParameterCollectionModifier:ClearParameterValues ``

Очистить значения скалярных и векторных параметров, установленные в этом модификаторе.

`` /Script/MovieRenderPipelineCore.MovieGraphMaterialParameterCollectionModifier:ClearParameterValues ``

## `` MovieGraphMember:CanRename ``

Определяет возможность переименования этой составляющей с указанием конкретного названия. Если переименование невозможно,
возвращает значение false и добавляет запись OutError с указанием причины, иначе — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMember:CanRename ``

## `` MovieGraphMember:GetGuid ``

Получает ГУИД, являющийся уникальным идентификатором этой составляющей.

`` /Script/MovieRenderPipelineCore.MovieGraphMember:GetGuid ``

## `` MovieGraphMember:GetMemberName ``

Получает название этой составляющей.

`` /Script/MovieRenderPipelineCore.MovieGraphMember:GetMemberName ``

## `` MovieGraphMember:IsDeletable ``

Определяет, может ли эта составляющая быть удалена.

`` /Script/MovieRenderPipelineCore.MovieGraphMember:IsDeletable ``

## `` MovieGraphMember:IsEditable ``

Получает информацию о том, можно ли редактировать эту составляющую в интерфейсе.

`` /Script/MovieRenderPipelineCore.MovieGraphMember:IsEditable ``

## `` MovieGraphMember:SetMemberName ``

Устанавливает название этой составляющей. Возвращает значение true, если операция переименования была успешной; в противном случае — false.

`` /Script/MovieRenderPipelineCore.MovieGraphMember:SetMemberName ``

## `` MovieGraphModifierBase:ApplyModifier ``

Применяет этот модификатор в предоставленном мире. Вызывается один раз для каждого слоя.

`` /Script/MovieRenderPipelineCore.MovieGraphModifierBase:ApplyModifier ``

## `` MovieGraphModifierBase:GetModifierName ``

Получает название этого модификатора. Обычно используется для отображения в интерфейсе.

`` /Script/MovieRenderPipelineCore.MovieGraphModifierBase:GetModifierName ``

## `` MovieGraphModifierBase:UndoModifier ``

Отменяет эффекты этого модификатора. Модификатор отслеживает изменения, которые вносит. Вызывается один раз для каждого слоя.

`` /Script/MovieRenderPipelineCore.MovieGraphModifierBase:UndoModifier ``

## `` MovieGraphModifierNode:AddModifier ``

Добавляет новый модификатор указанного типа. Возвращает указатель на новый модификатор или nullptr, если модификатор данного типа уже
присутствует на этом узле (в узел можно добавить только один модификатор каждого типа).

`` /Script/MovieRenderPipelineCore.MovieGraphModifierNode:AddModifier ``

## `` MovieGraphModifierNode:GetModifier ``

Получает модификатор указанного типа или значение nullptr, если он не существует в этом узле.

`` /Script/MovieRenderPipelineCore.MovieGraphModifierNode:GetModifier ``

## `` MovieGraphModifierNode:RemoveModifier ``

Удаляет модификатор указанного типа. Возвращает true в случае успеха или false, если модификатор указанного типа не существует на узле.

`` /Script/MovieRenderPipelineCore.MovieGraphModifierNode:RemoveModifier ``

## `` MovieGraphModifierNodeInterface:AddCollection ``

Добавляет коллекцию с заданным названием, на которую будут влиять модификаторы этого узла.

`` /Script/MovieRenderPipelineCore.MovieGraphModifierNodeInterface:AddCollection ``

## `` MovieGraphModifierNodeInterface:GetAllCollections ``

Получает все коллекции, которые будут затронуты модификаторами, используемыми этим узлом.

`` /Script/MovieRenderPipelineCore.MovieGraphModifierNodeInterface:GetAllCollections ``

## `` MovieGraphModifierNodeInterface:GetAllModifiers ``

Получает все модификаторы, которые будут применены с этим узлом модификатора.

`` /Script/MovieRenderPipelineCore.MovieGraphModifierNodeInterface:GetAllModifiers ``

## `` MovieGraphModifierNodeInterface:IsCollectionEnabled ``

Получает состояние включения (в рамках этого модификатора) коллекции с заданным названием.

`` /Script/MovieRenderPipelineCore.MovieGraphModifierNodeInterface:IsCollectionEnabled ``

## `` MovieGraphModifierNodeInterface:RemoveCollection ``

Удаляет коллекцию с заданным названием. Возвращает true, если коллекция была найдена и успешно удалена, в противном случае — false.

`` /Script/MovieRenderPipelineCore.MovieGraphModifierNodeInterface:RemoveCollection ``

## `` MovieGraphModifierNodeInterface:SetCollectionEnabled ``

Задаёт состояние включения (в рамках этого модификатора) для коллекции с указанным названием. Этот узел модификации не изменяет отключённые
коллекции. Коллекции, добавленные в модификатор, по умолчанию включены.

`` /Script/MovieRenderPipelineCore.MovieGraphModifierNodeInterface:SetCollectionEnabled ``

## `` MovieGraphModifierNodeInterface:SupportsCollections ``

Получает информацию о том, поддерживает ли (использует ли) этот узел модификатора коллекции.

`` /Script/MovieRenderPipelineCore.MovieGraphModifierNodeInterface:SupportsCollections ``

## `` MovieGraphMultiValueContainer:AddProperty ``

Добавляет новое свойство в контейнер. Если свойство с указанным названием уже существует, операция добавления не будет выполнена. Возвращает true
при успешном добавлении, в противном случае — false.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:AddProperty ``

## `` MovieGraphMultiValueContainer:GetNumProperties ``

Получает количество свойств, которые содержатся в этом контейнере.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:GetNumProperties ``

## `` MovieGraphMultiValueContainer:GetPropertyMetadata ``

Получает метаданные из указанного свойства.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:GetPropertyMetadata ``

## `` MovieGraphMultiValueContainer:GetPropertyNames ``

Получает названия свойств в этом контейнере.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:GetPropertyNames ``

## `` MovieGraphMultiValueContainer:GetValueBool ``

Получает значение типа bool хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:GetValueBool ``

## `` MovieGraphMultiValueContainer:GetValueByte ``

Получает значение байта хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:GetValueByte ``

## `` MovieGraphMultiValueContainer:GetValueClass ``

Получает значение UСlass хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:GetValueClass ``

## `` MovieGraphMultiValueContainer:GetValueContainerType ``

Получает тип контейнера содержащегося значения.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:GetValueContainerType ``

## `` MovieGraphMultiValueContainer:GetValueDouble ``

Получает значение типа double хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:GetValueDouble ``

## `` MovieGraphMultiValueContainer:GetValueEnum ``

Получает значение типа enum (для определённого перечисления) хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:GetValueEnum ``

## `` MovieGraphMultiValueContainer:GetValueFloat ``

Получает значение с плавающей запятой хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:GetValueFloat ``

## `` MovieGraphMultiValueContainer:GetValueInt32 ``

Получает значение типа int32 хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:GetValueInt32 ``

## `` MovieGraphMultiValueContainer:GetValueInt64 ``

Получает значение типа int64 хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:GetValueInt64 ``

## `` MovieGraphMultiValueContainer:GetValueName ``

Получает значение FName хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:GetValueName ``

## `` MovieGraphMultiValueContainer:GetValueObject ``

Получает значение типа object (для определённого класса) хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:GetValueObject ``

## `` MovieGraphMultiValueContainer:GetValueSerializedString ``

Получает значение сериализованной строки хранящихся данных.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:GetValueSerializedString ``

## `` MovieGraphMultiValueContainer:GetValueString ``

Получает значение FString хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:GetValueString ``

## `` MovieGraphMultiValueContainer:GetValueText ``

Получает значение FText хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:GetValueText ``

## `` MovieGraphMultiValueContainer:GetValueType ``

Получает тип сохранённых данных.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:GetValueType ``

## `` MovieGraphMultiValueContainer:GetValueTypeObject ``

Получает объект, который определяет перечисление, структуру или класс.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:GetValueTypeObject ``

## `` MovieGraphMultiValueContainer:HasProperty ``

Возвращает true, если свойство по заданному названию существует в контейнере, в противном случае — false.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:HasProperty ``

## `` MovieGraphMultiValueContainer:RemoveProperty ``

Удаляет свойство по заданному названию. Возвращает true при успешном удалении, в противном случае — false.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:RemoveProperty ``

## `` MovieGraphMultiValueContainer:SetValueBool ``

Устанавливает логическое значение хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:SetValueBool ``

## `` MovieGraphMultiValueContainer:SetValueByte ``

Устанавливает значение байта хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:SetValueByte ``

## `` MovieGraphMultiValueContainer:SetValueClass ``

Устанавливает значение класса хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:SetValueClass ``

## `` MovieGraphMultiValueContainer:SetValueContainerType ``

Устанавливает тип контейнера сохранённого значения.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:SetValueContainerType ``

## `` MovieGraphMultiValueContainer:SetValueDouble ``

Устанавливает двойное значение хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:SetValueDouble ``

## `` MovieGraphMultiValueContainer:SetValueEnum ``

Устанавливает значение перечисления хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:SetValueEnum ``

## `` MovieGraphMultiValueContainer:SetValueFloat ``

Устанавливает значение с плавающей запятой хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:SetValueFloat ``

## `` MovieGraphMultiValueContainer:SetValueInt32 ``

Устанавливает значение int32 хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:SetValueInt32 ``

## `` MovieGraphMultiValueContainer:SetValueInt64 ``

Устанавливает значение int64 хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:SetValueInt64 ``

## `` MovieGraphMultiValueContainer:SetValueName ``

Устанавливает значение FName хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:SetValueName ``

## `` MovieGraphMultiValueContainer:SetValueObject ``

Устанавливает значение объекта хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:SetValueObject ``

## `` MovieGraphMultiValueContainer:SetValueSerializedString ``

Устанавливает сериализованное значение хранящихся данных. Строка должна быть сериализованным представлением значения. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:SetValueSerializedString ``

## `` MovieGraphMultiValueContainer:SetValueString ``

Устанавливает значение FString хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:SetValueString ``

## `` MovieGraphMultiValueContainer:SetValueText ``

Устанавливает значение FText хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:SetValueText ``

## `` MovieGraphMultiValueContainer:SetValueType ``

Устанавливает тип сохранённых данных. Для перечисления, структуры и классов необходимо указать объект типа значения.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:SetValueType ``

## `` MovieGraphMultiValueContainer:SetValueTypeObject ``

Устанавливает объект, определяющий перечисление, структуру или класс.

`` /Script/MovieRenderPipelineCore.MovieGraphMultiValueContainer:SetValueTypeObject ``

## `` MovieGraphNode:CanBeAddedByUser ``

Определяет, будет пользователь добавлять узлы этого типа в граф интерактивно или через API при создании графа.
@return Принимает значение true, если объект можно добавить через API, в противном случае — false.

`` /Script/MovieRenderPipelineCore.MovieGraphNode:CanBeAddedByUser ``

## `` MovieGraphNode:CanBeDisabled ``

Определить, можно ли отключать этот узел.

`` /Script/MovieRenderPipelineCore.MovieGraphNode:CanBeDisabled ``

## `` MovieGraphNode:GetBranchRestriction ``

Определяет, в каких типах веток может быть создан узел.

`` /Script/MovieRenderPipelineCore.MovieGraphNode:GetBranchRestriction ``

## `` MovieGraphNode:GetCustomPromotionDefaultValue ``

Позволяет подклассам предоставлять пользовательское
сериализованное значение по умолчанию, когда свойство повышается до переменной. Вызывается во время "Promote to Variable" перед записью значения переменной по умолчанию.
Возвратите true и задайте OutSerializedValue для переопределения; возвратите false для обычного поведения.

`` /Script/MovieRenderPipelineCore.MovieGraphNode:GetCustomPromotionDefaultValue ``

## `` MovieGraphNode:GetDynamicPropertiesView ``

Получает динамические свойства в виде представления Представление обеспечивает удобный для сценариев способ получения
и изменения значений внутри динамических свойств.

`` /Script/MovieRenderPipelineCore.MovieGraphNode:GetDynamicPropertiesView ``

## `` MovieGraphNode:GetExposedProperties ``

Получает информацию о свойствах, которые в данный момент раскрыты как контакты в узле.

`` /Script/MovieRenderPipelineCore.MovieGraphNode:GetExposedProperties ``

## `` MovieGraphNode:GetFirstConnectedInputPin ``

Получает первый входной контакт на узле, который имеет соединение, или nullptr, если ни один контакт не подключён.

`` /Script/MovieRenderPipelineCore.MovieGraphNode:GetFirstConnectedInputPin ``

## `` MovieGraphNode:GetFirstConnectedOutputPin ``

Получает первый выходной контакт на узле, который имеет соединение, или nullptr, если ни один контакт не подключён.

`` /Script/MovieRenderPipelineCore.MovieGraphNode:GetFirstConnectedOutputPin ``

## `` MovieGraphNode:GetInputPin ``

Получает входной контакт с указанным названием или значение nullptr, если он не может быть найден. Большинство контактов в узле являются
"встроенными", то есть поставляются вместе с узлом. Динамические контакты (которые не являются встроенными) могут иметь тот
же самый набор названий, что и встроенные (например, контакты параметра на узле выбора). Чтобы различать между встроенными и динамическими
контактами, укажите bIsBuiltInPin = false, если вы пытаетесь получить контакт, который не является встроенным.

`` /Script/MovieRenderPipelineCore.MovieGraphNode:GetInputPin ``

## `` MovieGraphNode:GetInputPinProperties ``

Получает свойства для всех входных контактов.

`` /Script/MovieRenderPipelineCore.MovieGraphNode:GetInputPinProperties ``

## `` MovieGraphNode:GetInputPins ``

Получает все входные контакты узла. Обратите внимание, что возвращаемый массив является типом const, поэтому входные контакты нельзя добавить или удалить из узла через этот массив.

`` /Script/MovieRenderPipelineCore.MovieGraphNode:GetInputPins ``

## `` MovieGraphNode:GetKeywords ``

Получает ключевые слова (разделённые пробелами), которые будут искаться в контекстном меню создания узла.

`` /Script/MovieRenderPipelineCore.MovieGraphNode:GetKeywords ``

## `` MovieGraphNode:GetMenuCategory ``

Получает категорию, к которой принадлежит узел.

`` /Script/MovieRenderPipelineCore.MovieGraphNode:GetMenuCategory ``

## `` MovieGraphNode:GetNodeTitle ``

Получает заголовок этого узла. При необходимости получает более описательный многострочный заголовок для узла, если для параметра bGetDescriptive
установлено значение true.

`` /Script/MovieRenderPipelineCore.MovieGraphNode:GetNodeTitle ``

## `` MovieGraphNode:GetNodeValidationErrors ``

Получает любые ошибки проверки, генерируемые узлом. Ошибки проверки приостанавливают активную отрисовку, если она существует. Вызывается для полностью рассчитанного
узла после расчёта. Возвращает значение true, если возникли ошибки (они добавляются в OutValidationErrors), в другом случае — false.

`` /Script/MovieRenderPipelineCore.MovieGraphNode:GetNodeValidationErrors ``

## `` MovieGraphNode:GetOutputPin ``

Получает выходной контакт с указанным названием или значение nullptr, если он не может быть найден.

`` /Script/MovieRenderPipelineCore.MovieGraphNode:GetOutputPin ``

## `` MovieGraphNode:GetOutputPinProperties ``

Получает свойства для всех выходных контактов.

`` /Script/MovieRenderPipelineCore.MovieGraphNode:GetOutputPinProperties ``

## `` MovieGraphNode:GetOutputPins ``

Получает все выходные контакты узла. Обратите внимание, что возвращаемый массив является типом const, поэтому выходные контакты нельзя добавить или удалить из узла через этот массив.

`` /Script/MovieRenderPipelineCore.MovieGraphNode:GetOutputPins ``

## `` MovieGraphNode:GetOverrideablePropertyInfo ``

Получает информацию о свойствах, которые могут предоставляться в виде контакта на узле.

`` /Script/MovieRenderPipelineCore.MovieGraphNode:GetOverrideablePropertyInfo ``

## `` MovieGraphNode:IsDisabled ``

Определяет, отключён в данный момент этот узел или нет.

`` /Script/MovieRenderPipelineCore.MovieGraphNode:IsDisabled ``

## `` MovieGraphNode:PromotePropertyToPin ``

Передаёт указанное значение PropertyName закреплённому свойству, если оно обнаружено в GetOverrideablePropertyInfo(). Передаёт исключение Kismet (сценарий), если свойство не является переопределяемым.

`` /Script/MovieRenderPipelineCore.MovieGraphNode:PromotePropertyToPin ``

## `` MovieGraphNode:SetDisabled ``

Задать статус отключения этого узла.

`` /Script/MovieRenderPipelineCore.MovieGraphNode:SetDisabled ``

## `` MovieGraphNode:TogglePromotePropertyToPin ``

Переключает повышение значения свойства с заданным названием на контакт узла.

`` /Script/MovieRenderPipelineCore.MovieGraphNode:TogglePromotePropertyToPin ``

## `` MovieGraphNode:UnpromotePropertyFromPin ``

Отменяет закрепление указанного PropertyName. Передаёт исключение Kismet (сценарий), если оно не было предоставлено ранее. См. GetExposedProperties()

`` /Script/MovieRenderPipelineCore.MovieGraphNode:UnpromotePropertyFromPin ``

## `` MovieGraphPin:EdgeCount ``

Получает количество рёбер, связанных с этим контактом. Может включать в себя недопустимые рёбра (может случаться при подключении к недопустимому узлу).

`` /Script/MovieRenderPipelineCore.MovieGraphPin:EdgeCount ``

## `` MovieGraphPin:GetAllConnectedPins ``

Получает все подключённые контакты.

`` /Script/MovieRenderPipelineCore.MovieGraphPin:GetAllConnectedPins ``

## `` MovieGraphPin:GetConnectedNodes ``

Служебная функция для сценариев, которая собирает все узлы,
подключённые к этому конкретному контакту. Эквивалент циклического прохода по всем рёбрам,
получения подключённого контакта, а затем получения узла, связанного с этим контактом.

`` /Script/MovieRenderPipelineCore.MovieGraphPin:GetConnectedNodes ``

## `` MovieGraphPin:GetFirstConnectedPin ``

Получает первый контакт, подключённый к этому контакту. Возвращает nullptr, если действующего соединения не существует. Если bFollowRerouteConnections имеет значение true,
этот метод будет продолжать обход графа мимо узлов переадресации, пока не будет найден контакт без переадресации.

`` /Script/MovieRenderPipelineCore.MovieGraphPin:GetFirstConnectedPin ``

## `` MovieGraphPin:IsConnectionToBranchAllowed ``

Определяет, следует соединение между этим выводом и OtherPin правилам ограничения ветвления или нет. OutError содержит ошибку,
если соединение должно быть отклонено, и функция будет возвращать false.

`` /Script/MovieRenderPipelineCore.MovieGraphPin:IsConnectionToBranchAllowed ``

## `` MovieGraphPin:IsPinDirectionCompatibleWith ``

Определяет, совместимо ли направление этого контакта с направлением другого контакта. Один должен быть входом, а другой — выходом.

`` /Script/MovieRenderPipelineCore.MovieGraphPin:IsPinDirectionCompatibleWith ``

## `` MovieGraphPin:IsTypeCompatibleWith ``

Определяет, совместим ли тип этого контакта с типом другого контакта. Обычно типы должны полностью совпадать, чтобы считаться совместимыми, но
в некоторых случаях разные типы можно использовать взаимозаменяемо.

`` /Script/MovieRenderPipelineCore.MovieGraphPin:IsTypeCompatibleWith ``

## `` MovieGraphPipeline:GetCurrentJob ``

Возвращает внутреннюю задачу, используемую конвейером графов видеороликов, которая является дубликатом
задачи, предоставленной изначально от Initialize. Это позволяет сценариям изменять задачу (конфигурацию)
без утечки изменений в ресурсы или исходную пользовательскую запись очереди.

`` /Script/MovieRenderPipelineCore.MovieGraphPipeline:GetCurrentJob ``

## `` MovieGraphPipeline:GetInitializationTime ``

Возвращает время инициализации конвейера этого фильма.

`` /Script/MovieRenderPipelineCore.MovieGraphPipeline:GetInitializationTime ``

## `` MovieGraphPipeline:GetInitializationTimeOffset ``

Смещение, которое следует применить к GetInitializationTime() при генерации
связанных с {time} токенов имени файла. GetInitializationTime() — время часового пояса UTC, и поэтому равняется
или нулю (при вызове SetInitializationTime) или смещению от UTC.

`` /Script/MovieRenderPipelineCore.MovieGraphPipeline:GetInitializationTimeOffset ``

## `` MovieGraphPipeline:GetRendererInstance ``

Иногда используется для перекрёстных ссылок на другие компоненты. Не обращайтесь к этому параметру без чёткой ясности и необходимости.

`` /Script/MovieRenderPipelineCore.MovieGraphPipeline:GetRendererInstance ``

## `` MovieGraphPipeline:GetTimeStepInstance ``

Иногда используется для перекрёстных ссылок на другие компоненты. Не обращайтесь к этому параметру без чёткой ясности и необходимости.

`` /Script/MovieRenderPipelineCore.MovieGraphPipeline:GetTimeStepInstance ``

## `` MovieGraphPipeline:SetInitializationTime ``

Переопределить время инициализации конвейера этого видеоролика. Эту функцию можно использовать для ферм отрисовки,
чтобы задания на всех машинах использовали одни и те же дату и время вместо их расчёта на каждой машине отдельно.
Очищает автоматически рассчитанное значение InitializationTimeOffset, после чего токены времени будут записываться во времени часового пояса UTC.

Необходимо вызывать после ::Initialize(...)

@param InDateTime — Ожидается нахождение в часовом поясе UTC.

`` /Script/MovieRenderPipelineCore.MovieGraphPipeline:SetInitializationTime ``

## `` MovieGraphPropertyModifier:AddProperties ``

Добавляет свойства, которые должны быть изменены.

Ссылка на свойство может:
1) указывать актор без его компонента, чтобы изменить свойство актора;
2) указывать компонент с актором, чтобы изменить свойство этого компонента только для определенных типов акторов;
3) указывать компонент без типа актора, чтобы изменить свойство компонента для всех акторов, в которых он есть.

`` /Script/MovieRenderPipelineCore.MovieGraphPropertyModifier:AddProperties ``

## `` MovieGraphPropertyModifier:GetPropertiesForSettingValues ``

Получает представление значения, позволяющее устанавливать значения свойства. Свойства невозможно добавить/удалить при таком представлении.

Для возможности изменить значение свойства необходимо использовать название свойства, которое предоставила GetPropertyNameForSettingCustomValue().

`` /Script/MovieRenderPipelineCore.MovieGraphPropertyModifier:GetPropertiesForSettingValues ``

## `` MovieGraphPropertyModifier:GetPropertyNameForSettingCustomValue ``

Получает название свойства, которое необходимо использовать вместе с GetPropertiesForSettingValues() для установки значения свойства "Пользовательское".

`` /Script/MovieRenderPipelineCore.MovieGraphPropertyModifier:GetPropertyNameForSettingCustomValue ``

## `` MovieGraphPropertyModifier:MakePropertyReference ``

Вспомогательная функция написания сценариев, позволяющая использовать экземпляры unreal.MovieGraphPropertyReference с этим узлом. Мало используется за пределами сценариев. См. документацию к
FMovieGraphPropertyReference касательно использования этого свойства.

`` /Script/MovieRenderPipelineCore.MovieGraphPropertyModifier:MakePropertyReference ``

## `` MovieGraphQuickRenderModeSettings:GetVariableAssignmentsForGraph ``

Получает назначения переменных для указанного ресурса графа. Обратите внимание, что обычно используется один контейнер назначения переменных для этих
настроек быстрой отрисовки (назначения для графа, указанного в `GraphPreset`). Однако `GraphPreset` может содержать подграфы, у которых
назначения переменных хранятся в отдельных контейнерах. Если нужно изменить назначения переменных подграфов, этот метод
позволяет получить их назначения напрямую (без итерации по `GraphVariableAssignments`).

`` /Script/MovieRenderPipelineCore.MovieGraphQuickRenderModeSettings:GetVariableAssignmentsForGraph ``

## `` MovieGraphQuickRenderModeSettings:RefreshVariableAssignments ``

В пределах предоставленного объекта настроек обновляет назначения переменных в настройках в соответствии с GraphPreset настроек. Следует учесть, что
при изменении заготовки графа в пределах редактора это произойдёт автоматически, но при изменении графа вне редактора это может потребоваться сделать
вручную.

`` /Script/MovieRenderPipelineCore.MovieGraphQuickRenderModeSettings:RefreshVariableAssignments ``

## `` MovieGraphQuickRenderSettings:GetSavedQuickRenderModeSettings ``

Получает настройки быстрой отрисовки (для определённого режима), сохранённые на диске (Saved/MovieRenderPipeline/QuickRenderSettings.uasset).

`` /Script/MovieRenderPipelineCore.MovieGraphQuickRenderSettings:GetSavedQuickRenderModeSettings ``

## `` MovieGraphRenderLayerSubsystem:AddRenderLayer ``

Добавляет в систему слой отрисовки, который позже можно сделать активным с использованием SetActiveRenderLayer*(). Возвращает значение true,
если слой добавлен успешно, в противном случае — false.

`` /Script/MovieRenderPipelineCore.MovieGraphRenderLayerSubsystem:AddRenderLayer ``

## `` MovieGraphRenderLayerSubsystem:ClearActiveRenderLayer ``

Очищает активный слой отрисовки и возвращает его модификаторы.

`` /Script/MovieRenderPipelineCore.MovieGraphRenderLayerSubsystem:ClearActiveRenderLayer ``

## `` MovieGraphRenderLayerSubsystem:GetActiveRenderLayer ``

Получает текущий активный слой отрисовки (слой с применёнными модификаторами).

`` /Script/MovieRenderPipelineCore.MovieGraphRenderLayerSubsystem:GetActiveRenderLayer ``

## `` MovieGraphRenderLayerSubsystem:GetFromWorld ``

Получить эту подсистему для определённого мира. Полезно для использования от Python.

`` /Script/MovieRenderPipelineCore.MovieGraphRenderLayerSubsystem:GetFromWorld ``

## `` MovieGraphRenderLayerSubsystem:GetRenderLayers ``

Получает все слои отрисовки, которые в данный момент отслеживаются системой.

`` /Script/MovieRenderPipelineCore.MovieGraphRenderLayerSubsystem:GetRenderLayers ``

## `` MovieGraphRenderLayerSubsystem:RemoveRenderLayer ``

Удаляет слой отрисовки с заданным именем. После удаления слой нельзя сделать активным с помощью SetActiveRenderLayerBy*().

`` /Script/MovieRenderPipelineCore.MovieGraphRenderLayerSubsystem:RemoveRenderLayer ``

## `` MovieGraphRenderLayerSubsystem:Reset ``

Очистить все отслеживаемые коллекции и слои отрисовки.

`` /Script/MovieRenderPipelineCore.MovieGraphRenderLayerSubsystem:Reset ``

## `` MovieGraphRenderLayerSubsystem:SetActiveRenderLayerByName ``

Применяет слой с заданным названием. Слой должен быть зарегистрирован в AddRenderLayer().

`` /Script/MovieRenderPipelineCore.MovieGraphRenderLayerSubsystem:SetActiveRenderLayerByName ``

## `` MovieGraphRenderLayerSubsystem:SetActiveRenderLayerByObj ``

Применяет заданный слой. Слой не нужно регистрировать в AddRenderLayer().

`` /Script/MovieRenderPipelineCore.MovieGraphRenderLayerSubsystem:SetActiveRenderLayerByObj ``

## `` MovieGraphRenderPropertyModifier:SetHidden ``

~Интерфейс UObject

`` /Script/MovieRenderPipelineCore.MovieGraphRenderPropertyModifier:SetHidden ``

## `` MovieGraphRendererBase:GetPreviewData ``

Получить массив предпросмотра изображений, которые действительны в этом кадре.

`` /Script/MovieRenderPipelineCore.MovieGraphRendererBase:GetPreviewData ``

## `` MovieGraphRerouteNode:GetPinProperties ``

Устанавливает свойства контактов для этого узла переадресации. Обратите внимание, что это относится как к входному, так и к выходному контактам.

`` /Script/MovieRenderPipelineCore.MovieGraphRerouteNode:GetPinProperties ``

## `` MovieGraphRerouteNode:SetPinProperties ``

Устанавливает свойства контактов для этого узла переадресации (входной и выходной контакты имеют одинаковые свойства). Обычно этот метод не следует вызывать,
если вы не уверены, что это необходимо; для правильной настройки свойств должно быть достаточно обычного подключения/отключения.

`` /Script/MovieRenderPipelineCore.MovieGraphRerouteNode:SetPinProperties ``

## `` MovieGraphScriptBase:IsPerShotCallbackNeeded ``

При возврате здесь значения true система будет останавливаться в конце каждого эпизода и ждать, пока
все файлы не будут записаны на диск, прежде чем запускать этот обратный вызов. Это может увеличить время
отрисовки, но это важно, если нужно работать с файлами на диске в увязке с
обратным вызовом.

Для реализации на C++ следует переопределять virtual bool IsPerShotCallbackNeeded_Implementation() const override
Для реализации на Python/BP следует переопределять
      @unreal.ufunction(override=True)
      def is_per_shot_callback_needed():
              return False

`` /Script/MovieRenderPipelineCore.MovieGraphScriptBase:IsPerShotCallbackNeeded ``

## `` MovieGraphScriptBase:OnJobFinished ``

Этот обратный вызов вызывается в самом конце конвейера графов видеороликов,
непосредственно перед завершением работы. К этому моменту файлы, указанные в OutputData, должны быть
записаны на диск. Эта функция будет вызываться как в случае успешного
задания, так и в случае отмены пользователем. Можно использовать OutputData.bSuccess, чтобы определить, была ли
успешно завершена отрисовка.

Для реализаций C++ переопределить `virtual void OnJobFinished_Implementation(UMoviePipelineExecutorJob* InJobCopy, const FMovieGraphPipelineOutputData& OutputData) override`
Для реализаций Python переопределить
      @unreal.ufunction(override=True)
      def on_job_finished(self, inJobCopy, inOutputData):
              super().on_job_finished(inJobCopy, inOutputData)


@param InJobCopy - Копия задания, отображаемого с этой конфигурацией графа,
                                       с копированием и его конфигурациями готовых настроек, чтобы избежать
                                       случайной мутации ресурсов на диске.
@param InOutputData - Информация о файлах, созданных во время этой отрисовки.
                                              Содержит флаг (bSuccess) для проверки
                                              успешности задания, а также список слоёв отрисовки и файлов,
                                              записанных на диск для этого слоя отрисовки. Содержит
                                              данные для всех эпизодов, обработанных до этого момента.

`` /Script/MovieRenderPipelineCore.MovieGraphScriptBase:OnJobFinished ``

## `` MovieGraphScriptBase:OnJobStart ``

Этот обратный вызов выполняется на самом раннем этапе конвейера графов видеороликов до того, как
данные будут считаны из задания. Предоставленное задание является дубликатом задания,
определённого в UMoviePipelineQueue, что позволяет вам вносить изменения
в задание, не беспокоясь об их восстановлении в конце отрисовки. Кроме того, ресурсы
конфигурации графика (как для основной конфигурации, так и для переопределений
эпизодов) были продублированы, чтобы можно было изменять конфигурацию графа,
не беспокоясь об утечке этих изменений в ресурсы на диске. Однако другие￼
указатели на внешние пакеты (например, видеоряд в задании) не
дублируются, поэтому имейте в виду, что изменения в этих ресурсах
распространятся, если вы не восстановите изменения в OnJobFinished. OnJobFinished будет
вызываться, даже если задание отменено.

Для реализаций C++ переопределить `virtual void OnJobStart_Implementation(UMoviePipelineExecutorJob* InJobCopy) override`
Для реализаций Python переопределить
      @unreal.ufunction(override=True)
      def on_job_start(self, inJobCopy):
              super().on_job_start(inJobCopy)


@param InJobCopy - Копия задания, отображаемого с этой конфигурацией графа,
                                       с копированием и его конфигурациями готовых настроек, чтобы избежать
                                       случайной мутации ресурсов на диске.

`` /Script/MovieRenderPipelineCore.MovieGraphScriptBase:OnJobStart ``

## `` MovieGraphScriptBase:OnShotFinished ``

Это похоже на OnJobFinished, но вызывается после завершения эпизода. Вызывается, только если
IsPerShotCallbackNeeded() возвращает true.

Для реализаций C++ переопределить  `virtual void OnShotFinished_Implementation(UMoviePipelineExecutorJob* InJobCopy,  UMoviePipelineExecutorShot* InShotCopy, const FMovieGraphPipelineOutputData& InOutputData) override`
Для реализаций Python переопределить
      @unreal.ufunction(override=True)
      def on_shot_finished(self, inJobCopy, inShotCopy, inOutputData):
              super().on_shot_finished(inJobCopy, inShotCopy, inOutputData)


@param InJobCopy - Копия задания, отображаемого с этой конфигурацией графа,
                                       с копированием и его конфигурациями готовых настроек, чтобы избежать
                                       случайной мутации ресурсов на диске.
@param InShotCopy - копия только что законченного эпизода.
@param InOutputData - Данные, генерируемые этим эпизодом. Содержит только файлы,
                                              обработанные для этого конкретного эпизода, а не все файлы, созданные
                                              при отрисовке фильма (для этого использовать OnJobFinished).

`` /Script/MovieRenderPipelineCore.MovieGraphScriptBase:OnShotFinished ``

## `` MovieGraphScriptBase:OnShotStart ``

Это похоже на OnJobStart, но вызывается перед настройкой эпизода. Вызывается, только если
IsPerShotCallbackNeeded() возвращает true.

Для реализаций C++ переопределить `virtual void OnShotStart_Implementation(UMoviePipelineExecutorJob* InJobCopy,  UMoviePipelineExecutorShot* InShotCopy) override`
Для реализаций Python переопределить
      @unreal.ufunction(override=True)
      def on_shot_start(self, inJobCopy, inShotCopy):
              super().on_shot_start(inJobCopy, inShotCopy)


@param InJobCopy - Копия задания, отображаемого с этой конфигурацией графа,
                                       с копированием и его конфигурациями готовых настроек, чтобы избежать
                                       случайной мутации ресурсов на диске.
@param InShotCopy - копия эпизода, который начнётся в ближайшее время.

`` /Script/MovieRenderPipelineCore.MovieGraphScriptBase:OnShotStart ``

## `` MovieGraphSubgraphNode:GetSubgraphAsset ``

Получает ресурс графа, на который указывает этот подграф.

`` /Script/MovieRenderPipelineCore.MovieGraphSubgraphNode:GetSubgraphAsset ``

## `` MovieGraphSubgraphNode:SetSubGraphAsset ``

Устанавливает ресурс графа, на который указывает этот подграф.

`` /Script/MovieRenderPipelineCore.MovieGraphSubgraphNode:SetSubGraphAsset ``

## `` MovieGraphTimeStepBase:GetCalculatedTimeData ``

Для кадра будет вызываться TickProducingFrames (до начала кадра), а затем он будет
вызываться в конце кадра, когда мы завершаем отрисовку для кадра. Должен возвращать данные,
необходимые для правильной разбивки отрисовки по времени.

`` /Script/MovieRenderPipelineCore.MovieGraphTimeStepBase:GetCalculatedTimeData ``

## `` MovieGraphValueContainer:GetValueBool ``

Получает логическое значение хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:GetValueBool ``

## `` MovieGraphValueContainer:GetValueByte ``

Получает значение байта хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:GetValueByte ``

## `` MovieGraphValueContainer:GetValueClass ``

Получает значение UСlass хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:GetValueClass ``

## `` MovieGraphValueContainer:GetValueContainerType ``

Получает тип контейнера содержащегося значения.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:GetValueContainerType ``

## `` MovieGraphValueContainer:GetValueDouble ``

Получает двойное значение хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:GetValueDouble ``

## `` MovieGraphValueContainer:GetValueEnum ``

Получает значение перечисления (для конкретного перечисления) хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:GetValueEnum ``

## `` MovieGraphValueContainer:GetValueFloat ``

Получает значение с плавающей запятой хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:GetValueFloat ``

## `` MovieGraphValueContainer:GetValueInt32 ``

Получает значение int32 хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:GetValueInt32 ``

## `` MovieGraphValueContainer:GetValueInt64 ``

Получает значение int64 хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:GetValueInt64 ``

## `` MovieGraphValueContainer:GetValueName ``

Получает значение FName хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:GetValueName ``

## `` MovieGraphValueContainer:GetValueObject ``

Получает значение объекта (для конкретного класса) хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:GetValueObject ``

## `` MovieGraphValueContainer:GetValueSerializedString ``

Получает значение сериализованной строки хранящихся данных.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:GetValueSerializedString ``

## `` MovieGraphValueContainer:GetValueString ``

Получает значение FString хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:GetValueString ``

## `` MovieGraphValueContainer:GetValueText ``

Получает значение FText хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:GetValueText ``

## `` MovieGraphValueContainer:GetValueType ``

Получает тип сохранённых данных.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:GetValueType ``

## `` MovieGraphValueContainer:GetValueTypeObject ``

Получает объект, который определяет перечисление, структуру или класс.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:GetValueTypeObject ``

## `` MovieGraphValueContainer:SetValueBool ``

Устанавливает логическое значение хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:SetValueBool ``

## `` MovieGraphValueContainer:SetValueByte ``

Устанавливает значение байта хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:SetValueByte ``

## `` MovieGraphValueContainer:SetValueClass ``

Устанавливает значение класса хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:SetValueClass ``

## `` MovieGraphValueContainer:SetValueContainerType ``

Устанавливает тип контейнера сохранённого значения.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:SetValueContainerType ``

## `` MovieGraphValueContainer:SetValueDouble ``

Устанавливает двойное значение хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:SetValueDouble ``

## `` MovieGraphValueContainer:SetValueEnum ``

Устанавливает значение перечисления хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:SetValueEnum ``

## `` MovieGraphValueContainer:SetValueFloat ``

Устанавливает значение с плавающей запятой хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:SetValueFloat ``

## `` MovieGraphValueContainer:SetValueInt32 ``

Устанавливает значение int32 хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:SetValueInt32 ``

## `` MovieGraphValueContainer:SetValueInt64 ``

Устанавливает значение int64 хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:SetValueInt64 ``

## `` MovieGraphValueContainer:SetValueName ``

Устанавливает значение FName хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:SetValueName ``

## `` MovieGraphValueContainer:SetValueObject ``

Устанавливает значение объекта хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:SetValueObject ``

## `` MovieGraphValueContainer:SetValueSerializedString ``

Устанавливает сериализованное значение хранящихся данных. Строка должна быть сериализованным представлением значения. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:SetValueSerializedString ``

## `` MovieGraphValueContainer:SetValueString ``

Устанавливает значение FString хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:SetValueString ``

## `` MovieGraphValueContainer:SetValueText ``

Устанавливает значение FText хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:SetValueText ``

## `` MovieGraphValueContainer:SetValueType ``

Устанавливает тип сохранённых данных. Для перечисления, структуры и классов необходимо указать объект типа значения.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:SetValueType ``

## `` MovieGraphValueContainer:SetValueTypeObject ``

Устанавливает объект, определяющий перечисление, структуру или класс.

`` /Script/MovieRenderPipelineCore.MovieGraphValueContainer:SetValueTypeObject ``

## `` MovieGraphValueView:AddProperties ``

Массовое добавление свойств в контейнер. Этот способ гораздо эффективнее, чем циклически вызывать AddProperty(). Возвращает true, если все свойства успешно добавлены,
в противном случае — false.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:AddProperties ``

## `` MovieGraphValueView:AddProperty ``

Добавляет новое свойство в контейнер. Если свойство с указанным названием уже существует, операция добавления не будет выполнена. Возвращает true
при успешном добавлении, в противном случае — false.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:AddProperty ``

## `` MovieGraphValueView:GetNumProperties ``

Получает количество свойств, которые содержатся в этом контейнере.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:GetNumProperties ``

## `` MovieGraphValueView:GetPropertyMetadata ``

Получает метаданные из указанного свойства.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:GetPropertyMetadata ``

## `` MovieGraphValueView:GetPropertyNames ``

Получает названия свойств в этом контейнере.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:GetPropertyNames ``

## `` MovieGraphValueView:GetValueBool ``

Получает значение типа bool хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:GetValueBool ``

## `` MovieGraphValueView:GetValueByte ``

Получает значение байта хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:GetValueByte ``

## `` MovieGraphValueView:GetValueClass ``

Получает значение UСlass хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:GetValueClass ``

## `` MovieGraphValueView:GetValueContainerType ``

Получает контейнерный тип содержащегося значения.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:GetValueContainerType ``

## `` MovieGraphValueView:GetValueDouble ``

Получает значение типа double хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:GetValueDouble ``

## `` MovieGraphValueView:GetValueEnum ``

Получает значение типа enum (для определённого перечисления) хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:GetValueEnum ``

## `` MovieGraphValueView:GetValueFloat ``

Получает значение типа float хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:GetValueFloat ``

## `` MovieGraphValueView:GetValueInt32 ``

Получает значение int32 хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:GetValueInt32 ``

## `` MovieGraphValueView:GetValueInt64 ``

Получает значение int64 хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:GetValueInt64 ``

## `` MovieGraphValueView:GetValueName ``

Получает значение FName хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:GetValueName ``

## `` MovieGraphValueView:GetValueObject ``

Получает значение объекта (для конкретного класса) хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:GetValueObject ``

## `` MovieGraphValueView:GetValueSerializedString ``

Получает значение сериализованной строки хранящихся данных.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:GetValueSerializedString ``

## `` MovieGraphValueView:GetValueString ``

Получает значение FString хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:GetValueString ``

## `` MovieGraphValueView:GetValueText ``

Получает значение FText хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:GetValueText ``

## `` MovieGraphValueView:GetValueType ``

Получает тип сохранённых данных.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:GetValueType ``

## `` MovieGraphValueView:GetValueTypeObject ``

Получает объект, который определяет перечисление, структуру или класс.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:GetValueTypeObject ``

## `` MovieGraphValueView:HasProperty ``

Возвращает true, если свойство по заданному названию существует в контейнере, в противном случае — false.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:HasProperty ``

## `` MovieGraphValueView:IsValid ``

Определяет действительность этого представления (т. е. направляет на ненулевое мультимножество свойств, где само мультимножество действительно).

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:IsValid ``

## `` MovieGraphValueView:RemoveAllProperties ``

Удаляет все свойства и их значения, эффективно сбрасывая мультимножество свойств.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:RemoveAllProperties ``

## `` MovieGraphValueView:RemoveProperty ``

Удаляет свойство по заданному названию. Возвращает true при успешном удалении, в противном случае — false.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:RemoveProperty ``

## `` MovieGraphValueView:SetValueBool ``

Устанавливает логическое значение хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:SetValueBool ``

## `` MovieGraphValueView:SetValueByte ``

Устанавливает значение байта хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:SetValueByte ``

## `` MovieGraphValueView:SetValueClass ``

Устанавливает значение класса хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:SetValueClass ``

## `` MovieGraphValueView:SetValueContainerType ``

Устанавливает тип контейнера сохранённого значения.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:SetValueContainerType ``

## `` MovieGraphValueView:SetValueDouble ``

Устанавливает двойное значение хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:SetValueDouble ``

## `` MovieGraphValueView:SetValueEnum ``

Устанавливает значение перечисления хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:SetValueEnum ``

## `` MovieGraphValueView:SetValueFloat ``

Устанавливает значение с плавающей запятой хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:SetValueFloat ``

## `` MovieGraphValueView:SetValueInt32 ``

Устанавливает значение int32 хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:SetValueInt32 ``

## `` MovieGraphValueView:SetValueInt64 ``

Устанавливает значение int64 хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:SetValueInt64 ``

## `` MovieGraphValueView:SetValueName ``

Устанавливает значение FName хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:SetValueName ``

## `` MovieGraphValueView:SetValueObject ``

Устанавливает значение объекта хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:SetValueObject ``

## `` MovieGraphValueView:SetValueSerializedString ``

Устанавливает сериализованное значение хранящихся данных. Строка должна быть сериализованным представлением значения. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:SetValueSerializedString ``

## `` MovieGraphValueView:SetValueString ``

Устанавливает значение FString хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:SetValueString ``

## `` MovieGraphValueView:SetValueText ``

Устанавливает значение FText хранящихся данных. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:SetValueText ``

## `` MovieGraphValueView:SetValueType ``

Устанавливает тип сохранённых данных. Для перечисления, структуры и классов необходимо указать объект типа значения.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:SetValueType ``

## `` MovieGraphValueView:SetValueTypeObject ``

Устанавливает объект, определяющий перечисление, структуру или класс.

`` /Script/MovieRenderPipelineCore.MovieGraphValueView:SetValueTypeObject ``

## `` MovieGraphVariable:GetCategory ``

Получает категорию (если таковая имеется), назначенную этой переменной.

`` /Script/MovieRenderPipelineCore.MovieGraphVariable:GetCategory ``

## `` MovieGraphVariable:IsGlobal ``

Возвращает true, если эта переменная является глобальной

`` /Script/MovieRenderPipelineCore.MovieGraphVariable:IsGlobal ``

## `` MovieGraphVariable:SetCategory ``

Устанавливает для переменной указанную категорию. Учтите, что указанная здесь категория может не быть окончательной категорией, заданной для
переменной (InNewCategory передаётся через FName::NameToDisplayString()).

`` /Script/MovieRenderPipelineCore.MovieGraphVariable:SetCategory ``

## `` MovieGraphVariableNode:GetVariable ``

Получает переменную, которую представляет этот узел.

`` /Script/MovieRenderPipelineCore.MovieGraphVariableNode:GetVariable ``

## `` MovieGraphVariableNode:IsGlobalVariable ``

Возвращает true, если этот узел представляет глобальную переменную, в противном случае — false.

`` /Script/MovieRenderPipelineCore.MovieGraphVariableNode:IsGlobalVariable ``

## `` MovieGraphVariableNode:SetVariable ``

Задаёт переменную, которую представляет этот узел.

`` /Script/MovieRenderPipelineCore.MovieGraphVariableNode:SetVariable ``

## `` MovieJobVariableAssignmentContainer:GetGraphConfig ``

Получает граф, связанный с этим контейнером.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:GetGraphConfig ``

## `` MovieJobVariableAssignmentContainer:GetValueBool ``

Получает логическое значение указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:GetValueBool ``

## `` MovieJobVariableAssignmentContainer:GetValueByte ``

Получает значение байта указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:GetValueByte ``

## `` MovieJobVariableAssignmentContainer:GetValueClass ``

Получает значение UСlass указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:GetValueClass ``

## `` MovieJobVariableAssignmentContainer:GetValueContainerType ``

Получает тип контейнера содержащегося значения в указанном свойстве.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:GetValueContainerType ``

## `` MovieJobVariableAssignmentContainer:GetValueDouble ``

Получает двойное значение указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:GetValueDouble ``

## `` MovieJobVariableAssignmentContainer:GetValueEnum ``

Получает значение перечисления (для конкретного перечисления) указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:GetValueEnum ``

## `` MovieJobVariableAssignmentContainer:GetValueFloat ``

Получает значение с плавающей запятой указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:GetValueFloat ``

## `` MovieJobVariableAssignmentContainer:GetValueInt32 ``

Получает значение int32 указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:GetValueInt32 ``

## `` MovieJobVariableAssignmentContainer:GetValueInt64 ``

Получает значение int64 указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:GetValueInt64 ``

## `` MovieJobVariableAssignmentContainer:GetValueName ``

Получает значение FName указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:GetValueName ``

## `` MovieJobVariableAssignmentContainer:GetValueObject ``

Получает значение объекта (для конкретного класса) указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:GetValueObject ``

## `` MovieJobVariableAssignmentContainer:GetValueSerializedString ``

Получает значение сериализованной строки указанного свойства.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:GetValueSerializedString ``

## `` MovieJobVariableAssignmentContainer:GetValueString ``

Получает значение FString указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:GetValueString ``

## `` MovieJobVariableAssignmentContainer:GetValueText ``

Получает значение FText указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:GetValueText ``

## `` MovieJobVariableAssignmentContainer:GetValueType ``

Получает тип значения, сохранённого в указанном свойстве.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:GetValueType ``

## `` MovieJobVariableAssignmentContainer:GetValueTypeObject ``

Получает объект, который определяет перечисление, структуру или класс, сохранённые в указанном свойстве.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:GetValueTypeObject ``

## `` MovieJobVariableAssignmentContainer:GetVariableAssignmentEnableState ``

Получает состояние включения назначения переменной для предоставленной переменной графа. Состояние включения предоставляется
через bOutIsEnabled. Возвращает значение true, если состояние включения было установлено на переменной, а параметр bOutIsEnabled был изменён; в противном случае — возвращает false.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:GetVariableAssignmentEnableState ``

## `` MovieJobVariableAssignmentContainer:SetGraphConfig ``

Устанавливает конфигурацию графа, связанную с присвоениями переменных.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:SetGraphConfig ``

## `` MovieJobVariableAssignmentContainer:SetValueBool ``

Устанавливает логическое значение указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:SetValueBool ``

## `` MovieJobVariableAssignmentContainer:SetValueByte ``

Устанавливает значение байта указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:SetValueByte ``

## `` MovieJobVariableAssignmentContainer:SetValueClass ``

Устанавливает значение класса указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:SetValueClass ``

## `` MovieJobVariableAssignmentContainer:SetValueDouble ``

Устанавливает двойное значение указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:SetValueDouble ``

## `` MovieJobVariableAssignmentContainer:SetValueEnum ``

Устанавливает значение перечисления указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:SetValueEnum ``

## `` MovieJobVariableAssignmentContainer:SetValueFloat ``

Устанавливает значение с плавающей запятой указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:SetValueFloat ``

## `` MovieJobVariableAssignmentContainer:SetValueInt32 ``

Устанавливает значение int32 указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:SetValueInt32 ``

## `` MovieJobVariableAssignmentContainer:SetValueInt64 ``

Устанавливает значение int64 указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:SetValueInt64 ``

## `` MovieJobVariableAssignmentContainer:SetValueName ``

Устанавливает значение FName указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:SetValueName ``

## `` MovieJobVariableAssignmentContainer:SetValueObject ``

Устанавливает значение объекта указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:SetValueObject ``

## `` MovieJobVariableAssignmentContainer:SetValueSerializedString ``

Устанавливает сериализованное значение этого элемента. Строка должна быть сериализованным представлением значения. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:SetValueSerializedString ``

## `` MovieJobVariableAssignmentContainer:SetValueString ``

Устанавливает значение FString указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:SetValueString ``

## `` MovieJobVariableAssignmentContainer:SetValueText ``

Устанавливает значение FText указанного свойства. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:SetValueText ``

## `` MovieJobVariableAssignmentContainer:SetVariableAssignmentEnableState ``

Обновляет текущее назначение переменной для предоставленной переменной графа до нового состояния включения или добавляет новое
назначение и обновляет его состояние включения. При ошибке возвращает значение false, в противном случае — true.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:SetVariableAssignmentEnableState ``

## `` MovieJobVariableAssignmentContainer:UpdateGraphVariableOverrides ``

Обновляет переопределения сохранённых переменных, чтобы они отражали готовые настройки графа. Существующие переопределения будут изменены в соответствии с
именем переменной графа, типа значения, типа объекта и типа контейнера. Кроме того, устаревшие переопределения без
соответствующей переменой графа будут удаляться, а для переменных графов без переопределений будут созданы
новые переопределения.

`` /Script/MovieRenderPipelineCore.MovieJobVariableAssignmentContainer:UpdateGraphVariableOverrides ``

## `` MoviePipeline:GetInitializationTime ``

Возвращает время инициализации конвейера этого фильма.

`` /Script/MovieRenderPipelineCore.MoviePipeline:GetInitializationTime ``

## `` MoviePipeline:GetInitializationTimeOffset ``

Смещение, которое следует применить к GetInitializationTime() при генерации
связанных с {time} токенов имени файла. GetInitializationTime() — время часового пояса UTC, и поэтому равняется
или нулю (при вызове SetInitializationTime) или смещению от UTC.

`` /Script/MovieRenderPipelineCore.MoviePipeline:GetInitializationTimeOffset ``

## `` MoviePipeline:GetPipelinePrimaryConfig ``

Получить основную конфигурацию, использовавшуюся для отрисовки этой сцены. Содержит глобальные настройки сцены, а также конфигурации для каждой сцены,
которые могут содержать собственные настройки.

`` /Script/MovieRenderPipelineCore.MoviePipeline:GetPipelinePrimaryConfig ``

## `` MoviePipeline:Initialize ``

Инициализировать конвейер видео с указанными настройками. При этом будет запущен процесс отрисовки.
@param InJob  — Содержит настройки и последовательность для отрисовки этого конвейера видео.

`` /Script/MovieRenderPipelineCore.MoviePipeline:Initialize ``

## `` MoviePipeline:OnMoviePipelineFinishedImpl ``

Эта функция должна вызываться исполнителем, когда выполнение завершено (следует вызывать даже в случае ошибки)

`` /Script/MovieRenderPipelineCore.MoviePipeline:OnMoviePipelineFinishedImpl ``

## `` MoviePipeline:SetInitializationTime ``

Переопределить время инициализации конвейера этого видеоролика. Эту функцию можно использовать для ферм отрисовки,
чтобы задания на всех машинах использовали одни и те же дату и время вместо их расчёта на каждой машине отдельно.
Очищает автоматически рассчитанное значение InitializationTimeOffset, после чего токены времени будут записываться во времени часового пояса UTC.

Необходимо вызывать после ::Initialize(...)

@param InDateTime — Ожидается нахождение в часовом поясе UTC.

`` /Script/MovieRenderPipelineCore.MoviePipeline:SetInitializationTime ``

## `` MoviePipelineBase:IsShutdownRequested ``

Определяет статус вызова RequestShutdown().

`` /Script/MovieRenderPipelineCore.MoviePipelineBase:IsShutdownRequested ``

## `` MoviePipelineBase:RequestShutdown ``

Запросить остановку конвейера фильма в ближайшее доступное время. Конвейер попытается отказаться
от текущего кадра (например, как в случае, когда имеются ожидающиеся временные образцы), при этом для него можно задать принудительное
завершение, если пространственные образцы уже отправлены на графический процессор. Поток завершения будет выполнен, чтобы гарантировать
запись уже завершённой работы на диск. Это неблокирующая операция; если нужно заблокировать
выполнение до полного завершения, вместо неё используйте Shutdown().

@param bIsError — Является ли это запросом на преждевременное завершение из-за ошибки.

Эта функция потокобезопасна.

`` /Script/MovieRenderPipelineCore.MoviePipelineBase:RequestShutdown ``

## `` MoviePipelineBase:Shutdown ``

Прекращает всю дальнейшую работу на этом конвейере видеоролика и запускает процесс завершения работы,
чтобы обеспечить запись уже выполненной работы на диск. Это блокирующая операция, которая не возвращает результат до завершения
всей невыполненной работы.

@param bIsError — Состояние преждевременного завершения из-за ошибки

Эта функция должна вызываться только из игрового потока.

`` /Script/MovieRenderPipelineCore.MoviePipelineBase:Shutdown ``

## `` MoviePipelineBlueprintLibrary:DuplicateSequence ``

Копирует указанную последовательность с использованием копии средней глубины. При стандартном копировании будет скопирована только
последовательность верхнего уровня (поскольку сцены и подпоследовательности являются другими отдельными ресурсами), поэтому эта функция
рекурсивно копирует указанную последовательность, сцену и подпоследовательность, после чего исправляет ссылки
, чтобы они указывали на вновь скопированные последовательности.

Использовать на собственный страх и риск. Некоторые функции могут не работать, будучи скопированными (сложные расположения связанных объектов,
узлы схем GetSequenceBinding и т. д.), но могут быть полезны, когда требуется создать много вариантов
с минимальными отличиями (например, при замене актора, дорожки и т. д.).

При этом не копируются ресурсы за пределами "Сцены/Подпоследовательности", на которые указывает последовательность.

@param        Outer           - Outer вновь скопированного объекта. Оставьте null для TransientPackage();
@param        InSequence      - Последовательность для рекурсивного копирования.
@return                               - Скопированная последовательность, либо null, если последовательность для копирования не была предоставлена.

`` /Script/MovieRenderPipelineCore.MoviePipelineBlueprintLibrary:DuplicateSequence ``

## `` MoviePipelineBlueprintLibrary:FindOrGetDefaultSettingForShot ``

Разрешает доступ к настройке предоставленного типа для конкретной сцены.

`` /Script/MovieRenderPipelineCore.MoviePipelineBlueprintLibrary:FindOrGetDefaultSettingForShot ``

## `` MoviePipelineBlueprintLibrary:GetBackbufferResolution ``

Получает разрешение, которое будет использоваться движком при отрисовке кадра. Включает переполнение и замощение

`` /Script/MovieRenderPipelineCore.MoviePipelineBlueprintLibrary:GetBackbufferResolution ``

## `` MoviePipelineBlueprintLibrary:GetCompletionPercentage ``

Получает процент завершения конвейера в диапазоне 0–1

`` /Script/MovieRenderPipelineCore.MoviePipelineBlueprintLibrary:GetCompletionPercentage ``

## `` MoviePipelineBlueprintLibrary:GetCurrentVersionNumber ``

Получает номер кэшированной версии, рассчитанный для текущего снимка. Он зависит от того, где именно использовался токен версии в выводе имени файла.
Так, если {version} идёт до {shot_name}, то для всех снимков будет использоваться один номер версии, а если после — для каждого снимка может
использоваться свой номер версии (наибольший найденный номер для этого конкретного снимка). Эта функция должна получить номер, использованный на
шаге записи имени файла.

`` /Script/MovieRenderPipelineCore.MoviePipelineBlueprintLibrary:GetCurrentVersionNumber ``

## `` MoviePipelineBlueprintLibrary:GetDesiredOutputResolution ``

Получает требуемое выходное разрешение для очереди отрисовки фильма, указанное пользователем. Не включает ограничения на переполнение, замощение или соотношение сторон
и является целевым разрешением, которое конвейер обычно выводит (например, при обрезке переполнения в форматах, отличающихся от EXR). Использовать GetOverscannedResolution или
GetBackbufferResolution для получения разрешений, учитывающих переполнение и замощение соответственно

`` /Script/MovieRenderPipelineCore.MoviePipelineBlueprintLibrary:GetDesiredOutputResolution ``

## `` MoviePipelineBlueprintLibrary:GetEffectiveOutputResolution ``

Если процент нерабочей области больше 0, мы отрисовываем дополнительные пиксели. Эта функция возвращает разрешение с учётом нерабочей области.

`` /Script/MovieRenderPipelineCore.MoviePipelineBlueprintLibrary:GetEffectiveOutputResolution ``

## `` MoviePipelineBlueprintLibrary:GetEstimatedTimeRemaining ``

Получить приблизительное количество времени, остающегося для текущего конвейера. Определяется на основе отношения
общего количества образцов для отрисовки и уже отрисованных образцов. Выдаёт неточное значение при использовании замедления времени
и повышает точность в ходе отрисовки.

@param        InPipeline      Конвейер для получения оценки времени.
@param        OutEstimate     Полученная оценка или FTimespan(), если значение оценки некорректное.
@return                               true, если можно рассчитать корректную оценку, или false, если для расчёта ещё не все готово (т. е. не выполнена отрисовка достаточного количества образцов)

`` /Script/MovieRenderPipelineCore.MoviePipelineBlueprintLibrary:GetEstimatedTimeRemaining ``

## `` MoviePipelineBlueprintLibrary:GetMapPackageName ``

Получить название пакета для карты в этом задании. Команда перемещения уровня требует наличия пути пакета, а не пути ресурса.

`` /Script/MovieRenderPipelineCore.MoviePipelineBlueprintLibrary:GetMapPackageName ``

## `` MoviePipelineBlueprintLibrary:GetMoviePipelineEngineChangelistLabel ``

Получение строки для представления номера списка изменений для вшитого элемента. Для этого может использоваться модульная функция, если необходимо постоянно заменить эти данные другой информацией.

`` /Script/MovieRenderPipelineCore.MoviePipelineBlueprintLibrary:GetMoviePipelineEngineChangelistLabel ``

## `` MoviePipelineBlueprintLibrary:GetOverscanCropRectangle ``

Получает прямоугольник, который обрезает все переполнения, применённые к сцене. Если переполнение отсутствует, возвращаемый прямоугольник будет соответствовать прямоугольнику резервного буфера
@param InPrimaryConfig                       - Конфигурация конвейера, обеспечивающая контекст для определения разрешения
@param InPipelineExecutorShot        - Эпизод, генерируемый конвейером
@param DefaultOverscan                       - Значение переполнения по умолчанию, используемое при отсутствии настроек камеры, которые обеспечивают значение переопределения переполнения, в диапазоне от 0,0 до 1,0
@return                                                      - Возвращает прямоугольник обрезки с разрешением, соответствующим запрошенному выходному разрешению

`` /Script/MovieRenderPipelineCore.MoviePipelineBlueprintLibrary:GetOverscanCropRectangle ``

## `` MoviePipelineBlueprintLibrary:GetOverscannedResolution ``

Получает разрешение переполнения, которое является целевым выходным разрешением, масштабированным по любому настроенному значению переполнения

`` /Script/MovieRenderPipelineCore.MoviePipelineBlueprintLibrary:GetOverscannedResolution ``

## `` MoviePipelineBlueprintLibrary:GetPipelineState ``

Получить текущее состояние указанного конвейера. Для получения подробной информации о каждом состоянии см. EMovieRenderPipelineState.

@param        InPipeline      Конвейер, для которого необходимо получить состояние.
@return                               Возвращает текущее состояние.

`` /Script/MovieRenderPipelineCore.MoviePipelineBlueprintLibrary:GetPipelineState ``

## `` MoviePipelineBlueprintLibrary:LoadManifestFileFromString ``

Загружает указанный файл манифеста и преобразует его в UMoviePipelineQueue. Используется в сочетании с SaveQueueToManifestFile.

`` /Script/MovieRenderPipelineCore.MoviePipelineBlueprintLibrary:LoadManifestFileFromString ``

## `` MoviePipelineBlueprintLibrary:ResolveFilenameFormatArguments ``

Преобразует указанное значение InFormatString путём конвертации {format_strings} в настройки, указанные первичной конфигурацией.
@param        InFormatString          Строка формата (в виде "{format_key1}_{format_key2}") для преобразования.
@param        InParams                        Параметры преобразования строки формата. Для получения подробной информации см. свойства FMoviePipelineFilenameResolveParams.
                                                              Предполагается, что все параметры будут указаны, с тем чтобы их можно было использовать для преобразования строк, в противном случае могут использоваться значения
                                                              по умолчанию.
@param        OutFinalPath            Итоговый путь к файлу, составленный как сочетание строки формата и параметров преобразования.
@return       Возвращает OutMergedFormatArgs — объединённый набор пар ключ/значение для аргументов имени файла и метаданных, объединяющий все источники.

`` /Script/MovieRenderPipelineCore.MoviePipelineBlueprintLibrary:ResolveFilenameFormatArguments ``

## `` MoviePipelineBlueprintLibrary:ResolveVersionNumber ``

Если номер версии вручную указан в задаче, возвращает его. В противном случае ищет в выходном каталоге наивысшую уже существующую версию (и увеличивает её на единицу, если bGetNextVersion имеет значение true.

`` /Script/MovieRenderPipelineCore.MoviePipelineBlueprintLibrary:ResolveVersionNumber ``

## `` MoviePipelineBlueprintLibrary:UpdateJobShotListFromSequence ``

Сканирование предоставленной последовательности в задании для определения, какие отрезки переключения камеры мы попытаемся отрисовать, и обновление списка сцен задания.

`` /Script/MovieRenderPipelineCore.MoviePipelineBlueprintLibrary:UpdateJobShotListFromSequence ``

## `` MoviePipelineConfigBase:CopyFrom ``

Копировать эту конфигурацию из другой существующей конфигурации.

`` /Script/MovieRenderPipelineCore.MoviePipelineConfigBase:CopyFrom ``

## `` MoviePipelineConfigBase:FindOrAddSettingByClass ``

Находит настройку определённого типа для конфигурации этого конвейера и добавляет её, если она отсутствует.
@param InClass - Класс, для которого вы хотите найти или создать объект настройки.
@param bIncludeDisabledSettings - если true, отключённые настройки будут добавлены в поиск
@param bExactMatch — если true, будут обнаруживаться только точные соответствия указанного класса, в ином случае будут также обнаруживаться подклассы указанного класса
@return Возвращает экземпляр этого класса как настройку этой конфигурации.

`` /Script/MovieRenderPipelineCore.MoviePipelineConfigBase:FindOrAddSettingByClass ``

## `` MoviePipelineConfigBase:FindSettingByClass ``

Поиск настройки определённого типа для этой конфигурации.
@param InClass - Класс, для которого следует найти объект настройки.
@param bIncludeDisabledSettings - если true, отключённые настройки будут добавлены в поиск
@param bExactMatch — если true, будут обнаруживаться только точные соответствия указанного класса, в ином случае будут также обнаруживаться подклассы указанного класса
@return Возвращает экземпляр этого класса, если он уже существует как настройка этой конфигурации, иначе — \'null\'.

`` /Script/MovieRenderPipelineCore.MoviePipelineConfigBase:FindSettingByClass ``

## `` MoviePipelineConfigBase:FindSettingsByClass ``

Поиск всех настроек определённого типа для этой конфигурации.
@param InClass - Класс, для которого следует найти объект настройки.
@param bIncludeDisabledSettings - если true, отключённые настройки будут добавлены в поиск
@param bExactMatch — если true, будут обнаруживаться только точные соответствия указанного класса, в ином случае будут также обнаруживаться подклассы указанного класса
@return Возвращает массив экземпляров этого класса, если он уже существует как настройка этой конфигурации.

`` /Script/MovieRenderPipelineCore.MoviePipelineConfigBase:FindSettingsByClass ``

## `` MoviePipelineConfigBase:GetConfigOrigin ``

Получает информацию о конфигурации, на которой была изначально основана эта конфигурация (если таковая имеется). Начало координат будет установлено только на переходных
конфигурациях; начало координат будет иметь значение \'nullptr\' для непереходных конфигураций, поскольку началом координат будет этот объект.

`` /Script/MovieRenderPipelineCore.MoviePipelineConfigBase:GetConfigOrigin ``

## `` MoviePipelineConfigBase:GetUserSettings ``

Возвращает массив всех настроек в данной конфигурации, которые пользователь добавил с использованием интерфейса или сценариев.

`` /Script/MovieRenderPipelineCore.MoviePipelineConfigBase:GetUserSettings ``

## `` MoviePipelineConfigBase:RemoveSetting ``

Удаляет указанный экземпляр из нашего списка настроек.

`` /Script/MovieRenderPipelineCore.MoviePipelineConfigBase:RemoveSetting ``

## `` MoviePipelineConfigBase:SetConfigOrigin ``

Устанавливает конфигурацию, из которой произошла эта конфигурация (если таковая имеется). Начало координат следует устанавливать только для переходных конфигураций.

`` /Script/MovieRenderPipelineCore.MoviePipelineConfigBase:SetConfigOrigin ``

## `` MoviePipelineExecutorBase:CancelAllJobs ``

Прервать текущее выполняемое задание и пропустить все остальные задания.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorBase:CancelAllJobs ``

## `` MoviePipelineExecutorBase:CancelCurrentJob ``

Прервать текущее выполняемое задание.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorBase:CancelCurrentJob ``

## `` MoviePipelineExecutorBase:ConnectSocket ``

Пытается подключить разъём к указанному хосту и порту. Это блокирующий вызов.
@param InHostName     Имя хоста для подключения, например "127.0.0.1"
@param InPort         Порт хоста для подключения.
@return Возвращает true, если разъём успешно подключен к указанному хосту и порту.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorBase:ConnectSocket ``

## `` MoviePipelineExecutorBase:DisconnectSocket ``

Отключает держатель (если он в данный момент подключён).

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorBase:DisconnectSocket ``

## `` MoviePipelineExecutorBase:Execute ``

Выполнение в заданной очерёдности. Вы отвечаете за принятие решения о том, как
обрабатывать каждую задачу в очереди и выполнять их. Метод OnExecutorFinished следует вызывать, когда все задачи завершены,
и он может сообщать как о успешном завершении, так и о предупреждениях, отмене или ошибках.

Для реализации на C++ переопределите "virtual void Execute_Implementation() const override"
Для реализации на Python/BP переопределите
      @unreal.ufunction(override=True)
      def execute(self):

@param InPipelineQueue Очередь, для которой будет выполняться обработка всех задач. Может быть пустым
                                                        при использовании определённых комбинаций флажков командной строки для отрисовки/сценариев.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorBase:Execute ``

## `` MoviePipelineExecutorBase:GetPostRenderAction ``

Получить действие, которое будет выполняться по завершении всех отрисовок в очереди.

Для реализации на C++ переопределите `virtual EMoviePipelinePostRenderActionType GetPostRenderAction_Implementation() override`
Для реализации на Python/BP переопределите
      @unreal.ufunction(override=True)
      def get_post_render_action(self):

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorBase:GetPostRenderAction ``

## `` MoviePipelineExecutorBase:GetStatusMessage ``

Получить сообщение текущего состояния для этого задания. Может быть пустой строкой.

Для реализации на C++ переопределите `virtual FString GetStatusMessage_Implementation() override`
Для реализации на Python/BP переопределите
      @unreal.ufunction(override=True)
      def get_status_message(self):
              возврат ?

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorBase:GetStatusMessage ``

## `` MoviePipelineExecutorBase:GetStatusProgress ``

Получить текущий ход выполнения, установленный в последний раз SetStatusProgress. 0 по умолчанию.

Для реализации на C++ переопределите `virtual float GetStatusProgress_Implementation() override`
Для реализации на Python/BP переопределите
      @unreal.ufunction(override=True)
      def get_status_progress(self):
              возврат ?

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorBase:GetStatusProgress ``

## `` MoviePipelineExecutorBase:GetSupportsPostRenderActions ``

Уточнить, поддерживает ли этот исполнитель действие после отрисовки.

Базовые классы исполнителя не реализуют действия после отрисовки. Исполнители, возвращающие здесь значение true, должны реализовывать поддержку для самих
действий после отрисовки.

Для реализации на C++ переопределите `virtual bool GetSupportsPostRenderActions_Implementation() override`
Для реализации на Python/BP переопределите
      @unreal.ufunction(override=True)
      def get_supports_post_render_actions(self):

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorBase:GetSupportsPostRenderActions ``

## `` MoviePipelineExecutorBase:IsRendering ``

Сообщить о текущем состоянии исполнителя. Используется, чтобы узнать, можно ли снова вызвать Execute.

Для реализации на C++ переопределите "virtual void Execute_Implementation() const override"
Для реализации на Python/BP переопределите
      @unreal.ufunction(override=True)
      def is_rendering(self):
              возврат ?

@return "true", если исполнитель в данный момент работает с очередью на выполнение отрисовки.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorBase:IsRendering ``

## `` MoviePipelineExecutorBase:IsSocketConnected ``

Возвращает значение true, если держатель является подсоединённым в настоящее время, и false — в ином случае. Вызвать ConnectSocket для попытки выполнить соединение.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorBase:IsSocketConnected ``

## `` MoviePipelineExecutorBase:OnBeginFrame ``

Вызывается один раз в начале каждого кадра движка.

Для реализации на C++ переопределите `virtual bool OnBeginFrame_Implementation() override`
Для реализации на Python/BP переопределите
      @unreal.ufunction(override=True)
      def on_begin_frame(self):
              super().on_begin_frame()

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorBase:OnBeginFrame ``

## `` MoviePipelineExecutorBase:OnExecutorFinishedImpl ``

Следует вызывать, когда исполнитель завершил выполнение всех задач,
которые ему были поручены. Следует вызывать также в случае ошибки
и передавать "false" в качестве значения success, чтобы сообщить вызывающей функции о неудаче. Ошибки
должны передаваться через делегат ошибок. Это удобный способ узнать об ошибке в конце выполнения
без необходимости отслеживать её самостоятельно.

@param bInSuccess     "true", если конвейер успешно выполнил все задачи. False, если произошла ошибка.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorBase:OnExecutorFinishedImpl ``

## `` MoviePipelineExecutorBase:SendHTTPRequest ``

Отправляет асинхронный HTTP-запрос. Ответы будут возвращаться в событии OnHTTPResponseRecieved.

@param InURL          URL для отправки запроса.
@param InVerb         HTTP-операция для запроса. GET, PUT, POST и т. д.
@param InMessage      Содержимое запроса.
@param InHeaders      Заголовки, которые следует установить в запросе.

@return Возвращает индекс для запроса. Этот индекс будет предоставлен в событии OnHTTPResponseReceived, чтобы
                можно было сделать несколько HTTP-запросов одновременно и различать их при получении, даже если они поступят в неправильном порядке.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorBase:SendHTTPRequest ``

## `` MoviePipelineExecutorBase:SendSocketMessage ``

Отправляет сообщение по разъёму, если он в данный момент подсоединён. Сообщения в ответ будут поступать в событии OnSocketMessageReceived.
@param InMessage        Отправляемое сообщение. Будет отправлено по разъёму (при подключении) с префиксом размером 4 байта (int32) в
                                        сообщении, чтобы принимающая сторона знала, сколько данных нужно принять до завершения. Это предотвращает случайное разделение
                                        JSON-строк пополам.
@return "true", если сообщение было успешно отправлено.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorBase:SendSocketMessage ``

## `` MoviePipelineExecutorBase:SetMoviePipelineClass ``

Указать, какой тип класса MoviePipeline должен быть создан этим исполнителем при обработке задач.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorBase:SetMoviePipelineClass ``

## `` MoviePipelineExecutorBase:SetPostRenderAction ``

Установить действие после отрисовки, которое будет использовано по завершении всех отрисовок в очереди.

Для реализации на C++ переопределите `virtual void SetPostRenderAction_Implementation(const EMoviePipelinePostRenderActionType PostRenderAction) override`
Для переопределений реализации Python/схемы
      @unreal.ufunction(override=True)
      def set_post_render_action(self, postRenderAction):

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorBase:SetPostRenderAction ``

## `` MoviePipelineExecutorBase:SetStatusMessage ``

Установить статус исполнителя. Это сокращение ничего не делает в реализациях по умолчанию, но удобно
для реализаций для трансляции обновлений статуса, т. е. вы можете вызвать SetStatusMessage при изменении состояния вашего
исполнителя, и переопределить функцию SetStatusMessage, с тем чтобы она могла что-то сделать (например,
сделать запись в журнале или обновить сторонний API).

Для реализации на C++ переопределите `virtual bool SetStatusMessage_Implementation() override`
Для реализации на Python/BP переопределите
      @unreal.ufunction(override=True)
      def set_status_message(self, inStatus):

@param InStatus       Статусное сообщение, которое вы хотите назначить исполнителю.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorBase:SetStatusMessage ``

## `` MoviePipelineExecutorBase:SetStatusProgress ``

Установить ход выполнения для этого исполнителя. Это сокращение ничего не делает в реализациях по умолчанию, но удобно
для реализаций для трансляции обновлений хода выполнения, т. е. можно вызвать SetStatusProgress при изменении хода выполнения вашего
исполнителя, и переопределить функцию SetStatusProgress, с тем чтобы она могла что-то сделать (например,
сделать запись в журнале или обновить сторонний API).

Не обязательно отражает общий ход выполнения работы, это произвольное значение от 0 до 1, которое
можно использовать для обозначения разных элементов в зависимости от реализации.

Для реализации на C++ переопределите `virtual bool SetStatusProgress_Implementation() override`
Для реализации на Python/BP переопределите
      @unreal.ufunction(override=True)
      def set_status_progress(self, inStatus):

@param InProgress     Прогресс, который должен иметь исполнитель (в диапазоне от 0 до 1).

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorBase:SetStatusProgress ``

## `` MoviePipelineExecutorJob:CanUseConsoleVariableOverrides ``

Возвращает значение true, если переопределения консольных переменных могут использоваться в активной конфигурации.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorJob:CanUseConsoleVariableOverrides ``

## `` MoviePipelineExecutorJob:GetBasicConfig ``

Получает объект базовой конфигурации или nullptr, если базовая конфигурация не была настроена.
Ненулевая конфигурация Basic не означает, что используется именно она;
обратитесь к GetConfigMode() для получения активного типа конфигурации.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorJob:GetBasicConfig ``

## `` MoviePipelineExecutorJob:GetConfigMode ``

Возвращает активный режим конфигурации для этого задания.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorJob:GetConfigMode ``

## `` MoviePipelineExecutorJob:GetConfiguration ``

Получает конфигурацию для задания. Эта конфигурация является отдельной (не связанной ни с какой заготовкой) или содержит
копию исходной заготовки с какими-либо модификациями поверх неё. Если заготовка, на которой была изначально основана эта
конфигурация, больше не существует, эта конфигурация всё равно будет действительной.

Обратите внимание, что ненулевая конфигурация не означает, что эта заготовка является активной конфигурацией;
см. GetConfigMode() для получения типа активной конфигурации.

@see См. GetPresetOrigin()

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorJob:GetConfiguration ``

## `` MoviePipelineExecutorJob:GetGraphPreset ``

Получает графическую готовую настройку, назначенную этому заданию.
Ненулевая конфигурация графа не означает, что конфигурация графа используется;
см. GetConfigMode() для получения активного типа конфигурации.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorJob:GetGraphPreset ``

## `` MoviePipelineExecutorJob:GetOrCreateJobVariableAssignmentsForGraph ``

Этот метод возвращает объект, содержащий переопределения переменных первичного узла, назначенного для этого задания. Вы должны предоставить
точный указатель на граф, который хотите использовать (так как первичный граф может содержать подграфы, которые могут иметь собственные переменные),
хотя это будет то же самое, что и GetGraphPreset(), если вы не используете подграфы и ваши переменные находятся только в первичном графе.

Если вы хотите переопределить переменную в первичном графе только для определённого эпизода, вам нужно получить UMoviePipelineExecutorShot и
вызвать версию классов этой функции, за исключением отправки значения True для дополнительного логического значения.  Подробности см. в комментарии к этой функции.

@param InGraph - Ресурс графа для получения значений переопределения задания. Должен или нет быть определен граф, переменные которого вы хотите изменить.
Это может быть первичный граф (GetGraphPreset()) или один из подграфов, на который он указывает (так как подграф может содержать собственные
переменные, которые отображаются в задании верхнего уровня в интерфейсе редактора).
@return Возвращает объект контейнера, который содержит копию переменных указанного ресурса графа, которая может использоваться для переопределения значений графа
в заданиях без необходимости изменять ресурс по умолчанию.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorJob:GetOrCreateJobVariableAssignmentsForGraph ``

## `` MoviePipelineExecutorJob:GetPresetOrigin ``

Получает заготовку для этого задания, но только в том случае, если заготовка не подвергалась модификациям. Если она подвергалась модификациям, или заготовка
больше не существует, возвращает значение \'nullptr\'.
@see См. GetConfiguration()

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorJob:GetPresetOrigin ``

## `` MoviePipelineExecutorJob:GetStatusMessage ``

Получить сообщение текущего состояния для этого задания. Может быть пустой строкой.

Для реализации на C++ переопределите `virtual FString GetStatusMessage_Implementation() override`
Для реализации на Python/BP переопределите
      @unreal.ufunction(override=True)
      def get_status_message(self):
              возврат ?

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorJob:GetStatusMessage ``

## `` MoviePipelineExecutorJob:GetStatusProgress ``

Получить текущий ход выполнения, установленный в последний раз SetStatusProgress. 0 по умолчанию.

Для реализации на C++ переопределите `virtual float GetStatusProgress_Implementation() override`
Для реализации на Python/BP переопределите
      @unreal.ufunction(override=True)
      def get_status_progress(self):
              возврат ?

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorJob:GetStatusProgress ``

## `` MoviePipelineExecutorJob:IsConsumed ``

Получает информацию о том, помечена ли задача как использованная или нет. Использованную задачу нельзя редактировать
в интерфейсе, её не следует отправлять для отрисовки, так как она уже завершена или
уже выполняется.

Для реализации на C++ переопределите "virtual bool IsConsumed_Implementation() override"
Для реализации на Python/BP переопределите
      @unreal.ufunction(override=True)
      def is_consumed(self):
              возврат ?

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorJob:IsConsumed ``

## `` MoviePipelineExecutorJob:IsEnabled ``

Получает информацию о том, помечена ли задача как разрешённая или нет.

Для реализации на C++ переопределите "virtual bool IsEnabled_Implementation() const override"
Для реализации на Python/BP переопределите
      @unreal.ufunction(override=True)
      def is_enabled(self):
              возврат ?

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorJob:IsEnabled ``

## `` MoviePipelineExecutorJob:IsUsingBasicConfiguration ``

Возвращает значение true, если это задание использует режим базовой конфигурации.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorJob:IsUsingBasicConfiguration ``

## `` MoviePipelineExecutorJob:IsUsingGraphConfiguration ``

Возвращает значение true, если это задание использует конфигурацию в виде графа; в противном случае возвращает false.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorJob:IsUsingGraphConfiguration ``

## `` MoviePipelineExecutorJob:OnDuplicated ``

Следует вызывать для очистки статуса и пользовательских данных после дублирования, чтобы задачи оставались
уникальными и не получали идентификаторы или иное нежелательное поведение от родительской задачи.

Для реализации на C++ переопределите "virtual bool OnDuplicated_Implementation() override"
Для реализации на Python/BP переопределите
      @unreal.ufunction(override=True)
      def on_duplicated(self):

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorJob:OnDuplicated ``

## `` MoviePipelineExecutorJob:SetConfigMode ``

Переключает активный режим конфигурации в задаче.
Для базового режима пассивно инициализирует базовую конфигурацию, если он ещё не существует.
Для режима графа необходимо, чтобы готовая настройка графа уже была назначена (в противном случае возвращает false). See SetGraphPreset().
@return true, если режим был переключён (или уже был запрошенным режимом); false, если переключение невозможно.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorJob:SetConfigMode ``

## `` MoviePipelineExecutorJob:SetConsumed ``

Установить задачу для использования. Использованная задача отключена в интерфейсе,
её не следует отправлять для отрисовки. Это позволяет добавлять задачи в очередь,
отправлять очередь на удалённую ферму (использовать задачи), а затем добавлять дополнительные задачи.
Вторая отправка на ферму не позволит повторно отправлять уже выполняющиеся задачи.

Использование задач можно отменить, когда отрисовка завершится, чтобы снова обеспечить возможность редактирования.

Для реализации на C++ переопределите "virtual void SetConsumed_Implementation() override"
Для реализации на Python/BP переопределите
      @unreal.ufunction(override=True)
      def set_consumed(self, isConsumed):

@param bInConsumed    "true", если задача должна быть использована и отключена для редактирования в интерфейсе.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorJob:SetConsumed ``

## `` MoviePipelineExecutorJob:SetGraphPreset ``

Устанавливает готовую настройку в виде графа, которую будет использовать данное задание. Это приведёт к переключению графа на использование
конфигурации в виде графа, если он её уже не использует.

@param InGraphPreset — Готовая настройка графа, назначаемая для задания.
@param bUpdateVariableAssignments — Установить значение false, если назначение переменных НЕ СЛЕДУЕТ автоматически обновлять с учётом использования готовой настройки графа. Обычно это не требуется, поэтому данный параметр нужно использовать с осторожностью.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorJob:SetGraphPreset ``

## `` MoviePipelineExecutorJob:SetIsEnabled ``

Включить/выключить задание. Параметр отображается пользователю в интерфейсе очереди,
с тем чтобы он мог отключить задание после загрузки очереди и не делать попытку его запуска.

Для реализации на C++ переопределите `virtual void SetIsEnabled_Implementation() override`
Для реализации на Python/BP переопределите
      @unreal.ufunction(override=True)
      def set_is_enabled(self, isEnabled):

@param bInEnabled     True, если задание должно быть включено и отрисовано.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorJob:SetIsEnabled ``

## `` MoviePipelineExecutorJob:SetStatusMessage ``

Установить статус данной задачи в заданное значение. Будет отображаться в интерфейсе, если
значение прогресса установлено менее нуля. Если прогресс > 0, то вместо него
в интерфейсе будет отображаться шкала прогресса. Прогресс и сообщение о текущем состоянии являются косметическими элементами,
их обновление зависит от исполнителя. Похоже на функцию UMoviePipelineExecutor::SetStatusMessage,
но на уровне отдельной задачи.

Для реализации на C++ переопределите "virtual void SetStatusMessage_Implementation() override"
Для реализации на Python/BP переопределите
      @unreal.ufunction(override=True)
      def set_status_message(self, inStatus):

@param InStatus       Сообщение о текущем состоянии, которое вы хотите назначить исполнителю.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorJob:SetStatusMessage ``

## `` MoviePipelineExecutorJob:SetStatusProgress ``

Установить прогресс данной задачи в заданное значение. Если задать положительное значение,
интерфейс будет отображать индикатор прогресса, в то время как при отрицательном значении интерфейс
будет отображать сообщение о текущем состоянии. Прогресс и сообщение о текущем состоянии являются косметическими элементами,
их обновление зависит от исполнителя. Похоже на функцию UMoviePipelineExecutor::SetStatusProgress,
но на уровне отдельной задачи.

Для реализации на C++ переопределите "virtual void SetStatusProgress_Implementation() override"
Для реализации на Python/BP переопределите
      @unreal.ufunction(override=True)
      def set_status_progress(self, inProgress):

@param InProgress     Прогресс, который должен иметь исполнитель (в диапазоне от 0 до 1).

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorJob:SetStatusProgress ``

## `` MoviePipelineExecutorJob:SetupBasicConfiguration ``

Настраивает режим базовой конфигурации для этого задания. Обратите внимание, что это приведёт к переключению задания на
использование базовой конфигурации. Возвращает созданный объект базовой конфигурации.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorJob:SetupBasicConfiguration ``

## `` MoviePipelineExecutorShot:CanUseConsoleVariableOverrides ``

Возвращает значение true, если переопределения консольных переменных могут использоваться в активной конфигурации.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorShot:CanUseConsoleVariableOverrides ``

## `` MoviePipelineExecutorShot:GetBasicShotConfig ``

Получает базовые переопределения конфигурации кадра. Возвращает nullptr, если не заданы переопределения кадра.
Ненулевое переопределение конфигурации Basic не означает, что используется именно Basic;
обратитесь к GetConfigMode() задания для получения активного типа конфигурации.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorShot:GetBasicShotConfig ``

## `` MoviePipelineExecutorShot:GetGraphPreset ``

Получает графическую готовую настройку, которую использует этот кадр.
Ненулевая конфигурация графа не означает, что конфигурация графа используется;
см. GetConfigMode() в задании для получения активного типа конфигурации.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorShot:GetGraphPreset ``

## `` MoviePipelineExecutorShot:GetOrCreateJobVariableAssignmentsForGraph ``

Этот метод возвращает объект, содержащий переопределения переменных первичного узла задания или GraphPreset эпизода. UMoviePipelineExecutorShot
имеет два разных набора переопределений. Вы можете использовать эпизод для переопределения переменной первичного графа (например, назначенной для другого задания),
но у графа будет отдельный ресурс конфигурации UMovieGraph для запуска (хотя в среде выполнения некоторые переменные будут считываться из
первичного графа, т. е. из Custom Frame Range, так как они применяются ко всей последовательности).

Если задать true для bIsForPrimaryOverrides, то будет возвращаться объект, позволяющий этому эпизоду переопределять переменные, получаемые из первичного
графа. Если вы отправите false, вернётся объект, позволяющий конфигурации переопределения для этого эпизода переопределять переменные (см. GetGraphPreset).
См. подробности в версии UMoviePipelineExecutorJob этой функции.

@param InGraph - Ресурс графа, для которого возвращается конфигурация. Если у этого эпизода есть собственное переопределение графа предпросмотра, необходимо вернуть GetGraphPreset()
или указатели одного из его подграфов. Если эпизод пытается переопределить первичный граф из родительского элемента UMoviePipelineExecutorJob, то
нужно вернуть указатель на GetGraphPreset() задания (или один из его подграфов). Каждый граф/подграф получает собственный набор переопределений
так как переменные подграфов могут отличаться от переменных родительских графов, и поэтому необходимо предоставить указатель на элемент, для которого вы хотите переопределить переменные.

@param bIsForPrimaryOverride - По умолчанию — false. Если задано значение true, попытается переопределить переменные в родительских графах UMoviePipelineExecutorJob. Если задано значение false,
попытается переопределить переменные в первичном графе, назначенном для этого эпизода.

@return Возвращает объект контейнера, который содержит копию переменных указанного ресурса графа, которая может использоваться для переопределения значений графа
в заданиях без необходимости изменять ресурс по умолчанию.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorShot:GetOrCreateJobVariableAssignmentsForGraph ``

## `` MoviePipelineExecutorShot:GetStatusMessage ``

Получить сообщение текущего состояния для этой сцены. Может быть пустой строкой.

Для реализации на C++ переопределите `virtual FString GetStatusMessage_Implementation() override`
Для реализации на Python/BP переопределите
      @unreal.ufunction(override=True)
      def get_status_message(self):
              возврат ?

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorShot:GetStatusMessage ``

## `` MoviePipelineExecutorShot:GetStatusProgress ``

Получить текущий ход выполнения, установленный в последний раз SetStatusProgress. 0 по умолчанию.

Для реализации на C++ переопределите `virtual float GetStatusProgress_Implementation() override`
Для реализации на Python/BP переопределите
      @unreal.ufunction(override=True)
      def get_status_progress(self):
              возврат ?

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorShot:GetStatusProgress ``

## `` MoviePipelineExecutorShot:IsUsingBasicConfiguration ``

Возвращает значение true, если родительское задание использует базовый режим конфигурации.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorShot:IsUsingBasicConfiguration ``

## `` MoviePipelineExecutorShot:IsUsingGraphConfiguration ``

Возвращает значение true, если это задание использует конфигурацию в виде графа; в противном случае возвращает false.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorShot:IsUsingGraphConfiguration ``

## `` MoviePipelineExecutorShot:SetGraphPreset ``

Устанавливает готовую настройку в виде графа, которую будет использовать данное задание. Это приведёт к переключению графа на использование
конфигурации в виде графа, если он её уже не использует.

@param InGraphPreset — Готовая настройка графа, назначаемая эпизоду.
@param bUpdateVariableAssignments — Установить значение false, если назначение переменных НЕ СЛЕДУЕТ автоматически обновлять с учётом использования готовой настройки графа. Обычно это не требуется, поэтому данный параметр нужно использовать с осторожностью.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorShot:SetGraphPreset ``

## `` MoviePipelineExecutorShot:SetStatusMessage ``

Установить статус данной сцены в заданное значение. Будет отображаться в интерфейсе, если
значение прогресса установлено менее нуля. Если прогресс > 0, то вместо него
в интерфейсе будет отображаться шкала прогресса. Прогресс и сообщение о текущем состоянии являются косметическими элементами.

Для реализации на C++ переопределите "virtual void SetStatusMessage_Implementation() override"
Для реализации на Python/BP переопределите
      @unreal.ufunction(override=True)
      def set_status_message(self, inStatus):

@param InStatus       Сообщение о текущем состоянии, которое вы хотите назначить исполнителю.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorShot:SetStatusMessage ``

## `` MoviePipelineExecutorShot:SetStatusProgress ``

Установить прогресс данной сцены в заданное значение. Если задать положительное значение,
интерфейс будет отображать индикатор прогресса, в то время как при отрицательном значении интерфейс
будет отображать сообщение о текущем состоянии. Прогресс и сообщение о текущем состоянии являются косметическими элементами,
их обновление зависит от исполнителя. Похоже на функцию UMoviePipelineExecutor::SetStatusProgress,
но на уровне отдельной задачи.

Для реализации на C++ переопределите "virtual void SetStatusProgress_Implementation() override"
Для реализации на Python/BP переопределите
      @unreal.ufunction(override=True)
      def set_status_progress(self, inStatus):

@param InProgress     Прогресс, который должен иметь исполнитель (в диапазоне от 0 до 1).

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorShot:SetStatusProgress ``

## `` MoviePipelineExecutorShot:SetupBasicShotOverrides ``

Создаёт и возвращает базовые переопределения эпизода для этого эпизода.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorShot:SetupBasicShotOverrides ``

## `` MoviePipelineExecutorShot:ShouldRender ``

Возвращает значение, указывающее, отрисовывать этот элемент или нет.

`` /Script/MovieRenderPipelineCore.MoviePipelineExecutorShot:ShouldRender ``

## `` MoviePipelinePrimaryConfig:GetEffectiveFrameRate ``

Возвращает переопределение частоты кадров из первичной конфигурации (если она есть) или частоту кадров последовательности, если переопределение не указано.
Это следует рассматривать как фактическую частоту кадров на выходе всего конвейера.

`` /Script/MovieRenderPipelineCore.MoviePipelinePrimaryConfig:GetEffectiveFrameRate ``

## `` MoviePipelinePrimaryConfig:InitializeTransientSettings ``

Инициализирует один экземпляр каждого параметра, чтобы даже для параметров, ненастроенных пользователем, можно было применять значения по умолчанию. Ничего не происходит, если уже созданы их экземпляры для этой конфигурации.

`` /Script/MovieRenderPipelineCore.MoviePipelinePrimaryConfig:InitializeTransientSettings ``

## `` MoviePipelinePythonHostExecutor:ExecuteDelayed ``

Python/Blueprint API

`` /Script/MovieRenderPipelineCore.MoviePipelinePythonHostExecutor:ExecuteDelayed ``

## `` MoviePipelinePythonHostExecutor:GetLastLoadedWorld ``

~Python/Blueprint API

`` /Script/MovieRenderPipelineCore.MoviePipelinePythonHostExecutor:GetLastLoadedWorld ``

## `` MoviePipelineQueue:AllocateNewJob ``

Выделяет новую задачу в данной очереди. Очередь владеет задачами в целях управления памятью,
обработка будет произведена для вас.

@param InJobType      Указать конкретный тип задачи, которую следует создать. Пользовательские исполнители могут использовать пользовательские типы задач, чтобы позволить пользователю предоставлять дополнительную информацию.
@return       Созданный экземпляр задания исполнителя.

`` /Script/MovieRenderPipelineCore.MoviePipelineQueue:AllocateNewJob ``

## `` MoviePipelineQueue:CopyFrom ``

Заменить содержимое этой очереди копией содержимого другой очереди.
Возвращает указатель на эту очередь, если копирование прошло успешно, в противном случае — nullptr.

`` /Script/MovieRenderPipelineCore.MoviePipelineQueue:CopyFrom ``

## `` MoviePipelineQueue:DeleteAllJobs ``

Удалить все задания из очереди.

`` /Script/MovieRenderPipelineCore.MoviePipelineQueue:DeleteAllJobs ``

## `` MoviePipelineQueue:DeleteJob ``

Удаляет указанное задание из очереди.

@param InJob  Задание, которое необходимо найти и удалить.

`` /Script/MovieRenderPipelineCore.MoviePipelineQueue:DeleteJob ``

## `` MoviePipelineQueue:DuplicateJob ``

Дублировать определённое задание и вернуть дубликат. Конфигурации дублируются (недоступны для совместного пользования).

@param InJob  Задание, которое необходимо найти и продублировать.
@return Дубликат экземпляра или nullptr, если не удалось создать дубликат.

`` /Script/MovieRenderPipelineCore.MoviePipelineQueue:DuplicateJob ``

## `` MoviePipelineQueue:GetJobs ``

Получить все задания, содержащиеся в этой очереди.
@return Задания в этой очереди.

`` /Script/MovieRenderPipelineCore.MoviePipelineQueue:GetJobs ``

## `` MoviePipelineQueue:GetQueueOrigin ``

Получает очередь, на которой была изначально основана эта очередь (если таковая имеется). Начало координат будет установлено только на переходных
очередях; начало координат будет иметь значение \'nullptr\' для непереходных очередей, поскольку началом координат будет этот объект.

`` /Script/MovieRenderPipelineCore.MoviePipelineQueue:GetQueueOrigin ``

## `` MoviePipelineQueue:IsDirty ``

Получает несохранённое состояние этой очереди. Обратите внимание, что несохранённое состояние отслеживается только в том случае, когда редактор активен.

`` /Script/MovieRenderPipelineCore.MoviePipelineQueue:IsDirty ``

## `` MoviePipelineQueue:SetIsDirty ``

Устанавливает несохранённое состояние этой очереди. Как правило, очередь будет правильно отслеживать несохранённое состояние; но бывают
ситуации, когда у очереди может возникнуть необходимость сбросить несохранённое состояние (например, может быть уместно сбросить несохранённое состояние после
звонка в CopyFrom(), в зависимости от сценария использования).

`` /Script/MovieRenderPipelineCore.MoviePipelineQueue:SetIsDirty ``

## `` MoviePipelineQueue:SetJobIndex ``

Задаёт индекс указанного задания

`` /Script/MovieRenderPipelineCore.MoviePipelineQueue:SetJobIndex ``

## `` MoviePipelineQueue:SetQueueOrigin ``

Устанавливает очередь, откуда произошла эта очередь (если таковая имеется). Начало координат следует устанавливать только для переходных очередей.

`` /Script/MovieRenderPipelineCore.MoviePipelineQueue:SetQueueOrigin ``

## `` MoviePipelineQueueEngineSubsystem:AllocateJob ``

Удобная функция для создания UMoviePipelineExecutorJob из заданного ресурса видеоряда. Новая
созданная задача будет инициализирована для отрисовки на текущем уровне и не будет иметь никаких добавленных
по умолчанию настроек. Вместо этого вам нужно будет вызвать метод FindOrAddSettingByClass в конфигурации задачи, чтобы добавить
настройки, такие как проходы отрисовки (UMoviePipelineDeferredPassBase), типы вывода (UMoviePipelineImageSequenceOutput_PNG),
и настроить выходной каталог (UMoviePipelineOutputSetting). После завершения настройки зарегистрируйте
делегат для OnRenderFinished, а затем вызовите RenderJob.

При вызове этой функции внутренняя очередь будет очищена, см. RenderJob для получения более подробной информации.

При использовании этой функции (когда IsRendering() возвращает "true") будет инициировано исключение и не будет попыток
создать задание.

`` /Script/MovieRenderPipelineCore.MoviePipelineQueueEngineSubsystem:AllocateJob ``

## `` MoviePipelineQueueEngineSubsystem:GetActiveExecutor ``

Возвращает активного исполнителя (если он есть). Это можно использовать для подписки на события уже выполняемой отрисовки. Может иметь значение null.

`` /Script/MovieRenderPipelineCore.MoviePipelineQueueEngineSubsystem:GetActiveExecutor ``

## `` MoviePipelineQueueEngineSubsystem:GetQueue ``

Возвращает очередь конвейеров видеоролика, которые требуют отрисовки.

`` /Script/MovieRenderPipelineCore.MoviePipelineQueueEngineSubsystem:GetQueue ``

## `` MoviePipelineQueueEngineSubsystem:IsRendering ``

Возвращает значение "true", если есть активный исполнитель, работающий над созданием видеоролика. Это может относиться к процессу отрисовки кадров
или постобработки (финализации записей в файлах и т. д.). Использовать GetActiveExecutor() и отправить прямой запрос на
получение дополнительных сведений, информации о прогрессе и т. д.

`` /Script/MovieRenderPipelineCore.MoviePipelineQueueEngineSubsystem:IsRendering ``

## `` MoviePipelineQueueEngineSubsystem:RenderJob ``

Вспомогательная функция для отрисовки указанного задания. При вызове этой функции будет выполнена отрисовка указанного задания (если оно было назначено
с использованием AllocateJob). После завершения отрисовки функция сбросит очередь. Если требуется отрисовка нескольких
заданий (в очереди), необходимо задать поведение очереди самостоятельно, либо использовать
GetQueue()->AllocateJob(...) и не вспомогательные функции.

При вызове этой функции очередь будет очищена (после завершения).

При использовании этой функции (когда IsRendering() возвращает true) будет инициировано исключение и не будет попыток
выполнить отрисовку задания.

`` /Script/MovieRenderPipelineCore.MoviePipelineQueueEngineSubsystem:RenderJob ``

## `` MoviePipelineQueueEngineSubsystem:RenderQueueWithExecutor ``

Начинает обработку текущей очереди с предоставленного класса исполнителя. Начинает определяемый реализацией исполнителя асинхронный процесс,
который может запускаться или не запускаться в виде отдельного процесса (или на отдельных машинах).
Исполнитель должен отправлять данные о выполнении заданий в зависимости от реализации самого исполнителя.

@param InExecutorType Подкласс UMoviePipelineExecutorBase. Создаётся и запускается экземпляр класса.
@return Указатель на экземпляр созданного класса. Этот экземпляр будет поддерживаться подсистемой очерёдности в активном состоянии
                         до завершения (или отмены). Реестр отчётов о выполнении и сведений о различных возвратах этого экземпляра.

`` /Script/MovieRenderPipelineCore.MoviePipelineQueueEngineSubsystem:RenderQueueWithExecutor ``

## `` MoviePipelineQueueEngineSubsystem:RenderQueueWithExecutorInstance ``

Начинает обработку текущей очереди с предоставленного исполнителя. Начинает определяемый реализацией исполнителя асинхронный процесс,
который может запускаться или не запускаться в виде отдельного процесса (или на отдельных машинах).
Исполнитель должен отправлять данные о выполнении заданий в зависимости от реализации самого исполнителя.

@param InExecutor     Экземпляр подкласса UMoviePipelineExecutorBase.

`` /Script/MovieRenderPipelineCore.MoviePipelineQueueEngineSubsystem:RenderQueueWithExecutorInstance ``

## `` MoviePipelineQueueEngineSubsystem:SetConfiguration ``

Задаёт некоторые расширенные параметры конфигурации, используемые в редких случаях для более эффективного управления интеграцией
с игрой/приложением. Это распространяется на RenderQueueWithExecutor(Instance) и упрощённый API RenderJob. Сохраняется до
следующего вызова с другими настройками, необходимо вызвать перед применением функций отрисовки*.

@param ProgressWidget                 — Создать виджет пользователя, который наследует параметры из UMovieRenderDebugWidget.
                                                                При значении nullptr применяется виджет по умолчанию; если нужно скрыть виджет, создайте
 новый виджет, наследующий параметры из UMovieRenderDebugWidget, не помещая в него ничего.
@param bRenderPlayerViewport  — Если true, мы инициируем отрисовку стандартного окна просмотра игрока в дополнение к отрисовке MRQ за пределами экрана.
                                                                Это требует значительных ресурсозатрат (время отрисовки увеличивается вдвое), но может применяться в том случае,
 если вы хотите продолжить отрисовку окна просмотра игрока для более эффективной интеграции
 с вашим приложением.

`` /Script/MovieRenderPipelineCore.MoviePipelineQueueEngineSubsystem:SetConfiguration ``

## `` MoviePipelineSetting:BuildNewProcessCommandLineArgs ``

При отрисовке в новом процессе в некоторых настройках может потребоваться указать аргументы командной строки
для влияния на настройки движка, которые должны быть установлены до загрузки большей его части. Эта функция
позволяет настройке предоставить их, если пользователь хочет запустить их в отдельном процессе. Она не
будет использоваться при выполнении в текущем процессе, так как на этом этапе уже поздно изменять командную строку.

`` /Script/MovieRenderPipelineCore.MoviePipelineSetting:BuildNewProcessCommandLineArgs ``

## `` MoviePipelineSetting:IsEnabled ``

Эта настройка включена пользователем в интерфейсе?

`` /Script/MovieRenderPipelineCore.MoviePipelineSetting:IsEnabled ``

## `` MoviePipelineSetting_BlueprintBase:OnEngineTickBeginFrame ``

Такт

`` /Script/MovieRenderPipelineCore.MoviePipelineSetting_BlueprintBase:OnEngineTickBeginFrame ``

