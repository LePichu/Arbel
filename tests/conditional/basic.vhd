-- This file tests basic conditional analysis.
library ieee;
use ieee.std_logic_1164.all;

entity test is
end entity;

architecture rtl of test is
--?if TOOL = "ghdl" then
    signal dbg : std_logic;  -- valid VHDL-2008
--?elsif TOOL = "vivado" then
    -- some 2019-only construct would go here
--?else
    signal fallback : std_logic;
--?end if
begin
end architecture;
