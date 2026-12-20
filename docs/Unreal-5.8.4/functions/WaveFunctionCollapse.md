# WaveFunctionCollapse

[Все модули](README.md)

## `` WaveFunctionCollapseBPLibrary:AddToAdjacencyToOptionsMap ``

Добавить запись в AdjacencyToOptionsMap

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseBPLibrary:AddToAdjacencyToOptionsMap ``

## `` WaveFunctionCollapseBPLibrary:BuildInitialTile ``

Создаёт начальную плитку, которая добавляет каждый уникальный параметр модели в свой массив RemainingOptions и вычисляет его энтропию
@param WFCModel WaveFunctionCollapseModel

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseBPLibrary:BuildInitialTile ``

## `` WaveFunctionCollapseBPLibrary:CalculateShannonEntropy ``

Вычисляет энтропию Шэннона из массива параметров и заданной модели
@param Options Массив параметров
@param WFCmodel WaveFunctionCollapseModel, которая хранит значения веса для параметров

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseBPLibrary:CalculateShannonEntropy ``

## `` WaveFunctionCollapseBPLibrary:DeriveModelFromActors ``

Получить ограничения из данной компоновки акторов и добавить их к модели
@param Actors Оцениваемый массив акторов
@param WFCModel Модель, к которой добавляются ограничения
@param TileSize Расстояние между плитками
@param bIsBorderEmptyOption Считать границу как EmptyOption
@param bIsMinZFloorOption Считать минимальное значение акторов по оси Z самым низким (когда ничего не может находиться ниже)
@param bAutoDeriveZAxisRotationConstraints Автоматически получать соответствующие варианты вращения вокруг оси Z
@param SpawnExclusionAssets Исключаемые при создании ресурсы
@param IgnoreRotationAssets Ресурсы, для которых игнорируются варианты вращения

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseBPLibrary:DeriveModelFromActors ``

## `` WaveFunctionCollapseBPLibrary:GetAdjacentIndices ``

Получить соседние индексы заданного индекса и их смежность
@param Index Индекс в 2D-массиве
@param Resolution
@return Ассоциативный массив действительных смежных индексов и их смежность относительно заданного индекса

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseBPLibrary:GetAdjacentIndices ``

## `` WaveFunctionCollapseBPLibrary:GetAdjacentPositions ``

Получить соседние положения для заданного положения и их смежность
@param Position Положение в трёхмерной решётке
@param Resolution Разрешение решётки
@return Ассоциативный массив действительных соседних положений и их смежность относительно заданного положения

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseBPLibrary:GetAdjacentPositions ``

## `` WaveFunctionCollapseBPLibrary:GetNextZAxisClockwiseAdjacency ``

Получить следующее значение смежности по часовой стрелке по оси Z для заданной смежности.
К примеру, GetNextZAxisClockwiseAdjacency(Front) будет возвращать значение "Вправо".
"Вверх" и "Вниз" вернут изначальную смежность.
@param Adjacency Направление смежности

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseBPLibrary:GetNextZAxisClockwiseAdjacency ``

## `` WaveFunctionCollapseBPLibrary:GetOppositeAdjacency ``

Получить противоположную смежность для заданной смежности.  К примеру, GetOppositeAdjacency(Front) будет возвращать значение "Назад".
@param Adjacency Направление смежности

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseBPLibrary:GetOppositeAdjacency ``

## `` WaveFunctionCollapseBPLibrary:GetPositionToOptionMapFromActor ``

Получить PositionToOptionsMap заданного актора, имеющего компоненты ISM.
Функция полезна, когда требуется получить для последующей обработки данные соседних плиток актора, рассчитанного с помощью WFC.
При этом оцениваются только компоненты ISM.
@param Actor Актор с компонентами ISM
@param TileSize Расстояние между плитками
@param PositionToOptionMap

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseBPLibrary:GetPositionToOptionMapFromActor ``

## `` WaveFunctionCollapseBPLibrary:IndexAsPosition ``

Преобразовать индекс двухмерного массива в положение на трёхмерной решётке
@param Index Индекс двухмерного массива
@param Resolution
@return Положение на трёхмерной решётке

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseBPLibrary:IndexAsPosition ``

## `` WaveFunctionCollapseBPLibrary:IsOptionContained ``

Содержится ли вариант в данном массиве вариантов
@param Option Вариант для проверки
@param Options Массив вариантов

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseBPLibrary:IsOptionContained ``

## `` WaveFunctionCollapseBPLibrary:MakeBorderOption ``

Создать FWaveFunctionCollapseOption типа: BorderOption

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseBPLibrary:MakeBorderOption ``

## `` WaveFunctionCollapseBPLibrary:MakeEmptyOption ``

Создать FWaveFunctionCollapseOption типа: EmptyOption

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseBPLibrary:MakeEmptyOption ``

## `` WaveFunctionCollapseBPLibrary:MakeVoidOption ``

Создать FWaveFunctionCollapseOption типа: VoidOption

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseBPLibrary:MakeVoidOption ``

## `` WaveFunctionCollapseBPLibrary:PositionAsIndex ``

Преобразовать положение трёхмерной решётки в индекс двухмерного массива
@param Position Положение трёхмерной решётки
@param Resolution Разрешение решётки
@return Индекс двухмерного массива

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseBPLibrary:PositionAsIndex ``

## `` WaveFunctionCollapseBPLibrary:SanitizeRotator ``

Преобразует вращатель в матрицу и наоборот для очистки нескольких представлений того же вращения и создания общего значения вращателя

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseBPLibrary:SanitizeRotator ``

## `` WaveFunctionCollapseModel:AddConstraint ``

Создать ограничение
@param KeyOption Ключевая настройка
@param Adjacency Близость KeyOption к AdjacentOption
@param AdjacentOption Соседняя настройка

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseModel:AddConstraint ``

## `` WaveFunctionCollapseModel:GetConstraintCount ``

Получить общее количество ограничений для этой модели

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseModel:GetConstraintCount ``

## `` WaveFunctionCollapseModel:GetOptionContribution ``

Получить значение вклада параметра

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseModel:GetOptionContribution ``

## `` WaveFunctionCollapseModel:GetOptionWeight ``

Получить значение веса параметра

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseModel:GetOptionWeight ``

## `` WaveFunctionCollapseModel:GetOptions ``

Получить все варианты настройки заданной клавиши в заданной смежности
@param KeyOption Настройка клавиши
@param Adjacency Близость KeyOption к AdjacentOption

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseModel:GetOptions ``

## `` WaveFunctionCollapseModel:SetAllContributions ``

Установить указанное значение для значений вклада опорных кадров

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseModel:SetAllContributions ``

## `` WaveFunctionCollapseModel:SetAllWeights ``

Установить указанное значение для значений весов опорных кадров

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseModel:SetAllWeights ``

## `` WaveFunctionCollapseModel:SetOptionContribution ``

Установить указанное значение для значения вклада ключевого объекта

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseModel:SetOptionContribution ``

## `` WaveFunctionCollapseModel:SetWeightsFromContributions ``

Установить значения весов опорных кадров с учётом их значений вклада

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseModel:SetWeightsFromContributions ``

## `` WaveFunctionCollapseModel:SwapMeshes ``

Заменить сетки в модели другими сетками с учётом карты.
Функция полезна при работе с сетками шаблона, требующими замены.

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseModel:SwapMeshes ``

## `` WaveFunctionCollapseSubsystem:Collapse ``

Определить решётку с помощью модели WFC.  При успешном выполнении создать актор.
@param TryCount Количество попыток успешного определения
@param RandomSeed Начальное значение для получения однозначных результатов.  Когда это значение будет равно 0, будет сгенерировано начальное значение. Начальное значение будет записано в журнал во время определения.

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseSubsystem:Collapse ``

## `` WaveFunctionCollapseSubsystem:DeriveGridFromTransformBounds ``

Получить решётку из границ массива преобразований
Допущения:
 - Преобразования могут представлять только одну решётку
 - Задаёт пустой начальный параметр, если существует допустимая позиция решётки без преобразования
 - Ориентация определяется поворотом первого преобразования в массиве
@param Transforms Массив преобразований (по ссылке)

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseSubsystem:DeriveGridFromTransformBounds ``

## `` WaveFunctionCollapseSubsystem:DeriveGridFromTransforms ``

Получить решётку из массива преобразований
Допущения:
 - Все преобразования представляют центр положения плитки
 - Задаёт пустой начальный параметр, если существует допустимая позиция решётки без преобразования
 - Ориентация определяется по повороту первого преобразования в массиве
@param Transforms Массив преобразований (по ссылке)

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseSubsystem:DeriveGridFromTransforms ``

## `` WaveFunctionCollapseSubsystem:InitializeWFC ``

Инициализировать процесс WFC, который настраивает массивы Tiles и RemainingTiles
Предварительно заполняет Tiles следующими элементами: StarterOptions, BorderOptions и InitialTiles
@param Tiles Массив плиток (по ссылке)
@param RemainingTiles Массив оставшихся индексов плиток.  Частично отсортированные: плитки с минимальной энтропией спереди, остальные — без сортировки (по ссылке)

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseSubsystem:InitializeWFC ``

## `` WaveFunctionCollapseSubsystem:ObservationPropagation ``

Рекурсивный цикл наблюдения и распространения
@param Tiles Массив плиток (по ссылке)
@param RemainingTiles Массив оставшихся индексов плиток (по ссылке)
@param ObservationQueue Массив для хранения плиток, которые нужно проверить на факт влияния на оставшиеся варианты (по ссылке)

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseSubsystem:ObservationPropagation ``

## `` WaveFunctionCollapseSubsystem:Observe ``

Фаза наблюдения:
Этот процесс случайным образом выбирает одну плитку из числа плиток с минимальной энтропией,
а затем случайным образом выбирает допустимый вариант для этой плитки
@param Массив плиток (по ссылке)
@param RemainingTiles Массив индексов оставшихся плиток.  Частично отсортированные: плитки с минимальной энтропией спереди, остальные — без сортировки (по ссылке)
@param ObservationQueue Массив для хранения плиток, которые нужно проверить на предмет влияния на оставшиеся варианты во время фазы распространения (по ссылке)

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseSubsystem:Observe ``

## `` WaveFunctionCollapseSubsystem:Propagate ``

Фаза распространения:
во время этого процесса проверяется допустимость выбора, сделанного в ходе наблюдения, путём проверки соответствия ограничениям с соседними плитками.
Соседние плитки могут сократить оставшиеся варианты, оставив только допустимые.
Если оставшиеся варианты плитки были изменены, соседние с ней плитки будут добавлены в очередь.
Если в этом процессе обнаружится противоречие (плитка с нулевым количеством оставшихся вариантов), текущее решение завершится сбоем.
@param Tiles Массив плиток (по ссылке)
@param RemainingTiles Массив оставшихся индексов плиток.  Частично отсортированные: плитки с минимальной энтропией спереди, остальные — без сортировки (по ссылке)
@param ObservationQueue Массив для хранения плиток, которые нужно проверить на предмет влияния на оставшиеся варианты (по ссылке)
@param PropagationCount Счётчик проходов распространения

`` /Script/WaveFunctionCollapse.WaveFunctionCollapseSubsystem:Propagate ``

