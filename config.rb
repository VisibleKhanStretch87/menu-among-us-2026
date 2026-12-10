# frozen_string_literal: true

module Menu
  BUILD = 'gzbr-b4a61b'
  SCORES = { "core" => 9, "utils" => 3, "misc" => 1 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 3 }.keys.sort
  end
end

puts Menu::BUILD if $PROGRAM_NAME == __FILE__
# 783b-78df
