# Блоки GML Visual

[На главную](../README.md)

Заголовки, значения по умолчанию и ограничения ввода взяты из библиотеки действий установленной IDE. В колонке «Переменная» указано требование редактора ввести доступную для присваивания переменную. Флажок относительного режима позволяет применить действие относительно текущего значения там, где это предусмотрено блоком.

## Common

### Назначить переменную

`YoYo Games.Common.Variable`

Назначить значение переменной.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Имя | var | variable | true | false | YoYo Games.DnD_ExpressionInput |
| Значение | expr | 0 | false | true | YoYo Games.DnD_ExpressionInput |

### Объявить врем.

`YoYo Games.Common.Temp_Variable`

Объявить временную переменную.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Имя | var | temp | true | false | YoYo Games.DnD_ExpressionInput |
| Значение | value |  | false | false | YoYo Games.DnD_ExpressionInput |

### Установление глобальной переменной

`YoYo Games.Common.Set_Global`

Установить глобальную переменную.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Имя | var | variable | true | false | YoYo Games.DnD_ExpressionInput |
| Значение | value | 0 | false | true | YoYo Games.DnD_ExpressionInput |

### Получение глобальной переменной

`YoYo Games.Common.Get_Global`

Получить глобальную переменную.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Имя | var | variable | true | false | YoYo Games.DnD_ExpressionInput |
| Цель | output | temp | true | false | YoYo Games.DnD_ExpressionInput |

### Если переменная

`YoYo Games.Common.If_Variable`

Проверьте, удовлетворяет ли переменная условию.

### Если выражение

`YoYo Games.Common.If_Expression`

Проверьте, является выражение верным или неверным.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Выражение | expr | variable | false | false | YoYo Games.DnD_ExpressionInput |
| Нет | not | false | — | false | YoYo Games.DnD_BooleanInput |

### Если не определено

`YoYo Games.Common.If_Undefined`

Проверьте, определена или не определена переменная.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Переменная | var | variable | false | false | YoYo Games.DnD_ExpressionInput |
| Нет | not | false | — | false | YoYo Games.DnD_BooleanInput |

### Прочее

`YoYo Games.Common.Else`

Прикрепите это к оператору if для выполнения кода, когда условие будет оценено как неверное.

### Код выполнения

`YoYo Games.Common.Execute_Code`

Выполнить фрагмент кода.

### Выполнить скрипт

`YoYo Games.Common.Execute_Script`

Выполнить ресурс скрипта.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Скрипт | script | — | — | false | YoYo Games.DnD_ResourceSelection |
| Аргумент | arg |  | false | false | YoYo Games.DnD_ExpressionInput |
| Цель | var |  | true | false | YoYo Games.DnD_ExpressionInput |

### Новая структура

`YoYo Games.Common.New`

Создать новую структуру с необязательными аргументами и назначить ее переменной.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Функция | function |  | false | false | YoYo Games.DnD_ExpressionInput |
| Аргумент | arg |  | false | false | YoYo Games.DnD_ExpressionInput |
| Цель | var |  | true | false | YoYo Games.DnD_ExpressionInput |

### Вызов функции

`YoYo Games.Common.Function_Call`

Вызывает любую функцию с опциональными аргументами и выводит возвращаемое значение этой функции.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Функция | function |  | false | false | YoYo Games.DnD_ExpressionInput |
| Аргумент | arg |  | false | false | YoYo Games.DnD_ExpressionInput |
| Цель | var |  | true | false | YoYo Games.DnD_ExpressionInput |

### Возврат

`YoYo Games.Common.Return`

Вернуть значение из функции.

### Применить к

`YoYo Games.Common.Apply_To`

Выполнить код в контексте конкретного объекта или экземпляра.

### Макрос

`YoYo Games.Common.Macro`

Определить глобальный макрос на стадии компиляции.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Макрос | macro | name | true | false | YoYo Games.DnD_ExpressionInput |
| Значение | value | 0 | false | false | YoYo Games.DnD_ExpressionInput |

### Выход

`YoYo Games.Common.Exit_Event`

Выйти из текущего события без выполнения оставшегося кода.

### Объявить новую функцию

`YoYo Games.Common.Function`

Объявить новую функцию

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Имя | funcName |  | true | false | YoYo Games.DnD_ExpressionInput |
| Аргумент | arg |  | false | false | YoYo Games.DnD_ArgumentInput |
| Конструктор | constructor | false | — | false | YoYo Games.DnD_BooleanInput |
| Статический | static | false | — | false | YoYo Games.DnD_BooleanInput |
| Временный | temp | false | — | false | YoYo Games.DnD_BooleanInput |

## Instances

### Создать экземпляр

`YoYo Games.Instances.Create_Instance`

Создает экземпляр объекта.

### Уничтожить экземпляр

`YoYo Games.Instances.Destroy_Instance`

Уничтожить экземпляр и удалить его из рума.

### Уничтожить на позиции

`YoYo Games.Instances.Destroy_At_Position`

Уничтожение всех экземпляров на позиции.

### Изменить экземпляр

`YoYo Games.Instances.Change_Instance`

Изменить экземпляр и присвоить ему принадлежность к другому объекту.

### Установка обратного отсчета аларма

`YoYo Games.Instances.Set_Alarm`

Установить значение обратного отсчета для аларм-события.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Аларм | alarm | 0 | false | false | YoYo Games.DnD_ExpressionInput |
| Обратный отсчет | steps | 30 | — | true | YoYo Games.DnD_NumericInput |

### Получение обратного отсчета аларма

`YoYo Games.Instances.Get_Alarm`

Получить значение обратного отсчета аларм-события.

### Получить число экземпляров

`YoYo Games.Instances.Instance_Get_Count`

Возвращает число активных экземпляров объекта.

### Вызвать событие пользователя

`YoYo Games.Instances.Call_User_Event`

Вызов события пользователя на экземпляре.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Событие | event | 0 | false | false | YoYo Games.DnD_ExpressionInput |

### Установить переменную экземпляра

`YoYo Games.Instances.Set_Instance_Var`

Установить значение переменной экземпляра.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Переменная | instvar | 0 | — | false | YoYo Games.DnD_MenuInput |
| Значение | value | 0 | false | true | YoYo Games.DnD_ExpressionInput |

### Получить переменную экземпляра

`YoYo Games.Instances.Get_Instance_Var`

Получить значение переменной экземпляра.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Переменная | instvar | 0 | — | false | YoYo Games.DnD_MenuInput |
| Цель | target | variable | true | false | YoYo Games.DnD_ExpressionInput |

### Установить спрайт

`YoYo Games.Instances.Set_Sprite`

Изменение спрайта экземпляра объекта.

### Установка вращения экземпляра

`YoYo Games.Instances.Sprite_Rotate`

Установить вращение экземпляра.

### Установка скорости анимации

`YoYo Games.Instances.Sprite_Animation_Speed`

Установить скорость анимации спрайта экземпляра.

### Установка масштабирования экземпляра

`YoYo Games.Instances.Sprite_Scale`

Установить горизонтальное и вертикальное масштабирование спрайта экземпляра.

### Установить альфа экземпляра

`YoYo Games.Instances.Sprite_Image_Alpha`

Установить прозрачность (0-1) спрайта экземпляра.

### Установка цвета экземпляра

`YoYo Games.Instances.Color_Sprite`

Установить цветовую гамму спрайта экземпляра.

### Если экземпляр существует

`YoYo Games.Instances.If_Instance_Exists`

Проверяет, существует ли экземпляр.

### Вызов родительского события

`YoYo Games.Instances.Inherit_Event`

Вызвать это событие на родительском объекте экземпляра.

## Sequences

### Создать последовательность

`YoYo Games.Sequences.Sequence_Create`

Создает экземпляр последовательности.

### Уничтожить последовательность

`YoYo Games.Sequences.Sequence_Destroy`

Уничтожает экземпляр последовательности и удаляет его из рума.

### Получить позицию последовательности

`YoYo Games.Sequences.Sequence_Get_Position`

Устанавливает значения переменных x и y на позицию последовательности.

### Установить позицию последовательности

`YoYo Games.Sequences.Sequence_Set_Position`

Устанавливает позицию последовательности.

### Воспроизвести последовательность

`YoYo Games.Sequences.Sequence_Play`

Проигрывает последовательность.

### Поставить последовательность на паузу

`YoYo Games.Sequences.Sequence_Pause`

Ставит последовательность на паузу.

### Если последовательность существует

`YoYo Games.Sequences.If_Sequence_Exists`

Проверяет существование последовательности.

### Получить длину последовательности

`YoYo Games.Sequences.Sequence_Get_Length`

Получает длину элемента последовательности.

### Получить начало последовательности

`YoYo Games.Sequences.Sequence_Get_Head`

Получает позицию начала (в кадрах) элемента последовательности.

### Установить начало последовательности

`YoYo Games.Sequences.Sequence_Set_Head`

Устанавливает позицию начала (в кадрах) элемента последовательности.

## Mouse & Keyboard

### Проверка нажатия кнопки мыши

`YoYo Games.Mouse & Keyboard.If_Mouse_Pressed`

Проверить нажатие кнопки мыши.

### Проверка удержания кнопки мыши

`YoYo Games.Mouse & Keyboard.If_Mouse_Down`

Проверить, удерживается кнопка мыши или она отпущена.

### Проверка отсутствия удержания кнопки мыши

`YoYo Games.Mouse & Keyboard.If_Mouse_Released`

Проверить, отпущена ли кнопка мыши.

### Проверка нажатия клавиши

`YoYo Games.Mouse & Keyboard.If_Key_Pressed`

Проверить, нажата ли клавиша.

### Проверка удержания клавиши

`YoYo Games.Mouse & Keyboard.If_Key_Down`

Проверить, удерживается клавиша или она отпущена.

### Проверка отсутствия удержания клавиши

`YoYo Games.Mouse & Keyboard.If_Key_Released`

Проверить, отпущена ли клавиша.

### Отображение виртуальной клавиатуры

`YoYo Games.Mouse & Keyboard.Show_Virtual_Keyboard`

Отобразить виртуальную клавиатуру. После отображения клавиатуры возникает системное событие типа «статус клавиатуры».

### Скрытие виртуальной клавиатуры

`YoYo Games.Mouse & Keyboard.Hide_Virtual_Keyboard`

Скрыть виртуальную клавиатуру. После скрытия виртуальной клавиатуры возникает системное событие типа «статус клавиатуры».

### Уточнение высоты виртуальной клавиатуры

`YoYo Games.Mouse & Keyboard.Virtual_Keyboard_Height`

Уточнить текущую высоту в пикселях виртуальной клавиатуры, если она видима.

### Проверка отображения виртуальной клавиатуры

`YoYo Games.Mouse & Keyboard.If_Virtual_Keyboard_Status`

Проверить отображение виртуальной клавиатуры. При запросе статуса возникает системное событие типа «статус клавиатуры».

## Gamepad

### Узнать ось геймпада

`YoYo Games.Gamepad.Get_Gamepad_Axis_Value`

Узнать значение оси геймпада.

### Узнать триггер геймпада

`YoYo Games.Gamepad.Get_Gamepad_Trigger_Value`

Узнать значение триггерной кнопки геймпада.

### Установка числа геймпадов

`YoYo Games.Gamepad.Get_Gamepad_Device_Count`

Установить число присоединенных устройств с геймпадом.

### Присоединение геймпада

`YoYo Games.Gamepad.Get_Gamepad_Connected`

Проверить присоединение конкретного геймпада.

### Установка мертвой зоны для оси геймпада

`YoYo Games.Gamepad.Set_Gamepad_Axis_Deadzone`

Установить мертвую зону для оси геймпада.

### Установка порога чувствительности кнопки геймпада

`YoYo Games.Gamepad.Set_Gamepad_Button_Threshold`

Установить порог чувствительности для аналоговых кнопок конкретного устройства с геймпадом.

### Проверка удержания кнопки геймпада

`YoYo Games.Gamepad.If_Gamepad_Button_Down`

Проверить, удерживается кнопка геймпада или она отпущена.

### Проверка нажатия кнопки геймпада

`YoYo Games.Gamepad.If_Gamepad_Button_Pressed`

Проверить, нажата ли кнопка геймпада.

### Проверка отсутствие удержания кнопки геймпада

`YoYo Games.Gamepad.If_Gamepad_Button_Released`

Проверить, удерживается кнопка геймпада или она отпущена.

## Movement

### Установка фиксированного направления

`YoYo Games.Movement.Set_Direction_Fixed`

Установить фиксированное направление.

### Установка переменной направления

`YoYo Games.Movement.Set_Direction_Free`

Установить переменную направления.

### Установка направления к точке

`YoYo Games.Movement.Set_Direction_Point`

Установить направление к указанной точке.

### Установка произвольного направления

`YoYo Games.Movement.Set_Direction_Random`

Установить произвольное направление на основании конкретных направлений.

### Установка скорости

`YoYo Games.Movement.Set_Speed`

Установить скорость экземпляра.

### Установка направления гравитации

`YoYo Games.Movement.Set_Gravity_Direction`

Установить гравитационное направление.

### Установка силы гравитации

`YoYo Games.Movement.Set_Gravity_Force`

Установить гравитационную силу.

### Реверс

`YoYo Games.Movement.Reverse`

Реверс направления списка предварительных установок.

### Установка трения

`YoYo Games.Movement.Set_Friction`

Применить трение к перемещению экземпляра.

### Перемещение на точку.

`YoYo Games.Movement.Jump_To_Point`

Перемещение на указанную позицию.

### Переместить в начальную позицию

`YoYo Games.Movement.Jump_To_Start`

Перемещение на стартовую позицию экземпляра.

### Выравнивание позиции по сетке

`YoYo Games.Movement.Snap_Position`

Выровнять позицию экземпляра по сетке.

### Циклический переход рума

`YoYo Games.Movement.Wrap_Room`

Осуществить циклический переход рума.

### Add_Motion

`YoYo Games.Movement.Add_Motion`



### move_and_collide

`YoYo Games.Movement.move_and_collide`



| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Объект | object | noone | — | false | YoYo Games.DnD_ResourceSelection |
| GMStdXDir | xvel | 0 | — | false | YoYo Games.DnD_NumericInput |
| GMStdYDir | yvel | 0 | — | false | YoYo Games.DnD_NumericInput |
| GMStdNumIterations | num_iterations | 0 | — | false | YoYo Games.DnD_NumericInput |
| GMStdXOff | xoff | 0 | — | false | YoYo Games.DnD_NumericInput |
| GMStdYOff | yoff | 0 | — | false | YoYo Games.DnD_NumericInput |
| GMStdMaxXMove | maxxmove | 0 | — | false | YoYo Games.DnD_NumericInput |
| GMStdMaxYMove | maxymove | 0 | — | false | YoYo Games.DnD_NumericInput |

## Collisions

### Проверка наличия любого объекта на месте

`YoYo Games.Collisions.If_Any_Object_At`

Проверить, не накладывается ли какой-либо экземпляр на какие-либо другие экземпляры объекта в любой позиции.

### Проверка наличия объекта на месте

`YoYo Games.Collisions.If_Object_At`

Проверить, не накладывается ли какой-либо экземпляр на один или более экземпляров конкретного объекта в какой-либо позиции.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Объект | object | noone | — | false | YoYo Games.DnD_ResourceSelection |
| X | x | 0 | — | true | YoYo Games.DnD_NumericInput |
| Y | y | 0 | — | true | YoYo Games.DnD_NumericInput |
| Нет | not | false | — | false | YoYo Games.DnD_BooleanInput |
| Список возврата | aslist | false | — | false | YoYo Games.DnD_BooleanInput |
| Свободная цель | destroylist | true | false | false | YoYo Games.DnD_BooleanExpressionInput |
| Цель | target | — | true | false | YoYo Games.DnD_ExpressionInput |

### Проверка формы столкновения

`YoYo Games.Collisions.If_Collision_Shape`

Проверить, не пересекает ли один или более экземпляров форму.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Объект | obj | noone | — | false | YoYo Games.DnD_ResourceSelection |
| Форма | shape | 0 | — | false | YoYo Games.DnD_MenuInput |
| X | x1 | 0 | — | true | YoYo Games.DnD_NumericInput |
| Y | y1 | 0 | — | true | YoYo Games.DnD_NumericInput |
| X2 | x2 | 0 | — | true | YoYo Games.DnD_NumericInput |
| Y2 | y2 | 0 | — | true | YoYo Games.DnD_NumericInput |
| Самоисключение | notme | true | — | false | YoYo Games.DnD_BooleanInput |
| Нет | not | false | — | false | YoYo Games.DnD_BooleanInput |
| Список возврата | aslist | false | — | false | YoYo Games.DnD_BooleanInput |
| Свободная цель | destroylist | true | false | false | YoYo Games.DnD_BooleanExpressionInput |
| Цель | target | — | true | false | YoYo Games.DnD_ExpressionInput |

### Проверка точки столкновения

`YoYo Games.Collisions.If_Collision_Point`

Проверить, не пересекает ли один или более экземпляров точку.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Объект | obj | noone | — | false | YoYo Games.DnD_ResourceSelection |
| X | x | 0 | false | true | YoYo Games.DnD_ExpressionInput |
| Y | y | 0 | false | true | YoYo Games.DnD_ExpressionInput |
| Самоисключение | notme | true | — | false | YoYo Games.DnD_BooleanInput |
| Нет | not | false | — | false | YoYo Games.DnD_BooleanInput |
| Список возврата | aslist | false | — | false | YoYo Games.DnD_BooleanInput |
| Свободная цель | destroylist | true | false | false | YoYo Games.DnD_BooleanExpressionInput |
| Цель | target |  | true | false | YoYo Games.DnD_ExpressionInput |

## Drawing

### Изобразить себя

`YoYo Games.Drawing.Draw_Self`

Изобразить спрайт этого экземпляра.

### Изобразить значение

`YoYo Games.Drawing.Draw_Value`

Изобразить указанное значение. Это может быть цепочка, число или переменная.

### Изобразить трансформированное значение.

`YoYo Games.Drawing.Draw_Value_Transformed`

Изобразить значение с трансформацией. Это может быть цепочка, число или переменная.

### Изображение спрайта

`YoYo Games.Drawing.Draw_Sprite`

Изобразить спрайт.

### Изобразить трансформированный спрайт

`YoYo Games.Drawing.Draw_Sprite_Transformed`

Изобразить спрайт с трансформациями.

### Изобразить стекированные спрайты

`YoYo Games.Drawing.Draw_Sprites_Stacked`

Изобразить спрайт несколько раз в стеке.

### Изображение прямоугольника

`YoYo Games.Drawing.Draw_Rectangle`

Изобразить прямоугольник.

### Изображение градиентного прямоугольника

`YoYo Games.Drawing.Draw_Gradient_Rect`

Изобразить градиент прямоугольной формы.

### Изображение эллипса

`YoYo Games.Drawing.Draw_Ellipse`

Изобразить эллипс.

### Изображение градиентного эллипса

`YoYo Games.Drawing.Draw_Gradient_Ellipse`

Изобразить градиент эллиптической формы.

### Изображение линии

`YoYo Games.Drawing.Draw_Line`

Изобразить линию.

### Изображение шкалы здоровья

`YoYo Games.Drawing.Draw_Healthbar`

Изобразить шкалу здоровья с диапазоном значений 0-100.

### Изобразить счет экземпляра

`YoYo Games.Drawing.Draw_Instance_Score`

Изобразить счета экземпляра с заголовком.

### Изобразить здоровье экземпляра

`YoYo Games.Drawing.Draw_Instance_Health`

Изобразить здоровье экземпляра с помощью шкалы здоровья.

### Изобразить жизни экземпляра

`YoYo Games.Drawing.Draw_Instance_Lives`

Изобразить жизни экземпляра со стекироваными спрайтами.

### Установить цвет изображения

`YoYo Games.Drawing.Set_Color`

Установить цвет, с которым будут смешиваться все изображения.

### Получить цвет изображения

`YoYo Games.Drawing.Get_Color`

Получить цвет, использованный для смешивания всех изображений.

### Установить изображение альфа

`YoYo Games.Drawing.Set_Alpha`

Установить канал альфа (от 0 до 1), использованный для изображения.

### Получить изображение альфа

`YoYo Games.Drawing.Get_Alpha`

Получить канал альфа (от 0 до 1), использованный для изображения.

### Установить шрифт

`YoYo Games.Drawing.Set_Font`

Установить шрифт для использования для всех текстовых рисунков.

### Получить шрифт изображения

`YoYo Games.Drawing.Get_Font`

Получить шрифт, использованный для всех текстовых рисунков.

### Установить выравнивание текста

`YoYo Games.Drawing.Set_Alignment`

Установить горизонтальное или вертикальное выравнивание текстового рисунка.

### Получить выравнивание текста

`YoYo Games.Drawing.Get_Alignment`

Получить горизонтальное или вертикальное выравнивание текстового рисунка.

## Tiles

### Установить индекс плитки на пикселе

`YoYo Games.Tiles.Tile_Set_At_Pixel`

Установить индекс плитки на указанной позиции.

### Получить индекс плитки на пикселе

`YoYo Games.Tiles.Tile_Get_At_Pixel`

Получить индекс плитки на указанной позиции.

### Установить индекс плитки в ячейке

`YoYo Games.Tiles.Tile_Set_In_Cell`

Установить индекс плитки в указанной ячейке.

### Получить индекс плитки в ячейке

`YoYo Games.Tiles.Tile_Get_In_Cell`

Получить индекс плитки в указанной ячейке.

### Установить набор плитки

`YoYo Games.Tiles.Tile_Set_TileSet`

Установить ресурс набора плитки карты плитки.

### Получить переменную карты плитки

`YoYo Games.Tiles.TileSet_Get_Variable`

Получить переменную из элемента карты плитки.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Слой | layername | "Layer" | false | false | YoYo Games.DnD_ExpressionInput |
| Переменная | var | 0 | — | false | YoYo Games.DnD_MenuInput |
| Цель | target | variable | true | false | YoYo Games.DnD_ExpressionInput |

### Установить данные плитки на пикселе

`YoYo Games.Tiles.Tile_Set_Element_At_Pixel`

Установить данные плитки в указанной позиции на слое плитки.

### Получить данные плитки на пикселе

`YoYo Games.Tiles.Tile_Get_Element_At_Pixel`

Получить данные плитки в указанной позиции на слое плитки.

### Установить данные плитки в ячейке

`YoYo Games.Tiles.Tile_Set_Element_In_Cell`

Установить данные плитки в ячейке на слое плитки.

### Получить данные плитки в ячейке

`YoYo Games.Tiles.Tile_Get_Element_In_Cell`

Получить данные плитки в ячейке на слое плитки.

### Установить преобразование данных плитки

`YoYo Games.Tiles.Tile_Set_Transform`

Применить трансформацию к данным плитки.

### Получить трансформацию данных плитки

`YoYo Games.Tiles.Tile_Get_Transform`

Получение трансформации данных плитки.

## Audio

### Воспроизвести звук

`YoYo Games.Audio.Play_Audio`

Воспроизвести звуковой эффект или музыкальный трек.

### Остановить воспроизведение звука

`YoYo Games.Audio.Stop_Audio`

Остановить воспроизведение звука или музыкального трека.

### Остановить все звуки

`YoYo Games.Audio.Stop_All_Audio`

Остановить все звуки.

### Поставить звуки на паузу

`YoYo Games.Audio.Pause_Audio`

Поставить на паузу звуковой эффект или музыкальный трек.

### Все звуки на паузе

`YoYo Games.Audio.Pause_All_Audio`

Поставить все звуки на паузу.

### Возобновить звук

`YoYo Games.Audio.Resume_Audio`

Возобновить воспроизведение звукового эффекта или музыкального трека.

### Возобновить все звуки

`YoYo Games.Audio.Resume_All_Audio`

Возобновить воспроизведение всех поставленных на паузу звуков.

### Установить позицию звука

`YoYo Games.Audio.Audio_Set_Position`

Установить позицию воспроизведения звукового эффекта или музыкального трека.

### Получить продолжительность звука

`YoYo Games.Audio.Audio_Get_Length`

Получить продолжительность звукового эффекта или музыкального трека в секундах.

### Установить высоту звука

`YoYo Games.Audio.Audio_Set_Pitch`

Установить высоту звукового эффекта или музыкального трека.

### Получить высоту звука

`YoYo Games.Audio.Audio_Get_Pitch`

Получить высоту звукового эффекта или музыкального трека.

### Установить громкость звукового сигнала

`YoYo Games.Audio.Audio_Set_Volume`

Установить громкость звукового эффекта или музыкального трека.

### Получить громкость звукового сигнала

`YoYo Games.Audio.Audio_Get_Volume`

Получить громкость звукового эффекта или музыкального трека.

### Установить общую громкость

`YoYo Games.Audio.Audo_Set_Master_Volume`

Установить общую громкость, с которой соотносятся другие громкости.

### Получить общую громкость

`YoYo Games.Audio.Audio_Get_Master_Volume`

Получить общую громкость, с которой соотносятся другие громкости.

### Воспроизводится ли звук

`YoYo Games.Audio.If_Audio_Playing`

Проверить, воспроизводятся ли звуковые эффекты или музыкальные треки.

### Стоит ли звук на паузе

`YoYo Games.Audio.If_Audio_Paused`

Проверить, стоят ли на паузе звуковые эффекты или музыкальные треки.

### Set_Audio_Loop_State

`YoYo Games.Audio.Set_Audio_Loop_State`



### Get_Audio_Loop_State

`YoYo Games.Audio.Get_Audio_Loop_State`



### Set_Audio_Loop_Start

`YoYo Games.Audio.Set_Audio_Loop_Start`



### Get_Audio_Loop_Start

`YoYo Games.Audio.Get_Audio_Loop_Start`



### Set_Audio_Loop_End

`YoYo Games.Audio.Set_Audio_Loop_End`



### Get_Audio_Loop_End

`YoYo Games.Audio.Get_Audio_Loop_End`



## Loops

### Цикл

`YoYo Games.Loops.Loop`

Общий цикл, который продолжается до срабатывания действия прерывания.

### Повторить

`YoYo Games.Loops.Repeat`

Повторить код определенное число раз.

### Цикл типа While (цикл с предусловием)

`YoYo Games.Loops.While_Loop`

Выполнить код, пока выражение верно.

### Для цикла

`YoYo Games.Loops.For_Loop`

Структура с замкнутым циклом с оператором инициализации, условия и приращения.

### Прерывание

`YoYo Games.Loops.Break`

Вырваться из цикла.

## Switch

### Переключение

`YoYo Games.Switch.Switch`

Переключиться на исполнение ветки на основании ввода.

### Кейс

`YoYo Games.Switch.Case`

Ветка для исполнения в переключении, если кейс верный.

### По умолчанию

`YoYo Games.Switch.Default`

Кейс оператора переключения по умолчанию при отсутствии совпадения с другим кейсом.

## Data Structures

### Создать список

`YoYo Games.Data Structures.Create_List`

Создать список структуры данных.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Цель | var | variable | true | false | YoYo Games.DnD_ExpressionInput |

### Создать карту

`YoYo Games.Data Structures.Create_Map`

Создать карту структуры данных.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Цель | var | variable | true | false | YoYo Games.DnD_ExpressionInput |

### Создать сетку

`YoYo Games.Data Structures.Create_Grid`

Создать новую структуру данных сетки.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Ширина | width | 1 | — | false | YoYo Games.DnD_NumericInput |
| Высота | height | 1 | — | false | YoYo Games.DnD_NumericInput |
| Цель | var | variable | true | false | YoYo Games.DnD_ExpressionInput |

### Создать стек

`YoYo Games.Data Structures.Create_Stack`

Создать стек структуры данных.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Цель | var | variable | true | false | YoYo Games.DnD_ExpressionInput |

### Очистить структуру данных

`YoYo Games.Data Structures.DS_Clear`

Очистить контент структуры данных.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Структура | ds | 0 | — | false | YoYo Games.DnD_MenuInput |
| Переменная | var | variable | false | false | YoYo Games.DnD_ExpressionInput |

### Освободить структуру данных

`YoYo Games.Data Structures.DS_Free`

Освободить существующую структуру данных.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Структура | ds | 0 | — | false | YoYo Games.DnD_MenuInput |
| Переменная | var | variable | false | false | YoYo Games.DnD_ExpressionInput |

### Добавить в список

`YoYo Games.Data Structures.List_Add`

Добавить значение в список.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Список | var | list | false | false | YoYo Games.DnD_ExpressionInput |
| Значение | value | 0 | false | false | YoYo Games.DnD_ExpressionInput |

### Удалить из списка

`YoYo Games.Data Structures.List_Remove`

Удалить значение из списка.

### Получить элемент списка в

`YoYo Games.Data Structures.List_Get_At`

Получить элемент списка на индексе.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Список | var | list | false | false | YoYo Games.DnD_ExpressionInput |
| Индекс | index | 0 | — | false | YoYo Games.DnD_NumericInput |
| Цель | assignee | variable | true | false | YoYo Games.DnD_ExpressionInput |

### Получение индекса элемента списка

`YoYo Games.Data Structures.List_IndexOf`

Получить индекс элемента списка.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Список | var | list | false | false | YoYo Games.DnD_ExpressionInput |
| Значение | value | 0 | false | false | YoYo Games.DnD_ExpressionInput |
| Цель | assignee | variable | true | false | YoYo Games.DnD_ExpressionInput |

### Вставить в список

`YoYo Games.Data Structures.List_Insert`

Вставить элемент в список на индексе.

### Получить число элементов списка

`YoYo Games.Data Structures.List_Count`

Получить число элементов в списке.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Список | var | list | false | false | YoYo Games.DnD_ExpressionInput |
| Цель | assignee | variable | true | false | YoYo Games.DnD_ExpressionInput |

### Установить значение карты

`YoYo Games.Data Structures.Map_Set_Value`

Установить значение записи карты.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Карта | var | map | false | false | YoYo Games.DnD_ExpressionInput |
| Ключ | key | key | false | false | YoYo Games.DnD_ExpressionInput |
| Значение | value | value | false | false | YoYo Games.DnD_ExpressionInput |

### Получить значение карты

`YoYo Games.Data Structures.Map_Get_Value`

Получить значение записи карты.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Карта | var | map | false | false | YoYo Games.DnD_ExpressionInput |
| Ключ | key | key | false | false | YoYo Games.DnD_ExpressionInput |
| Цель | assignee | variable | true | false | YoYo Games.DnD_ExpressionInput |

### Убрать запись карты

`YoYo Games.Data Structures.Map_Remove`

Убрать запись одной из карт.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Карта | map | map | false | false | YoYo Games.DnD_ExpressionInput |
| Ключ | key | key | false | false | YoYo Games.DnD_ExpressionInput |

### Установить значение сетки

`YoYo Games.Data Structures.Grid_Set_Value`

Установить значение на сетке.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Сетка | var | grid | false | false | YoYo Games.DnD_ExpressionInput |
| X | x | 0 | — | false | YoYo Games.DnD_NumericInput |
| Y | y | 0 | — | false | YoYo Games.DnD_NumericInput |
| Значение | value | value | false | false | YoYo Games.DnD_ExpressionInput |

### Установить значение сетки

`YoYo Games.Data Structures.Grid_Get_Value`

Получить значение на сетке.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Сетка | var | grid | false | false | YoYo Games.DnD_ExpressionInput |
| X | x | 0 | — | false | YoYo Games.DnD_NumericInput |
| Y | y | 0 | — | false | YoYo Games.DnD_NumericInput |
| Цель | assignee | variable | true | false | YoYo Games.DnD_ExpressionInput |

### Очистить сетку

`YoYo Games.Data Structures.Grid_Clear`

Очистить сетку до конкретного значения.

### Вытолкнуть в стек

`YoYo Games.Data Structures.Stack_Push`

Вытолкнуть значение в стек.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Стек | var | variable | false | false | YoYo Games.DnD_ExpressionInput |
| Значение | value | 0 | false | false | YoYo Games.DnD_ExpressionInput |

### Вытолкнуть из стека

`YoYo Games.Data Structures.Stack_Pop`

Выталкивать значение из стека.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Стек | var | variable | false | false | YoYo Games.DnD_ExpressionInput |
| Цель | assignee | variable | true | false | YoYo Games.DnD_ExpressionInput |

### Если структура данных существует

`YoYo Games.Data Structures.If_DS_Exists`

Проверить существует ли структура данных.

### Если структура данных пуста

`YoYo Games.Data Structures.If_DS_Empty`

Проверить, пуста ли структура данных.

## Buffers

### Создать буфер

`YoYo Games.Buffers.Buffer_Create`

Создание буфера.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Цель | target | buffer | true | false | YoYo Games.DnD_ExpressionInput |

### Копировать буфер

`YoYo Games.Buffers.Buffer_Copy`

Копирование буфера.

### Удалить буфер

`YoYo Games.Buffers.Buffer_Delete`

Удаление буфера.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Буфер | buffer | buffer | true | false | YoYo Games.DnD_ExpressionInput |

### Прочесть буфер

`YoYo Games.Buffers.Buffer_Read`

Чтение из буфера.

### Записать в буфер

`YoYo Games.Buffers.Buffer_Write`

Запись в буфер.

### Искать буфер

`YoYo Games.Buffers.Buffer_Seek`

Поиск позиции в буфере.

### Получить размер буфера

`YoYo Games.Buffers.Buffer_Get_Size`

Получение размера буфера.

### Получить позицию буфера

`YoYo Games.Buffers.Buffer_Get_Position`

Получение текущей позиции в буфере.

### Существование буфера

`YoYo Games.Buffers.If_Buffer_Exists`

Проверить, существует ли буфер.

### Конец буфера

`YoYo Games.Buffers.If_End_Of_Buffer`

Проверить, был ли достигнут конец буфера.

## Files

### Загрузить буфер

`YoYo Games.Files.Buffer_Load`

Загрузка файла в буфер.

### Сохранить буфер

`YoYo Games.Files.Buffer_Save`

Сохранение буфера в файле.

### Переименовать файл

`YoYo Games.Files.File_Rename`

Переименование файла.

### Копировать файл

`YoYo Games.Files.File_Copy`

Копирование файла в новое местоположение.

### Удалить файл

`YoYo Games.Files.File_Delete`

Удаление файла.

### Открыть ini-файл

`YoYo Games.Files.Open_Ini`

Открыть ini-файл для чтения и записи. Может быть открыт только 1 ini-файл.

### Закрыть ini-файл

`YoYo Games.Files.Close_Ini`

Закрыть открытый в настоящее время ini-файл.

### Записать в ini-файл

`YoYo Games.Files.Ini_Write`

Записать цепочку или цифровое значение в ini-файл.

### Прочитать ini-файл

`YoYo Games.Files.Ini_Read`

Прочитать цепочку или цифровое значение из ini-файла.

### Существует ли файл

`YoYo Games.Files.If_File_Exists`

Проверяет, существует ли файл.

## Layers

### Layer_Set_Visible

`YoYo Games.Layers.Layer_Set_Visible`



## Types

### От десятичного к целому

`YoYo Games.Types.Decimal_To_Integer`

Округлить десятичное значение до целого значения — до среднего, самого высокого или самого низкого.

### Цепочка в число

`YoYo Games.Types.String_To_Number`

Преобразовать цепочку в число.

### Число в цепочку

`YoYo Games.Types.Number_To_String`

Преобразовать число в цепочку.

## Random

### Получение произвольного числа

`YoYo Games.Random.Get_Random_Number`

Получить произвольное число (включительно).

### Рандомизировать

`YoYo Games.Random.Randomize`

Создать новое случайное начальное число, использованное генератором произвольных чисел.

### Выбрать

`YoYo Games.Random.Choose`

Произвольно выбирает один из предоставленных аргументов.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Опция | option | 0 | false | false | YoYo Games.DnD_ExpressionInput |
| Цель | var |  | true | false | YoYo Games.DnD_ExpressionInput |

## Cameras

### Установить переменную обзора

`YoYo Games.Cameras.Set_View_Var`

Установить переменную, относящуюся к обзору рума.

### Установить переменную обзора

`YoYo Games.Cameras.Get_View_Var`

Получить переменную, относящуюся к обзору рума.

## Rooms

### Перейти в рум

`YoYo Games.Rooms.Go_To_Room`

Перейти в конкретный рум.

### Перейти в следующий рум

`YoYo Games.Rooms.Next_Room`

Перейти в следующий в списке рум.

### Перейти в предыдущий рум

`YoYo Games.Rooms.Previous_Room`

Перейти в рум, который ранее был активным.

### Перезапустить рум

`YoYo Games.Rooms.Restart_Room`

Перезапустить текущий рум.

### Является ли рум первым

`YoYo Games.Rooms.If_First_Room`

Проверить, является текущий рум первым или нет.

### Является ли рум последним

`YoYo Games.Rooms.If_Last_Room`

Проверить, является текущий рум последним или нет.

### Получить текущий рум

`YoYo Games.Rooms.Get_Current_Room`

Получить активный в настоящее время рум.

## Paths

### Начать следующий путь

`YoYo Games.Paths.Start_Path`

Начать следующий путь с экземпляра.

### Остановить следующий путь

`YoYo Games.Paths.Stop_Path`

Остановить экземпляр со следующего пути.

### Установить позицию на пути

`YoYo Games.Paths.Path_Position`

Установить позицию экземпляра на его пути.

### Получить позицию вдоль пути

`YoYo Games.Paths.Get_Path_Position`

Получить позицию экземпляра вдоль пути, по которому он следует.

### Установить скорость следования пути

`YoYo Games.Paths.Path_Speed`

Установить скорость экземпляра на пути.

### Получить скорость следования по пути

`YoYo Games.Paths.Get_Path_Speed`

Получить скорость следования экземпляра по пути.

## Timelines

### Установить временную шкалу экземпляра

`YoYo Games.Timelines.Set_Timeline`

Присоединить временную шкалу к экземпляру.

### Установить момент временной шкалы

`YoYo Games.Timelines.Position_Timeline`

Установить текущий момент временной шкалы экземпляра.

### Установить скорость временной шкалы

`YoYo Games.Timelines.Speed_Timeline`

Установить скорость временной шкалы экземпляра.

### Установить состояние временной шкалы

`YoYo Games.Timelines.Set_Timeline_State`

Установить состояние временной шкалы экземпляра.

## Game

### Повторный запуск игры

`YoYo Games.Game.Restart_Game`

Перезапустить эту игру.

### Выйти из игры

`YoYo Games.Game.End_Game`

Выйти из игрового приложения.

### Сохранить игру

`YoYo Games.Game.Save_Game`

Сохранить текущий прогресс.

### Загрузить игру

`YoYo Games.Game.Load_Game`

Загрузить игру с файла сохранения.

## Instance Variables

### Установить счет

`YoYo Games.Instance Variables.Set_Score`

Установить переменную счета на экземпляре.

### Получить счет

`YoYo Games.Instance Variables.Get_Score`

Получение счета экземпляра.

### Установить жизни

`YoYo Games.Instance Variables.Set_Lives`

Установить счет жизни экземпляра.

### Получить жизни

`YoYo Games.Instance Variables.Get_Lives`

Получить счет жизни экземпляра.

### Установить здоровье

`YoYo Games.Instance Variables.Set_Health`

Установить переменную здоровья экземпляра.

### Получить здоровье

`YoYo Games.Instance Variables.Get_Health`

Получить здоровье экземпляра.

### Если счет

`YoYo Games.Instance Variables.If_Score`

Проверьте, удовлетворяет ли счет экземпляра условию.

### Если жизни

`YoYo Games.Instance Variables.If_Lives`

Проверьте, удовлетворяют ли жизни экземпляра условию.

### Если здоровье

`YoYo Games.Instance Variables.If_Health`

Проверьте, удовлетворяет ли здоровье экземпляра условию.

## Miscellaneous

### Отобразить сообщение отладки

`YoYo Games.Miscellaneous.Debug_Show_Message`

Отобразить сообщение отладки в консоли вывода.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Сообщение | msg | "debug message" | false | false | YoYo Games.DnD_ExpressionInput |

### Установить состояние окна

`YoYo Games.Miscellaneous.Set_Window_State`

Установить состояние окна игры.

## Particles

### Создать систему частиц

`YoYo Games.Particles.Part_Syst_Create`

Создать новую систему частиц.

### Уничтожение системы частиц

`YoYo Games.Particles.Part_Syst_Destroy`

Уничтожить систему частиц.

### Очищение системы частиц

`YoYo Games.Particles.Part_Syst_Clear`

Очистить систему частиц.

### Приостановить систему частиц

`YoYo Games.Particles.Pause_Particles`

Приостановить или возобновить систему частиц.

### Обновить систему частиц

`YoYo Games.Particles.Refresh_Particles`

Обновите систему частиц, переведя их на один шаг вперед.

### Создать тип частиц

`YoYo Games.Particles.Part_Type_Create`

Создать новый вид частицы.

### Уничтожение типа частицы

`YoYo Games.Particles.Part_Type_Destroy`

Уничтожить тип частицы.

### Установить размер частицы

`YoYo Games.Particles.Part_Type_Size`

Установление размера типа частицы.

### Установить спрайт частицы

`YoYo Games.Particles.Part_Type_Sprite`

Установление спрайта типа частицы.

### Установить вид частицы

`YoYo Games.Particles.Part_Type_Shape`

Установление вида типа частицы.

### Установить цвет частицы

`YoYo Games.Particles.Part_Type_Color`

Установить цвет типа частицы.

### Установить альфа-частицу

`YoYo Games.Particles.Part_Type_Alpha`

Установление канала альфа типа частицы.

### Установить жизнь частицы

`YoYo Games.Particles.Part_Type_Life`

Установить жизнь типа частицы.

### Установить скорость частицы

`YoYo Games.Particles.Part_Type_Speed`

Установка скорости типа частицы.

### Установить направление частицы

`YoYo Games.Particles.Part_Type_Direction`

Установка направления типа частицы.

### Установить ориентацию частицы

`YoYo Games.Particles.Part_Type_Orientation`

Установить ориентацию типа частицы.

### Установить гравитацию частицы

`YoYo Games.Particles.Part_Type_Gravity`

Установить гравитацию типа частицы.

### Установить вторичные частицы

`YoYo Games.Particles.Part_Type_Secondary`

Добавить излучения вторичных частиц к типу частицы.

### Частицы всплеска

`YoYo Games.Particles.Part_Particles_Create`

Создать всплеск частиц без эмиттера.

### Создать эмиттер частиц

`YoYo Games.Particles.Part_Emit_Create`

Создать новый эмиттер частиц.

### Уничтожение эмиттера частиц

`YoYo Games.Particles.Part_Emit_Destroy`

Уничтожить эмиттер частиц.

### Излучать частицы

`YoYo Games.Particles.Part_Emit_Emit`

Излучать частицы из системы частиц.

### Установить регион эмиттера

`YoYo Games.Particles.Part_Emit_Region`

Установка региона эмиттера.

### Произвести эффект

`YoYo Games.Particles.Effect`

Отобразить эффект на указанной позиции.

## Time

### Создать источник времени

`YoYo Games.Time.Time_Source_Create`

Создайте источник времени.

### Удалить источник времени

`YoYo Games.Time.Time_Source_Destroy`

Удалите источник времени.

### Запуск источника времени

`YoYo Games.Time.Time_Source_Start`

Запустите источник времени.

### Остановить источник времени

`YoYo Games.Time.Time_Source_Stop`

Остановите источник времени.

### Приостановить источник времени

`YoYo Games.Time.Time_Source_Pause`

Приостановите источник времени.

### Time_Source_Resume

`YoYo Games.Time.Time_Source_Resume`



### Сбросить источник времени

`YoYo Games.Time.Time_Source_Reset`

Сбросьте источник времени.

### Реконфигурировать источник времени

`YoYo Games.Time.Time_Source_Reconfigure`

Сбросьте и реконфигурируйте источник времени.

### Получить период

`YoYo Games.Time.Time_Source_Get_Period`

Получите период источника времени.

### Получить завершенные повторы

`YoYo Games.Time.Time_Source_Get_Reps_Completed`

Получите количество завершенных повторов источника времени.

### Получить оставшиеся повторы

`YoYo Games.Time.Time_Source_Get_Reps_Remaining`

Получите количество оставшихся повторов источника времени.

### Получить единицы

`YoYo Games.Time.Time_Source_Get_Units`

Получите единицы источника времени.

### Получить оставшееся время

`YoYo Games.Time.Time_Source_Get_Time_Remaining`

Получите оставшееся время источника времени.

### Получить состояние

`YoYo Games.Time.Time_Source_Get_State`

Получите текущее состояние источника времени.

### Получить родительский элемент

`YoYo Games.Time.Time_Source_Get_Parent`

Получите родительский элемент источника времени.

### Получить дочерние элементы

`YoYo Games.Time.Time_Source_Get_Children`

Получите дочерние элементы источника времени.

### Если источник времени существует

`YoYo Games.Time.If_Time_Source_Exists`

Проверьте, существует ли источник времени.

### Если состояние

`YoYo Games.Time.If_Time_Source_State`

Проверьте, удовлетворяет ли состояние источника времени условию.

### Если единицы

`YoYo Games.Time.If_Time_Source_Units`

Проверьте, удовлетворяют ли единицы источника времени условию.

### Если родительский элемент

`YoYo Games.Time.If_Time_Source_Parent`

Проверьте, удовлетворяет ли родительский элемент источника времени условию.

### Time_Bpm_To_Seconds

`YoYo Games.Time.Time_Bpm_To_Seconds`



### Time_Seconds_To_Bpm

`YoYo Games.Time.Time_Seconds_To_Bpm`



## Rollback

Архивная группа библиотеки. В выпуске 2026.1 систему rollback удалили.

### Присоединиться к игре

`YoYo Games.Rollback.rollback_join_game`

Эта функция проверяет, была ли игра начата по приглашению в игру GXC, и если это так, то выполняет присоединение к ней.

### rollback_create_game

`YoYo Games.Rollback.rollback_create_game`

Эта функция подключается к GXC и создает экземпляр игры указанного размера. Пользователь должен выполнить вход в GXC.

### Определить игрока

`YoYo Games.Rollback.rollback_define_player`

Эта функция определяет объект, который будет использоваться для игроков в многопользовательской игре Rollback.

### Определить входные данные

`YoYo Games.Rollback.rollback_define_input`

Эта функция определяет входные данные, которые будут использоваться системой Rollback.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| Входные данные | var | fire | true | false | YoYo Games.DnD_ExpressionInput |
| Значение | expr | mb_left | false | false | YoYo Games.DnD_ExpressionInput |

### rollback_use_manual_start

`YoYo Games.Rollback.rollback_use_manual_start`



### rollback_start_game

`YoYo Games.Rollback.rollback_start_game`

Эта функция запускает текущую игру.

### Покинуть игру

`YoYo Games.Rollback.rollback_leave_game`

Эта функция осуществляет выход из текущей игры.

### Нажата ли кнопка (Rollback)

`YoYo Games.Rollback.rollback_if_input_down`

Проверяет, нажата ли кнопка, контролируемая системой Rollback.

### Отжата ли кнопка (Rollback)

`YoYo Games.Rollback.rollback_if_input_up`

Проверяет, отжата ли кнопка, контролируемая системой Rollback.

### Зажата ли кнопка (Rollback)

`YoYo Games.Rollback.rollback_if_input_pressed`

Проверяет, зажата ли кнопка, контролируемая системой Rollback.

### rollback_chat

`YoYo Games.Rollback.rollback_chat`



### rollback_get_input

`YoYo Games.Rollback.rollback_get_input`

Эта функция возвращает структуру, содержащую поля w,a,s,d,z,x,c,space,up,left,down,right и соответствующие поля last_? для последних поступивших фреймов.

### Подробнее

`YoYo Games.Rollback.rollback_get_info`

Эта функция возвращает структуру, содержащую player_name и avatar_url для игрока.

### rollback_use_player_prefs

`YoYo Games.Rollback.rollback_use_player_prefs`



### rollback_set_player_prefs

`YoYo Games.Rollback.rollback_set_player_prefs`



### rollback_get_player_prefs

`YoYo Games.Rollback.rollback_get_player_prefs`



### Запущено ли событие Rollback

`YoYo Games.Rollback.rollback_if_event_fired`

Было ли запущено событие Rollback

### Определить имитационные входные данные

`YoYo Games.Rollback.rollback_define_mock_input`

Эта функция определяет имитационные входные данные, которые будут использоваться системой Rollback во время теста синхронизации.

| Поле | Имя | Начальное значение | Переменная | Относительный режим | Тип контрола |
| --- | --- | --- | --- | --- | --- |
| ID игрока | player_id | 1 | false | false | YoYo Games.DnD_ExpressionInput |
| Входные данные | var | fire | true | false | YoYo Games.DnD_ExpressionInput |
| Значение | expr | mb_left | false | false | YoYo Games.DnD_ExpressionInput |

### Определить задержку входных фреймов

`YoYo Games.Rollback.rollback_define_input_frame_delay`

Эта функция задает фиксированную локальную задержку входных фреймов.

### Использовать случайные входные данные

`YoYo Games.Rollback.rollback_use_random_input`

Эта функция включает случайные входные данные для других игроков в тесте синхронизации.

### Показывать события

`YoYo Games.Rollback.rollback_display_events`

Эта функция указывает, следует ли использовать отображение событий Rollback по умолчанию. Значение по умолчанию — истина.

### Синхронизировать по фрейму

`YoYo Games.Rollback.rollback_sync_on_frame`

Синхронизировать игру Rollback по текущему фрейму. Это означает, что прохождение после текущего фрейма будет происходить только в том случае, если все входные данные подтвердятся. «Истина» в случае успеха, «ложь», если будет возвращен текущий фрейм.
