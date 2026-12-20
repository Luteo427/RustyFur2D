# SlateIMBlueprint

[Все модули](README.md)

## `` SlateIMBlueprintFunctionLibrary:ActivateTab ``

Вызывает однократную активацию вкладки в её родительской панели вкладок. Можно использовать в любой момент во время компоновки.

Для эффективного использования все идентификаторы вкладок должны быть уникальными. Будет активирована только первая вкладка, зарегистрированная с указанным идентификатором.
Может вызываться несколько раз для активации нескольких вкладок в одном обновлении.
@see ActivateInParent(ETabActivationCause).

@param TabId Идентификатор вкладки для активации.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:ActivateTab ``

## `` SlateIMBlueprintFunctionLibrary:AddMenuBarEntry ``

Добавляет меню к пункту меню с указанным названием.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:AddMenuBarEntry ``

## `` SlateIMBlueprintFunctionLibrary:AddMenuButton ``

Добавить кнопку пункта меню в текущее контекстное меню

@param RowText Метка для пункта меню
@param Params Дополнительные параметры, используемые для создания кнопки меню

@return Возвращает true, если пользователь нажал на пункт меню в этом кадре

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:AddMenuButton ``

## `` SlateIMBlueprintFunctionLibrary:AddMenuCheckButton ``

Отобразить кнопку пункта меню с флажком

@param RowText Метка для пункта меню
@param InOutCurrentState Текущее состояние флажка
@param Params Дополнительные параметры, используемые для создания кнопки меню

@return Возвращает значение true, если пользователь нажал на пункт меню в этом кадре

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:AddMenuCheckButton ``

## `` SlateIMBlueprintFunctionLibrary:AddMenuSection ``

Добавить новую секцию в текущее контекстное меню

@param SectionText Метка добавляемой секции

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:AddMenuSection ``

## `` SlateIMBlueprintFunctionLibrary:AddMenuSeparator ``

Добавить разделитель в текущее контекстное меню

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:AddMenuSeparator ``

## `` SlateIMBlueprintFunctionLibrary:AddMenuToggleButton ``

Отобразить кнопку пункта меню с флажком

@param RowText Метка для пункта меню
@param InOutCurrentState Текущее состояние переключателя
@param Params Дополнительные параметры, используемые для создания кнопки меню

@return Возвращает значение true, если пользователь переключил флажок в этом кадре

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:AddMenuToggleButton ``

## `` SlateIMBlueprintFunctionLibrary:AddTableColumn ``

Добавляет столбец и немедленно завершает его с указанной меткой в качестве тела.

@param ColumnID Имя, используемое в качестве идентификатора столбца
@param Params Параметры, используемые для создания столбца

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:AddTableColumn ``

## `` SlateIMBlueprintFunctionLibrary:AutoSize ``

Установить для следующей ячейки автоматический размер по содержимому

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:AutoSize ``

## `` SlateIMBlueprintFunctionLibrary:BeginBorder ``

Начать контейнер с фоновым изображением.

@param BorderStyleName Название кисти в FAppStyle, используемой в качестве фона для этого контейнера
@param Params Дополнительные параметры для создания этой границы

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginBorder ``

## `` SlateIMBlueprintFunctionLibrary:BeginCanvas ``

Начать постановку команд в очередь для отрисовки на цели отрисовки холста.

@param Width Ширина холста в пикселях.
@param Height Высота холста в пикселях.
@param Params Дополнительные параметры для создания этого холста.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginCanvas ``

## `` SlateIMBlueprintFunctionLibrary:BeginContextMenuAnchor ``

Начать область, где меню появляется по щелчку правой кнопкой мыши

@return Возвращает значение, указывающее, открыто меню или нет

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginContextMenuAnchor ``

## `` SlateIMBlueprintFunctionLibrary:BeginDisabledState ``

Отключает все виджеты, пока не будет вызвано EndDisabledState.

Примечание: невозможно включить виджет внутри отключённого родительского виджета, вызвав EndDisabledState до создания дочернего элемента внутри отключённого виджета.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginDisabledState ``

## `` SlateIMBlueprintFunctionLibrary:BeginGraph ``

Начать виджет графа, вызвать функции построения графа между этим и EndGraph, чтобы включить несколько графов в одну диаграмму

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginGraph ``

## `` SlateIMBlueprintFunctionLibrary:BeginHorizontalStack ``

Начинает контейнер с горизонтальным расположением элементов. Все виджеты, созданные в контейнере горизонтального стека, будут размещены по порядку слева направо

@param bMaximizeContent Развернуть () содержимое стека

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginHorizontalStack ``

## `` SlateIMBlueprintFunctionLibrary:BeginHorizontalWrap ``

Начинает контейнер с горизонтальным расположением элементов с переносом. Все виджеты, созданные в горизонтальном контейнере с переносом, будут размещаться по порядку слева направо, пока не заполнится выделенная ширина,
затем содержимое начнётся с новой строки и так далее.

@param bMaximizeContent Maximize() переносимое содержимое

@note Дочерние элементы контейнера имеют функцию автоматического подбора размера и не поддерживают заполнение

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginHorizontalWrap ``

## `` SlateIMBlueprintFunctionLibrary:BeginMenuBar ``

Начать строку меню, аналогичную тем, что показаны в верхней части окон. Можно разместить где угодно.

@см. AddMenuSeparator AddMenuButton AddMenuToggleButton AddMenuCheckButton BeginSubMenu

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginMenuBar ``

## `` SlateIMBlueprintFunctionLibrary:BeginPopUp ``

Начать контейнер с фоновым изображением.

@param BorderStyleName Название кисти в FAppStyle, используемой в качестве фона для этого контейнера
@param Params Дополнительные параметры для создания этой границы

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginPopUp ``

## `` SlateIMBlueprintFunctionLibrary:BeginScrollBox ``

Начинает контейнер, который позволит пользователю прокручивать содержимое, когда оно превышает отведённое пространство.

@param Params Параметры для создания поля прокрутки

@return Возвращает значение, указывающее, прокручивает ли пользователь содержимое в этом кадре

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginScrollBox ``

## `` SlateIMBlueprintFunctionLibrary:BeginSubMenu ``

Добавить пункт подменю в текущее меню

@param SubMenuText Метка для пункта меню

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginSubMenu ``

## `` SlateIMBlueprintFunctionLibrary:BeginTab ``

Начинает вкладку для размещения любого другого содержимого

@param TabId Указать идентификатор вкладки, уникальный в группе вкладок
@param Params Дополнительные параметры, используемые для создания этой вкладки

@return Возвращает значение true, если вкладка активна, в противном случае — false. Логику отрисовки содержимого вкладки можно пропустить, если значение — false.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginTab ``

## `` SlateIMBlueprintFunctionLibrary:BeginTabGroup ``

Начать группу вкладок, может содержать TabStacks и TabSplitters

@param TabGroupId Указать уникальный идентификатор для этой группы вкладок

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginTabGroup ``

## `` SlateIMBlueprintFunctionLibrary:BeginTabSplitter ``

Начать разделитель вкладок, отображает дочерние TabSplitters и TabStacks рядом

@param Orientation Направление размещения дочерних TabSplitters и TabStacks

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginTabSplitter ``

## `` SlateIMBlueprintFunctionLibrary:BeginTabStack ``

Начать стек вкладок, может содержать только вкладки

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginTabStack ``

## `` SlateIMBlueprintFunctionLibrary:BeginTable ``

Начать контейнер таблицы. Содержимое автоматически прокручивается, если размер таблицы меньше всего её содержимого.

@param Params Настройки построения таблицы.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginTable ``

## `` SlateIMBlueprintFunctionLibrary:BeginTableBody ``

Начинает тело таблицы.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginTableBody ``

## `` SlateIMBlueprintFunctionLibrary:BeginTableHeader ``

Запускает заголовок. Вызывается перед добавлением любого контента в таблицу.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginTableHeader ``

## `` SlateIMBlueprintFunctionLibrary:BeginTableRowChildren ``

Начать добавлять контент как дочерний элемент к текущей строке таблицы. После этой функции всё ещё необходимо вызвать NextTableCell().
Если таблица представляет собой дерево, при запуске нового набора дочерних строк необходимо
предоставить уникальный идентификатор строки, чтобы состояние развёртывания родительской строки было сохранено. Отсутствие идентификатора строки приведёт к возврату родительской строки в состояние
развёртывания по умолчанию, если её родительская строка закрыта.

@param Params Параметры, используемые для начала дочерних элементов таблицы.

@return Развёрнута родительская строка или нет. Если false, дочерний контент можно пропустить для экономии циклов.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginTableRowChildren ``

## `` SlateIMBlueprintFunctionLibrary:BeginVerticalStack ``

Начинает создание контейнера с вертикальным расположением элементов. Все виджеты, созданные в контейнере вертикального стека, будут размещены по порядку сверху вниз

@param bMaximizeContent Развернуть() содержимое стека

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginVerticalStack ``

## `` SlateIMBlueprintFunctionLibrary:BeginVerticalWrap ``

Начинает контейнер с вертикальным расположением элементов с переносом. Все виджеты, созданные в вертикальном контейнере с переносом, будут размещены по порядку сверху вниз, пока не будет заполнена выделенная высота,
затем содержимое начнёт заполнять новый столбец и так далее.

@param bMaximizeContent Максимизируйте () содержимое упаковки

@note Контейнер Wrap для детей всегда поддерживает функцию AutoSize и не поддерживает функцию заполнения

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginVerticalWrap ``

## `` SlateIMBlueprintFunctionLibrary:BeginViewportClientRoot ``

Начинает новый корень в окне просмотра игры

@param UniqueName глобально уникальное имя для идентификации этого корня
@param ViewportClient клиент окна просмотра, в которое добавляется виджет
@param Params Параметры, используемые для создания корня.

@return Возвращает статус допустимости и обновления корня

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginViewportClientRoot ``

## `` SlateIMBlueprintFunctionLibrary:BeginViewportPlayerRoot ``

Начинает новый корень в указанном окне просмотра игрока

Используйте приведённый ниже метод с параметром структуры.

@param UniqueName глобально уникальное название для идентификации этого корня
@param LocalPlayer игрок, в окно просмотра которого добавляется виджет
@param Layout Способ размещения корня в окне просмотра

@return true, если корень действителен и обновляется

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginViewportPlayerRoot ``

## `` SlateIMBlueprintFunctionLibrary:BeginWindowRoot ``

Начинает новый корень плавающего окна

@param UniqueName — уникальное имя для идентификации этого окна
@param Params — параметры конфигурации для окна.

@return Возвращает текущее состояние окна. True, если открыто, false, если закрыто или не обновляется

@note Рекомендуется использовать FSlateIMWindowBase для создания и обновления окна Slate IM

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:BeginWindowRoot ``

## `` SlateIMBlueprintFunctionLibrary:Button ``

Отобразить кнопку с текстом

@param InText Текст на кнопке
@param Params Дополнительные параметры создания этой кнопки

@return Возвращает значение true, если пользователь нажал кнопку в этом кадре

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:Button ``

## `` SlateIMBlueprintFunctionLibrary:CanUpdateSlateIM ``

Обновления SlateIM отключены в определённых сценариях (например, когда открыто диалоговое окно SlateIM::ModalDialog), используйте эту функцию для соответствующей реакции

@return Возвращает значение true, если SlateIM может обновляться в данный момент

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:CanUpdateSlateIM ``

## `` SlateIMBlueprintFunctionLibrary:CheckBox ``

Отобразить флажок с двумя состояниями

@param InOutCurrentState Текущее состояние флажка. Может предоставить значение по умолчанию.
@param Params Дополнительные параметры для создания флажка

@return Изменил ли пользователь состояние флажка в этом кадре

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:CheckBox ``

## `` SlateIMBlueprintFunctionLibrary:ComboBox ``

Показать раскрывающийся список текстовых вариантов

@param ComboItems Варианты, которые может выбрать пользователь
@param InOutSelectedItemIndex Индекс выбранного в данный момент варианта
@param Params Дополнительный параметр для создания этого комбинированного поля

@return Возвращает значение true, если пользователь изменил выбранный вариант в этом кадре

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:ComboBox ``

## `` SlateIMBlueprintFunctionLibrary:DrawBorder ``

Поставить в очередь отрисовку границы на холсте.

@param BorderTexture Текстура для центра границы.
@param BackgroundTexture Текстура для фона границы.
@param LeftBorderTexture Текстура для левой части границы.
@param RightBorderTexture Текстура для правой части границы.
@param TopBorderTexture Текстура для верхней части границы.
@param BottomBorderTexture Текстура для нижней части границы.
@param CanvasPosition Положение границы на холсте, в пикселях.
@param CanvasSize Размер границы на холсте, в пикселях.
@param RenderParams Дополнительные необязательные параметры для отрисовки границы.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:DrawBorder ``

## `` SlateIMBlueprintFunctionLibrary:DrawBox ``

Поставить в очередь отрисовку незаполненного прямоугольника на холсте.

@param CanvasPosition Положение прямоугольника на холсте в пикселях.
@param CanvasSize Размер прямоугольника на холсте в пикселях.
@param Thickness Толщина линий для отрисовки.
@param RenderColor Цвет линий для отрисовки.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:DrawBox ``

## `` SlateIMBlueprintFunctionLibrary:DrawIcon ``

Поставить в очередь отрисовку значка холста (текстуры) на холст.

@param Icon Отрисовываемый значок. Область рисования текстуры выражена в пикселях.
@param CanvasPosition Положение значка на холсте в пикселях.
@param Scale Масштаб значка.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:DrawIcon ``

## `` SlateIMBlueprintFunctionLibrary:DrawLine ``

Поставить в очередь отрисовку линии на холсте.

@param CanvasPositionA Один конец линии на холсте, в пикселях.
@param CanvasPositionB Другой конец линии на холсте, в пикселях.
@param Thickness Толщина линии в пикселях.
@param RenderColor Цвет линии.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:DrawLine ``

## `` SlateIMBlueprintFunctionLibrary:DrawMaterial ``

Поставить в очередь отрисовку материала на холсте.

@param RenderMaterial Материал для отрисовки.
@param CanvasPosition Положение материала на холсте, в пикселях.
@param CanvasSize Размер материала на холсте, в пикселях.
@param RenderParams Дополнительные необязательные параметры для отрисовки плитки. RenderColor и BlendMode не используются.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:DrawMaterial ``

## `` SlateIMBlueprintFunctionLibrary:DrawPolygon ``

Поставить в очередь отрисовку заполненного полигона на холсте.

@param RenderTexture Текстура для отрисовки.
@param CanvasPosition Положение центра полигона на холсте (в пикселях).
@param Radius Радиус полигона (в пикселях).
@param NumberOfSides Количество сторон полигона.
@param RenderColor Цвет полигона.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:DrawPolygon ``

## `` SlateIMBlueprintFunctionLibrary:DrawText ``

Поставить в очередь отрисовку текста на холст.

@param RenderFont Шрифт, используемый для отрисовки текста.
@param RenderText Строка для отрисовки.
@param CanvasPosition Положение текста на холсте в пикселях.
@param RenderParams Дополнительные необязательные параметры для отрисовки текста.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:DrawText ``

## `` SlateIMBlueprintFunctionLibrary:DrawTextRenderInfo ``

Поставить в очередь отрисовку текста на холст.

Альтернативный метод, позволяющий использовать FFontRenderInfo.

@param RenderFont Шрифт, используемый для отрисовки текста.
@param RenderText Строка для отрисовки.
@param CanvasPosition Положение текста на холсте в пикселях.
@param Scale Масштаб текста на холсте.
@param RenderInfo Дополнительные необязательные параметры для отрисовки текста.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:DrawTextRenderInfo ``

## `` SlateIMBlueprintFunctionLibrary:DrawTexture ``

Поставить в очередь отрисовку текстуры на холсте.

@param RenderTexture Текстура для отрисовки.
@param CanvasPosition Положение текстуры на холсте, в пикселях.
@param CanvasSize Размер текстуры на холсте, в пикселях.
@param RenderParams Дополнительные необязательные параметры для отрисовки плитки.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:DrawTexture ``

## `` SlateIMBlueprintFunctionLibrary:DrawWrappedText ``

Поставить в очередь отрисовку текста с переносом на холст.

Использует FFontRenderInfo для текстовых эффектов.

Размер текста и перенос строк вычисляются автоматически на основе положения текста и @see SetCanvasClip.
Положение обрезки по умолчанию — весь холст. Не сбрасывается между вызовами в очереди.

@param RenderFont Шрифт, используемый для отрисовки текста.
@param RenderText Отрисовываемый текст.
@param CanvasPosition Положение текста на холсте в пикселях.
@param bCenterTextX Если true, текст центрируется по заданной позиции отрисовки на оси X.
@param bCenterTextY Если true, текст центрируется по заданной позиции отрисовки на оси Y.
@param Scale Масштаб текста на холсте.
@param RenderInfo Дополнительные необязательные параметры для отрисовки текста.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:DrawWrappedText ``

## `` SlateIMBlueprintFunctionLibrary:EditableText ``

Создать поле ввода текста

@param InOutText Текст, который находится в поле ввода. Может иметь значение по умолчанию
@param Params Дополнительные параметры для создания этого виджета

@return Изменил ли пользователь или зафиксировал текст в этом кадре

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:EditableText ``

## `` SlateIMBlueprintFunctionLibrary:EndCanvas ``

Завершает отрисовку текущего холста и выполняет все команды из очереди.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:EndCanvas ``

## `` SlateIMBlueprintFunctionLibrary:EndGraph ``

Вызывать по завершении вызова функций построения графиков для виджета

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:EndGraph ``

## `` SlateIMBlueprintFunctionLibrary:EndMenuBar ``

Завершить строку меню.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:EndMenuBar ``

## `` SlateIMBlueprintFunctionLibrary:EndMenuBarEntry ``

Завершает запись в строке меню

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:EndMenuBarEntry ``

## `` SlateIMBlueprintFunctionLibrary:EndRoot ``

Завершает любой тип корневого элемента; должен вызываться всегда независимо от результата функции Begin

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:EndRoot ``

## `` SlateIMBlueprintFunctionLibrary:EndTab ``

Завершает работу текущей вкладки. Необходимо вызвать это, даже если BeginTab возвращает значение false.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:EndTab ``

## `` SlateIMBlueprintFunctionLibrary:EndTabGroup ``

Завершает текущую группу вкладок

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:EndTabGroup ``

## `` SlateIMBlueprintFunctionLibrary:EndTabSplitter ``

Завершает текущий разделитель вкладок

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:EndTabSplitter ``

## `` SlateIMBlueprintFunctionLibrary:EndTabStack ``

Завершает текущий стек вкладок

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:EndTabStack ``

## `` SlateIMBlueprintFunctionLibrary:EndTable ``

Завершить текущий контейнер таблицы.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:EndTable ``

## `` SlateIMBlueprintFunctionLibrary:EndTableBody ``

Завершает тело таблицы.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:EndTableBody ``

## `` SlateIMBlueprintFunctionLibrary:EndTableHeader ``

Завершает заголовок таблицы.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:EndTableHeader ``

## `` SlateIMBlueprintFunctionLibrary:EndTableRowChildren ``

Прекратить добавление дочернего содержимого в родительскую строку. Это должно вызываться независимо от результата BeginTableRowChildren()

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:EndTableRowChildren ``

## `` SlateIMBlueprintFunctionLibrary:Fill ``

Задаёт следующую ячейку для заполнения оставшегося пространства в её контейнере

@note Заполненное пространство равномерно распределяется между всеми другими ячейками, для которых задано заполнение одного и того же контейнера

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:Fill ``

## `` SlateIMBlueprintFunctionLibrary:FixedTableColumnWidth ``

Установить для столбца фиксированную ширину, размер которой пользователь не может изменять. Вызвать это перед вызовом AddTableColumn().

@param Width Фиксированная ширина столбца

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:FixedTableColumnWidth ``

## `` SlateIMBlueprintFunctionLibrary:GetKeyAnalogValue ``

Получить аналоговое значение для клавиши

Учитываются только события ввода, доходящие до корня SlateIM. События ввода, обрабатываемые дочерними виджетами, не учитываются.

@param InKey Ключ для запроса состояния
@return Возвращает последнее аналоговое значение, полученное корневым элементом SlateIM для указанного ключа

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:GetKeyAnalogValue ``

## `` SlateIMBlueprintFunctionLibrary:GraphLinePoints ``

Добавить график линий для двумерных векторов в виджет графика

@param Points Точки X,Y для построения на графике
@param Params Дополнительные параметры, используемые для отрисовки линии

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:GraphLinePoints ``

## `` SlateIMBlueprintFunctionLibrary:GraphLineValues ``

Добавить график линий значений в виджет графика.
Индекс значения используется как значение X при построении графика, график будет масштабироваться по горизонтали, чтобы вместить все значения в массиве.

@param Values Значения Y для построения на графе
@param Params Дополнительные параметры, используемые для отрисовки линии

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:GraphLineValues ``

## `` SlateIMBlueprintFunctionLibrary:HAlign ``

Задаёт выравнивание по горизонтали для следующего виджета

@param NextAlignment Выравнивание, применяемое к следующему виджету.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:HAlign ``

## `` SlateIMBlueprintFunctionLibrary:Image ``

Отобразить текстуру

@param ImageTexture Текстура для отображения
@param Params Дополнительные параметры для отображения этой текстуры

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:Image ``

## `` SlateIMBlueprintFunctionLibrary:ImageBlock ``

Отобразить цветной прямоугольник

@param Params Дополнительные параметры для отображения этого изображения (включая цвет)

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:ImageBlock ``

## `` SlateIMBlueprintFunctionLibrary:ImageMaterial ``

Отобразить материал

@param ImageMaterial Отображаемый материал
@param BrushSize Размер для создания внутренней кисти
@param Params Дополнительные параметры для отображения этого изображения

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:ImageMaterial ``

## `` SlateIMBlueprintFunctionLibrary:ImageName ``

Отобразить кисть стиля Slate

@param ImageStyleName Имя кисти из FAppStyle, которую нужно отобразить
@param Params Дополнительные параметры для отображения этого изображения

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:ImageName ``

## `` SlateIMBlueprintFunctionLibrary:ImageTexture ``

Отобразить текстуру динамической текстуры

@param ImageRenderTarget Динамическая текстура для отображения
@param Params Дополнительные параметры для отображения этого изображения

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:ImageTexture ``

## `` SlateIMBlueprintFunctionLibrary:InitialTableColumnWidth ``

Задать столбцу начальную ширину, которую затем пользователи смогут изменить. Вызвать это перед вызовом AddTableColumn().

@param Width Начальная ширина столбца

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:InitialTableColumnWidth ``

## `` SlateIMBlueprintFunctionLibrary:Invalidate ``

Делает текущий холст недействительным, принудительно вызывая перерисовку, если его UpdateType имеет значение Invalidation.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:Invalidate ``

## `` SlateIMBlueprintFunctionLibrary:IsFocused ``

Проверить, находится ли предыдущий виджет в фокусе

@param Depth Насколько глубоко проверять фокус. По умолчанию включает дочерние виджеты.
@return true, если предыдущий виджет находится в фокусе (для указанной глубины), в противном случае false

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:IsFocused ``

## `` SlateIMBlueprintFunctionLibrary:IsHovered ``

Проверить, наведён ли курсор на последний виджет

@return true, если курсор наведён на последний отрисованный виджет, иначе false

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:IsHovered ``

## `` SlateIMBlueprintFunctionLibrary:IsKeyHeld ``

Проверить, удерживается ли клавиша в этом кадре.

Учитывает только события ввода, которые доходят до корня SlateIM. События ввода, обрабатываемые дочерними виджетами, не учитываются.

@param InKey Ключ для запроса состояния
@return true, если клавиша была нажата или удерживалась в этом кадре

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:IsKeyHeld ``

## `` SlateIMBlueprintFunctionLibrary:IsKeyPressed ``

Проверить, была ли нажата клавиша в этом кадре.

Учитывает только события ввода, которые доходят до корня SlateIM. События ввода, обрабатываемые дочерними виджетами, не учитываются.

@param InKey Ключ для запроса состояния
@return true, если клавиша была только что нажата в этом кадре

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:IsKeyPressed ``

## `` SlateIMBlueprintFunctionLibrary:IsKeyReleased ``

Проверить, была ли отпущена клавиша в этом кадре.

Учитывает только события ввода, которые доходят до корня SlateIM. События ввода, обрабатываемые дочерними виджетами, не учитываются.

@param InKey Ключ для запроса состояния
@return true, если клавиша была только что отпущена в этом кадре

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:IsKeyReleased ``

## `` SlateIMBlueprintFunctionLibrary:MaxHeight ``

Задать максимальную высоту, которую может иметь следующий слот.

@param InMaxHeight InMaxHeight Максимальная высота следующего слота

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:MaxHeight ``

## `` SlateIMBlueprintFunctionLibrary:MaxWidth ``

Задать максимальную ширину, которую может иметь следующий слот.

@param InMaxWidth Максимальная ширина следующего слота

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:MaxWidth ``

## `` SlateIMBlueprintFunctionLibrary:Maximize ``

Установить выравнивание Fill и отключить автоподбор размера.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:Maximize ``

## `` SlateIMBlueprintFunctionLibrary:MinHeight ``

Задать минимальную высоту для следующего слота.

@param InMinHeight Минимальная высота для следующего слота

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:MinHeight ``

## `` SlateIMBlueprintFunctionLibrary:MinWidth ``

Задать минимальную ширину для следующего слота.

@param InMinWidth Минимальная ширина для следующего слота

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:MinWidth ``

## `` SlateIMBlueprintFunctionLibrary:ModalDialog ``

Открывает модальное диалоговое окно указанного типа. Эта функция не вернёт результат, пока пользователь не закроет модальное диалоговое окно

@param MessageType Тип вариантов ответа, доступных пользователю в диалоговом окне
@param DialogText Сообщение для пользователя
@param Params Дополнительные параметры, используемые для создания этого диалогового окна

@return Вариант, выбранный пользователем.

@note Обновления SlateIM отключены, пока открыто модальное окно SlateIM
@see CanUpdateSlateIM()

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:ModalDialog ``

## `` SlateIMBlueprintFunctionLibrary:NextTableCell ``

Запустить содержимое для следующей ячейки таблицы. Столбец и строка отслеживаются внутренне с учётом количества столбцов.

@param bOutRowSelected Если задано, вернёт значение true, если строка, к которой относится эта ячейка, выбрана.

@return Определяет видимость содержимого этой ячейки таблицы. Если false, содержимое можно пропустить для экономии циклов.

@note Для этого вызова нет соответствующей функции "End". Эта функция поддерживает различные функции ячеек (задание отступов, выравнивание по горизонтали, выравнивание по вертикали, мин./макс. ширина/высота и т. д.).

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:NextTableCell ``

## `` SlateIMBlueprintFunctionLibrary:NextTableColumn ``

Переходит к следующему столбцу. Позволяет подстраивать представление содержимого столбца.

@param ColumnID Имя, используемое в качестве идентификатора столбца

@note Столбцы таблицы поддерживают задание подсказок, выравнивание по горизонтали и вертикали. О настройках размеров читайте в описании функций FixedTableColumnWidth() и InitialTableColumnWidth().

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:NextTableColumn ``

## `` SlateIMBlueprintFunctionLibrary:Padding ``

Задаёт отступ для следующего виджета

@param NextPadding Отступ для применения к следующему виджету

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:Padding ``

## `` SlateIMBlueprintFunctionLibrary:ProgressBar ``

Отобразить шкалу хода выполнения

@param Percent Значение шкалы хода выполнения (от 0,0 до 1,0)
@param Params Дополнительные параметры для построения шкалы хода выполнения

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:ProgressBar ``

## `` SlateIMBlueprintFunctionLibrary:SelectionList ``

Показать список параметров текста

@param ListItems Список параметров для пользователя
@param InOutSelectedItemIndex Индекс выбранного в данный момент параметра
@param Params Дополнительные параметры, используемые для создания этого списка выбираемых элементов

@return Изменил пользователь выбранный параметр в этом кадре или нет

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:SelectionList ``

## `` SlateIMBlueprintFunctionLibrary:SetClip ``

Задаёт положение нижнего правого угла области обрезки холста

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:SetClip ``

## `` SlateIMBlueprintFunctionLibrary:SetLinearDrawColor ``

Задаёт цвет отрисовки холста.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:SetLinearDrawColor ``

## `` SlateIMBlueprintFunctionLibrary:SetToolTip ``

Задаёт подсказку, которая будет использоваться для следующего создаваемого виджета. Сбрасывается после использования подсказки

@param NextToolTip Отображаемая подсказка

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:SetToolTip ``

## `` SlateIMBlueprintFunctionLibrary:Slider ``

Отобразить ползунок со значением с плавающей запятой

@param InOutValue Текущее значение ползунка. Может предоставить значение по умолчанию.
@param Params Дополнительные параметры для создания этого ползунка

@return Определяет, изменил пользователь значение ползунка в этом кадре или нет

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:Slider ``

## `` SlateIMBlueprintFunctionLibrary:Spacer ``

Создать блок пустого пространства

@param Size Размер создаваемого пробела

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:Spacer ``

## `` SlateIMBlueprintFunctionLibrary:SpinBoxDouble ``

Отобразить счётчик на основе значения двойной точности

@param InOutValue Текущее значение счётчика. Может предоставить значение по умолчанию.
@param Params Дополнительные параметры для создания этого счётчика

@return Статус изменения или фиксации значения счётчика пользователем в этом кадре

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:SpinBoxDouble ``

## `` SlateIMBlueprintFunctionLibrary:SpinBoxFloat ``

Отобразить счётчик на основе значения с плавающей запятой

@param InOutValue Текущее значение счётчика. Может предоставить значение по умолчанию.
@param Params Дополнительные параметры для создания этого счётчика

@return Статус изменения или фиксации значения счётчика пользователем в этом кадре

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:SpinBoxFloat ``

## `` SlateIMBlueprintFunctionLibrary:SpinBoxInt32 ``

Отобразить счётчик на основе int32

@param InOutValue Текущее значение счётчика. Может предоставить значение по умолчанию.
@param Params Дополнительные параметры для создания этого счётчика

@return Статус изменения или фиксации значения счётчика пользователем в этом кадре

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:SpinBoxInt32 ``

## `` SlateIMBlueprintFunctionLibrary:TabSplitterSizeCoefficient ``

Присваивает коэффициент размера для следующего дочернего элемента разделителя вкладок

@param SizeCoefficient Значение веса, которое присваивается следующему дочернему элементу родительского разделителя вкладок

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:TabSplitterSizeCoefficient ``

## `` SlateIMBlueprintFunctionLibrary:Text ``

Отобразить строку текста

@param InText Строка текста для отображения
@param Params Дополнительные параметры для создания текста.

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:Text ``

## `` SlateIMBlueprintFunctionLibrary:VAlign ``

Задаёт выравнивание по вертикали для следующего виджета

@param NextAlignment Выравнивание, применяемое к следующему виджету

`` /Script/SlateIMBlueprint.SlateIMBlueprintFunctionLibrary:VAlign ``

