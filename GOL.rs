#![allow(warnings)]

use std::time::{Instant, Duration};  
use std::ffi::CString;
use std::ffi::c_char;

unsafe extern "C" {
    fn InitWindow(width: i32, height: i32, title: *const c_char);
    fn WindowShouldClose()->bool;
    fn BeginDrawing();
    fn EndDrawing();
    fn ClearBackground(color: Color);
    fn DrawRectangle(posX: i32, posY: i32, width:i32, height: i32, color: Color);
    fn DrawRectangleLines(posX: i32, posY: i32, width:i32, height: i32, color: Color);
    fn IsMouseButtonPressed(button: i32)->bool;
    fn GetMousePosition()->Vector2;
    fn IsKeyPressed(key: i32)->bool;
    fn IsKeyDown(key: i32)->bool;
    fn DrawText(text: *const c_char, posX: i32, posY:i32, fontSize:i32, color:Color);
    fn MeasureText(text: *const c_char, fontSize:i32)->i32;
    fn SetConfigFlags(flags: u32);
    fn IsWindowResized()->bool;
    fn GetScreenWidth()->i32;
    fn GetScreenHeight()->i32;
    fn DrawFPS(posX: i32,posY: i32);
    fn MeasureTextEx(font: Font, text: *const c_char, fontSize:f32, spacing:f32)->Vector2;
    fn GetFontDefault()->Font;
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct Color{
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub alpha: u8,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct Vector2{
    pub x: f32,
    pub y: f32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct Image {
    pub data: *mut core::ffi::c_void,
    pub width: i32,
    pub height: i32,
    pub mipmaps: i32,
    pub format: i32,
}

// GlyphInfo, font characters glyphs info
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct GlyphInfo {
    pub value: i32,              // Character value (Unicode)
    pub offsetX: i32,            // Character offset X when drawing
    pub offsetY: i32,            // Character offset Y when drawing
    pub advanceX: i32,           // Character advance position X
    pub image: Image,            // Character image data
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct Rectangle {
    pub x: f32,                // Rectangle top-left corner position x
    pub y: f32,                // Rectangle top-left corner position y
    pub width: f32,            // Rectangle width
    pub height: f32,           // Rectangle height
}

// Texture, tex data stored in GPU memory (VRAM)
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct Texture {
    pub id: u32,        // OpenGL texture id
    pub width: i32,              // Texture base width
    pub height: i32,             // Texture base height
    pub mipmaps: i32,            // Mipmap levels, 1 by default
    pub format: i32,             // Data format (PixelFormat type)
}

// Font, font texture and GlyphInfo array data
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct Font {
    pub baseSize: i32,           // Base size (default chars height)
    pub glyphCount: i32,         // Number of glyph characters
    pub glyphPadding: i32,       // Padding around the glyph characters
    pub texture: Texture,      // Texture atlas containing the glyphs
    pub recs: *mut Rectangle,        // Rectangles in texture for the glyphs
    pub glyphs: *mut GlyphInfo,      // Glyphs info data
}

enum MouseButton{
    MOUSE_BUTTON_LEFT    = 0,       // Mouse button left
}

enum ConfigFlags{
    FLAG_WINDOW_RESIZABLE   = 0x00000004,   // Set to allow resizable window
}

// Custom raylib color palette for amazing visuals on WHITE background
const LIME:Color       = Color{ r:0, g:158, b:47, alpha:255 };      // Lime
const WHITE:Color      = Color{ r:255, g:255, b:255, alpha:255 };   // White
const BLACK:Color      = Color{ r:0, g:0, b: 0, alpha:255 };         // Black

const GRID_OFFSCREEN:i32 = 20;

unsafe fn RenderCells(grid:Vec<Vec<bool>>){
    for y in GRID_OFFSCREEN/2..(grid.len() as i32){
        for x in GRID_OFFSCREEN/2..(grid[y as usize].len() as i32){
            if grid[y as usize][x as usize] == false{
                DrawRectangle(((x*25)-((GRID_OFFSCREEN/2)*25)) as i32, ((y*25)-((GRID_OFFSCREEN/2)*25)) as i32, 25,25, BLACK);
            }else{
                DrawRectangle(((x*25)-((GRID_OFFSCREEN/2)*25)) as i32, ((y*25)-((GRID_OFFSCREEN/2)*25)) as i32, 25,25, WHITE);
            }
            DrawRectangleLines(((x*25)-((GRID_OFFSCREEN/2)*25)) as i32, ((y*25)-((GRID_OFFSCREEN/2)*25)) as i32, 25,25, Color{r:50,g:50,b:50,alpha:255});
        }
    }
}

fn UpdateCells(grid: Vec<Vec<bool>>)->Vec<Vec<bool>>{
    let mut new_grid = grid.clone();

    for y in 0..grid.len(){
        for x in 0.. grid[y].len(){
            let mut live_neighbours = 0;
            //bottom neighbour
            if (x != grid[y].len()-1){
                if(grid[y][x+1]){live_neighbours+=1;}
            }
            //top neighbour
            if (x != 0){
                if(grid[y][x-1]){live_neighbours+=1;}
            }
            //right neighbour
            if(y != grid.len()-1){
                if(grid[y+1][x]){live_neighbours+=1;}
            }
            //left neighbour
            if(y != 0){
                if(grid[y-1][x]){live_neighbours+=1;}
            }
            //top left diagonal neighbour
            if(x != 0 && y != 0){
                if(grid[y-1][x-1]){live_neighbours+=1;}
            }
            //top left diagonal neighbour
            if(x != grid[y].len()-1 && y != 0){
                if(grid[y-1][x+1]){live_neighbours+=1;}
            }
            //bottom right diagonal neighbour
            if(x != grid[y].len()-1 && y != grid.len()-1){
                if(grid[y+1][x+1]){live_neighbours+=1;}
            }
            //bottom left diagonal neighbour
            if(x != 0 && y != grid.len()-1){
                if(grid[y+1][x-1]){live_neighbours+=1;}
            }
            if (grid[y][x]) && (live_neighbours < 2) || (live_neighbours > 3){
                new_grid[y][x] = false;
            }
            else if(live_neighbours == 3){
                new_grid[y][x] = true;
            }
        }
    }
    return new_grid;
}

fn main(){
unsafe{
    let mut WIDTH = 800;
    let mut HEIGHT = 600;
    SetConfigFlags(ConfigFlags::FLAG_WINDOW_RESIZABLE as u32);
    InitWindow(WIDTH,HEIGHT, CString::new("PBL's GOL").unwrap().as_ptr());
    let mut grid = vec![vec![false; ((WIDTH/25)+GRID_OFFSCREEN) as usize]; ((HEIGHT/25)+GRID_OFFSCREEN) as usize];
    let mut refresh_timer = Instant::now();
    let mut cleanup_timer = Instant::now();
    let mut is_playing = false;
    let mut is_playing_text = "Pause";
    let mut delay = 100;
    let fontSize = 40;
    let mut debugToggle = false;
    let mut helpToggle = false;
    while !WindowShouldClose(){
        BeginDrawing();
        ClearBackground(Color {r:18,g:18,b:18,alpha:255});
        RenderCells(grid.clone());

        if(IsMouseButtonPressed(MouseButton::MOUSE_BUTTON_LEFT as i32)){
            let mousePos = GetMousePosition();
            let grid_x = ((mousePos.x+(((GRID_OFFSCREEN/2) as f32)*25.0))/25.0);
            let grid_y = ((mousePos.y+(((GRID_OFFSCREEN/2) as f32)*25.0))/25.0);
            grid[grid_y.floor() as usize][grid_x.floor() as usize] = !grid[grid_y.floor() as usize][grid_x.floor() as usize];
        }
        if(IsKeyPressed(32)){ // space
            is_playing = !is_playing;
            if(is_playing){is_playing_text = "Play";}else{is_playing_text = "Pause";}
        }
        if(IsKeyPressed(264)) {//key down
            delay += 20;
        }
        if(IsKeyPressed(265)) {//key up
            if delay >= 20 {
                delay -= 20;
            }
        }
        if(IsKeyPressed(82)) {// R
            grid = vec![vec![false; ((WIDTH/25)+GRID_OFFSCREEN) as usize]; ((HEIGHT/25)+GRID_OFFSCREEN) as usize];
            //delay = 360;
            is_playing = false;
            is_playing_text = "Pause";
        }
        if(IsKeyPressed(292)) { // F3
            debugToggle = !debugToggle;
        }
        if(IsKeyPressed(72)){
            helpToggle = !helpToggle;
        }
        let text_cstr = CString::new(is_playing_text).unwrap();
        let text_width = MeasureText(text_cstr.as_ptr(), fontSize);
        DrawText(text_cstr.as_ptr(), WIDTH-text_width-10, 10, fontSize, Color{r:255, g:255,b:255,alpha:128});
        DrawText(CString::new(format!("Update rate : {}ms", delay)).unwrap().as_ptr(), 10, 10, fontSize, Color{r:255, g:255,b:255,alpha:128});
        //DrawFPS(200,200);
        if(IsWindowResized()){
            let new_WIDTH = GetScreenWidth();
            let new_HEIGHT = GetScreenHeight();
            let new_grid_x = ((new_WIDTH/25)+GRID_OFFSCREEN); 
            let new_grid_y = ((new_HEIGHT/25)+GRID_OFFSCREEN);
            // expanding
            if(new_grid_x > grid[0].len() as i32){
                for i in 0..grid.len() as i32{
                    for j in grid[i as usize].len() as i32..new_grid_x{
                        grid[i as usize].push(false);
                    }
                }
            }
            if(new_grid_y > grid.len() as i32){
                for j in grid.len() as i32..new_grid_y{
                    grid.push(vec![false; grid[0].len()]);
                }
            }
            //shrinking
            if(new_grid_x < grid[0].len() as i32){
                for i in 0..grid.len() as i32{
                    for j in new_grid_x..grid[i as usize].len() as i32{
                        grid[i as usize].pop();
                    }
                }
            }
            if(new_grid_y < grid.len() as i32){
                for j in new_grid_y..grid.len() as i32{
                    grid.pop();
                }
            }
            WIDTH = new_WIDTH;
            HEIGHT = new_HEIGHT;
        }

        if(debugToggle){
            DrawFPS((WIDTH/2)-50, HEIGHT/2);
            let text_cstr = CString::new(format!("On screen cells : x:{};y:{}\nTotal cells : x:{};y:{}",((WIDTH/25) as f32).floor(), ((HEIGHT/25) as f32).floor(), grid[0].len(), grid.len())).unwrap();
            let text_width = MeasureText(text_cstr.as_ptr(), 20);
            DrawText(text_cstr.as_ptr(), WIDTH/2-(text_width/2), (HEIGHT/2)+20, 20, LIME);
        }
        let text_cstr = CString::new("Press H to toggle help!").unwrap();
        let text_width = MeasureText(text_cstr.as_ptr(), 20);
        DrawText(text_cstr.as_ptr(), 10, HEIGHT-25, 20, Color{r:255, g:255,b:255,alpha:128});

        if(helpToggle){
            let text_cstr = CString::new("Space : pauses/plays the simulation\nArrow up/down : \nincreases/decreases simulation speed\nR : resets the grid\nF3 : shows debug info").unwrap();
            let text_size = MeasureTextEx(GetFontDefault(), text_cstr.as_ptr(), 20.0, 20.0/10.0);
            DrawText(text_cstr.as_ptr(), 10, ((HEIGHT as f32)-text_size.y-30.0) as i32, 20, Color{r:255, g:255,b:255,alpha:128});
        }

        EndDrawing();
        if(is_playing && refresh_timer.elapsed() >= Duration::from_millis(delay)){
            grid = UpdateCells(grid);
            refresh_timer = Instant::now();
        }
        if(cleanup_timer.elapsed() >= Duration::from_secs(5)){
            for i in 0..grid.len(){
                for j in 0..grid[i].len(){
                    if(j > ((WIDTH/25)+10) as usize && grid[i][j] == true){grid[i][j] = false;}
                    if(j < 10 && grid[i][j] == true){grid[i][j] = false;}
                    if(i > ((WIDTH/25)+10) as usize && grid[i][j] == true){grid[i][j] = false;}
                    if(i < 10 && grid[i][j] == true){grid[i][j] = false;}
                }
            }
            cleanup_timer = Instant::now();
        }
    }

}
}
