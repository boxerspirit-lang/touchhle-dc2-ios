#include "SDL_main.h"

#ifdef main
#undef main
#endif

extern int SDL_main(int argc, char *argv[]);

int main(int argc, char *argv[]) {
    return SDL_UIKitRunApp(argc, argv, SDL_main);
}
