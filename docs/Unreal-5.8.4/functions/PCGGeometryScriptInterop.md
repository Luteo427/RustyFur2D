# PCGGeometryScriptInterop

[Все модули](README.md)

## `` PCGGeometryBlueprintElement:CopyOrStealInputData ``

Позволяет перенести данные и работать с ними в одном месте, если они больше нигде не используются. При возможности кэширования этого элемента такой элемент будет автоматически копироваться.

`` /Script/PCGGeometryScriptInterop.PCGGeometryBlueprintElement:CopyOrStealInputData ``

## `` PCGGeometryBlueprintElement:ProcessDynamicMesh ``

Оптимизированная версия функции Execute, только для обработки динамических сеток.
Для каждого ввода, который является динамической сеткой, мы будем вызывать эту функцию, и она создаст столько выходные данные для каждого ввода.
@param InDynMesh — обрабатываемая динамическая сетка. Можно использовать как есть и выполнять операцию на месте.
@param OutTags — необязательные теги, добавляемые к выходу. По умолчанию, это теги наследуемые от ввода.

`` /Script/PCGGeometryScriptInterop.PCGGeometryBlueprintElement:ProcessDynamicMesh ``

