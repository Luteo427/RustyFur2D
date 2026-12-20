# ZoneGraphAnnotations

[Все модули](README.md)

## `` ZoneGraphAnnotationTestingActor:Trigger ``

Простая функция триггера для активации процессов в тестах.
Желательно, чтобы эта функция была в каждом тесте, но там она не работает.

`` /Script/ZoneGraphAnnotations.ZoneGraphAnnotationTestingActor:Trigger ``

## `` ZoneGraphDisturbanceAnnotationBPLibrary:TriggerDanger ``

Инициирует событие опасности в определённом местоположении.
@param Instigator Это необязательный параметр, который идентифицирует данное событие, источником которого является определённый инициатор; для каждого инициатора сохраняется только одна опасность.
@param Position Положение опасности.
@param Radius Радиус опасности.
@param Duration Продолжительность существования опасности.

`` /Script/ZoneGraphAnnotations.ZoneGraphDisturbanceAnnotationBPLibrary:TriggerDanger ``

