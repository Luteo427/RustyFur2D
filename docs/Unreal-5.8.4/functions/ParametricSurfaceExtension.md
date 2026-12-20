# ParametricSurfaceExtension

[Все модули](README.md)

## `` ParametricSurfaceBlueprintLibrary:RetessellateStaticMesh ``

Повторно тесселировать уровень детализации 0 статичной сетки, если он содержит данные параметрической поверхности.
@param       StaticMesh                      Статичная сетка для повторной тесселяции.
@param       TessellationSettings    Используемые настройки тесселяции.
@param       FailureReason                   Текст, описывающий причину сбоя.
@return Принимает значение true в случае успеха, в противном случае — false

`` /Script/ParametricSurfaceExtension.ParametricSurfaceBlueprintLibrary:RetessellateStaticMesh ``

## `` ParametricSurfaceBlueprintLibrary:RetessellateStaticMeshWithNotification ``

Тесселировать повторно уровень детализации 0 статичной сетки, если он содержит данные параметрической поверхности.
Эта реализация позволяет пропускать операции постредактирования (bApplyChanges=false)
— за их обработку отвечает вызывающий элемент.
@param       StaticMesh                              Статичная сетка для повторной тесселяции.
@param       TessellationSettings    Настройки тесселяции для использования.
@param       bApplyChanges                   Указывает, нужно ли сообщить об изменении.
@param       FailureReason                   Текст, описывающий причину сбоя, либо предупреждение об успешности операции.
@return Возвращает true, если операция успешно выполнена; иначе — false

`` /Script/ParametricSurfaceExtension.ParametricSurfaceBlueprintLibrary:RetessellateStaticMeshWithNotification ``

