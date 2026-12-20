# LearningAgentsTraining

[Все модули](README.md)

## `` LearningAgentsCommunicatorLibrary:MakeSharedMemoryCommunicator ``

Создает коммуникатор, который можно использовать для взаимодействия с ранее запущенным в общей памяти процессом инструктора.

@param TrainerProcess                                                                        Запущенный в общей памяти процесс инструктора, с которым производится взаимодействие.
@param TrainerProcessSettings                                                        Универсальные настройки для всех процессов инструктора.
@param FLearningAgentsSharedMemoryCommunicatorSettings       Настройки, относящиеся к коммуникаторам в общей памяти.

`` /Script/LearningAgentsTraining.LearningAgentsCommunicatorLibrary:MakeSharedMemoryCommunicator ``

## `` LearningAgentsCommunicatorLibrary:MakeSharedMemoryTrainingProcess ``

Запустить и подключить подпроцесс для обучения, который будет использовать для связи общую память. При использовании общей памяти
издержки связи минимальны, так что для локальной разработки предпочтителен этот вариант.

Вызывается в потоке игры!

Можно использовать это вместо вызова SpawnSharedMemoryTrainingProcess, за которым следует MakeSharedMemoryCommunicator
для большинства случаев использования.

Если вы хотите подключиться к внешнему инструктору (для отладки, масштабирования и т. д.), можно
использовать следующие параметры командной строки для переопределения некоторых настроек:
             -LearningAgentsUseExternalTrainingProcess       При наличии создание подпроцесса будет пропущено.
             -LearningAgentsControlsGuid={guid}                      Этот необязательный ГУИД будет переопределять SharedMemorySettings, так что
                                                                                                     можно будет присоединиться к управлению общей памятью, созданной инструктором.

@param TrainerProcessSettings                                                        Универсальные настройки для всех процессов инструктора.
@param FLearningAgentsSharedMemoryCommunicatorSettings       Настройки, относящиеся к коммуникаторам в общей памяти.

`` /Script/LearningAgentsTraining.LearningAgentsCommunicatorLibrary:MakeSharedMemoryTrainingProcess ``

## `` LearningAgentsCommunicatorLibrary:MakeSocketCommunicator ``

Создает коммуникатор, который можно использовать для взаимодействия с ранее запущенным в сокете процессом инструктора.

@param TrainerProcess                                                                        Запущенный в сокете процесс инструктора, с которым производится взаимодействие (необязательно).
@param TrainerProcessSettings                                        Универсальные настройки для всех процессов инструктора.
@param FLearningAgentsSocketCommunicatorSettings     Настройки, относящиеся к коммуникаторам в сокете.

`` /Script/LearningAgentsTraining.LearningAgentsCommunicatorLibrary:MakeSocketCommunicator ``

## `` LearningAgentsCommunicatorLibrary:MakeSocketTrainingProcess ``

Запустить и подключить подпроцесс для обучения, который будет использовать для связи разъёмы. Держатели имеют избыточную нагрузку
по сравнению с общей памятью, но могут работать через сетевые соединения. При этом не предоставляется шифрование, поэтому их не следует использовать
в общедоступном интернете, если конфиденциальность данных имеет значение.

Вызывается в потоке игры!

Если вы хотите подключиться к внешнему инструктору (для отладки, масштабирования и т. д.), можно
использовать следующие параметры командной строки для переопределения некоторых настроек:
             -LearningAgentsUseExternalTrainingProcess       При наличии создание подпроцесса будет пропущено.
             -LearningAgentsIpAddress=                                       Этот дополнительный IP-адрес будет переопределять SocketSettings
             -LearningAgentsPort=                                            Этот необязательный порт будет переопределять настройки SocketSettings

@param TrainerProcessSettings                                        Настройки универсальны для всех процессов инструктора.
@param FLearningAgentsSocketCommunicatorSettings     Настройки, относящиеся к коммуникаторам в сокете.

`` /Script/LearningAgentsTraining.LearningAgentsCommunicatorLibrary:MakeSocketTrainingProcess ``

## `` LearningAgentsCommunicatorLibrary:SpawnSharedMemoryTrainingProcess ``

Запустить локальный подпроцесс обучения Python, который будет использовать для связи общую память. При использовании общей памяти
издержки связи минимальны, так что для локальной разработки предпочтителен этот вариант.

Вызывается в потоке игры!

@param TrainerProcessSettings                                                        Универсальные настройки для всех процессов инструктора.
@param FLearningAgentsSharedMemoryCommunicatorSettings       Настройки, относящиеся к коммуникаторам в общей памяти.

`` /Script/LearningAgentsTraining.LearningAgentsCommunicatorLibrary:SpawnSharedMemoryTrainingProcess ``

## `` LearningAgentsCommunicatorLibrary:SpawnSocketTrainingProcess ``

Запустить локальный подпроцесс обучения Python, который будет использовать сокеты для связи. Держатели имеют избыточную нагрузку
по сравнению с общей памятью, но могут работать через сетевые соединения. При этом не предоставляется шифрование, поэтому их не следует использовать
в общедоступном интернете, если конфиденциальность данных имеет значение.

Вызывается в потоке игры!

@param TrainerProcessSettings                                        Универсальные настройки для всех процессов инструктора.
@param FLearningAgentsSocketCommunicatorSettings     Настройки, относящиеся к коммуникаторам в сокете.

`` /Script/LearningAgentsTraining.LearningAgentsCommunicatorLibrary:SpawnSocketTrainingProcess ``

## `` LearningAgentsCompletions:CompletionAnd ``

Возвращает завершение, если оба входа находятся в состоянии завершения; если хотя бы один из входов находится в состоянии сокращения или завершения — сокращение; в остальных случаях возвращается выполнение.

`` /Script/LearningAgentsTraining.LearningAgentsCompletions:CompletionAnd ``

## `` LearningAgentsCompletions:CompletionNot ``

Возвращает выполнение, если вход А находится в состоянии завершения или сокращения; в остальных случаях возвращается завершение, указанное типом NotRunningType

`` /Script/LearningAgentsTraining.LearningAgentsCompletions:CompletionNot ``

## `` LearningAgentsCompletions:CompletionOr ``

Возвращает завершение, если хотя бы один из входов находится в состоянии завершения; если хотя бы один из входов находится в состоянии сокращения — сокращение; в остальных случаях возвращается выполнение.

`` /Script/LearningAgentsTraining.LearningAgentsCompletions:CompletionOr ``

## `` LearningAgentsCompletions:IsCompletionCompleted ``

Возвращает значение true, если завершение сокращено или прекращено, в противном случае — false.

`` /Script/LearningAgentsTraining.LearningAgentsCompletions:IsCompletionCompleted ``

## `` LearningAgentsCompletions:IsCompletionRunning ``

Возвращает значение true, если завершение выполняется, в противном случае — false.

`` /Script/LearningAgentsTraining.LearningAgentsCompletions:IsCompletionRunning ``

## `` LearningAgentsCompletions:IsCompletionTermination ``

Возвращает значение true, если завершение прекращено, в противном случае — false.

`` /Script/LearningAgentsTraining.LearningAgentsCompletions:IsCompletionTermination ``

## `` LearningAgentsCompletions:IsCompletionTruncation ``

Возвращает значение true, если завершение сокращено, в противном случае — false.

`` /Script/LearningAgentsTraining.LearningAgentsCompletions:IsCompletionTruncation ``

## `` LearningAgentsCompletions:MakeCompletion ``

Выполнить завершение.

@param CompletionType Тип выполняемого завершения
@param Tag Тег завершения. Используется для отладки.
@param bVisualLoggerEnabled Если имеет значение true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющего это завершение. Для использования функции регистрации необходимо задать это значение.
@param VisualLoggerAgentId Идентификатор агента, связанного с этим завершением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Конечное завершение.

`` /Script/LearningAgentsTraining.LearningAgentsCompletions:MakeCompletion ``

## `` LearningAgentsCompletions:MakeCompletionOnCondition ``

Выполнить завершение на основе какого-либо условия.

@param bCondition Если true, возвращает заданный CompletionType, в противном случае возвращает Running.
@param CompletionType Тип выполняемого завершения
@param Tag Тег завершения. Используется для отладки.
@param bVisualLoggerEnabled Если имеет значение true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющего это завершение. Для использования функции регистрации необходимо задать это значение.
@param VisualLoggerAgentId Идентификатор агента, связанного с этим завершением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Конечное завершение.

`` /Script/LearningAgentsTraining.LearningAgentsCompletions:MakeCompletionOnCondition ``

## `` LearningAgentsCompletions:MakeCompletionOnEpisodeStepsRecorded ``

Выполнить завершение, если количество записанных шагов эпизода превышает некоторый порог.

@param EpisodeSteps Количество записанных шагов.
@param MaxEpisodeSteps Порог шага, при превышении которого необходимо выполнить данный CompletionType.
@param CompletionType Тип выполняемого завершения
@param Tag Тег для завершения. Используется для отладки.
@param bVisualLoggerEnabled Если имеет значение true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющего это завершение. Для использования функции регистрации необходимо задать это значение.
@param VisualLoggerAgentId Идентификатор агента, связанного с этим завершением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Конечное завершение.

`` /Script/LearningAgentsTraining.LearningAgentsCompletions:MakeCompletionOnEpisodeStepsRecorded ``

## `` LearningAgentsCompletions:MakeCompletionOnLocationDifferenceAboveThreshold ``

Выполнить завершение, когда расстояние между двумя локациями превышает некоторый порог.

@param LocationA Первое местоположение.
@param LocationB Второе местоположение.
@param DistanceThreshold Порог расстояния.
@param CompletionType Тип выполняемого завершения
@param Tag Тег для завершения. Используется для отладки.
@param bVisualLoggerEnabled Если имеет значение true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющего это завершение. Для использования функции регистрации необходимо задать это значение.
@param VisualLoggerAgentId Идентификатор агента, связанного с этим завершением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Конечное завершение.

`` /Script/LearningAgentsTraining.LearningAgentsCompletions:MakeCompletionOnLocationDifferenceAboveThreshold ``

## `` LearningAgentsCompletions:MakeCompletionOnLocationDifferenceBelowThreshold ``

Выполнить завершение, когда расстояние между двумя локациями ниже некоторого порога.

@param LocationA Первое местоположение.
@param LocationB Второе местоположение.
@param DistanceThreshold Порог расстояния.
@param CompletionType Тип выполняемого завершения
@param Tag Тег для завершения. Используется для отладки.
@param bVisualLoggerEnabled Если имеет значение true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющего это завершение. Для использования функции регистрации необходимо задать это значение.
@param VisualLoggerAgentId Идентификатор агента, связанного с этим завершением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Конечное завершение.

`` /Script/LearningAgentsTraining.LearningAgentsCompletions:MakeCompletionOnLocationDifferenceBelowThreshold ``

## `` LearningAgentsCompletions:MakeCompletionOnLocationOutsideBounds ``

Выполнить завершение, когда местоположение выходит за границы звука.

@param Location Местоположение.
@param BoundsTransform Трансформация объекта границы.
@param BoundsMins Минимальные значения объекта границы.
@param BoundsMaxs Максимальные значения объекта границы.
@param CompletionType Тип выполняемого завершения
@param Tag Тег для завершения. Используется для отладки.
@param bVisualLoggerEnabled Если имеет значение true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющего это завершение. Для использования функции регистрации необходимо задать это значение.
@param VisualLoggerAgentId Идентификатор агента, связанного с этим завершением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Конечное завершение.

`` /Script/LearningAgentsTraining.LearningAgentsCompletions:MakeCompletionOnLocationOutsideBounds ``

## `` LearningAgentsCompletions:MakeCompletionOnTimeElapsed ``

Выполнить завершение при превышении порогового значения времени.

@param Time Текущее время.
@param TimeThreshold Порог времени, при превышении которого необходимо выполнить данный CompletionType.
@param CompletionType Тип выполняемого завершения
@param Tag Тег для завершения. Используется для отладки.
@param bVisualLoggerEnabled Если имеет значение true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющего это завершение. Для использования функции регистрации необходимо задать это значение.
@param VisualLoggerAgentId Идентификатор агента, связанного с этим завершением.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Конечное завершение.

`` /Script/LearningAgentsTraining.LearningAgentsCompletions:MakeCompletionOnTimeElapsed ``

## `` LearningAgentsEntitiesManagerComponent:SpawnEntities ``

Создаёт несколько объединённых сущностей.

`` /Script/LearningAgentsTraining.LearningAgentsEntitiesManagerComponent:SpawnEntities ``

## `` LearningAgentsEntitiesManagerComponent:SpawnEntitiesAtRandomLocations ``

Создаёт объединённые в пул сущности в случайных местах.

`` /Script/LearningAgentsTraining.LearningAgentsEntitiesManagerComponent:SpawnEntitiesAtRandomLocations ``

## `` LearningAgentsEntitiesManagerComponent:SpawnEntityAtProjectedLocation ``

Создаёт одну объединённую сущность с указанным преобразованием, спроецированным в тренажёрный зал.

`` /Script/LearningAgentsTraining.LearningAgentsEntitiesManagerComponent:SpawnEntityAtProjectedLocation ``

## `` LearningAgentsEntityInterface:DisableEntity ``

Отключает сущность, используемую для обучения.

`` /Script/LearningAgentsTraining.LearningAgentsEntityInterface:DisableEntity ``

## `` LearningAgentsEntityInterface:EnableEntity ``

Разрешает использовать сущность для обучения.

`` /Script/LearningAgentsTraining.LearningAgentsEntityInterface:EnableEntity ``

## `` LearningAgentsEntityInterface:IsEntityEnabled ``

Проверяет, может или нет эта сущность использоваться для обучения.

`` /Script/LearningAgentsTraining.LearningAgentsEntityInterface:IsEntityEnabled ``

## `` LearningAgentsEntityTrainingInterface:GetGym ``

Сбрасывает сущность для нового эпизода обучения.

`` /Script/LearningAgentsTraining.LearningAgentsEntityTrainingInterface:GetGym ``

## `` LearningAgentsEntityTrainingInterface:InitializeEntity ``

Инициализировать сущность в начале обучения.

`` /Script/LearningAgentsTraining.LearningAgentsEntityTrainingInterface:InitializeEntity ``

## `` LearningAgentsEntityTrainingInterface:ResetEntity ``

Сбрасывает сущность для нового эпизода обучения.

`` /Script/LearningAgentsTraining.LearningAgentsEntityTrainingInterface:ResetEntity ``

## `` LearningAgentsFlowMatchingTrainer:BeginTraining ``

Начинает процесс обучения с заданными настройками.

@param Recording Данные для обучения.
@param ImitationTrainerSettings Настройки этого инструктора.
@param ImitationTrainerTrainingSettings Настройки инструктора этой сети.
@param FlowMatchingTrainerPathSettings Настройки пути, используемые инструктором сопоставления потоков.

`` /Script/LearningAgentsTraining.LearningAgentsFlowMatchingTrainer:BeginTraining ``

## `` LearningAgentsFlowMatchingTrainer:EndTraining ``

Останавливает процесс обучения.

`` /Script/LearningAgentsTraining.LearningAgentsFlowMatchingTrainer:EndTraining ``

## `` LearningAgentsFlowMatchingTrainer:HasTrainingFailed ``

Возвращает значение true, если инструктору не удалось связаться с внешним процессом обучения. Можно использовать в
сочетании с RunTraining, чтобы избежать заполнения журналов ошибками.

@returns                             Возвращает значение true, если обучение завершилось неудачей. В противном случае — false.

`` /Script/LearningAgentsTraining.LearningAgentsFlowMatchingTrainer:HasTrainingFailed ``

## `` LearningAgentsFlowMatchingTrainer:IsTraining ``

Возвращает значение true, если инструктор в данный момент проводит обучение, в противном случае — false.

`` /Script/LearningAgentsTraining.LearningAgentsFlowMatchingTrainer:IsTraining ``

## `` LearningAgentsFlowMatchingTrainer:IterateTraining ``

Выполняет итерацию процесса обучения и получает обновлённую сеть шумоподавителя.

`` /Script/LearningAgentsTraining.LearningAgentsFlowMatchingTrainer:IterateTraining ``

## `` LearningAgentsFlowMatchingTrainer:MakeFlowMatchingTrainer ``

Создаёт компонент обучения сопоставлению потоков и запускает функции настройки.

@param InManager Используемый диспетчер агентов.
@param InInteractor Интерактор агента, с помощью которого ведётся запись.
@param InFlowMatchingModel   Модель сопоставления потоков, которую мы используем.
@param Communicator          Коммуникатор.
@param Class                         Класс компонента обучения.
@param Name                          Название компонента обучения.

`` /Script/LearningAgentsTraining.LearningAgentsFlowMatchingTrainer:MakeFlowMatchingTrainer ``

## `` LearningAgentsFlowMatchingTrainer:RunTraining ``

Вспомогательная функция, которая запускает базовый цикл обучения. Если обучение ещё не началось, этот цикл его запустит. С
каждым последующим вызовом этой функции будет вызываться IterateTraining.

@param Recording                                                             Данные для обучения.
@param FlowMatchingTrainerSettings                   Настройки этого инструктора.
@param FlowMatchingTrainerTrainingSettings   Настройки инструктора этой сети.
@param FlowMatchingTrainerPathSettings               Настройки пути, используемые инструктором сопоставления потоков.

`` /Script/LearningAgentsTraining.LearningAgentsFlowMatchingTrainer:RunTraining ``

## `` LearningAgentsGymBase:GetRandomStream ``

Получает текущий случайный поток, используемый средой для обучения.

`` /Script/LearningAgentsTraining.LearningAgentsGymBase:GetRandomStream ``

## `` LearningAgentsGymBase:Initialize ``

Инициализирует среду для обучения в начале обучения.

`` /Script/LearningAgentsTraining.LearningAgentsGymBase:Initialize ``

## `` LearningAgentsGymBase:Reset ``

Сбрасывает среду для обучения для нового эпизода обучения.

`` /Script/LearningAgentsTraining.LearningAgentsGymBase:Reset ``

## `` LearningAgentsGymsManager:GetGymsCount ``

Получить количество тренажёрных залов, управляемых GymsManager.

`` /Script/LearningAgentsTraining.LearningAgentsGymsManager:GetGymsCount ``

## `` LearningAgentsGymsManager:Start ``

Создаёт и инициализирует экземпляры среды для обучения.

`` /Script/LearningAgentsTraining.LearningAgentsGymsManager:Start ``

## `` LearningAgentsImitationTrainer:BeginTraining ``

Начинает процесс обучения с заданными настройками.

@param Recording                                                     Данные, на которых проводится обучение.
@param ImitationTrainerSettings                      Настройки этого инструктора.
@param ImitationTrainerTrainingSettings      Настройки обучения этой сети.
@param ImitationTrainerPathSettings          Настройки пути, используемые инструктором имитации.

`` /Script/LearningAgentsTraining.LearningAgentsImitationTrainer:BeginTraining ``

## `` LearningAgentsImitationTrainer:EndTraining ``

Останавливает процесс обучения.

`` /Script/LearningAgentsTraining.LearningAgentsImitationTrainer:EndTraining ``

## `` LearningAgentsImitationTrainer:HasTrainingFailed ``

Возвращает значение true, если инструктору не удалось связаться с внешним процессом обучения. Можно использовать в
сочетании с RunTraining, чтобы избежать заполнения журналов ошибками.

@returns                             Возвращает значение true, если не удалось выполнить обучение. В противном случае — false.

`` /Script/LearningAgentsTraining.LearningAgentsImitationTrainer:HasTrainingFailed ``

## `` LearningAgentsImitationTrainer:IsTraining ``

Возвращает значение true, если инструктор в данный момент проводит обучение, в противном случае — false.

`` /Script/LearningAgentsTraining.LearningAgentsImitationTrainer:IsTraining ``

## `` LearningAgentsImitationTrainer:IterateTraining ``

Повторяет процесс обучения и получает обновлённую сеть политики.

`` /Script/LearningAgentsTraining.LearningAgentsImitationTrainer:IterateTraining ``

## `` LearningAgentsImitationTrainer:MakeImitationTrainer ``

Создаёт обучающий алгоритм для имитации и запускает функции настройки.

@param InManager                     Используемый диспетчер агента.
@param InInteractor          Интерактор агента, с помощью которого ведётся запись.
@param InPolicy                      Используемая политика.
@param Communicator          Коммуникатор.
@param Class                         Класс обучающего алгоритма.
@param Name                          Название обучающего алгоритма.

`` /Script/LearningAgentsTraining.LearningAgentsImitationTrainer:MakeImitationTrainer ``

## `` LearningAgentsImitationTrainer:RunTraining ``

Вспомогательная функция, которая запускает базовый цикл обучения. Если обучение ещё не началось, его запустит этот цикл. С
каждым последующим вызовом этой функции будет вызываться IterateTraining.

@param Recording                                                     Данные, на которых проводится обучение.
@param ImitationTrainerSettings                      Настройки этого инструктора.
@param ImitationTrainerTrainingSettings      Настройки обучения этой сети.
@param ImitationTrainerPathSettings          Настройки пути, используемые инструктором имитации.

`` /Script/LearningAgentsTraining.LearningAgentsImitationTrainer:RunTraining ``

## `` LearningAgentsLearningComponentInterface:InitializeLearningComponent ``

Инициализирует компонент в начале обучения.

`` /Script/LearningAgentsTraining.LearningAgentsLearningComponentInterface:InitializeLearningComponent ``

## `` LearningAgentsLearningComponentInterface:ResetLearningComponent ``

Сбрасывает компонент для нового эпизода обучения.

`` /Script/LearningAgentsTraining.LearningAgentsLearningComponentInterface:ResetLearningComponent ``

## `` LearningAgentsPPOTrainer:BeginTraining ``

Начинает процесс обучения с заданными настройками.

@param TrainerTrainingSettings       Настройки для запуска этого обучения.
@param TrainingGameSettings          Настройки, влияющие на симуляцию игры.
@param bResetAgentsOnBegin           Если true, то сбросить значения для всех агентов в начале обучения.

`` /Script/LearningAgentsTraining.LearningAgentsPPOTrainer:BeginTraining ``

## `` LearningAgentsPPOTrainer:EndTraining ``

Останавливает процесс обучения.

`` /Script/LearningAgentsTraining.LearningAgentsPPOTrainer:EndTraining ``

## `` LearningAgentsPPOTrainer:GetEpisodeStepNum ``

Получает количество шагов, записанных в эпизоде для заданного агента.

@param AgentId       АгентId для поиска количества записанных шагов эпизода
@returns                     Количество записанных шагов эпизода

`` /Script/LearningAgentsTraining.LearningAgentsPPOTrainer:GetEpisodeStepNum ``

## `` LearningAgentsPPOTrainer:HasTrainingFailed ``

Возвращает значение true, если инструктору не удалось связаться с внешним процессом обучения. Можно использовать в
сочетании с RunTraining, чтобы избежать заполнения журналов ошибками.

@returns                             Возвращает значение true, если не удалось выполнить обучение. В противном случае — false.

`` /Script/LearningAgentsTraining.LearningAgentsPPOTrainer:HasTrainingFailed ``

## `` LearningAgentsPPOTrainer:IsTraining ``

Возвращает значение true, если инструктор в данный момент проводит обучение, в противном случае — false.

`` /Script/LearningAgentsTraining.LearningAgentsPPOTrainer:IsTraining ``

## `` LearningAgentsPPOTrainer:MakePPOTrainer ``

Выполняет построение обучающего алгоритма.

@param InManager                             Используемый диспетчер агента.
@param InInteractor                  Инструмент взаимодействия агента, с которым проводится обучение.
@param InTrainingEnvironment Среда обучения.
@param InPolicy                              Политика, обучение которой проводится.
@param InCritic                              Критик для обучения.
@param Communicator                  Коммуникатор.
@param Class                                 Класс обучающего алгоритма.
@param Name                                  Название обучающего алгоритма.
@param TrainerSettings               Используемые настройки обучающего алгоритма.

`` /Script/LearningAgentsTraining.LearningAgentsPPOTrainer:MakePPOTrainer ``

## `` LearningAgentsPPOTrainer:ProcessExperience ``

Вызвать эту функцию в конце каждого шага цикла обучения. Она переносит текущие наблюдения, действия
и награды в буфер опыта эпизода. Все агенты с заполненными буферами эпизодов или те, которые
были помечены как завершённые, будут сброшены. При достижении достаточного уровня опыта он отправляется в процесс
обучения, проводится итерация обучения и обратная синхронизация обновлённой политики.

@param bResetAgentsOnUpdate                          Если true, выполнять сброс для всех агентов при получении обновлённой политики.

`` /Script/LearningAgentsTraining.LearningAgentsPPOTrainer:ProcessExperience ``

## `` LearningAgentsPPOTrainer:RunTraining ``

Вспомогательная функция, которая запускает базовый цикл обучения. Если обучение ещё не началось, этот цикл его запустит, а
затем вызовет RunInference. С каждым последующим вызовом этой функции цикл будет вызывать GatherRewards,
GatherCompletions и ProcessExperience, а затем RunInference.

@param TrainerTrainingSettings                       Настройки для запуска этого обучения.
@param TrainingGameSettings                          Настройки, влияющие на симуляцию игры.
@param bResetAgentsOnBegin                           Если true, выполнить сброс для всех агентов в начале обучения.
@param bResetAgentsOnUpdate                          Если true, выполнять сброс для всех агентов при получении обновлённой политики.

`` /Script/LearningAgentsTraining.LearningAgentsPPOTrainer:RunTraining ``

## `` LearningAgentsPPOTrainer:SetupPPOTrainer ``

Инициализирует инструктор.

@param InManager                             Используемый диспетчер агента.
@param InInteractor                  Инструмент взаимодействия агента, с которым проводится обучение.
@param InTrainingEnvironment Среда обучения.
@param InPolicy                              Политика, обучение которой проводится.
@param InCritic                              Критик для обучения.
@param InCommunicator                Коммуникатор.
@param TrainerSettings               Используемые настройки инструктора.

`` /Script/LearningAgentsTraining.LearningAgentsPPOTrainer:SetupPPOTrainer ``

## `` LearningAgentsRecorder:AddExperience ``

Во время записи добавляет текущие накопленные наблюдения и действия добавляемых агентов во внутренний буфер. Вызвать после
GatherObservations и либо EvaluateAgentController (если выполняется запись действий человека/ИИ), либо DecodeAndSampleActions (при записи на основе
другой политики).

`` /Script/LearningAgentsTraining.LearningAgentsRecorder:AddExperience ``

## `` LearningAgentsRecorder:BeginRecording ``

Начинает запись наблюдений и действий каждого добавленного агента.

`` /Script/LearningAgentsTraining.LearningAgentsRecorder:BeginRecording ``

## `` LearningAgentsRecorder:EndRecording ``

Заканчивает запись наблюдений и действий каждого агента и сохраняет их в текущем объекте записи.

`` /Script/LearningAgentsTraining.LearningAgentsRecorder:EndRecording ``

## `` LearningAgentsRecorder:EndRecordingAndDiscard ``

Заканчивает запись наблюдений и действий каждого агента и отбрасывает их.

`` /Script/LearningAgentsTraining.LearningAgentsRecorder:EndRecordingAndDiscard ``

## `` LearningAgentsRecorder:GetRecordingAsset ``

Получает текущий объект записи. Примечание: это поле может быть пустым, пока не будет вызвана функция EndRecording.

`` /Script/LearningAgentsTraining.LearningAgentsRecorder:GetRecordingAsset ``

## `` LearningAgentsRecorder:IsRecording ``

Возвращает значение true, если запись активна; в противном случае — false.

`` /Script/LearningAgentsTraining.LearningAgentsRecorder:IsRecording ``

## `` LearningAgentsRecorder:MakeRecorder ``

Создаёт этот объект и запускает функции настройки для базового хранилища данных.

@param InManager                                     Используемый диспетчер агента.
@param InInteractor                          Интерактор агента, с помощью которого ведётся запись.
@param Class                                         Класс устройства записи
@param Name                                          Название устройства записи
@param RecorderPathSettings          Настройки пути, используемые устройством записи.
@param RecordingAsset                        Опционально используемый ресурс записи. Если не задано значение или задано значение bReinitializeRecording,
                                                                     то создаётся новый объект записи.
@pram bReinitializeRecording         Выполнять или нет повторную инициализацию ресурса записи

`` /Script/LearningAgentsTraining.LearningAgentsRecorder:MakeRecorder ``

## `` LearningAgentsRecorder:SaveSchemaConfig ``

Сохраняет конфигурацию схемы JSON в каталог записи с заданным именем файла.
По умолчанию: "schema-config.json".

`` /Script/LearningAgentsTraining.LearningAgentsRecorder:SaveSchemaConfig ``

## `` LearningAgentsRecorder:SetupRecorder ``

Инициализирует этот объект и запускает функции настройки для базового хранилища данных.

@param InManager                                     Используемый диспетчер агента.
@param InInteractor                          Интерактор агента, с помощью которого ведётся запись.
@param RecorderPathSettings          Настройки пути, используемые регистратором дублей.
@param RecordingAsset                        Опционально используемый ресурс записи. Если не задано значение или задано значение bReinitializeRecording,
                                                                     то создаётся новый объект записи.
@pram bReinitializeRecording         Выполнять или нет повторную инициализацию ресурса записи

`` /Script/LearningAgentsTraining.LearningAgentsRecorder:SetupRecorder ``

## `` LearningAgentsRecording:AppendAllRecordingsFromFolder ``

Добавляет все файлы с расширением .record из заданной папки к этому ресурсу записи

`` /Script/LearningAgentsTraining.LearningAgentsRecording:AppendAllRecordingsFromFolder ``

## `` LearningAgentsRecording:AppendRecording ``

Добавляет запись из "RecordingFile" в эту запись.

`` /Script/LearningAgentsTraining.LearningAgentsRecording:AppendRecording ``

## `` LearningAgentsRecording:AppendRecordingFromFile ``

Добавляет к этой записи из файла.

`` /Script/LearningAgentsTraining.LearningAgentsRecording:AppendRecordingFromFile ``

## `` LearningAgentsRecording:AppendRecordingToAsset ``

Добавляет эту запись к заданному ресурсу записи

`` /Script/LearningAgentsTraining.LearningAgentsRecording:AppendRecordingToAsset ``

## `` LearningAgentsRecording:AppendSchema ``

Добавляет схему из файла "SchemaFile" к этой записи.

`` /Script/LearningAgentsTraining.LearningAgentsRecording:AppendSchema ``

## `` LearningAgentsRecording:AppendSchemaFromFile ``

Добавляет схему из файла к этой записи.

`` /Script/LearningAgentsTraining.LearningAgentsRecording:AppendSchemaFromFile ``

## `` LearningAgentsRecording:GetActionVector ``

Получить вектор действия, связанный с определённым шагом заданной записи

@param OutActionVector                                       Выходной вектор действия
@param OutActionCompatibilityHash            Выходной кэш совместимости для заданного вектора действия
@param Record                                                        Индекс записи в массиве записей.
@param Step                                                          Шаг записи

`` /Script/LearningAgentsTraining.LearningAgentsRecording:GetActionVector ``

## `` LearningAgentsRecording:GetObservationVector ``

Получить вектор наблюдения, связанный с определённым шагом заданной записи

@param OutObservationVector                          Выходной вектор наблюдения
@param OutObservationCompatibilityHash       Выходной кэш совместимости для заданного вектора наблюдения
@param Record                                                        Индекс записи в массиве записей.
@param Step                                                          Шаг записи

`` /Script/LearningAgentsTraining.LearningAgentsRecording:GetObservationVector ``

## `` LearningAgentsRecording:GetRecordNum ``

Получить количество записей

`` /Script/LearningAgentsTraining.LearningAgentsRecording:GetRecordNum ``

## `` LearningAgentsRecording:GetRecordStepNum ``

Получить количество шагов в заданной записи

`` /Script/LearningAgentsTraining.LearningAgentsRecording:GetRecordStepNum ``

## `` LearningAgentsRecording:LoadRecordingFromAsset ``

Загружает эту запись из заданного ресурса записи

`` /Script/LearningAgentsTraining.LearningAgentsRecording:LoadRecordingFromAsset ``

## `` LearningAgentsRecording:LoadRecordingFromFile ``

Загрузить эту запись из файла.

`` /Script/LearningAgentsTraining.LearningAgentsRecording:LoadRecordingFromFile ``

## `` LearningAgentsRecording:ResetRecording ``

Сбрасывает этот ресурс записи на пустое значение.

`` /Script/LearningAgentsTraining.LearningAgentsRecording:ResetRecording ``

## `` LearningAgentsRecording:SaveRecordingToAsset ``

Сохраняет эту запись в заданном ресурсе записи

`` /Script/LearningAgentsTraining.LearningAgentsRecording:SaveRecordingToAsset ``

## `` LearningAgentsRecording:SaveRecordingToFile ``

Сохранить эту запись в файл.

`` /Script/LearningAgentsTraining.LearningAgentsRecording:SaveRecordingToFile ``

## `` LearningAgentsRewards:MakeReward ``

Создать награду на основе значения с плавающей запятой.

@param RewardValue Значение с плавающей запятой, используемое для создания награды.
@param RewardScale Масштаб награды. Использовать отрицательный масштаб для создания штрафа.
@param Tag Тег награды. Используется для отладки.
@param bVisualLoggerEnabled Если имеет значение true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющего эту награду. Для использования функции регистрации необходимо задать это значение.
@param VisualLoggerAgentId Идентификатор агента, связанного с этой наградой.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Конечное значение награды.

`` /Script/LearningAgentsTraining.LearningAgentsRewards:MakeReward ``

## `` LearningAgentsRewards:MakeRewardFromAngleSimilarity ``

Создать награду на основе сходства между двумя углами. Углы следует указывать в градусах.

@param AngleA Первый угол.
@param AngleB Второй угол.
@param RewardScale Масштаб награды. Использовать отрицательный масштаб для создания штрафа.
@param Tag Тег награды. Используется для отладки.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются в визуальный регистратор.
@param VisualLoggerListener Объект слушателя, создающего эту награду. Для использования функции регистрации необходимо задать это значение.
@param VisualLoggerAgentId Идентификатор агента, связанный с этой наградой.
@param VisualLoggerAngleLocationA Местоположение отображения первого угла в мире визуальным регистратором.
@param VisualLoggerAngleLocationB Местоположение отображения второго угла в мире визуальным регистратором.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Конечное значение награды.

`` /Script/LearningAgentsTraining.LearningAgentsRewards:MakeRewardFromAngleSimilarity ``

## `` LearningAgentsRewards:MakeRewardFromDirectionSimilarity ``

Создать награду на основе сходства между двумя направлениями.

@param DirectionA Первое направление.
@param DirectionB Второе направление.
@param RewardScale Масштаб награды. Использовать отрицательный масштаб для создания штрафа.
@param Tag Тег награды. Используется для отладки.
@param bVisualLoggerEnabled Если true, то данные отладки отправляются в визуальный регистратор.
@param VisualLoggerListener Объект слушателя, создающего эту награду. Для использования функции регистрации необходимо задать это значение.
@param VisualLoggerAgentId Идентификатор агента, связанный с этой наградой.
@param VisualLoggerDirectionLocationA Местоположение отображения первого направления в мире визуальным регистратором.
@param VisualLoggerDirectionLocationB Местоположение отображения второго направления в мире визуальным регистратором.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerArrowLength Длина отображаемой стрелки для представления направлений.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Конечное значение награды.

`` /Script/LearningAgentsTraining.LearningAgentsRewards:MakeRewardFromDirectionSimilarity ``

## `` LearningAgentsRewards:MakeRewardFromLocationDifference ``

Создать награду на основе расстояния между двумя местоположениями. Чем больше расстояние между местоположениями, тем выше награда.

@param LocationA Первое местоположение.
@param LocationB Второе местоположение.
@param LocationScale Ожидаемый масштаб расстояния между местоположениями.
@param RewardScale Масштаб награды. Использовать отрицательный масштаб для создания штрафа.
@param Tag Тег награды. Используется для отладки.
@param bVisualLoggerEnabled Если имеет значение true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, создающего эту награду. Для использования функции регистрации необходимо задать это значение.
@param VisualLoggerAgentId Идентификатор агента, связанный с этой наградой.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Возвращает значение награды.

`` /Script/LearningAgentsTraining.LearningAgentsRewards:MakeRewardFromLocationDifference ``

## `` LearningAgentsRewards:MakeRewardFromLocationSimilarity ``

Создать награду на основе сходства между двумя местоположениями.

@param LocationA Первое местоположение.
@param LocationB Второе местоположение.
@param LocationScale Ожидаемый масштаб расстояния между местоположениями.
@param RewardScale Масштаб награды. Использовать отрицательный масштаб для создания штрафа.
@param Tag Тег награды. Используется для отладки.
@param bVisualLoggerEnabled Если имеет значение true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющего эту награду. Для использования функции регистрации необходимо задать это значение.
@param VisualLoggerAgentId Идентификатор агента, связанного с этой наградой.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Конечное значение награды.

`` /Script/LearningAgentsTraining.LearningAgentsRewards:MakeRewardFromLocationSimilarity ``

## `` LearningAgentsRewards:MakeRewardFromRotationSimilarity ``

Создать награду на основе сходства между двумя вращениями.

@param RotationA Первое вращение.
@param RotationB Второе вращение.
@param RewardScale Масштаб награды. Использовать отрицательный масштаб для создания штрафа.
@param Tag Тег награды. Используется для отладки.
@param bVisualLoggerEnabled Если имеет значение true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющего эту награду. Для использования функции регистрации необходимо задать это значение.
@param VisualLoggerAgentId Идентификатор агента, связанного с этой наградой.
@param VisualLoggerRotationLocationA Местоположение для визуального регистратора, отображающее первое вращение в мире.
@param VisualLoggerRotationLocationB Местоположение для визуального регистратора, отображающее второе вращение в мире.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Конечное значение награды.

`` /Script/LearningAgentsTraining.LearningAgentsRewards:MakeRewardFromRotationSimilarity ``

## `` LearningAgentsRewards:MakeRewardFromRotationSimilarityAsQuats ``

Создать награду на основе представления сходства между двумя вращениями в виде кватернионов.

@param RotationA Первое вращение.
@param RotationB Второе вращение.
@param RewardScale Масштаб награды. Использовать отрицательный масштаб для создания штрафа.
@param Tag Тег награды. Используется для отладки.
@param bVisualLoggerEnabled Если имеет значение true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющего эту награду. Для использования функции регистрации необходимо задать это значение.
@param VisualLoggerAgentId Идентификатор агента, связанного с этой наградой.
@param VisualLoggerRotationLocationA Местоположение для визуального регистратора, отображающее первое вращение в мире.
@param VisualLoggerRotationLocationB Местоположение для визуального регистратора, отображающее второе вращение в мире.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Конечное значение награды.

`` /Script/LearningAgentsTraining.LearningAgentsRewards:MakeRewardFromRotationSimilarityAsQuats ``

## `` LearningAgentsRewards:MakeRewardFromVelocityAlongSpline ``

Создать награду на основе скорости, с которой объект движется по сплайну.

@param SplineComponent Сплайн.
@param Location Местоположение объекта.
@param Velocity Скорость объекта.
@param VelocityScale Ожидаемый масштаб скорости.
@param RewardScale Масштаб награды. Использовать отрицательный масштаб для создания штрафа.
@param FiniteDifferenceDelta Конечная разность, используемая для вычисления скорости перемещения вдоль сплайна.
@param Tag Тег награды. Используется для отладки.
@param bVisualLoggerEnabled Если имеет значение true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющего эту награду. Для использования функции регистрации необходимо задать это значение.
@param VisualLoggerAgentId Идентификатор агента, связанного с этой наградой.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Конечное значение награды.

`` /Script/LearningAgentsTraining.LearningAgentsRewards:MakeRewardFromVelocityAlongSpline ``

## `` LearningAgentsRewards:MakeRewardOnCondition ``

Создать награду, равную RewardScale, если bCondition имеет значение true, в противном случае возвращает ноль.

@param bCondition Условие, при котором создаётся награда.
@param RewardScale Масштаб награды. Использовать отрицательный масштаб для создания штрафа.
@param Tag Тег награды. Используется для отладки.
@param bVisualLoggerEnabled Если имеет значение true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющего эту награду. Для использования функции регистрации необходимо задать это значение.
@param VisualLoggerAgentId Идентификатор агента, связанного с этой наградой.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Конечное значение награды.

`` /Script/LearningAgentsTraining.LearningAgentsRewards:MakeRewardOnCondition ``

## `` LearningAgentsRewards:MakeRewardOnLocationDifferenceAboveThreshold ``

Создать награду, когда расстояние между двумя локациями превышает некоторый порог, в противном случае возвращает ноль.

@param LocationA Первое местоположение.
@param LocationB Второе местоположение.
@param DistanceThreshold Порог расстояния.
@param RewardScale Масштаб награды. Использовать отрицательный масштаб для создания штрафа.
@param Tag Тег награды. Используется для отладки.
@param bVisualLoggerEnabled Если имеет значение true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющего эту награду. Для использования функции регистрации необходимо задать это значение.
@param VisualLoggerAgentId Идентификатор агента, связанного с этой наградой.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Конечное значение награды.

`` /Script/LearningAgentsTraining.LearningAgentsRewards:MakeRewardOnLocationDifferenceAboveThreshold ``

## `` LearningAgentsRewards:MakeRewardOnLocationDifferenceBelowThreshold ``

Создать награду, когда расстояние между двумя локациями ниже некоторого порога, в противном случае возвращает ноль.

@param LocationA Первое местоположение.
@param LocationB Второе местоположение.
@param DistanceThreshold Порог расстояния.
@param RewardScale Масштаб награды. Использовать отрицательный масштаб для создания штрафа.
@param Tag Тег награды. Используется для отладки.
@param bVisualLoggerEnabled Если имеет значение true, то данные отладки отправляются на визуальный регистратор.
@param VisualLoggerListener Объект слушателя, выполняющего эту награду. Для использования функции регистрации необходимо задать это значение.
@param VisualLoggerAgentId Идентификатор агента, связанного с этой наградой.
@param VisualLoggerLocation Местоположение информации визуального регистратора в мире.
@param VisualLoggerColor Цвет экрана визуального регистратора.
@return Конечное значение награды.

`` /Script/LearningAgentsTraining.LearningAgentsRewards:MakeRewardOnLocationDifferenceBelowThreshold ``

## `` LearningAgentsTrainingEnvironment:GatherAgentCompletion ``

Этот обратный вызов должен быть перезаписан инструктором; он собирает завершение для заданного агента.

@param OutCompletion         Завершение вывода для заданного агента.
@param AgentId                       Идентификатор агента для сбора завершения.

`` /Script/LearningAgentsTraining.LearningAgentsTrainingEnvironment:GatherAgentCompletion ``

## `` LearningAgentsTrainingEnvironment:GatherAgentCompletions ``

Этот обратный сигнал может быть перезаписан инструктором; он собирает все завершения для заданного набора агентов. По умолчанию вызывает
GatherAgentCompletion для каждого агента.

@param OutCompletions        Выходные завершения для каждого агента в AgentIds
@param AgentIds                      Агенты, для которых выполняется сбор завершений.

`` /Script/LearningAgentsTraining.LearningAgentsTrainingEnvironment:GatherAgentCompletions ``

## `` LearningAgentsTrainingEnvironment:GatherAgentReward ``

Этот обратный вызов должен быть перезаписан инструктором; он собирает значения награды для заданного агента.

@param OutReward                     Выходная награда для заданного агента.
@param AgentId                       Идентификатор агента для сбора наград.

`` /Script/LearningAgentsTraining.LearningAgentsTrainingEnvironment:GatherAgentReward ``

## `` LearningAgentsTrainingEnvironment:GatherAgentRewards ``

Этот обратный вызов может быть перезаписан инструктором; он собирает все значения наград для заданного набора агентов. По умолчанию вызывает
GatherAgentReward для каждого агента.

@param OutRewards            Выходные награды для каждого агента в AgentIds
@param AgentIds                      Агенты, для которых выполняется сбор наград.

`` /Script/LearningAgentsTraining.LearningAgentsTrainingEnvironment:GatherAgentRewards ``

## `` LearningAgentsTrainingEnvironment:GatherCompletions ``

Вызывать эту функцию, когда наступит очередь оценить завершения для агентов. Это следует делать в начале
каждой итерации цикла обучения после начального шага, т. е. после выполнения действия требуется перейти в
следующее состояние, прежде чем оценивать завершения.

`` /Script/LearningAgentsTraining.LearningAgentsTrainingEnvironment:GatherCompletions ``

## `` LearningAgentsTrainingEnvironment:GatherRewards ``

Вызывать эту функцию, когда наступит очередь оценить вознаграждения для агентов. Это следует делать в начале
каждой итерации цикла обучения после начального шага, т. е. после выполнения действия требуется перейти в
следующее состояние, прежде чем оценивать вознаграждения.

`` /Script/LearningAgentsTraining.LearningAgentsTrainingEnvironment:GatherRewards ``

## `` LearningAgentsTrainingEnvironment:GetCompletion ``

Получает текущее завершение для агента. Следует вызывать только после GatherCompletions.

@param AgentId       AgentId для поиска завершения
@returns                     Тип завершения

`` /Script/LearningAgentsTraining.LearningAgentsTrainingEnvironment:GetCompletion ``

## `` LearningAgentsTrainingEnvironment:GetEpisodeTime ``

Получает текущее прошедшее время эпизода для заданного агента.

@param AgentId       AgentId для поиска времени эпизода.
@returns                     Прошедшее время эпизода

`` /Script/LearningAgentsTraining.LearningAgentsTrainingEnvironment:GetEpisodeTime ``

## `` LearningAgentsTrainingEnvironment:GetReward ``

Получает текущую награду для агента. Следует вызывать только после GatherRewards.

@param AgentId       AgentId, для которого выполняется поиск награды
@returns                     Награда

`` /Script/LearningAgentsTraining.LearningAgentsTrainingEnvironment:GetReward ``

## `` LearningAgentsTrainingEnvironment:HasCompletion ``

Возвращает значение true, если был вызван метод GatherCompletions и завершение уже настроено для заданного агента.

`` /Script/LearningAgentsTraining.LearningAgentsTrainingEnvironment:HasCompletion ``

## `` LearningAgentsTrainingEnvironment:HasReward ``

Возвращает значение true, если был вызван метод GatherRewards, и награда уже настроена для заданного агента.

`` /Script/LearningAgentsTraining.LearningAgentsTrainingEnvironment:HasReward ``

## `` LearningAgentsTrainingEnvironment:MakeTrainingEnvironment ``

Создаёт среду обучения и запускает функции настройки для наград и событий выполнения.

`` /Script/LearningAgentsTraining.LearningAgentsTrainingEnvironment:MakeTrainingEnvironment ``

## `` LearningAgentsTrainingEnvironment:ResetAgentEpisode ``

Этот обратный вызов должен быть перезаписан инструктором и сбрасывает эпизод для заданного агента.

@param AgentId                       Идентификатор агента, для которого нужно выполнить сброс.

`` /Script/LearningAgentsTraining.LearningAgentsTrainingEnvironment:ResetAgentEpisode ``

## `` LearningAgentsTrainingEnvironment:ResetAgentEpisodes ``

Этот обратный вызов может быть перезаписан инструктором и сбрасывает все эпизоды для каждого агента в заданном массиве. По умолчанию вызывает
ResetAgentEpisode для каждого агента.

@param AgentIds                      Идентификаторы агентов, для которых требуется сброс.

`` /Script/LearningAgentsTraining.LearningAgentsTrainingEnvironment:ResetAgentEpisodes ``

## `` LearningAgentsTrainingEnvironment:SetupTrainingEnvironment ``

Инициализирует среду обучения и запускает функции настройки для наград и событий выполнения.

`` /Script/LearningAgentsTraining.LearningAgentsTrainingEnvironment:SetupTrainingEnvironment ``

