# SlateInspectorToolset

[Все модули](README.md)

## `` SlateInspectorToolset:Click ``

Нажмите на виджет Slate, определённый по его ссылке.
@param Ref         Ссылка на виджет Slate.
@param Button      "left", "right" или "middle".
@param DoubleClick True для двойного щелчка.
@param Modifiers   Клавиши-модификаторы, удерживаемые во время нажатия.

`` /Script/SlateInspectorToolset.SlateInspectorToolset:Click ``

## `` SlateInspectorToolset:Drag ``

Перетащить из одного виджета Slate в другой (нажатие кнопки мыши, перемещение, отпускание кнопки мыши).
@param StartRef   Ссылка на виджет Slate для источника перетаскивания.
@param EndRef     Ссылка на виджет Slate для цели размещения.
@param Modifiers  Клавиши-модификаторы, удерживаемые во время перетаскивания.

`` /Script/SlateInspectorToolset.SlateInspectorToolset:Drag ``

## `` SlateInspectorToolset:FillForm ``

Заполнить несколько полей формы Slate одновременно.
@param Fields  Массив {Ref, Value, FieldType}, где FieldType —
              "textbox", "checkbox" или "combobox".

`` /Script/SlateInspectorToolset.SlateInspectorToolset:FillForm ``

## `` SlateInspectorToolset:Hover ``

Навести курсор на виджет Slate, чтобы вызвать состояние наведения или всплывающую подсказку.
@param Ref Ссылка на виджет Slate.

`` /Script/SlateInspectorToolset.SlateInspectorToolset:Hover ``

## `` SlateInspectorToolset:ListObservers ``

Выводит список всех активных наблюдателей в виде массива JSON для отладки.
Каждая запись включает идентификатор наблюдателя, информацию о том, является ли он корневым наблюдателем,
ссылку на корневой виджет (если есть), максимальную глубину и размер кэшированного снимка.

`` /Script/SlateInspectorToolset.SlateInspectorToolset:ListObservers ``

## `` SlateInspectorToolset:Observe ``

Зарегистрировать наблюдателя в поддереве виджета, чтобы его ссылки непрерывно
обновлялись (тик ~100 мс).  Вызвать это в окне или на панели,
с которыми вы собираетесь работать. Благодаря этому новым виджетам, появляющимся в этом поддереве,
ссылки будут назначаются автоматически.  Отменить наблюдение по завершении.
Поверхностный корневой наблюдатель (глубина 0) уже охватывает окна верхнего уровня.
@param Ref       Ссылка на корневой виджет для наблюдения. Пусто = все видимые окна.
@param MaxDepth  Максимальная глубина отхода от корня.

`` /Script/SlateInspectorToolset.SlateInspectorToolset:Observe ``

## `` SlateInspectorToolset:PressKey ``

Нажать и отпустить клавишу клавиатуры на виджете монтажного кадра, находящемся в фокусе.
Поддерживает префиксы модификаторов: "Ctrl+C", "Shift+1".
@param Key  Название клавиши с необязательными модификаторами, например, "Enter", "Ctrl+A", "Shift+Tab".

`` /Script/SlateInspectorToolset.SlateInspectorToolset:PressKey ``

## `` SlateInspectorToolset:Screenshot ``

Сделать снимок экрана виджета монтажного кадра или активного окна редактора. Предпочитается вместо
SceneTools.take_screenshot для пользовательского интерфейса редактора; использовать инструменты сцены только для окна трёхмерного просмотра.
@param Ref Ссылка на виджет монтажного кадра. Пусто = активное окно.

`` /Script/SlateInspectorToolset.SlateInspectorToolset:Screenshot ``

## `` SlateInspectorToolset:SelectOption ``

Выбрать параметр в поле со списком "Монтажный кадр" по его текстовой метке.
Открывает выпадающее меню, находит соответствующий текст и нажимает на него.
@param Ref    Ссылка на комбинированный список "Монтажный кадр".
@param Value  Точный текст параметра для выбора.

`` /Script/SlateInspectorToolset.SlateInspectorToolset:SelectOption ``

## `` SlateInspectorToolset:Snapshot ``

Захватить снимок состояния доступности пользовательского интерфейса монтажного кадра.  Использовать для чтения текущего
дерева виджетов и поиска ссылок на инструменты действия (щелчок, ввод, наведение курсора и т. д.).
Наблюдатель неглубокого корня (глубина 0) автоматически охватывает окна верхнего уровня.
Перед взаимодействием с конкретным окном или панелью вызовите
для него функцию Observe() для глубокого покрытия, а затем создайте снимок состояния этого поддерева, чтобы просмотреть его содержимое.
Ссылки, обнаруженные предыдущим снимком состояния, остаются пригодными для использования. НЕТ НЕОБХОДИМОСТИ
снова вызывать снимок состояния перед каждым действием.
@param Ref Ссылка на корень поддерева. Пусто = все окна.
@param MaxDepth                 Максимальная глубина (по умолчанию — 30).
@param bIncludeSourceLocations Включить теги [src=File:Line], показывающие, где каждый виджет был создан в C++.

`` /Script/SlateInspectorToolset.SlateInspectorToolset:Snapshot ``

## `` SlateInspectorToolset:Type ``

Ввести текст в виджет текстового ввода монтажного кадра. Сначала устанавливает фокус на виджете,
а затем отправляет по одному событию нажатия клавиши на каждый символ.
@param Ref    Ссылка на текстовое поле монтажного кадра.
@param Text   Вводимый текст.
@param Submit Нажать Enter после ввода текста.

`` /Script/SlateInspectorToolset.SlateInspectorToolset:Type ``

## `` SlateInspectorToolset:Unobserve ``

Удалить наблюдатель по его идентификатору.
@param Identifier  Идентификатор, возвращаемый от Observe().

`` /Script/SlateInspectorToolset.SlateInspectorToolset:Unobserve ``

## `` SlateInspectorToolset:WaitFor ``

Проверить, присутствует или отсутствует текст в дереве виджетов монтажного кадра.
Без блокировки: выполняет проверку один раз и сразу возвращает результат. Опрос для ожидания.
@param Text       Текст, который должен присутствовать (пусто = пропустить).
@param TextGone   Текст, который должен отсутствовать (пусто = пропустить).

`` /Script/SlateInspectorToolset.SlateInspectorToolset:WaitFor ``

## `` SlateInspectorToolset:Windows ``

Перечисление, выбор или закрытие окон редактора монтажного кадра верхнего уровня.
@param Action  При перечислении возвращает массив JSON, при выборе выводит на передний план, а при закрытии уничтожает.
@param Index   Индекс окна для выбора/закрытия.

`` /Script/SlateInspectorToolset.SlateInspectorToolset:Windows ``

