# MVVMToolset

[Все модули](README.md)

## `` MVVMToolset:AddViewModelProperty ``

Добавить свойство в существующую модель просмотра

@param ViewModel — используемый ресурс модели просмотра.
@param PropertyName — желаемое название нового свойства
@param PropertyType — желаемый тип нового свойства. Соответствует PinType
@param DefaultValue — если требуется свойство по умолчанию, строковое представление значения
@return True, если свойство успешно добавлено.

`` /Script/MVVMToolset.MVVMToolset:AddViewModelProperty ``

## `` MVVMToolset:AddViewModelToWidget ``

Добавляет ViewModel в WidgetBlueprint

@param WidgetBlueprint — используемая схема Blueprint виджета
@param ViewModelClass — класс используемой модели просмотра.

`` /Script/MVVMToolset.MVVMToolset:AddViewModelToWidget ``

## `` MVVMToolset:CreateViewBinding ``

Создаёт привязку представления от исходного свойства к целевому.
Если есть несоответствие типов, попытается использовать существующую функцию преобразования.

@param WidgetBlueprint — используемая схема Blueprint виджета
@param SourceContext — исходный объект, содержащий исходное свойство.
        Может быть следующим:
        - UWidget: исходное свойство берётся из виджета в дереве виджетов схемы Blueprint виджета;
        - UClass: исходное свойство берётся из ViewModel схемы Blueprint виджета;
        - Null: исходное свойство берётся из схемы Blueprint виджета.
@param SourcePropertyPath — свойство, из которого считываются данные. Содержит путь к полю, разделённый точкой (путь.подполе)
@param DestinationContext — целевой объект с целевым свойством.
        Может быть следующим:
        - UWidget: целевое свойство берётся из виджета в дереве виджетов схемы Blueprint виджета;
        - UClass: целевое свойство берётся из схемы ViewModel Blueprint виджета;
        - Null: целевое свойство берётся из схемы Blueprint виджета.
@param DestinationPropertyPath — свойство, в которое записываются данные. Содержит путь к полю, разделённый точкой (путь.подполе)
@param ConversionName — необязательный параметр, название функции преобразования, которую следует использовать при необходимости. Если ничего не указано, будет определено автоматически.
@return Действительный FGuid, если привязка была создана

`` /Script/MVVMToolset.MVVMToolset:CreateViewBinding ``

## `` MVVMToolset:CreateViewModel ``

Создаёт новый ресурс ViewModel

@param ViewModelName — желаемое название ресурса ViewModel.
@param PackagePath — целевой путь, по которому должен находиться ресурс
@param ParentClass — класс, производной к которому должна быть ViewModel. Должен быть производным от UMVVMViewModelBase
@return новая созданная схема Blueprint ViewModel.

`` /Script/MVVMToolset.MVVMToolset:CreateViewModel ``

## `` MVVMToolset:ListConversionFunctions ``

Функции списка доступных преобразований для WidgetBlueprint, которые привязывают исходное свойство к целевому свойству
@param WidgetBlueprintобъект; объект окружения— используемая схема WidgetBlueprint
@return FMVVMViewConversionFunctionDescription для доступных функций преобразования.

`` /Script/MVVMToolset.MVVMToolset:ListConversionFunctions ``

## `` MVVMToolset:ListViewModels ``

Список всех ViewModel по пути поиска

@param SearchPath — путь поиска точки монтирования для ресурсов ViewModel
@return Список классов ViewModel.

`` /Script/MVVMToolset.MVVMToolset:ListViewModels ``

## `` MVVMToolset:ListWidgetViewBindings ``

Список всех привязок представлений в WidgetBlueprint

@param WidgetBlueprint — используемая схема WidgetBlueprint
@return Список FMVVMBlueprintViewBinding, описывающий каждую доступную привязку представления.

`` /Script/MVVMToolset.MVVMToolset:ListWidgetViewBindings ``

## `` MVVMToolset:ListWidgetViewModels ``

Список всех ViewModel в WidgetBlueprint

@param WidgetBlueprint — используемая схема WidgetBlueprint
@return Список классов ViewModel.

`` /Script/MVVMToolset.MVVMToolset:ListWidgetViewModels ``

## `` MVVMToolset:RemoveWidgetViewBinding ``

Удаляет привязку представления к WidgetBlueprint

@param WidgetBlueprint — используемая схема WidgetBlueprint
@return True, если привязка удалена.

`` /Script/MVVMToolset.MVVMToolset:RemoveWidgetViewBinding ``

