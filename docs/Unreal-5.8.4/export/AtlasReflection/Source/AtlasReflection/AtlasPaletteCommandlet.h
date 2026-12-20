#pragma once
#include "Commandlets/Commandlet.h"
#include "AtlasPaletteCommandlet.generated.h"

UCLASS()
class UAtlasPaletteCommandlet : public UCommandlet {
    GENERATED_BODY()
public:
    virtual int32 Main(const FString& Params) override;
};
