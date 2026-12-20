# EditorToolset

[Все модули](README.md)

## `` EditorAppToolset:CaptureAssetImage ``

Отрисовывает миниатюру для указанного ресурса (например, статичные сетки, скелетные сетки,
скелеты, анимации, монтажи, материалы, текстуры).
@param AssetPath Путь к ресурсу, например: \'/Game/Meshes/SM_Cube\'.
@return Изображение ресурса.

`` /Script/EditorToolset.EditorAppToolset:CaptureAssetImage ``

## `` EditorAppToolset:CaptureEditorImage ``

Записывает изображение всего приложения редактора в том виде, в котором его видит пользователь.
@возвращает Изображение окон редактора в том виде, в котором они появляются на рабочем столе пользователя.

`` /Script/EditorToolset.EditorAppToolset:CaptureEditorImage ``

## `` EditorAppToolset:CaptureViewport ``

Захватывает окна просмотра уровня с дополнительными аннотациями.

При отрисовке аннотаций накладывается проецируемая трёхмерная решётка пространства мира, а также
метки названия и положения на видимых акторах. Решётка отрисовывается на настраиваемой
высоте Z опорной плоскости и проецируется через камеру со значениями координат на
пересечениях (отображаются в метрах). Каждый актор с меткой получает перекрестие в своей
спроецированной позиции на экране с линией-выноской, размещённой так, чтобы избежать наложения. Это
даёт агенту, наделённому машинным зрением, пространственное восприятие: он может использовать координаты решетки
для управления размещением и идентифицировать контент сцены по меткам.

@param CaptureTransform Необязательная поза, из которой выполняется захват. Если не задано, используется текущая камера
  окна просмотра.
@param Annotations Необязательная конфигурация наложения аннотаций. Используйте только в том случае, если
  нужна эта информация для выполнения пространственных действий.
@param bShowUI Если false (по умолчанию), наложения в интерфейсе редактора, такие как графические ориентиры преобразования и
  контуры выделения, будут скрыты на захваченном изображении. Установите true для точного захвата
 содержимого экрана, включая виджеты и всё остальное.
@return Захваченное изображение и связанные с ним метаданные.

`` /Script/EditorToolset.EditorAppToolset:CaptureViewport ``

## `` EditorAppToolset:FocusOnActors ``

Перемещает камеру редактора уровней, чтобы сфокусироваться на указанных акторах.
Невозможно вызвать, пока активна игра в редакторе.
@param Actors Акторы, на которых нужно сфокусировать камеру уровня.

`` /Script/EditorToolset.EditorAppToolset:FocusOnActors ``

## `` EditorAppToolset:GetCameraTransform ``

Возвращает положение и поворот камеры окна просмотра уровня.
@return Преобразование камеры окна просмотра уровня.

`` /Script/EditorToolset.EditorAppToolset:GetCameraTransform ``

## `` EditorAppToolset:GetContentBrowserPath ``

Получает текущий путь активного Каталога ресурсов.
@return Путь к папке, которая в данный момент показана в Каталоге ресурсов.

`` /Script/EditorToolset.EditorAppToolset:GetContentBrowserPath ``

## `` EditorAppToolset:GetOpenAssets ``

Получает список ресурсов, открытых в данный момент в редакторах ресурсов.
@return Список путей пакетов к ресурсам, открытым в редакторах ресурсов.

`` /Script/EditorToolset.EditorAppToolset:GetOpenAssets ``

## `` EditorAppToolset:GetSelectedActors ``

Получает выбранные в данный момент акторы в редакторе уровней.
@return Список выбранных в данный момент акторов.

`` /Script/EditorToolset.EditorAppToolset:GetSelectedActors ``

## `` EditorAppToolset:GetSelectedAssets ``

Получает список ресурсов, выбранных в каталоге ресурсов.
@return Список путей пакетов к ресурсам, выбранным в каталоге ресурсов.

`` /Script/EditorToolset.EditorAppToolset:GetSelectedAssets ``

## `` EditorAppToolset:GetVisibleActors ``

Возвращает все акторы на текущем уровне, границы которых пересекаются с пирамидой видимости окна просмотра.
@return Акторы, которые хотя бы частично находятся в поле зрения.

`` /Script/EditorToolset.EditorAppToolset:GetVisibleActors ``

## `` EditorAppToolset:IsPIERunning ``

Возвращает значение, указывающее, запущен ли в настоящее время сеанс игры в редакторе.
@return true, если сеанс PIE активен; в противном случае — false.

`` /Script/EditorToolset.EditorAppToolset:IsPIERunning ``

## `` EditorAppToolset:OpenEditorForAsset ``

Открывает редактор ресурса для указанного ресурса.
@param AssetPath Путь к открываемому ресурсу, например, \'/Game/Meshes/SM_Cube\'.

`` /Script/EditorToolset.EditorAppToolset:OpenEditorForAsset ``

## `` EditorAppToolset:ScreenCoordsToWorld ``

Находит положение в мире ближайшего твёрдого объекта в указанном наборе нормализованных координат пространства вида.
@param Coords Нормализованные координаты экранного пространства для применения трассировки.
@param TraceDistance Максимальное расстояние для трассировки в пределах сцены.
@return Координаты точки пересечения в пространстве мира.

`` /Script/EditorToolset.EditorAppToolset:ScreenCoordsToWorld ``

## `` EditorAppToolset:SearchCVars ``

Находит все консольные переменные, которые содержат заданное имя.
@param Name Полное имя для поиска или его часть.
@return Словарь JSON с информацией о соответствующих консольных переменных.

`` /Script/EditorToolset.EditorAppToolset:SearchCVars ``

## `` EditorAppToolset:SelectActors ``

Выбирает указанные акторы в текущей сцене.
@param Actors Выбираемые акторы.

`` /Script/EditorToolset.EditorAppToolset:SelectActors ``

## `` EditorAppToolset:SelectAssets ``

Выбирает указанные ресурсы в Каталоге ресурсов.
Завершается, как только Каталог ресурсов применит выбор.
@param AssetPaths Пути к пакетам выбираемых ресурсов.

`` /Script/EditorToolset.EditorAppToolset:SelectAssets ``

## `` EditorAppToolset:SetCameraTransform ``

Задаёт положение и поворот камеры окна просмотра уровня.
@param Transform Преобразование, применяемое к камере окна просмотра.

`` /Script/EditorToolset.EditorAppToolset:SetCameraTransform ``

## `` EditorAppToolset:SetContentBrowserPath ``

Переходит в указанный путь к папке в активном Каталоге ресурсов.
@param Path Внутренний путь для перехода, например, \'/Game/Meshes\'.

`` /Script/EditorToolset.EditorAppToolset:SetContentBrowserPath ``

## `` EditorAppToolset:StartPIE ``

Запускает сеанс игры в редакторе или симуляции в редакторе, используя текущий уровень.
Завершается после того, как движок вызывает PostPIEStarted (сеанс полностью запущен,
вызван BeginPlay) и истекает время Options.WarmupSeconds, предоставляя время для
завершения инициализации проекта (службы, аутентификация, подготовка плагинов)
до того, как агент проверит состояние или журналы.
Вызывает ошибку, если сеанс игры уже запущен.
@param Options Конфигурация сеанса: PIE или симуляция, режим игры, необязательное
  переопределение преобразования при создании, продолжительность подготовки. См. FPIESessionOptions.

`` /Script/EditorToolset.EditorAppToolset:StartPIE ``

## `` EditorAppToolset:StopPIE ``

Останавливает текущий запущенный сеанс игры (PIE или симуляция).
Вызывает ошибку, если сеанс игры не запущен.

`` /Script/EditorToolset.EditorAppToolset:StopPIE ``

## `` EditorAppToolset:WorldPosToScreenCoords ``

Преобразует положение в пространстве мира в нормализованное пространство экрана на основе камеры окна просмотра редактора.
@param Position Положение в пространстве мира, которое будет преобразовано.
@return Нормализованные координаты пространства экрана для положения, если оно находится в поле зрения.

`` /Script/EditorToolset.EditorAppToolset:WorldPosToScreenCoords ``

## `` LogsToolset:GetLogCategories ``

Возвращает отсортированный список зарегистрированных категорий журнала.
@param Filter Если не пусто, возвращает только категории, имя которых содержит эту
 подстроку.
@return Отсортированный список названий категорий журнала (например, ["LogBlueprint", "LogTemp"]).

`` /Script/EditorToolset.LogsToolset:GetLogCategories ``

## `` LogsToolset:GetLogEntries ``

Возвращает записи журнала из файла журнала текущего сеанса.
@param Category Если не пусто, возвращает только записи из этой категории журнала (например, "LogTemp").
@param Pattern Если не пусто, возвращает только записи, текст которых соответствует этому регулярному
  выражению.
@param MaxEntries Максимальное количество возвращаемых записей, взятых из конца журнала.
  Указать 0 для отсутствия ограничения. По умолчанию установлено значение 1000.
@return Список соответствующих записей журнала в хронологическом порядке.

`` /Script/EditorToolset.LogsToolset:GetLogEntries ``

## `` LogsToolset:GetVerbosity ``

Возвращает текущий уровень детализации для категории журнала.
@param Category Название категории журнала, например "LogTemp".
@return Уровень детализации в виде строки: один из "NoLogging", "Fatal", "Error",
 "Warning", "Display", "Log", "Verbose" или "VeryVerbose". Вызывает ошибку сценария,
 если категория не найдена.

`` /Script/EditorToolset.LogsToolset:GetVerbosity ``

## `` LogsToolset:SetVerbosity ``

Задаёт уровень детализации для категории журнала.
@param Category Название категории журнала, например: "LogTemp".
@param Verbosity Уровень детализации, один из следующих: "NoLogging" (без ведения журнала), "Fatal" (фатально), "Error" (ошибка),
  "Warning" (предупреждение), "Display" (отображение), "Log" (журнал), "Verbose" (детализация) или "VeryVerbose" (подробная детализация).

`` /Script/EditorToolset.LogsToolset:SetVerbosity ``

