# UMGToolSet

[Все модули](README.md)

## `` UMGToolSet:AddUIComponent ``

Добавляет UI-компонент заданного класса в именованный виджет.
@param WidgetBlueprint Схема виджета, которую нужно изменить.
@param WidgetName Имя экземпляра виджета, к которому нужно добавить компонент.
@param ComponentClass Добавляемый подкласс UIComponent.
@return Сведения о виджете, к которому был добавлен компонент, включая заполненный массив UIComponents. В случае ошибки возвращает пустые сведения.

`` /Script/UMGToolSet.UMGToolSet:AddUIComponent ``

## `` UMGToolSet:AddWidget ``

Добавляет виджет в дерево в указанную позицию. Возвращает полные сведения о виджете, включая указатель Slot.
Если ParentWidget имеет значение null и корневого элемента нет, новый виджет становится корнем дерева.
Используйте ObjectTools.list_properties для возвращённых Widget и Slot, чтобы получить названия свойств перед вызовом set_properties.
@param WidgetBlueprint Схема виджета, которую нужно изменить.
@param WidgetClass Класс виджета, экземпляр которого нужно создать.
@param WidgetDisplayName Отображаемое имя нового экземпляра виджета.
@param ParentWidget Виджет панели, в который нужно добавить элемент. Передайте null, чтобы добавить в корень или сделать этот виджет корневым, если дерево пустое.
@param ChildIndex Позиция в списке дочерних элементов родителя (0 = первый дочерний элемент). -1 (по умолчанию) добавляет в конец.

`` /Script/UMGToolSet.UMGToolSet:AddWidget ``

## `` UMGToolSet:BindToEventProperty ``

Добавляет узел графа обработчика события Blueprint, привязанный к событию многоадресного делегата виджета.

Типичные события: UButton::OnClicked / OnPressed / OnReleased / OnHovered / OnUnhovered,
UCheckBox::OnCheckStateChanged, USlider::OnValueChanged. Соответствующий делегат
UPROPERTY должен существовать в PropertyClass или в его родительском классе.

Предварительные условия:
  - PropertyName должно существовать в схеме.
  - PropertyClass должен быть классом виджета или родительским классом, который объявляет делегат.

@param WidgetBlueprint Схема виджета, которой будет принадлежать обработчик события.
@param EventName Имя многоадресного делегата UPROPERTY в PropertyClass, например "OnClicked".
@param PropertyName Имя переменной схемы, которой принадлежит событие.
@param PropertyClass Класс, объявляющий делегат, обычно класс виджета, например UButton::StaticClass()).

`` /Script/UMGToolSet.UMGToolSet:BindToEventProperty ``

## `` UMGToolSet:CompileWidgetBlueprint ``

Компилирует схему создания виджетов. Возвращает false со сведениями об ошибке, если компиляция не удалась.
Ошибки включают отсутствующие привязки BindWidget, несоответствия типов и ошибки графа.
Вызывайте после настройки всех виджетов и свойств. Сохраняйте отдельно через AssetTools.save_asset.
@param WidgetBlueprint Схема создания виджетов, которую нужно скомпилировать.

`` /Script/UMGToolSet.UMGToolSet:CompileWidgetBlueprint ``

## `` UMGToolSet:CreateWidgetBlueprint ``

Создаёт новый ресурс схемы создания виджетов. Возвращает схему или nullptr в случае ошибки.
@param FolderPath Путь к папке Content, например "/Game/UI/Widgets".
@param AssetName Имя нового ресурса схемы.
@param ParentClass Родительский класс UUserWidget. Получите его из GetWidgets Info.ParentClass в исходной схеме.

`` /Script/UMGToolSet.UMGToolSet:CreateWidgetBlueprint ``

## `` UMGToolSet:GetNamedSlots ``

Возвращает привязки именованных слотов (отдельно от иерархии дерева).
@param WidgetBlueprint Схема виджета, к которой выполняется запрос.

`` /Script/UMGToolSet.UMGToolSet:GetNamedSlots ``

## `` UMGToolSet:GetWidgetClassInfo ``

Возвращает категорию, описание и сведения о том, является ли класс панелью, для одного класса виджета.
Те же данные для каждой записи, что и в ListWidgetClasses, но позволяет вызывающему коду запрашивать уже имеющийся класс
без сканирования каждого UClass. Возвращает пустую запись, если WidgetClass имеет значение null.
Можно использовать, чтобы получить дополнительные сведения о классе из Description и Category.
@param WidgetClass Класс виджета для проверки.

`` /Script/UMGToolSet.UMGToolSet:GetWidgetClassInfo ``

## `` UMGToolSet:GetWidgetDescription ``

Полный дамп свойств каждого виджета в дереве.
Каждая строка: [N] Type Name Prop:Value ... slot:(SlotProp:Value ...)
N — индекс с нуля в result.Widgets; используйте result.Widgets[N], чтобы получить ссылку на виджет без разбора текста.

Тот же формат отступов, что и у GetTaggedWidgetDescription; более подробные сведения по каждому виджету.

@param WidgetBlueprint Ресурс WBP.
@param StartWidget nullptr = всё дерево от корня..
@param MaxDepth -1 = без ограничения; 0 = только StartWidget; N = N уровней.

`` /Script/UMGToolSet.UMGToolSet:GetWidgetDescription ``

## `` UMGToolSet:GetWidgetTreeDepth ``

Возвращает максимальную глубину дерева виджетов. Глубина: корень без дочерних элементов = 0; корень + дочерние элементы = 1 и т. д.

@return Глубина как int32; -1 в случае ошибки.

`` /Script/UMGToolSet.UMGToolSet:GetWidgetTreeDepth ``

## `` UMGToolSet:GetWidgets ``

Возвращает сведения о схеме и все виджеты в порядке обхода в глубину.
Дочерние элементы внутри каждого родителя идут в порядке ячеек панели — это порядок иерархии, отображаемый в дизайнере.
Info содержит ParentClass (передайте в CreateWidgetBlueprint) и RootWidgetClass.
Используйте ObjectTools.list_properties для каждого возвращённого Widget и Slot, чтобы получить названия свойств перед вызовом set_properties.
@param WidgetBlueprint Ресурс схемы виджета (например, "/Game/UI/WBP_MyWidget"), без суффикса "_C".

`` /Script/UMGToolSet.UMGToolSet:GetWidgets ``

## `` UMGToolSet:ListWidgetBlueprints ``

Перечисляет схемы виджетов в папке Content.
@param FolderPath Папка Content для поиска, например "/Game/UI". Поиск выполняется рекурсивно.

`` /Script/UMGToolSet.UMGToolSet:ListWidgetBlueprints ``

## `` UMGToolSet:ListWidgetClasses ``

Перечисляет доступные классы виджетов с возможной фильтрацией по подстроке в имени.
@param Filter Подстрока для сопоставления с именами классов. Передайте пустую строку, чтобы вернуть все классы.

`` /Script/UMGToolSet.UMGToolSet:ListWidgetClasses ``

## `` UMGToolSet:MoveUIComponent ``

Перемещает UI-компонент до или после другого компонента на том же виджете.
@param WidgetBlueprint Схема виджета, которую нужно изменить.
@param WidgetName Имя экземпляра виджета, компонент которого нужно переместить.
@param ComponentClassToMove Подкласс UIComponent, порядок которого нужно изменить.
@param RelativeToComponentClass Подкласс UIComponent, относительно которого нужно выполнить перемещение.
@param bMoveAfter True — разместить после RelativeToComponentClass, false — разместить перед ним.
@return True, если компонент был перемещён, false, если какой-либо из компонентов не найден.

`` /Script/UMGToolSet.UMGToolSet:MoveUIComponent ``

## `` UMGToolSet:MoveWidget ``

Перемещает виджет в новую родительскую панель в указанную позицию. Возвращает обновлённые сведения о виджете с новым Slot.
@param WidgetBlueprint Схема виджета, которую нужно изменить.
@param Widget Виджет, который нужно переместить.
@param NewParent Целевой виджет панели.
@param ChildIndex Позиция в списке дочерних элементов нового родителя (0 = первый дочерний элемент). -1 (по умолчанию) добавляет в конец.

`` /Script/UMGToolSet.UMGToolSet:MoveWidget ``

## `` UMGToolSet:RemoveUIComponent ``

Удаляет UI-компонент заданного класса из именованного виджета.
@param WidgetBlueprint Схема виджета, которую нужно изменить.
@param WidgetName Имя экземпляра виджета, из которого нужно удалить компонент.
@param ComponentClass Удаляемый подкласс UIComponent.
@return True, если компонент был удалён, false, если он не найден.

`` /Script/UMGToolSet.UMGToolSet:RemoveUIComponent ``

## `` UMGToolSet:RemoveWidget ``

Удаляет виджет и его дочерние элементы из дерева.
@param WidgetBlueprint Схема виджета, которую нужно изменить.
@param Widget Виджет, который нужно удалить (вместе с дочерними элементами).

`` /Script/UMGToolSet.UMGToolSet:RemoveWidget ``

## `` UMGToolSet:RenameWidget ``

Переименовывает виджет. Возвращает обновлённые сведения о виджете или пустой результат в случае ошибки.
@param WidgetBlueprint Схема виджета, которую нужно изменить.
@param Widget Виджет, который нужно переименовать.
@param NewDisplayName Новое отображаемое имя.

`` /Script/UMGToolSet.UMGToolSet:RenameWidget ``

## `` UMGToolSet:ReplaceWidgetWithChild ``

Заменяет виджет панели его первым дочерним элементом, удаляя панель из дерева.
Заменяемый виджет должен быть UPanelWidget только с одним дочерним элементом.

@param WidgetBlueprint Схема создания виджетов, содержащая виджет панели.
@param WidgetToReplace    Виджет панели, который нужно заменить его первым дочерним элементом.
@return true в случае успеха, false, если проверка не пройдена.

`` /Script/UMGToolSet.UMGToolSet:ReplaceWidgetWithChild ``

## `` UMGToolSet:ReplaceWidgetWithNamedSlot ``

Заменяет хост-виджет содержимым одной из его именованных ячеек. Хост должен реализовывать
INamedSlotInterface (например, UUserWidget, предоставляющий именованные ячейки). Виджет содержимого ячейки
перемещается выше, чтобы занять место хоста в дереве.

@param WidgetBlueprint Схема виджета, содержащая хост-виджет.
@param WidgetToReplace Заменяемый хост-виджет.
@param NamedSlot Ячейка, содержимое которой заменяет WidgetToReplace.
@return true в случае успеха, false, если проверка не пройдена.

`` /Script/UMGToolSet.UMGToolSet:ReplaceWidgetWithNamedSlot ``

## `` UMGToolSet:ReplaceWidgetWithTemplate ``

Заменяет экземпляр виджета в дереве виджетов схемы новым экземпляром, созданным из
другого класса шаблонного виджета. Сохраняет ссылки на элементы, которые есть в обоих классах
и имеют совместимый тип/сигнатуру: привязки, ссылки на переменные графа схемы, привязки анимации
и привязки делегатов. Элементы без совместимого аналога в новом классе
перечисляются в возвращаемом отчёте; ссылки на такие элементы во внешней схеме
станут изолированными узлами графа / висячими привязками.

@param WidgetBlueprint Схема виджета, содержащая заменяемый виджет.
@param WidgetToReplace Экземпляр виджета для замены (должен находиться в дереве WidgetBlueprint).
@param TemplateClass Класс виджета, из которого нужно создать замену.
@return Отчёт, где флаг bSuccess указывает, была ли выполнена замена; MissingReferencesWarning
 описывает предупреждения, требующие действий, а массивы Unmatched* перечисляют элементы, у которых нет
 совместимого аналога в новом классе (при этом подмножества Referenced — это те элементы,
 которые схема фактически использует сейчас).

`` /Script/UMGToolSet.UMGToolSet:ReplaceWidgetWithTemplate ``

## `` UMGToolSet:SetNamedSlotContent ``

Задаёт содержимое именованной ячейки. Возвращает полные сведения о виджете, включая указатель Slot.
@param WidgetBlueprint Схема виджета, которую нужно изменить.
@param HostWidget Виджет, которому принадлежит именованный слот, или null для обращения к корню WidgetTree.
@param SlotName Название заполняемого слота (например, "content", "header").
@param WidgetClass Класс виджета, который нужно поместить в ячейку.
@param WidgetName Имя нового экземпляра виджета.

`` /Script/UMGToolSet.UMGToolSet:SetNamedSlotContent ``

## `` UMGToolSet:ToggleWidgetAsVariable ``

Задаёт флаг bIsVariable.
@param WidgetBlueprint Схема виджета, которую нужно изменить.
@param Widget Виджет, который нужно обновить.
@param bIsVariable True — показать как переменную схемы, false — скрыть.

`` /Script/UMGToolSet.UMGToolSet:ToggleWidgetAsVariable ``

## `` UMGToolSet:WrapWidgets ``

Оборачивает один или несколько виджетов в новый виджет панели указанного класса.
Оборачиваются только самые верхние виджеты в выбранном наборе — дочерние элементы других выбранных виджетов
пропускаются, поскольку их родитель будет обёрнут. Возвращает сведения для каждой вновь созданной обёртки.

Используйте ObjectTools.list_properties для каждого возвращённого Widget и Slot, чтобы узнать названия свойств
перед вызовом set_properties (отступы, выравнивание, привязки и т. д. зависят от класса панели).

@param WidgetBlueprint Схема виджета, которую нужно изменить.
@param Widgets Виджеты, которые нужно обернуть. Все они должны находиться в дереве WidgetBlueprint.
@param WrapperClass Класс виджета панели для обёртывания (должен быть подклассом UPanelWidget).

`` /Script/UMGToolSet.UMGToolSet:WrapWidgets ``

